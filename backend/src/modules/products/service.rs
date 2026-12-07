use std::collections::HashSet;

use mongodb::bson::{doc, oid::ObjectId, DateTime, Document};

use crate::{
    common::{
        errors::{AppError, AppResult},
        pagination::PaginationParams,
        responses::PaginatedData,
        slug::{slugify, suffixed_slug},
    },
    modules::categories::repository::CategoryRepository,
};

use super::{
    dto::{
        CreateProductRequest, ProductResponse, SetStatusRequest, UpdateProductRequest,
        VariantInput,
    },
    model::{
        Product, ProductImage, ProductVariant, Rating, STATUS_ACTIVE, STATUS_ARCHIVED,
        STATUS_DRAFT,
    },
    query::{Availability, ProductQuery},
    repository::ProductRepository,
    validate::{
        self, activation_gaps, compute_in_stock, validate_image_url, validate_inventory,
        validate_prices, validate_status_transition,
    },
};

/// The homepage Featured section holds at most this many
/// products; featuring a ninth is rejected at save time.
pub const MAX_FEATURED_PRODUCTS: u64 = 8;

/// Pure cap rule: a product may be (or stay) featured when it is
/// already featured, or when fewer than MAX_FEATURED_PRODUCTS are.
pub fn featured_slot_available(featured_count: u64, already_featured: bool) -> bool {
    already_featured || featured_count < MAX_FEATURED_PRODUCTS
}

#[derive(Clone)]
pub struct ProductService {
    repo: ProductRepository,
    categories: CategoryRepository,
}

impl ProductService {
    pub fn new(db: &mongodb::Database) -> Self {
        Self {
            repo: ProductRepository::new(db),
            categories: CategoryRepository::new(db),
        }
    }

    pub fn repository(&self) -> &ProductRepository {
        &self.repo
    }

    fn parse_id(raw: &str, field: &str) -> AppResult<ObjectId> {
        ObjectId::parse_str(raw)
            .map_err(|_| AppError::Validation(format!("{field} is not a valid id")))
    }

    async fn unique_slug(&self, base: &str, exclude: Option<ObjectId>) -> AppResult<String> {
        let mut attempt = 1;
        loop {
            let candidate = suffixed_slug(base, attempt);
            if !self.repo.slug_exists(&candidate, exclude).await? {
                return Ok(candidate);
            }
            attempt += 1;
        }
    }

    async fn ensure_category_exists(&self, category_id: ObjectId) -> AppResult<()> {
        if self.categories.find_by_id(category_id).await?.is_none() {
            return Err(AppError::Validation("category does not exist".into()));
        }
        Ok(())
    }

    /// SKU uniqueness across products AND variants (DATABASE.md §7):
    /// a SKU may not collide with another product's SKU, another
    /// product's variant SKU, or a sibling SKU inside the same product.
    async fn ensure_skus_unique(
        &self,
        product: &Product,
        exclude: Option<ObjectId>,
    ) -> AppResult<()> {
        let mut seen: HashSet<&str> = HashSet::new();
        if !seen.insert(product.sku.as_str()) {
            return Err(AppError::Conflict(format!(
                "sku '{}' is duplicated inside the product",
                product.sku
            )));
        }
        for variant in &product.variants {
            if !seen.insert(variant.sku.as_str()) {
                return Err(AppError::Conflict(format!(
                    "sku '{}' is duplicated inside the product",
                    variant.sku
                )));
            }
        }
        if self.repo.product_sku_exists(&product.sku, exclude).await?
            || self.repo.variant_sku_exists(&product.sku, exclude).await?
        {
            return Err(AppError::Conflict(format!(
                "sku '{}' is already in use",
                product.sku
            )));
        }
        for variant in &product.variants {
            if self.repo.product_sku_exists(&variant.sku, exclude).await?
                || self.repo.variant_sku_exists(&variant.sku, exclude).await?
            {
                return Err(AppError::Conflict(format!(
                    "variant sku '{}' is already in use",
                    variant.sku
                )));
            }
        }
        Ok(())
    }

