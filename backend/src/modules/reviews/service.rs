//! Reviews (Phase 5) — PRD sections 5.8 and 6.5, ARCHITECTURE.md
//! section 10, DATABASE.md section 13.
//!
//! Rules enforced here:
//!   * only a customer with a DELIVERED order containing the product
//!     may review it (403 `NOT_PURCHASED` otherwise);
//!   * one review per user per product (409 on a second POST — edit
//!     the existing one instead; the unique index backs this up);
//!   * new and edited reviews (re-)enter moderation as `pending`;
//!   * only `approved` reviews are public, and the product's stored
//!     `rating` summary is recomputed from approved reviews whenever
//!     a review is created, edited, deleted, or moderated.

use std::collections::HashMap;

use mongodb::bson::{doc, oid::ObjectId, Bson, DateTime, Document};

use crate::{
    common::{
        errors::{AppError, AppResult},
        pagination::PaginationParams,
        responses::PaginatedData,
    },
    modules::{
        audit::{model::change_doc, service::AuditService},
        orders::repository::OrderRepository,
        products::repository::ProductRepository,
        users::repository::UserRepository,
    },
};

use super::{
    dto::{
        AdminReviewQuery, CreateReviewRequest, PublicReviewList, RatingDistribution,
        RatingSummary, ReviewEligibility, ReviewResponse, UpdateReviewRequest,
    },
    model::{
        AdminResponse, Review, STATUS_APPROVED, STATUS_HIDDEN, STATUS_PENDING, STATUS_REJECTED,
    },
    repository::ReviewRepository,
};

const MAX_COMMENT_LEN: usize = 2_000;
const MAX_TITLE_LEN: usize = 120;
const MAX_IMAGES: usize = 5;

/// Pure rating summary over a set of ratings (unit-tested).
pub fn summarize(ratings: &[i64]) -> RatingSummary {
    let mut distribution = RatingDistribution {
        one: 0,
        two: 0,
        three: 0,
        four: 0,
        five: 0,
    };
    let mut sum: i64 = 0;
    for rating in ratings {
        sum += rating;
        match rating {
            1 => distribution.one += 1,
            2 => distribution.two += 1,
            3 => distribution.three += 1,
            4 => distribution.four += 1,
            5 => distribution.five += 1,
            _ => {}
        }
    }
    let count = ratings.len() as i64;
    let average = if count == 0 {
        0.0
    } else {
        ((sum as f64 / count as f64) * 100.0).round() / 100.0
    };
    RatingSummary {
        average,
        count,
        distribution,
    }
}

fn validate_rating(rating: i64) -> AppResult<()> {
    if !(1..=5).contains(&rating) {
        return Err(AppError::Validation(
            "rating must be between 1 and 5".into(),
        ));
    }
    Ok(())
}

fn validate_comment(comment: &str) -> AppResult<String> {
    let trimmed = comment.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation("comment is required".into()));
    }
    if trimmed.chars().count() > MAX_COMMENT_LEN {
        return Err(AppError::Validation(format!(
            "comment must be at most {MAX_COMMENT_LEN} characters"
        )));
    }
    Ok(trimmed.to_string())
}

fn validate_title(title: &Option<String>) -> AppResult<Option<String>> {
    match title {
        Some(t) => {
            let trimmed = t.trim();
            if trimmed.is_empty() {
                Ok(None)
            } else if trimmed.chars().count() > MAX_TITLE_LEN {
                Err(AppError::Validation(format!(
                    "title must be at most {MAX_TITLE_LEN} characters"
                )))
            } else {
                Ok(Some(trimmed.to_string()))
            }
        }
        None => Ok(None),
    }
}

fn validate_images(images: &[String]) -> AppResult<Vec<String>> {
    if images.len() > MAX_IMAGES {
        return Err(AppError::Validation(format!(
            "at most {MAX_IMAGES} images per review"
        )));
    }
    Ok(images.to_vec())
}

#[derive(Clone)]
pub struct ReviewService {
    reviews: ReviewRepository,
    products: ProductRepository,
    orders: OrderRepository,
    users: UserRepository,
    audit: AuditService,
}

impl ReviewService {
    pub fn new(db: &mongodb::Database) -> Self {
        Self {
            reviews: ReviewRepository::new(db),
            products: ProductRepository::new(db),
            orders: OrderRepository::new(db),
            users: UserRepository::new(db),
            audit: AuditService::new(db),
        }
    }

