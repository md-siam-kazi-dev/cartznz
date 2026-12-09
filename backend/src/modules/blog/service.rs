use std::collections::HashMap;

use futures_util::TryStreamExt;
use mongodb::{
    bson::{doc, oid::ObjectId, Bson, DateTime, Document},
    options::{FindOptions, ReturnDocument},
    Collection, Database,
};

use crate::{
    common::{
        errors::{AppError, AppResult},
        pagination::PaginationParams,
        responses::PaginatedData,
        slug::{slugify, suffixed_slug},
    },
    modules::{
        audit::{model::change_doc, service::AuditService},
        cj::mapping::html_to_text,
        products::model::Product,
        users::model::User,
    },
};

use super::{
    dto::{
        AdminListQuery, BlogCategoryResponse, BlogPostAdmin, BlogPostDetail, BlogPostSummary,
        BlogStats, BlogTagResponse, NamedRef, PublicListQuery, RelatedProduct, ScheduleRequest,
        UpsertCategoryRequest, UpsertPostRequest, UpsertTagRequest, rfc3339, rfc3339_opt,
    },
    model::{
        BlogCategory, BlogPost, BlogTag, STATUS_DRAFT, STATUS_PUBLISHED, STATUS_SCHEDULED,
    },
};

const MAX_TITLE_CHARS: usize = 200;
const MAX_EXCERPT_CHARS: usize = 320;
const MAX_CONTENT_CHARS: usize = 2_000_000;
const WORDS_PER_MINUTE: usize = 200;

/// The Mongo filter matching publicly visible posts at `now`:
/// published, plus scheduled posts whose time has arrived (they
/// go live on their own — no cron or status flip required).
pub fn public_filter(now: DateTime) -> Document {
    doc! {
        "$or": [
            { "status": STATUS_PUBLISHED },
            { "status": STATUS_SCHEDULED, "scheduledAt": { "$lte": now } },
        ]
    }
}

/// Escape user input before embedding it in a Mongo `$regex`, so
/// a search string can never become a regex injection.
pub fn escape_regex(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        if "\\^$.|?*+()[]{}".contains(ch) {
            out.push('\\');
        }
        out.push(ch);
    }
    out
}

/// Reading time from plain text: ceil(words / 200), at least one
/// minute for any non-empty body.
pub fn reading_time_minutes(content_text: &str) -> i32 {
    let words = content_text.split_whitespace().count();
    if words == 0 {
        0
    } else {
        (words.div_ceil(WORDS_PER_MINUTE) as i32).max(1)
    }
}

/// Derive an excerpt from the body text when the admin left it
/// blank: the first ~160 chars, cut on a word boundary.
pub fn derive_excerpt(content_text: &str) -> String {
    let flat = content_text.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() <= 160 {
        return flat;
    }
    let truncated: String = flat.chars().take(160).collect();
    match truncated.rfind(' ') {
        Some(i) if i > 40 => format!("{}…", &truncated[..i]),
        _ => format!("{truncated}…"),
    }
}

fn pagination_of(page: Option<i64>, limit: Option<i64>) -> PaginationParams {
    PaginationParams {
        page: page.unwrap_or(1).max(1) as u64,
        limit: limit.unwrap_or(20).clamp(1, 100) as u64,
    }
}

fn parse_ids(values: &[String], field: &str) -> AppResult<Vec<ObjectId>> {
    values
        .iter()
        .map(|v| {
            ObjectId::parse_str(v)
                .map_err(|_| AppError::Validation(format!("invalid {field} id: {v}")))
        })
        .collect()
}

fn parse_scheduled_at(value: &str) -> AppResult<DateTime> {
    let parsed = chrono::DateTime::parse_from_rfc3339(value.trim()).map_err(|_| {
        AppError::Validation("scheduledAt must be an ISO 8601 timestamp".into())
    })?;
    Ok(DateTime::from_millis(parsed.timestamp_millis()))
}

pub struct BlogService {
    posts: Collection<BlogPost>,
    categories: Collection<BlogCategory>,
    tags: Collection<BlogTag>,
    products: Collection<Product>,
    users: Collection<User>,
    audit: AuditService,
}

impl BlogService {
    pub fn new(db: &Database) -> Self {
        Self {
            posts: db.collection::<BlogPost>("blog_posts"),
            categories: db.collection::<BlogCategory>("blog_categories"),
            tags: db.collection::<BlogTag>("blog_tags"),
            products: db.collection::<Product>("products"),
            users: db.collection::<User>("users"),
            audit: AuditService::new(db),
        }
    }

    // -- shared helpers -----------------------------------------------------

    async fn category_map(&self) -> AppResult<HashMap<ObjectId, NamedRef>> {
        let mut map = HashMap::new();
        let mut cursor = self.categories.find(doc! {}).await?;
        while let Some(cat) = cursor.try_next().await? {
            if let Some(id) = cat.id {
                map.insert(
                    id,
                    NamedRef { id: id.to_hex(), name: cat.name.clone(), slug: cat.slug.clone() },
                );
            }
        }
        Ok(map)
    }

    async fn tag_map(&self) -> AppResult<HashMap<ObjectId, NamedRef>> {
        let mut map = HashMap::new();
        let mut cursor = self.tags.find(doc! {}).await?;
        while let Some(tag) = cursor.try_next().await? {
            if let Some(id) = tag.id {
                map.insert(
                    id,
                    NamedRef { id: id.to_hex(), name: tag.name.clone(), slug: tag.slug.clone() },
                );
            }
        }
        Ok(map)
    }