    /// Enforce the featured-products cap for a save whose result
    /// would be featured. `already_featured` is the product's
    /// current flag (false on create), so re-saving an already
    /// featured product never trips the cap.
    async fn ensure_featured_slot(&self, already_featured: bool) -> AppResult<()> {
        let count = self.repo.count_featured().await?;
        if featured_slot_available(count, already_featured) {
            Ok(())
        } else {
            Err(AppError::Validation(format!(
                "maximum of {MAX_FEATURED_PRODUCTS} featured products reached — unfeature another product first"
            )))
        }
    }

    /// Full validation of a product document that is about to be stored.
    async fn validate_product(&self, product: &Product, exclude: Option<ObjectId>) -> AppResult<()> {
        if product.name.trim().is_empty() {
            return Err(AppError::Validation("name is required".into()));
        }
        if product.sku.trim().is_empty() {
            return Err(AppError::Validation("sku is required".into()));
        }
        validate_prices(product.price, product.compare_at_price)?;
        validate_inventory(&product.inventory, "product")?;
        for image in &product.images {
            validate_image_url(&image.url)?;
        }
        if product.has_variants && product.variants.is_empty() {
            return Err(AppError::Validation(
                "a variant product must have at least one variant".into(),
            ));
        }
        if !product.has_variants && !product.variants.is_empty() {
            return Err(AppError::Validation(
                "variants were provided but has_variants is false (variants are derived from the variants list)".into(),
            ));
        }
        for variant in &product.variants {
            if variant.sku.trim().is_empty() {
                return Err(AppError::Validation("variant sku is required".into()));
            }
            if variant.name.trim().is_empty() {
                return Err(AppError::Validation("variant name is required".into()));
            }
            validate_prices(variant.price, variant.compare_at_price)?;
            validate_inventory(&variant.inventory, "variant")?;
        }
        self.ensure_category_exists(product.category_id).await?;
        self.ensure_skus_unique(product, exclude).await?;
        if product.status == STATUS_ACTIVE {
            let gaps = activation_gaps(product);
            if !gaps.is_empty() {
                return Err(AppError::Validation(format!(
                    "product cannot be activated: {}",
                    gaps.join("; ")
                )));
            }
        }
        Ok(())
    }

    fn build_variants(inputs: &[VariantInput]) -> AppResult<Vec<ProductVariant>> {
        inputs
            .iter()
            .map(|v| {
                let id = match &v.id {
                    Some(raw) => Self::parse_id(raw, "variant id")?,
                    None => ObjectId::new(),
                };
                Ok(ProductVariant {
                    id,
                    sku: v.sku.trim().to_string(),
                    name: v.name.trim().to_string(),
                    attributes: v.attributes.clone(),
                    price: v.price,
                    compare_at_price: v.compare_at_price,
                    inventory: v.inventory.clone(),
                    is_active: v.is_active,
                    // CJ linkage is set only by the CJ import path;
                    // a generic update replaces the variant list and
                    // therefore deliberately drops stale CJ ids rather
                    // than risk syncing against the wrong variant.
                    cj_variant_id: None,
                    cj_cost_cents: None,
                })
            })
            .collect()
    }

    pub async fn create(&self, input: CreateProductRequest) -> AppResult<ProductResponse> {
        let category_id = Self::parse_id(&input.category_id, "category_id")?;
        let variants = Self::build_variants(&input.variants)?;
        let status = input.status.clone().unwrap_or_else(|| STATUS_DRAFT.to_string());
        if ![STATUS_DRAFT, STATUS_ACTIVE, STATUS_ARCHIVED].contains(&status.as_str()) {
            return Err(AppError::Validation(format!(
                "status must be one of: draft, active, archived (got '{status}')"
            )));
        }
        let now = DateTime::now();
        let mut product = Product {
            id: None,
            name: input.name.trim().to_string(),
            slug: String::new(), // set below
            description: input.description,
            short_description: input.short_description,
            category_id,
            sku: input.sku.trim().to_string(),
            images: input
                .images
                .iter()
                .map(|i| ProductImage {
                    url: i.url.clone(),
                    alt: i.alt.clone(),
                    is_primary: i.is_primary,
                    sort_order: i.sort_order,
                })
                .collect(),
            price: input.price,
            compare_at_price: input.compare_at_price,
            currency: "USD".to_string(),
            has_variants: !variants.is_empty(),
            variants,
            inventory: input.inventory,
            attributes: input.attributes,
            tags: input.tags,
            status,
            is_featured: input.is_featured,
            seo: input.seo,
            rating: Rating::default(),
            in_stock: false,
            cj_product_id: None,
            cj_cost_cents: None,
            cj_last_synced_at: None,
            cj_auto_price: true,
            created_at: now,
            updated_at: now,
        };
        let base = match &input.slug {
            Some(s) if !s.trim().is_empty() => slugify(s),
            _ => slugify(&product.name),
        };
        product.slug = self.unique_slug(&base, None).await?;
        product.in_stock = compute_in_stock(&product);
        if product.is_featured {
            self.ensure_featured_slot(false).await?;
        }
        self.validate_product(&product, None).await?;
        let id = self.repo.insert(&product).await?;
        product.id = Some(id);
        Ok(ProductResponse::from(&product))
    }