    fn parse_product_id(raw: &str) -> AppResult<ObjectId> {
        ObjectId::parse_str(raw)
            .map_err(|_| AppError::NotFound("product not found".to_string()))
    }

    fn parse_review_id(raw: &str) -> AppResult<ObjectId> {
        ObjectId::parse_str(raw)
            .map_err(|_| AppError::NotFound("review not found".to_string()))
    }

    async fn require_product(&self, product_id: ObjectId) -> AppResult<()> {
        self.products
            .find_by_id(product_id)
            .await?
            .map(|_| ())
            .ok_or_else(|| AppError::NotFound("product not found".to_string()))
    }

    async fn author_names(&self, reviews: &[Review]) -> HashMap<ObjectId, String> {
        let mut ids: Vec<ObjectId> = reviews.iter().map(|r| r.user_id).collect();
        ids.sort();
        ids.dedup();
        match self.users.find_by_ids(&ids).await {
            Ok(users) => users
                .into_iter()
                .filter_map(|u| u.id.map(|id| (id, u.name)))
                .collect(),
            Err(_) => HashMap::new(),
        }
    }

    fn to_responses(
        reviews: &[Review],
        names: &HashMap<ObjectId, String>,
    ) -> Vec<ReviewResponse> {
        reviews
            .iter()
            .map(|r| {
                ReviewResponse::from_review(
                    r,
                    names.get(&r.user_id).cloned().unwrap_or_default(),
                )
            })
            .collect()
    }

    /// Recompute and store the product's rating summary from its
    /// approved reviews.
    async fn recompute_product_rating(&self, product_id: ObjectId) -> AppResult<()> {
        let ratings = self.reviews.approved_ratings(product_id).await?;
        let summary = summarize(&ratings);
        self.products
            .update_rating(product_id, summary.average, summary.count)
            .await
    }

    // -----------------------------------------------------------------
    // Customer side
    // -----------------------------------------------------------------

    pub async fn create(
        &self,
        user_id: ObjectId,
        product_raw: &str,
        input: CreateReviewRequest,
    ) -> AppResult<ReviewResponse> {
        let product_id = Self::parse_product_id(product_raw)?;
        self.require_product(product_id).await?;
        validate_rating(input.rating)?;
        let comment = validate_comment(&input.comment)?;
        let title = validate_title(&input.title)?;
        let images = validate_images(&input.images)?;

        if self
            .reviews
            .find_by_product_user(product_id, user_id)
            .await?
            .is_some()
        {
            return Err(AppError::Conflict(
                "you have already reviewed this product; edit your existing review instead"
                    .into(),
            ));
        }
        let order = self
            .orders
            .find_delivered_with_product(user_id, product_id)
            .await?
            .ok_or_else(|| {
                AppError::NotPurchased(
                    "you can only review a product from an order that has been delivered"
                        .into(),
                )
            })?;

        let now = DateTime::now();
        let review = Review {
            id: None,
            product_id,
            user_id,
            order_id: order.id,
            rating: input.rating,
            title,
            comment,
            images,
            is_verified_purchase: true,
            status: STATUS_PENDING.to_string(),
            admin_response: None,
            created_at: now,
            updated_at: now,
        };
        let id = match self.reviews.insert(&review).await {
            Ok(id) => id,
            // Unique index on {productId, userId} raced the pre-check.
            Err(AppError::Database(msg)) if msg.contains("E11000") => {
                return Err(AppError::Conflict(
                    "you have already reviewed this product; edit your existing review instead"
                        .into(),
                ))
            }
            Err(err) => return Err(err),
        };
        let mut stored = review;
        stored.id = Some(id);
        let names = self.author_names(&[stored.clone()]).await;
        Ok(Self::to_responses(&[stored], &names).into_iter().next().unwrap())
    }

    pub async fn list_public(
        &self,
        product_raw: &str,
        pagination: &PaginationParams,
    ) -> AppResult<PublicReviewList> {
        let product_id = Self::parse_product_id(product_raw)?;
        self.require_product(product_id).await?;
        let (reviews, total) = self
            .reviews
            .list_public(product_id, pagination.skip(), pagination.limit())
            .await?;
        let ratings = self.reviews.approved_ratings(product_id).await?;
        let names = self.author_names(&reviews).await;
        Ok(PublicReviewList {
            summary: summarize(&ratings),
            items: Self::to_responses(&reviews, &names),
            pagination: pagination.meta(total),
        })
    }