    fn summary(
        post: &BlogPost,
        cats: &HashMap<ObjectId, NamedRef>,
        tags: &HashMap<ObjectId, NamedRef>,
    ) -> BlogPostSummary {
        let resolve = |ids: &[ObjectId], map: &HashMap<ObjectId, NamedRef>| {
            ids.iter().filter_map(|id| map.get(id).cloned()).collect::<Vec<_>>()
        };
        BlogPostSummary {
            id: post.id.map(|i| i.to_hex()).unwrap_or_default(),
            title: post.title.clone(),
            slug: post.slug.clone(),
            excerpt: post.excerpt.clone(),
            featured_image: post.featured_image.clone(),
            author_name: post.author_name.clone(),
            categories: resolve(&post.category_ids, cats),
            tags: resolve(&post.tag_ids, tags),
            status: post.status.clone(),
            published_at: rfc3339_opt(post.display_date()),
            reading_time_minutes: post.reading_time_minutes,
            view_count: post.view_count,
            featured: post.featured,
            created_at: rfc3339(post.created_at),
            updated_at: rfc3339(post.updated_at),
        }
    }

    async fn summaries(&self, posts: &[BlogPost]) -> AppResult<Vec<BlogPostSummary>> {
        let cats = self.category_map().await?;
        let tags = self.tag_map().await?;
        Ok(posts.iter().map(|p| Self::summary(p, &cats, &tags)).collect())
    }

    async fn find_public(&self, filter: Document) -> AppResult<Vec<BlogPost>> {
        let mut full = public_filter(DateTime::now());
        full.extend(filter);
        let mut cursor = self.posts.find(full).await?;
        let mut out = Vec::new();
        while let Some(post) = cursor.try_next().await? {
            out.push(post);
        }
        Ok(out)
    }

    async fn count_with(&self, filter: Document) -> AppResult<u64> {
        Ok(self.posts.count_documents(filter).await?)
    }

    // -- public reads ---------------------------------------------------------

    pub async fn list_public(
        &self,
        query: PublicListQuery,
    ) -> AppResult<PaginatedData<BlogPostSummary>> {
        let pagination = pagination_of(query.page, query.limit);
        let mut filter = public_filter(DateTime::now());

        if let Some(slug) = query.category.as_deref().filter(|s| !s.trim().is_empty()) {
            let category = self
                .categories
                .find_one(doc! { "slug": slug })
                .await?
                .ok_or_else(|| AppError::NotFound("blog category not found".into()))?;
            filter.insert("categoryIds", doc! { "$in": [category.id.unwrap_or_default()] });
        }
        if let Some(slug) = query.tag.as_deref().filter(|s| !s.trim().is_empty()) {
            let tag = self
                .tags
                .find_one(doc! { "slug": slug })
                .await?
                .ok_or_else(|| AppError::NotFound("blog tag not found".into()))?;
            filter.insert("tagIds", doc! { "$in": [tag.id.unwrap_or_default()] });
        }
        if let Some(q) = query.q.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            let pattern = escape_regex(q);
            let regex = doc! { "$regex": pattern, "$options": "i" };
            filter.insert(
                "$and",
                vec![doc! { "$or": [
                    { "title": regex.clone() },
                    { "excerpt": regex.clone() },
                    { "contentText": regex },
                ] }],
            );
        }
        if query.featured == Some(true) {
            filter.insert("featured", true);
        }

        let sort = match query.sort.as_deref() {
            Some("popular") => doc! { "viewCount": -1, "publishedAt": -1, "createdAt": -1 },
            Some("trending") => doc! { "viewCount": -1, "createdAt": -1 },
            _ => doc! { "publishedAt": -1, "scheduledAt": -1, "createdAt": -1 },
        };

