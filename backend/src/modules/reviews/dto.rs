use serde::{Deserialize, Serialize};

use crate::common::pagination::{PaginationMeta, PaginationParams};

use super::model::Review;

fn rfc3339(dt: mongodb::bson::DateTime) -> String {
    chrono::DateTime::from_timestamp_millis(dt.timestamp_millis())
        .map(|c| c.to_rfc3339())
        .unwrap_or_default()
}

/// A store reply, clearly marked as such for API consumers.
#[derive(Debug, Clone, Serialize)]
pub struct AdminResponseDto {
    pub message: String,
    pub responded_by: String,
    pub responded_at: String,
    /// Always true — distinguishes the store's reply from customer
    /// content in the UI.
    pub is_store_reply: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ReviewResponse {
    pub id: String,
    pub product_id: String,
    pub user_id: String,
    /// Display name of the author (resolved from the user record;
    /// empty when the account no longer exists).
    pub user_name: String,
    pub order_id: Option<String>,
    pub rating: i64,
    pub title: Option<String>,
    pub comment: String,
    pub images: Vec<String>,
    pub is_verified_purchase: bool,
    pub status: String,
    pub admin_response: Option<AdminResponseDto>,
    pub created_at: String,
    pub updated_at: String,
}

impl ReviewResponse {
    pub fn from_review(review: &Review, user_name: String) -> Self {
        Self {
            id: review.id.map(|id| id.to_hex()).unwrap_or_default(),
            product_id: review.product_id.to_hex(),
            user_id: review.user_id.to_hex(),
            user_name,
            order_id: review.order_id.map(|id| id.to_hex()),
            rating: review.rating,
            title: review.title.clone(),
            comment: review.comment.clone(),
            images: review.images.clone(),
            is_verified_purchase: review.is_verified_purchase,
            status: review.status.clone(),
            admin_response: review.admin_response.as_ref().map(|r| AdminResponseDto {
                message: r.message.clone(),
                responded_by: r.responded_by.to_hex(),
                responded_at: rfc3339(r.responded_at),
                is_store_reply: true,
            }),
            created_at: rfc3339(review.created_at),
            updated_at: rfc3339(review.updated_at),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct RatingDistribution {
    #[serde(rename = "1")]
    pub one: i64,
    #[serde(rename = "2")]
    pub two: i64,
    #[serde(rename = "3")]
    pub three: i64,
    #[serde(rename = "4")]
    pub four: i64,
    #[serde(rename = "5")]
    pub five: i64,
}

/// Rating summary over APPROVED reviews only.
#[derive(Debug, Clone, Serialize)]
pub struct RatingSummary {
    /// Mean rating, rounded to two decimals (0 when no reviews).
    pub average: f64,
    pub count: i64,
    pub distribution: RatingDistribution,
}

/// Public review listing: the rating summary plus one page of
/// approved reviews.
#[derive(Debug, Clone, Serialize)]
pub struct PublicReviewList {
    pub summary: RatingSummary,
    pub items: Vec<ReviewResponse>,
    pub pagination: PaginationMeta,
}

#[derive(Debug, Deserialize)]
pub struct CreateReviewRequest {
    pub rating: i64,
    #[serde(default)]
    pub title: Option<String>,
    pub comment: String,
    #[serde(default)]
    pub images: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateReviewRequest {
    #[serde(default)]
    pub rating: Option<i64>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub comment: Option<String>,
    #[serde(default)]
    pub images: Option<Vec<String>>,
}

/// Whether the signed-in user may review this product, and why not
/// when they may not. `existing_review` is included when they already
/// reviewed it, so the UI can offer editing instead.
#[derive(Debug, Clone, Serialize)]
pub struct ReviewEligibility {
    pub can_review: bool,
    /// `not_purchased` | `already_reviewed` | null
    pub reason: Option<String>,
    pub existing_review: Option<ReviewResponse>,
}

#[derive(Debug, Deserialize)]
pub struct AdminReviewQuery {
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default, alias = "productId")]
    pub product_id: Option<String>,
    #[serde(default)]
    pub rating: Option<i64>,
    #[serde(default)]
    pub page: Option<u64>,
    #[serde(default)]
    pub limit: Option<u64>,
}

impl AdminReviewQuery {
    /// Pagination as the shared value type. `page`/`limit` are direct
    /// fields rather than a `#[serde(flatten)]` PaginationParams:
    /// serde_urlencoded cannot coerce numbers inside a flattened
    /// struct ("invalid type: string \"1\", expected u64"), which
    /// made every paginated admin request fail with 400.
    pub fn pagination(&self) -> PaginationParams {
        PaginationParams {
            page: self.page.unwrap_or(1),
            limit: self.limit.unwrap_or(20),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct SetReviewStatusRequest {
    pub status: String,
}

#[derive(Debug, Deserialize)]
pub struct ReviewReplyRequest {
    pub message: String,
}