    /// Insert a fully built product document from an importer (the CJ
    /// Dropshipping module). Runs the exact same slug-uniqueness,
    /// category, SKU and field validation as an admin create — the
    /// importer only controls how the document was mapped.
    pub async fn create_imported(&self, mut product: Product) -> AppResult<ProductResponse> {
        let base = if product.slug.trim().is_empty() {
            slugify(&product.name)
        } else {
            slugify(&product.slug)
        };
        product.slug = self.unique_slug(&base, None).await?;
        product.in_stock = compute_in_stock(&product);
        self.validate_product(&product, None).await?;
        let id = self.repo.insert(&product).await?;
        product.id = Some(id);
        Ok(ProductResponse::from(&product))
    }

    /// Persist a mutated product (CJ sync) with the same validation as
    /// an admin update, excluding the product itself from uniqueness
    /// checks.
    pub async fn replace_validated(&self, mut product: Product) -> AppResult<ProductResponse> {
        let id = product
            .id
            .ok_or_else(|| AppError::Internal("product has no id".into()))?;
        product.in_stock = compute_in_stock(&product);
        product.updated_at = DateTime::now();
        self.validate_product(&product, Some(id)).await?;
        self.repo.replace(&product).await?;
        Ok(ProductResponse::from(&product))
    }

    pub async fn update(
        &self,
        id_raw: &str,
        input: UpdateProductRequest,
    ) -> AppResult<ProductResponse> {
        let id = Self::parse_id(id_raw, "id")?;
        let mut product = self
            .repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::NotFound("product not found".to_string()))?;
        let was_featured = product.is_featured;