        let total = self.count_with(filter.clone()).await?;
        let options = FindOptions::builder()
            .sort(sort)
            .skip(pagination.skip())
            .limit(pagination.limit() as i64)
            .build();
        let mut cursor = self.posts.find(filter).with_options(options).await?;
        let mut posts = Vec::new();
        while let Some(post) = cursor.try_next().await? {
            posts.push(post);
        }
        Ok(PaginatedData {
            items: self.summaries(&posts).await?,
            pagination: pagination.meta(total),
        })
    }

    pub async fn get_public_by_slug(&self, slug: &str) -> AppResult<BlogPostDetail> {
        let now = DateTime::now();
        let mut filter = public_filter(now);
        filter.insert("slug", slug);
        // Reading an article counts a view; the returned document
        // carries the incremented count.
        let post = self
            .posts
            .find_one_and_update(filter, doc! { "$inc": { "viewCount": 1 } })
            .return_document(ReturnDocument::After)
            .await?
            .ok_or_else(|| AppError::NotFound("article not found".into()))?;

        let cats = self.category_map().await?;
        let tags = self.tag_map().await?;
        let summary = Self::summary(&post, &cats, &tags);

        let related_products = self.resolve_products(&post.related_product_ids).await?;

        // Related articles: public posts sharing a category.
        let mut related = Vec::new();
        if !post.category_ids.is_empty() {
            let mut rel_filter = public_filter(now);
            rel_filter.insert(
                "categoryIds",
                doc! { "$in": post.category_ids.clone() },
            );
            rel_filter.insert("slug", doc! { "$ne": post.slug.clone() });
            let options = FindOptions::builder()
                .sort(doc! { "publishedAt": -1, "scheduledAt": -1, "createdAt": -1 })
                .limit(4)
                .build();
            let mut cursor = self.posts.find(rel_filter).with_options(options).await?;
            while let Some(p) = cursor.try_next().await? {
                related.push(Self::summary(&p, &cats, &tags));
            }
        }

        let (previous, next) = self.neighbours(&post, &cats, &tags).await?;

        Ok(BlogPostDetail {
            summary,
            content_html: post.content_html.clone(),
            seo: post.seo.clone(),
            related_products,
            related_posts: related,
            previous,
            next,
        })
    }

    /// Previous (older) and next (newer) public articles by
    /// display date, for the article page footer navigation.
    async fn neighbours(
        &self,
        post: &BlogPost,
        cats: &HashMap<ObjectId, NamedRef>,
        tags: &HashMap<ObjectId, NamedRef>,
    ) -> AppResult<(Option<BlogPostSummary>, Option<BlogPostSummary>)> {
        let Some(date) = post.display_date() else {
            return Ok((None, None));
        };
        let date_filter = |op: &str| {
            doc! { "$or": [
                { "publishedAt": { op: date } },
                { "publishedAt": Bson::Null, "scheduledAt": { op: date } },
            ] }
        };
        let fetch = |op: &str, sort: Document| {
            let mut filter = public_filter(DateTime::now());
            filter.insert("$and", vec![date_filter(op)]);
            filter.insert("slug", doc! { "$ne": post.slug.clone() });
            let options = FindOptions::builder().sort(sort).limit(1).build();
            async move {
                let mut cursor = self.posts.find(filter).with_options(options).await?;
                let mut found = None;
                if let Some(p) = cursor.try_next().await? {
                    found = Some(Self::summary(&p, cats, tags));
                }
                Ok::<_, AppError>(found)
            }
        };
        let previous = fetch(
            "$lt",
            doc! { "publishedAt": -1, "scheduledAt": -1, "createdAt": -1 },
        )
        .await?;
        let next = fetch(
            "$gt",
            doc! { "publishedAt": 1, "scheduledAt": 1, "createdAt": 1 },
        )
        .await?;
        Ok((previous, next))
    }

    async fn resolve_products(&self, ids: &[ObjectId]) -> AppResult<Vec<RelatedProduct>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let mut cursor = self
            .products
            .find(doc! { "_id": { "$in": ids.to_vec() } })
            .await?;
        let mut by_id: HashMap<ObjectId, RelatedProduct> = HashMap::new();
        while let Some(product) = cursor.try_next().await? {
            if let Some(id) = product.id {
                by_id.insert(
                    id,
                    RelatedProduct {
                        id: id.to_hex(),
                        name: product.name.clone(),
                        slug: product.slug.clone(),
                        price: product.price,
                        image: product
                            .images
                            .iter()
                            .find(|i| i.is_primary)
                            .or_else(|| product.images.first())
                            .map(|i| i.url.clone()),
                    },
                );
            }
        }
        // Preserve the admin's chosen order.
        Ok(ids.iter().filter_map(|id| by_id.get(id).cloned()).collect())
    }

    /// Articles linked to a product — the product page's
    /// "Related Buying Guides" section.
    pub async fn list_for_product(
        &self,
        product_id: &str,
    ) -> AppResult<Vec<BlogPostSummary>> {
        let oid = ObjectId::parse_str(product_id)
            .map_err(|_| AppError::Validation("invalid product id".into()))?;
        let mut filter = public_filter(DateTime::now());
        filter.insert("relatedProductIds", doc! { "$in": [oid] });
        let options = FindOptions::builder()
            .sort(doc! { "publishedAt": -1, "scheduledAt": -1, "createdAt": -1 })
            .limit(6)
            .build();
        let mut cursor = self.posts.find(filter).with_options(options).await?;
        let mut posts = Vec::new();
        while let Some(p) = cursor.try_next().await? {
            posts.push(p);
        }
        self.summaries(&posts).await
    }

    pub async fn list_categories(&self, public_only: bool) -> AppResult<Vec<BlogCategoryResponse>> {
        let counts = self.category_counts(public_only).await?;
        let mut cursor = self
            .categories
            .find(doc! {})
            .with_options(FindOptions::builder().sort(doc! { "name": 1 }).build())
            .await?;
        let mut out = Vec::new();
        while let Some(cat) = cursor.try_next().await? {
            let count = cat.id.and_then(|id| counts.get(&id).copied()).unwrap_or(0);
            out.push(BlogCategoryResponse::from_category(&cat, count));
        }
        Ok(out)
    }

    pub async fn list_tags(&self, public_only: bool) -> AppResult<Vec<BlogTagResponse>> {
        let counts = self.tag_counts(public_only).await?;
        let mut cursor = self
            .tags
            .find(doc! {})
            .with_options(FindOptions::builder().sort(doc! { "name": 1 }).build())
            .await?;
        let mut out = Vec::new();
        while let Some(tag) = cursor.try_next().await? {
            let count = tag.id.and_then(|id| counts.get(&id).copied()).unwrap_or(0);
            out.push(BlogTagResponse::from_tag(&tag, count));
        }
        Ok(out)
    }

    async fn category_counts(&self, public_only: bool) -> AppResult<HashMap<ObjectId, i64>> {
        let posts = if public_only {
            self.find_public(doc! {}).await?
        } else {
            let mut cursor = self.posts.find(doc! {}).await?;
            let mut all = Vec::new();
            while let Some(p) = cursor.try_next().await? {
                all.push(p);
            }
            all
        };
        let mut counts: HashMap<ObjectId, i64> = HashMap::new();
        for post in &posts {
            for id in &post.category_ids {
                *counts.entry(*id).or_default() += 1;
            }
        }
        Ok(counts)
    }

    async fn tag_counts(&self, public_only: bool) -> AppResult<HashMap<ObjectId, i64>> {
        let posts = if public_only {
            self.find_public(doc! {}).await?
        } else {
            let mut cursor = self.posts.find(doc! {}).await?;
            let mut all = Vec::new();
            while let Some(p) = cursor.try_next().await? {
                all.push(p);
            }
            all
        };
        let mut counts: HashMap<ObjectId, i64> = HashMap::new();
        for post in &posts {
            for id in &post.tag_ids {
                *counts.entry(*id).or_default() += 1;
            }
        }
        Ok(counts)
    }
}