    pub async fn eligibility(
        &self,
        user_id: ObjectId,
        product_raw: &str,
    ) -> AppResult<ReviewEligibility> {
        let product_id = Self::parse_product_id(product_raw)?;
        self.require_product(product_id).await?;
        if let Some(existing) = self
            .reviews
            .find_by_product_user(product_id, user_id)
            .await?
        {
            let names = self.author_names(&[existing.clone()]).await;
            return Ok(ReviewEligibility {
                can_review: false,
                reason: Some("already_reviewed".to_string()),
                existing_review: Self::to_responses(&[existing], &names)
                    .into_iter()
                    .next(),
            });
        }
        let purchased = self
            .orders
            .find_delivered_with_product(user_id, product_id)
            .await?
            .is_some();
        Ok(ReviewEligibility {
            can_review: purchased,
            reason: if purchased {
                None
            } else {
                Some("not_purchased".to_string())
            },
            existing_review: None,
        })
    }

    async fn load_own(&self, user_id: ObjectId, raw_id: &str) -> AppResult<Review> {
        let id = Self::parse_review_id(raw_id)?;
        let review = self
            .reviews
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::NotFound("review not found".to_string()))?;
        if review.user_id != user_id {
            // Same 404 as a missing review: don't leak existence.
            return Err(AppError::NotFound("review not found".to_string()));
        }
        Ok(review)
    }

    pub async fn update(
        &self,
        user_id: ObjectId,
        raw_id: &str,
        input: UpdateReviewRequest,
    ) -> AppResult<ReviewResponse> {
        let mut review = self.load_own(user_id, raw_id).await?;
        if let Some(rating) = input.rating {
            validate_rating(rating)?;
            review.rating = rating;
        }
        if let Some(comment) = &input.comment {
            review.comment = validate_comment(comment)?;
        }
        if input.title.is_some() {
            review.title = validate_title(&input.title)?;
        }
        if let Some(images) = &input.images {
            review.images = validate_images(images)?;
        }
        // Editing re-enters moderation.
        review.status = STATUS_PENDING.to_string();
        review.updated_at = DateTime::now();
        let product_id = review.product_id;
        self.reviews.replace(&review).await?;
        self.recompute_product_rating(product_id).await?;
        let names = self.author_names(&[review.clone()]).await;
        Ok(Self::to_responses(&[review], &names).into_iter().next().unwrap())
    }

    pub async fn delete(&self, user_id: ObjectId, raw_id: &str) -> AppResult<()> {
        let review = self.load_own(user_id, raw_id).await?;
        let product_id = review.product_id;
        self.reviews.delete(review.id.unwrap_or_default()).await?;
        self.recompute_product_rating(product_id).await
    }

    // -----------------------------------------------------------------
    // Admin side
    // -----------------------------------------------------------------

    pub async fn admin_list(
        &self,
        query: &AdminReviewQuery,
    ) -> AppResult<PaginatedData<ReviewResponse>> {
        let mut conditions: Vec<Document> = Vec::new();
        if let Some(status) = &query.status {
            if !super::model::REVIEW_STATUSES.contains(&status.as_str()) {
                return Err(AppError::Validation(format!(
                    "unknown review status: {status}"
                )));
            }
            conditions.push(doc! { "status": status });
        }
        if let Some(raw) = &query.product_id {
            let product_id = ObjectId::parse_str(raw)
                .map_err(|_| AppError::Validation("productId is not a valid id".into()))?;
            conditions.push(doc! { "productId": product_id });
        }
        if let Some(rating) = query.rating {
            validate_rating(rating)?;
            conditions.push(doc! { "rating": rating });
        }
        let filter = if conditions.is_empty() {
            doc! {}
        } else {
            doc! { "$and": conditions }
        };
        let pagination = query.pagination();
        let (reviews, total) = self
            .reviews
            .list_admin(filter, pagination.skip(), pagination.limit())
            .await?;
        let names = self.author_names(&reviews).await;
        Ok(PaginatedData {
            items: Self::to_responses(&reviews, &names),
            pagination: pagination.meta(total),
        })
    }

    async fn load_any(&self, raw_id: &str) -> AppResult<Review> {
        let id = Self::parse_review_id(raw_id)?;
        self.reviews
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::NotFound("review not found".to_string()))
    }

    pub async fn admin_set_status(
        &self,
        admin_id: ObjectId,
        raw_id: &str,
        status: &str,
    ) -> AppResult<ReviewResponse> {
        let status = status.trim().to_lowercase();
        if ![STATUS_APPROVED, STATUS_REJECTED, STATUS_HIDDEN].contains(&status.as_str()) {
            return Err(AppError::Validation(format!(
                "status must be one of: approved, rejected, hidden (got {status})"
            )));
        }
        let mut review = self.load_any(raw_id).await?;
        let previous = review.status.clone();
        review.status = status.clone();
        review.updated_at = DateTime::now();
        let product_id = review.product_id;
        self.reviews.replace(&review).await?;
        self.recompute_product_rating(product_id).await?;
        self.audit
            .record(
                admin_id,
                "review.moderated",
                "review",
                review.id.map(|i| i.to_hex()).unwrap_or_default(),
                change_doc(&[(
                    "status",
                    Bson::String(previous),
                    Bson::String(status),
                )]),
            )
            .await;
        let names = self.author_names(&[review.clone()]).await;
        Ok(Self::to_responses(&[review], &names).into_iter().next().unwrap())
    }

    pub async fn admin_set_reply(
        &self,
        admin_id: ObjectId,
        raw_id: &str,
        message: &str,
    ) -> AppResult<ReviewResponse> {
        let message = message.trim();
        if message.is_empty() {
            return Err(AppError::Validation("reply message is required".into()));
        }
        if message.chars().count() > MAX_COMMENT_LEN {
            return Err(AppError::Validation(format!(
                "reply must be at most {MAX_COMMENT_LEN} characters"
            )));
        }
        let mut review = self.load_any(raw_id).await?;
        let is_new = review.admin_response.is_none();
        review.admin_response = Some(AdminResponse {
            message: message.to_string(),
            responded_by: admin_id,
            responded_at: DateTime::now(),
        });
        review.updated_at = DateTime::now();
        self.reviews.replace(&review).await?;
        self.audit
            .record(
                admin_id,
                if is_new {
                    "review.replied"
                } else {
                    "review.reply_updated"
                },
                "review",
                review.id.map(|i| i.to_hex()).unwrap_or_default(),
                change_doc(&[]),
            )
            .await;
        let names = self.author_names(&[review.clone()]).await;
        Ok(Self::to_responses(&[review], &names).into_iter().next().unwrap())
    }

    pub async fn admin_delete_reply(
        &self,
        admin_id: ObjectId,
        raw_id: &str,
    ) -> AppResult<ReviewResponse> {
        let mut review = self.load_any(raw_id).await?;
        if review.admin_response.is_none() {
            return Err(AppError::NotFound("this review has no store reply".into()));
        }
        review.admin_response = None;
        review.updated_at = DateTime::now();
        self.reviews.replace(&review).await?;
        self.audit
            .record(
                admin_id,
                "review.reply_deleted",
                "review",
                review.id.map(|i| i.to_hex()).unwrap_or_default(),
                change_doc(&[]),
            )
            .await;
        let names = self.author_names(&[review.clone()]).await;
        Ok(Self::to_responses(&[review], &names).into_iter().next().unwrap())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summarize_empty() {
        let s = summarize(&[]);
        assert_eq!(s.count, 0);
        assert_eq!(s.average, 0.0);
        assert_eq!(s.distribution.five, 0);
    }

    #[test]
    fn summarize_distribution_and_average() {
        let s = summarize(&[5, 4, 5, 1, 3, 5]);
        assert_eq!(s.count, 6);
        assert_eq!(s.distribution.five, 3);
        assert_eq!(s.distribution.four, 1);
        assert_eq!(s.distribution.three, 1);
        assert_eq!(s.distribution.two, 0);
        assert_eq!(s.distribution.one, 1);
        assert_eq!(s.average, 3.83); // 23/6 = 3.8333 -> 3.83
    }

    #[test]
    fn validation_bounds() {
        assert!(validate_rating(1).is_ok());
        assert!(validate_rating(5).is_ok());
        assert!(validate_rating(0).is_err());
        assert!(validate_rating(6).is_err());
        assert!(validate_comment("  hello  ").is_ok());
        assert!(validate_comment("   ").is_err());
        assert!(validate_images(&vec!["a".to_string(); 6]).is_err());
        assert!(validate_images(&vec!["a".to_string(); 5]).is_ok());
    }
}