        if let Some(name) = input.name {
            product.name = name.trim().to_string();
        }
        if let Some(slug) = input.slug {
            let base = slugify(&slug);
            product.slug = self.unique_slug(&base, Some(id)).await?;
        }
        if let Some(v) = input.description {
            product.description = v;
        }
        if let Some(v) = input.short_description {
            product.short_description = v;
        }
        if let Some(raw) = input.category_id {
            product.category_id = Self::parse_id(&raw, "category_id")?;
        }
        if let Some(sku) = input.sku {
            product.sku = sku.trim().to_string();
        }
        if let Some(images) = input.images {
            product.images = images
                .iter()
                .map(|i| ProductImage {
                    url: i.url.clone(),
                    alt: i.alt.clone(),
                    is_primary: i.is_primary,
                    sort_order: i.sort_order,
                })
                .collect();
        }
        if let Some(price) = input.price {
            product.price = price;
        }
        if input.clear_compare_at_price {
            product.compare_at_price = None;
        } else if let Some(compare) = input.compare_at_price {
            product.compare_at_price = Some(compare);
        }
        if let Some(variant_inputs) = input.variants {
            product.variants = Self::build_variants(&variant_inputs)?;
            product.has_variants = !product.variants.is_empty();
        }
        if let Some(inventory) = input.inventory {
            product.inventory = inventory;
        }
        if let Some(attributes) = input.attributes {
            product.attributes = attributes;
        }
        if let Some(tags) = input.tags {
            product.tags = tags;
        }
        if let Some(featured) = input.is_featured {
            product.is_featured = featured;
        }
        if let Some(seo) = input.seo {
            product.seo = seo;
        }
        if let Some(status) = input.status {
            validate_status_transition(&product.status, &status)?;
            product.status = status;
        }
        product.in_stock = compute_in_stock(&product);
        product.updated_at = DateTime::now();
        if product.is_featured {
            self.ensure_featured_slot(was_featured).await?;
        }
        self.validate_product(&product, Some(id)).await?;
        self.repo.replace(&product).await?;
        Ok(ProductResponse::from(&product))
    }

    pub async fn set_status(
        &self,
        id_raw: &str,
        input: SetStatusRequest,
    ) -> AppResult<ProductResponse> {
        let id = Self::parse_id(id_raw, "id")?;
        let mut product = self
            .repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::NotFound("product not found".to_string()))?;
        validate_status_transition(&product.status, &input.status)?;
        product.status = input.status;
        if product.status == STATUS_ACTIVE {
            let gaps = activation_gaps(&product);
            if !gaps.is_empty() {
                return Err(AppError::Validation(format!(
                    "product cannot be activated: {}",
                    gaps.join("; ")
                )));
            }
        }
        product.updated_at = DateTime::now();
        self.repo.replace(&product).await?;
        Ok(ProductResponse::from(&product))
    }

    /// Admin delete is an archive: products referenced by historical
    /// orders must never disappear (DATABASE.md §7.3).
    pub async fn archive(&self, id_raw: &str) -> AppResult<ProductResponse> {
        let id = Self::parse_id(id_raw, "id")?;
        let mut product = self
            .repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::NotFound("product not found".to_string()))?;
        product.status = STATUS_ARCHIVED.to_string();
        product.updated_at = DateTime::now();
        self.repo.replace(&product).await?;
        Ok(ProductResponse::from(&product))
    }

    pub async fn get_admin(&self, id_raw: &str) -> AppResult<ProductResponse> {
        let id = Self::parse_id(id_raw, "id")?;
        let product = self
            .repo
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::NotFound("product not found".to_string()))?;
        Ok(ProductResponse::from(&product))
    }

    pub async fn get_public_by_slug(&self, slug: &str) -> AppResult<ProductResponse> {
        let product = self
            .repo
            .find_by_slug(slug, true)
            .await?
            .ok_or_else(|| AppError::NotFound("product not found".to_string()))?;
        Ok(ProductResponse::from(&product))
    }

    /// Resolve the `category` query value (slug or hex id) to an
    /// ObjectId. Returns `Ok(None)` when a slug names no category —
    /// the caller then returns an empty page rather than an error.
    async fn resolve_category(&self, raw: &str) -> AppResult<Option<ObjectId>> {
        if let Ok(id) = ObjectId::parse_str(raw) {
            return Ok(Some(id));
        }
        Ok(self
            .categories
            .find_by_slug(raw, false)
            .await?
            .and_then(|c| c.id))
    }

    fn build_filter(&self, query: &ProductQuery, category_id: Option<Option<ObjectId>>, public: bool) -> Document {
        let mut filter = doc! {};
        if public {
            filter.insert("status", STATUS_ACTIVE);
        } else if let Some(status) = &query.status {
            filter.insert("status", status.clone());
        }
        if let Some(resolved) = category_id {
            match resolved {
                Some(id) => {
                    filter.insert("categoryId", id);
                }
                None => {
                    // Unknown category slug: match nothing.
                    filter.insert("categoryId", ObjectId::new());
                }
            }
        }
        if let Some(q) = &query.q {
            let pattern = validate::regex_escape(q.trim());
            filter.insert(
                "$or",
                vec![
                    doc! { "name": { "$regex": &pattern, "$options": "i" } },
                    doc! { "sku": { "$regex": &pattern, "$options": "i" } },
                    doc! { "tags": { "$regex": &pattern, "$options": "i" } },
                ],
            );
        }
        if query.min_price.is_some() || query.max_price.is_some() {
            let mut range = doc! {};
            if let Some(min) = query.min_price {
                range.insert("$gte", min);
            }
            if let Some(max) = query.max_price {
                range.insert("$lte", max);
            }
            filter.insert("price", range);
        }
        if let Some(av) = query.availability {
            filter.insert(
                "inStock",
                matches!(av, Availability::InStock),
            );
        }
        if let Some(min) = query.min_rating {
            filter.insert("rating.average", doc! { "$gte": min });
        }
        if query.on_sale == Some(true) {
            filter.insert(
                "$expr",
                doc! { "$and": [
                    { "$ne": ["$compareAtPrice", null] },
                    { "$gt": ["$compareAtPrice", "$price"] },
                ] },
            );
        }
        if let Some(featured) = query.featured {
            filter.insert("isFeatured", featured);
        }
        filter
    }

    async fn list_impl(
        &self,
        query: &ProductQuery,
        public: bool,
    ) -> AppResult<PaginatedData<ProductResponse>> {
        let category_id = match &query.category {
            Some(raw) => Some(self.resolve_category(raw).await?),
            None => None,
        };
        let filter = self.build_filter(query, category_id, public);
        let pagination: &PaginationParams = &query.pagination;
        let (items, total) = self
            .repo
            .list(
                filter,
                query.sort.sort_doc(),
                pagination.skip(),
                pagination.limit(),
            )
            .await?;
        Ok(PaginatedData {
            items: items.iter().map(ProductResponse::from).collect(),
            pagination: pagination.meta(total),
        })
    }

    pub async fn list_public(
        &self,
        query: &ProductQuery,
    ) -> AppResult<PaginatedData<ProductResponse>> {
        self.list_impl(query, true).await
    }

    pub async fn list_admin(
        &self,
        query: &ProductQuery,
    ) -> AppResult<PaginatedData<ProductResponse>> {
        // Validate the admin status filter eagerly.
        if let Some(status) = &query.status {
            if ![STATUS_DRAFT, STATUS_ACTIVE, STATUS_ARCHIVED].contains(&status.as_str()) {
                return Err(AppError::Validation(format!(
                    "status must be one of: draft, active, archived (got '{status}')"
                )));
            }
        }
        self.list_impl(query, false).await
    }

    pub async fn featured(&self, limit: u64) -> AppResult<Vec<ProductResponse>> {
        let query = ProductQuery {
            q: None,
            category: None,
            min_price: None,
            max_price: None,
            availability: None,
            min_rating: None,
            on_sale: None,
            featured: Some(true),
            status: None,
            sort: super::query::ProductSort::Recommended,
            pagination: PaginationParams { page: 1, limit },
        };
        Ok(self.list_public(&query).await?.items)
    }

    pub async fn best_selling(&self, limit: u64) -> AppResult<Vec<ProductResponse>> {
        let query = ProductQuery {
            q: None,
            category: None,
            min_price: None,
            max_price: None,
            availability: None,
            min_rating: None,
            on_sale: None,
            featured: None,
            status: None,
            // Falls back to featured+newest until order data exists —
            // see ProductSort::sort_doc.
            sort: super::query::ProductSort::BestSelling,
            pagination: PaginationParams { page: 1, limit },
        };
        Ok(self.list_public(&query).await?.items)
    }

    pub async fn related(&self, slug: &str, limit: u64) -> AppResult<Vec<ProductResponse>> {
        let product = self
            .repo
            .find_by_slug(slug, true)
            .await?
            .ok_or_else(|| AppError::NotFound("product not found".to_string()))?;
        let filter = doc! {
            "status": STATUS_ACTIVE,
            "categoryId": product.category_id,
            "_id": { "$ne": product.id },
        };
        let (items, _) = self
            .repo
            .list(filter, doc! { "isFeatured": -1, "createdAt": -1 }, 0, limit)
            .await?;
        Ok(items.iter().map(ProductResponse::from).collect())
    }
}

#[cfg(test)]
mod featured_cap_tests {
    use super::{featured_slot_available, MAX_FEATURED_PRODUCTS};

    #[test]
    fn featured_cap_allows_up_to_eight_and_blocks_the_ninth() {
        assert_eq!(MAX_FEATURED_PRODUCTS, 8);
        assert!(featured_slot_available(0, false));
        assert!(featured_slot_available(7, false));
        assert!(!featured_slot_available(8, false));
        assert!(!featured_slot_available(12, false));
    }

    #[test]
    fn featured_cap_never_blocks_resaving_an_already_featured_product() {
        assert!(featured_slot_available(8, true));
        assert!(featured_slot_available(20, true));
    }
}