// ---------------------------------------------------------------------------
// Admin writes
// ---------------------------------------------------------------------------

/// A validated, normalized post ready to persist.
struct PreparedPost {
    title: String,
    excerpt: String,
    content_html: String,
    content_text: String,
    featured_image: Option<String>,
    category_ids: Vec<ObjectId>,
    tag_ids: Vec<ObjectId>,
    related_product_ids: Vec<ObjectId>,
    featured: bool,
    status: String,
    scheduled_at: Option<DateTime>,
    seo: super::model::BlogSeo,
}

impl BlogService {
    async fn author_name(&self, author_id: ObjectId) -> String {
        match self.users.find_one(doc! { "_id": author_id }).await {
            Ok(Some(user)) if !user.name.trim().is_empty() => user.name,
            _ => "Cartznz Team".to_string(),
        }
    }

    async fn slug_taken(&self, slug: &str, exclude: Option<ObjectId>) -> AppResult<bool> {
        let mut filter = doc! { "slug": slug };
        if let Some(id) = exclude {
            filter.insert("_id", doc! { "$ne": id });
        }
        Ok(self.posts.count_documents(filter).await? > 0)
    }

    /// Resolve the slug for a write: an explicit slug must be
    /// well-formed and free (a clash is a 400, so the admin can
    /// fix it); an omitted slug is derived from the title and
    /// suffixed until free.
    async fn resolve_slug(
        &self,
        requested: Option<&str>,
        title: &str,
        exclude: Option<ObjectId>,
    ) -> AppResult<String> {
        if let Some(raw) = requested.map(str::trim).filter(|s| !s.is_empty()) {
            let slug = slugify(raw);
            if slug.is_empty() {
                return Err(AppError::Validation(
                    "slug must contain at least one letter or digit".into(),
                ));
            }
            if slug != raw {
                return Err(AppError::Validation(
                    "slug may only contain lowercase letters, digits and hyphens".into(),
                ));
            }
            if self.slug_taken(&slug, exclude).await? {
                return Err(AppError::Validation(format!(
                    "slug '{slug}' is already in use"
                )));
            }
            return Ok(slug);
        }
        let base = slugify(title);
        if base.is_empty() {
            return Err(AppError::Validation(
                "title must contain at least one letter or digit".into(),
            ));
        }
        for attempt in 1..=50 {
            let candidate = suffixed_slug(&base, attempt);
            if !self.slug_taken(&candidate, exclude).await? {
                return Ok(candidate);
            }
        }
        Err(AppError::Validation("could not generate a unique slug".into()))
    }

    async fn ensure_ids_exist(
        &self,
        categories: &[ObjectId],
        tags: &[ObjectId],
        products: &[ObjectId],
    ) -> AppResult<()> {
        if !categories.is_empty() {
            let found = self
                .categories
                .count_documents(doc! { "_id": { "$in": categories.to_vec() } })
                .await?;
            if found as usize != categories.len() {
                return Err(AppError::Validation(
                    "one or more categoryIds do not exist".into(),
                ));
            }
        }
        if !tags.is_empty() {
            let found = self
                .tags
                .count_documents(doc! { "_id": { "$in": tags.to_vec() } })
                .await?;
            if found as usize != tags.len() {
                return Err(AppError::Validation(
                    "one or more tagIds do not exist".into(),
                ));
            }
        }
        if !products.is_empty() {
            let found = self
                .products
                .count_documents(doc! { "_id": { "$in": products.to_vec() } })
                .await?;
            if found as usize != products.len() {
                return Err(AppError::Validation(
                    "one or more relatedProductIds do not exist".into(),
                ));
            }
        }
        Ok(())
    }

    fn prepare(
        &self,
        input: &UpsertPostRequest,
        existing: Option<&BlogPost>,
        now: DateTime,
    ) -> AppResult<PreparedPost> {
        let title = input.title.trim().to_string();
        if title.is_empty() || title.chars().count() > MAX_TITLE_CHARS {
            return Err(AppError::Validation(format!(
                "title is required and must be at most {MAX_TITLE_CHARS} characters"
            )));
        }
        if input.content_html.len() > MAX_CONTENT_CHARS {
            return Err(AppError::Validation("content is too large".into()));
        }
        let content_text = html_to_text(&input.content_html);
        let excerpt = match input.excerpt.as_deref().map(str::trim) {
            Some(e) if !e.is_empty() => {
                if e.chars().count() > MAX_EXCERPT_CHARS {
                    return Err(AppError::Validation(format!(
                        "excerpt must be at most {MAX_EXCERPT_CHARS} characters"
                    )));
                }
                e.to_string()
            }
            _ => derive_excerpt(&content_text),
        };

        let status = match input.status.as_deref() {
            None => existing
                .map(|p| p.status.clone())
                .unwrap_or_else(|| STATUS_DRAFT.to_string()),
            Some(s @ (STATUS_DRAFT | STATUS_PUBLISHED | STATUS_SCHEDULED)) => s.to_string(),
            Some(other) => {
                return Err(AppError::Validation(format!(
                    "status must be draft, published or scheduled (got '{other}')"
                )))
            }
        };
        let scheduled_at = if status == STATUS_SCHEDULED {
            match input
                .scheduled_at
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                Some(raw) => {
                    let at = parse_scheduled_at(raw)?;
                    if at.timestamp_millis() <= now.timestamp_millis() {
                        return Err(AppError::Validation(
                            "scheduledAt must be in the future".into(),
                        ));
                    }
                    Some(at)
                }
                None => Some(existing.and_then(|p| p.scheduled_at).ok_or_else(|| {
                    AppError::Validation(
                        "scheduledAt is required when status is scheduled".into(),
                    )
                })?),
            }
        } else {
            None
        };

        Ok(PreparedPost {
            title,
            excerpt,
            content_html: input.content_html.clone(),
            content_text,
            featured_image: input
                .featured_image
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string),
            category_ids: parse_ids(&input.category_ids, "category")?,
            tag_ids: parse_ids(&input.tag_ids, "tag")?,
            related_product_ids: parse_ids(&input.related_product_ids, "product")?,
            featured: input.featured,
            status,
            scheduled_at,
            seo: input.seo.clone(),
        })
    }

    pub async fn create_post(
        &self,
        author_id: ObjectId,
        input: UpsertPostRequest,
    ) -> AppResult<BlogPostAdmin> {
        let now = DateTime::now();
        let prepared = self.prepare(&input, None, now)?;
        self.ensure_ids_exist(
            &prepared.category_ids,
            &prepared.tag_ids,
            &prepared.related_product_ids,
        )
        .await?;
        let slug = self
            .resolve_slug(input.slug.as_deref(), &prepared.title, None)
            .await?;
        let published_at = if prepared.status == STATUS_PUBLISHED {
            Some(now)
        } else {
            None
        };
        let post = BlogPost {
            id: None,
            title: prepared.title,
            slug,
            excerpt: prepared.excerpt,
            content_html: prepared.content_html,
            content_text: prepared.content_text.clone(),
            featured_image: prepared.featured_image,
            author_id,
            author_name: self.author_name(author_id).await,
            category_ids: prepared.category_ids,
            tag_ids: prepared.tag_ids,
            related_product_ids: prepared.related_product_ids,
            status: prepared.status.clone(),
            published_at,
            scheduled_at: prepared.scheduled_at,
            reading_time_minutes: reading_time_minutes(&prepared.content_text),
            view_count: 0,
            featured: prepared.featured,
            seo: prepared.seo,
            created_at: now,
            updated_at: now,
        };
        let result = self.posts.insert_one(&post).await?;
        let id = result
            .inserted_id
            .as_object_id()
            .ok_or_else(|| AppError::Validation("insert did not return an id".into()))?;
        self.audit
            .record(
                author_id,
                "blog.post_created",
                "blog_post",
                id.to_hex(),
                change_doc(&[("status", Bson::from(""), Bson::from(post.status.as_str()))]),
            )
            .await;
        let mut stored = post;
        stored.id = Some(id);
        Ok(BlogPostAdmin::from_post(&stored))
    }

    pub async fn update_post(
        &self,
        actor_id: ObjectId,
        id: ObjectId,
        input: UpsertPostRequest,
    ) -> AppResult<BlogPostAdmin> {
        let existing = self
            .posts
            .find_one(doc! { "_id": id })
            .await?
            .ok_or_else(|| AppError::NotFound("article not found".into()))?;
        let now = DateTime::now();
        let prepared = self.prepare(&input, Some(&existing), now)?;
        self.ensure_ids_exist(
            &prepared.category_ids,
            &prepared.tag_ids,
            &prepared.related_product_ids,
        )
        .await?;
        let slug = self
            .resolve_slug(input.slug.as_deref(), &prepared.title, Some(id))
            .await?;

        // First publish stamps published_at; later edits keep the
        // original date. Unpublishing keeps the stamp for history
        // (drafts are never public regardless).
        let published_at = match prepared.status.as_str() {
            STATUS_PUBLISHED => existing.published_at.or(Some(now)),
            _ => existing.published_at,
        };

        let mut updated = existing.clone();
        updated.title = prepared.title;
        updated.slug = slug;
        updated.excerpt = prepared.excerpt;
        updated.content_html = prepared.content_html;
        updated.reading_time_minutes = reading_time_minutes(&prepared.content_text);
        updated.content_text = prepared.content_text;
        updated.featured_image = prepared.featured_image;
        updated.category_ids = prepared.category_ids;
        updated.tag_ids = prepared.tag_ids;
        updated.related_product_ids = prepared.related_product_ids;
        updated.featured = prepared.featured;
        updated.status = prepared.status.clone();
        updated.published_at = published_at;
        updated.scheduled_at = prepared.scheduled_at;
        updated.seo = prepared.seo;
        updated.updated_at = now;

        self.posts
            .replace_one(doc! { "_id": id }, &updated)
            .await?;
        self.audit
            .record(
                actor_id,
                "blog.post_updated",
                "blog_post",
                id.to_hex(),
                change_doc(&[(
                    "status",
                    Bson::from(existing.status.as_str()),
                    Bson::from(updated.status.as_str()),
                )]),
            )
            .await;
        Ok(BlogPostAdmin::from_post(&updated))
    }

    async fn transition(
        &self,
        actor_id: ObjectId,
        id: ObjectId,
        action: &str,
        status: &str,
        published_at: Option<Option<DateTime>>,
        scheduled_at: Option<DateTime>,
    ) -> AppResult<BlogPostAdmin> {
        let existing = self
            .posts
            .find_one(doc! { "_id": id })
            .await?
            .ok_or_else(|| AppError::NotFound("article not found".into()))?;
        let mut set = doc! {
            "status": status,
            "scheduledAt": match scheduled_at {
                Some(at) => Bson::DateTime(at),
                None => Bson::Null,
            },
            "updatedAt": DateTime::now(),
        };
        if let Some(published) = published_at {
            set.insert(
                "publishedAt",
                match published {
                    Some(at) => Bson::DateTime(at),
                    None => Bson::Null,
                },
            );
        }
        self.posts
            .update_one(doc! { "_id": id }, doc! { "$set": set })
            .await?;
        self.audit
            .record(
                actor_id,
                action,
                "blog_post",
                id.to_hex(),
                change_doc(&[(
                    "status",
                    Bson::from(existing.status.as_str()),
                    Bson::from(status),
                )]),
            )
            .await;
        let updated = self
            .posts
            .find_one(doc! { "_id": id })
            .await?
            .ok_or_else(|| AppError::NotFound("article not found".into()))?;
        Ok(BlogPostAdmin::from_post(&updated))
    }

    pub async fn publish_post(
        &self,
        actor_id: ObjectId,
        id: ObjectId,
    ) -> AppResult<BlogPostAdmin> {
        let existing = self
            .posts
            .find_one(doc! { "_id": id })
            .await?
            .ok_or_else(|| AppError::NotFound("article not found".into()))?;
        let published_at = existing.published_at.or(Some(DateTime::now()));
        self.transition(
            actor_id,
            id,
            "blog.post_published",
            STATUS_PUBLISHED,
            Some(published_at),
            None,
        )
        .await
    }

    pub async fn schedule_post(
        &self,
        actor_id: ObjectId,
        id: ObjectId,
        input: ScheduleRequest,
    ) -> AppResult<BlogPostAdmin> {
        let at = parse_scheduled_at(&input.scheduled_at)?;
        if at.timestamp_millis() <= DateTime::now().timestamp_millis() {
            return Err(AppError::Validation(
                "scheduledAt must be in the future".into(),
            ));
        }
        self.transition(
            actor_id,
            id,
            "blog.post_scheduled",
            STATUS_SCHEDULED,
            None,
            Some(at),
        )
        .await
    }

    pub async fn unpublish_post(
        &self,
        actor_id: ObjectId,
        id: ObjectId,
    ) -> AppResult<BlogPostAdmin> {
        self.transition(actor_id, id, "blog.post_unpublished", STATUS_DRAFT, None, None)
            .await
    }

    pub async fn delete_post(&self, actor_id: ObjectId, id: ObjectId) -> AppResult<()> {
        let deleted = self.posts.delete_one(doc! { "_id": id }).await?;
        if deleted.deleted_count == 0 {
            return Err(AppError::NotFound("article not found".into()));
        }
        self.audit
            .record(
                actor_id,
                "blog.post_deleted",
                "blog_post",
                id.to_hex(),
                change_doc(&[]),
            )
            .await;
        Ok(())
    }

    pub async fn get_admin(&self, id: ObjectId) -> AppResult<BlogPostAdmin> {
        let post = self
            .posts
            .find_one(doc! { "_id": id })
            .await?
            .ok_or_else(|| AppError::NotFound("article not found".into()))?;
        Ok(BlogPostAdmin::from_post(&post))
    }

    pub async fn list_admin(
        &self,
        query: AdminListQuery,
    ) -> AppResult<PaginatedData<BlogPostSummary>> {
        let pagination = pagination_of(query.page, query.limit);
        let mut filter = doc! {};
        if let Some(status) = query.status.as_deref().filter(|s| !s.trim().is_empty()) {
            filter.insert("status", status);
        }
        if let Some(q) = query.q.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            let regex = doc! { "$regex": escape_regex(q), "$options": "i" };
            filter.insert(
                "$or",
                vec![
                    doc! { "title": regex.clone() },
                    doc! { "excerpt": regex },
                ],
            );
        }
        let total = self.count_with(filter.clone()).await?;
        let options = FindOptions::builder()
            .sort(doc! { "updatedAt": -1 })
            .skip(pagination.skip())
            .limit(pagination.limit() as i64)
            .build();
        let mut cursor = self.posts.find(filter).with_options(options).await?;
        let mut posts = Vec::new();
        while let Some(p) = cursor.try_next().await? {
            posts.push(p);
        }
        Ok(PaginatedData {
            items: self.summaries(&posts).await?,
            pagination: pagination.meta(total),
        })
    }

    pub async fn stats(&self) -> AppResult<BlogStats> {
        let total = self.count_with(doc! {}).await?;
        let published = self
            .count_with(doc! { "status": STATUS_PUBLISHED })
            .await?;
        let drafts = self.count_with(doc! { "status": STATUS_DRAFT }).await?;
        let scheduled = self
            .count_with(doc! { "status": STATUS_SCHEDULED })
            .await?;

        let recent_opts = FindOptions::builder()
            .sort(doc! { "updatedAt": -1 })
            .limit(5)
            .build();
        let mut cursor = self.posts.find(doc! {}).with_options(recent_opts).await?;
        let mut recent = Vec::new();
        while let Some(p) = cursor.try_next().await? {
            recent.push(p);
        }
        let viewed_opts = FindOptions::builder()
            .sort(doc! { "viewCount": -1 })
            .limit(5)
            .build();
        let mut cursor = self.posts.find(doc! {}).with_options(viewed_opts).await?;
        let mut viewed = Vec::new();
        while let Some(p) = cursor.try_next().await? {
            viewed.push(p);
        }
        Ok(BlogStats {
            total: total as i64,
            published: published as i64,
            drafts: drafts as i64,
            scheduled: scheduled as i64,
            recently_updated: self.summaries(&recent).await?,
            most_viewed: self.summaries(&viewed).await?,
        })
    }

    // -- taxonomy -----------------------------------------------------------

    async fn category_slug_taken(
        &self,
        slug: &str,
        exclude: Option<ObjectId>,
    ) -> AppResult<bool> {
        let mut filter = doc! { "slug": slug };
        if let Some(id) = exclude {
            filter.insert("_id", doc! { "$ne": id });
        }
        Ok(self.categories.count_documents(filter).await? > 0)
    }

    async fn tag_slug_taken(&self, slug: &str, exclude: Option<ObjectId>) -> AppResult<bool> {
        let mut filter = doc! { "slug": slug };
        if let Some(id) = exclude {
            filter.insert("_id", doc! { "$ne": id });
        }
        Ok(self.tags.count_documents(filter).await? > 0)
    }

    fn taxonomy_slug(
        requested: Option<&str>,
        name: &str,
    ) -> AppResult<String> {
        let raw = requested.map(str::trim).filter(|s| !s.is_empty());
        match raw {
            Some(slug) => {
                let cleaned = slugify(slug);
                if cleaned.is_empty() || cleaned != slug {
                    return Err(AppError::Validation(
                        "slug may only contain lowercase letters, digits and hyphens".into(),
                    ));
                }
                Ok(cleaned)
            }
            None => {
                let slug = slugify(name);
                if slug.is_empty() {
                    return Err(AppError::Validation(
                        "name must contain at least one letter or digit".into(),
                    ));
                }
                Ok(slug)
            }
        }
    }

    pub async fn create_category(
        &self,
        actor_id: ObjectId,
        input: UpsertCategoryRequest,
    ) -> AppResult<BlogCategoryResponse> {
        let name = input.name.trim().to_string();
        if name.is_empty() || name.chars().count() > 80 {
            return Err(AppError::Validation(
                "category name is required (max 80 characters)".into(),
            ));
        }
        let slug = Self::taxonomy_slug(input.slug.as_deref(), &name)?;
        if self.category_slug_taken(&slug, None).await? {
            return Err(AppError::Validation(format!(
                "category slug '{slug}' is already in use"
            )));
        }
        let now = DateTime::now();
        let category = BlogCategory {
            id: None,
            name,
            slug,
            description: input.description.unwrap_or_default().trim().to_string(),
            created_at: now,
            updated_at: now,
        };
        let result = self.categories.insert_one(&category).await?;
        let id = result.inserted_id.as_object_id().ok_or_else(|| {
            AppError::Validation("insert did not return an id".into())
        })?;
        self.audit
            .record(actor_id, "blog.category_created", "blog_category", id.to_hex(), change_doc(&[]))
            .await;
        let mut stored = category;
        stored.id = Some(id);
        Ok(BlogCategoryResponse::from_category(&stored, 0))
    }

    pub async fn update_category(
        &self,
        actor_id: ObjectId,
        id: ObjectId,
        input: UpsertCategoryRequest,
    ) -> AppResult<BlogCategoryResponse> {
        let existing = self
            .categories
            .find_one(doc! { "_id": id })
            .await?
            .ok_or_else(|| AppError::NotFound("blog category not found".into()))?;
        let name = input.name.trim().to_string();
        if name.is_empty() || name.chars().count() > 80 {
            return Err(AppError::Validation(
                "category name is required (max 80 characters)".into(),
            ));
        }
        let slug = Self::taxonomy_slug(input.slug.as_deref(), &name)?;
        if self.category_slug_taken(&slug, Some(id)).await? {
            return Err(AppError::Validation(format!(
                "category slug '{slug}' is already in use"
            )));
        }
        let mut updated = existing;
        updated.name = name;
        updated.slug = slug;
        updated.description = input.description.unwrap_or_default().trim().to_string();
        updated.updated_at = DateTime::now();
        self.categories
            .replace_one(doc! { "_id": id }, &updated)
            .await?;
        self.audit
            .record(actor_id, "blog.category_updated", "blog_category", id.to_hex(), change_doc(&[]))
            .await;
        let counts = self.category_counts(false).await?;
        Ok(BlogCategoryResponse::from_category(
            &updated,
            counts.get(&id).copied().unwrap_or(0),
        ))
    }

    pub async fn delete_category(&self, actor_id: ObjectId, id: ObjectId) -> AppResult<()> {
        let deleted = self.categories.delete_one(doc! { "_id": id }).await?;
        if deleted.deleted_count == 0 {
            return Err(AppError::NotFound("blog category not found".into()));
        }
        // Keep posts clean: drop the reference everywhere.
        self.posts
            .update_many(
                doc! { "categoryIds": id },
                doc! { "$pull": { "categoryIds": id } },
            )
            .await?;
        self.audit
            .record(actor_id, "blog.category_deleted", "blog_category", id.to_hex(), change_doc(&[]))
            .await;
        Ok(())
    }

    pub async fn create_tag(
        &self,
        actor_id: ObjectId,
        input: UpsertTagRequest,
    ) -> AppResult<BlogTagResponse> {
        let name = input.name.trim().to_string();
        if name.is_empty() || name.chars().count() > 50 {
            return Err(AppError::Validation(
                "tag name is required (max 50 characters)".into(),
            ));
        }
        let slug = Self::taxonomy_slug(input.slug.as_deref(), &name)?;
        if self.tag_slug_taken(&slug, None).await? {
            return Err(AppError::Validation(format!(
                "tag slug '{slug}' is already in use"
            )));
        }
        let tag = BlogTag {
            id: None,
            name,
            slug,
            created_at: DateTime::now(),
        };
        let result = self.tags.insert_one(&tag).await?;
        let id = result.inserted_id.as_object_id().ok_or_else(|| {
            AppError::Validation("insert did not return an id".into())
        })?;
        self.audit
            .record(actor_id, "blog.tag_created", "blog_tag", id.to_hex(), change_doc(&[]))
            .await;
        let mut stored = tag;
        stored.id = Some(id);
        Ok(BlogTagResponse::from_tag(&stored, 0))
    }

    pub async fn update_tag(
        &self,
        actor_id: ObjectId,
        id: ObjectId,
        input: UpsertTagRequest,
    ) -> AppResult<BlogTagResponse> {
        let existing = self
            .tags
            .find_one(doc! { "_id": id })
            .await?
            .ok_or_else(|| AppError::NotFound("blog tag not found".into()))?;
        let name = input.name.trim().to_string();
        if name.is_empty() || name.chars().count() > 50 {
            return Err(AppError::Validation(
                "tag name is required (max 50 characters)".into(),
            ));
        }
        let slug = Self::taxonomy_slug(input.slug.as_deref(), &name)?;
        if self.tag_slug_taken(&slug, Some(id)).await? {
            return Err(AppError::Validation(format!(
                "tag slug '{slug}' is already in use"
            )));
        }
        let mut updated = existing;
        updated.name = name;
        updated.slug = slug;
        self.tags.replace_one(doc! { "_id": id }, &updated).await?;
        self.audit
            .record(actor_id, "blog.tag_updated", "blog_tag", id.to_hex(), change_doc(&[]))
            .await;
        let counts = self.tag_counts(false).await?;
        Ok(BlogTagResponse::from_tag(
            &updated,
            counts.get(&id).copied().unwrap_or(0),
        ))
    }

    pub async fn delete_tag(&self, actor_id: ObjectId, id: ObjectId) -> AppResult<()> {
        let deleted = self.tags.delete_one(doc! { "_id": id }).await?;
        if deleted.deleted_count == 0 {
            return Err(AppError::NotFound("blog tag not found".into()));
        }
        self.posts
            .update_many(doc! { "tagIds": id }, doc! { "$pull": { "tagIds": id } })
            .await?;
        self.audit
            .record(actor_id, "blog.tag_deleted", "blog_tag", id.to_hex(), change_doc(&[]))
            .await;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn post_with(status: &str, scheduled_at: Option<DateTime>) -> BlogPost {
        BlogPost {
            id: None,
            title: "T".into(),
            slug: "t".into(),
            excerpt: String::new(),
            content_html: String::new(),
            content_text: String::new(),
            featured_image: None,
            author_id: ObjectId::new(),
            author_name: "A".into(),
            category_ids: vec![],
            tag_ids: vec![],
            related_product_ids: vec![],
            status: status.into(),
            published_at: None,
            scheduled_at,
            reading_time_minutes: 0,
            view_count: 0,
            featured: false,
            seo: Default::default(),
            created_at: DateTime::now(),
            updated_at: DateTime::now(),
        }
    }

    #[test]
    fn visibility_rule_covers_draft_published_and_due_schedule() {
        let now = DateTime::from_millis(1_700_000_000_000);
        let past = DateTime::from_millis(1_699_999_000_000);
        let future = DateTime::from_millis(1_700_001_000_000);
        assert!(!post_with(STATUS_DRAFT, None).is_public(now));
        assert!(post_with(STATUS_PUBLISHED, None).is_public(now));
        assert!(post_with(STATUS_SCHEDULED, Some(past)).is_public(now));
        assert!(!post_with(STATUS_SCHEDULED, Some(future)).is_public(now));
        assert!(!post_with(STATUS_SCHEDULED, None).is_public(now));
    }

    #[test]
    fn reading_time_rounds_up_with_a_one_minute_floor() {
        assert_eq!(reading_time_minutes(""), 0);
        assert_eq!(reading_time_minutes("one two three"), 1);
        let words = vec!["word"; 201].join(" ");
        assert_eq!(reading_time_minutes(&words), 2);
        let words = vec!["word"; 400].join(" ");
        assert_eq!(reading_time_minutes(&words), 2);
    }

    #[test]
    fn excerpt_derivation_flattens_and_truncates_on_words() {
        assert_eq!(derive_excerpt("  Hello   world "), "Hello world");
        let long = "alpha ".repeat(60);
        let excerpt = derive_excerpt(&long);
        assert!(excerpt.ends_with('…'));
        assert!(excerpt.chars().count() <= 161);
    }

    #[test]
    fn regex_escaping_neutralizes_metacharacters() {
        assert_eq!(escape_regex("a.b*c"), "a\\.b\\*c");
        assert_eq!(escape_regex("(x|y)"), "\\(x\\|y\\)");
        assert_eq!(escape_regex("plain words"), "plain words");
    }

    #[test]
    fn taxonomy_slug_validation() {
        assert_eq!(
            BlogService::taxonomy_slug(None, "Buying Guides").unwrap(),
            "buying-guides"
        );
        assert_eq!(
            BlogService::taxonomy_slug(Some("custom-slug"), "X").unwrap(),
            "custom-slug"
        );
        assert!(BlogService::taxonomy_slug(Some("Bad Slug"), "X").is_err());
        // The shared slugify falls back to "item" for punctuation-only
        // names (the products/categories convention).
        assert_eq!(BlogService::taxonomy_slug(None, "!!!").unwrap(), "item");
    }
}
