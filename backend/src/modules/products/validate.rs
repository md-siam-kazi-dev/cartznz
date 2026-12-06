//! Pure validation and computation helpers for products.
//! Everything in this module is DB-free and unit-tested.

use crate::common::errors::{AppError, AppResult};

use super::model::{Inventory, Product, STATUS_ACTIVE, STATUS_ARCHIVED, STATUS_DRAFT, STATUSES};

/// Supported product-image extensions (checked on the URL path, before
/// any query string).
pub const IMAGE_EXTENSIONS: [&str; 6] = ["jpg", "jpeg", "png", "webp", "avif", "gif"];

/// Images must be https URLs pointing at a supported image format.
pub fn validate_image_url(url: &str) -> AppResult<()> {
    if !url.starts_with("https://") {
        return Err(AppError::Validation(format!(
            "image url must use https: {url}"
        )));
    }
    let path = url.split(['?', '#']).next().unwrap_or(url);
    let ext = path.rsplit('.').next().unwrap_or("").to_lowercase();
    if path.contains('.') && IMAGE_EXTENSIONS.contains(&ext.as_str()) {
        Ok(())
    } else {
        Err(AppError::Validation(format!(
            "image url must end in a supported image extension ({}): {url}",
            IMAGE_EXTENSIONS.join(", ")
        )))
    }
}

/// Price rules: price is integer USD cents, never negative; a
/// compare-at price is the original (higher) price, so it must be
/// strictly greater than the selling price.
pub fn validate_prices(price: i64, compare_at_price: Option<i64>) -> AppResult<()> {
    if price < 0 {
        return Err(AppError::Validation("price cannot be negative".into()));
    }
    if let Some(compare) = compare_at_price {
        if compare <= price {
            return Err(AppError::Validation(
                "compareAtPrice must be greater than price".into(),
            ));
        }
    }
    Ok(())
}

/// Stock rules: quantities never negative, and reserved stock can never
/// exceed physical stock (DATABASE.md section 7.5).
pub fn validate_inventory(inv: &Inventory, label: &str) -> AppResult<()> {
    if inv.quantity < 0 {
        return Err(AppError::Validation(format!(
            "{label} stock quantity cannot be negative"
        )));
    }
    if inv.reserved < 0 {
        return Err(AppError::Validation(format!(
            "{label} reserved quantity cannot be negative"
        )));
    }
    if inv.reserved > inv.quantity {
        return Err(AppError::Validation(format!(
            "{label} reserved quantity cannot exceed stock quantity"
        )));
    }
    if inv.low_stock_threshold < 0 {
        return Err(AppError::Validation(format!(
            "{label} low stock threshold cannot be negative"
        )));
    }
    Ok(())
}

/// Discount percentage of `price` relative to `compare_at_price`,
/// rounded to the nearest whole percent. `None` when there is no valid
/// compare-at price.
pub fn discount_percent(price: i64, compare_at_price: Option<i64>) -> Option<i64> {
    let compare = compare_at_price?;
    if compare <= price || compare <= 0 {
        return None;
    }
    Some(((compare - price) * 100 + compare / 2) / compare)
}

/// Is one inventory pool purchasable right now?
fn inventory_in_stock(inv: &Inventory) -> bool {
    !inv.track_inventory || inv.quantity - inv.reserved > 0
}

/// Availability across the whole product: variant products are in stock
/// when at least one active variant is purchasable.
pub fn compute_in_stock(product: &Product) -> bool {
    if product.has_variants {
        product
            .variants
            .iter()
            .filter(|v| v.is_active)
            .any(|v| inventory_in_stock(&v.inventory))
    } else {
        inventory_in_stock(&product.inventory)
    }
}

/// What is missing for a product to be sellable (status `active`)?
/// Returns human-readable gaps; an empty list means it can be activated.
pub fn activation_gaps(product: &Product) -> Vec<String> {
    let mut gaps = Vec::new();
    if product.name.trim().is_empty() {
        gaps.push("name is required".to_string());
    }
    if product.price < 0 {
        gaps.push("price must be set".to_string());
    }
    // category_id is a required field on the document, so presence is
    // structural; existence is checked by the service against the DB.
    if product.images.is_empty() {
        gaps.push("at least one image is required".to_string());
    }
    if product.has_variants && product.variants.iter().all(|v| !v.is_active) {
        gaps.push("at least one active variant is required".to_string());
    }
    gaps
}

/// Valid status transitions. Archived products must come back through
/// draft before they can be activated again (so the activation checks
/// always run on the way to `active`).
pub fn validate_status_transition(from: &str, to: &str) -> AppResult<()> {
    if !STATUSES.contains(&to) {
        return Err(AppError::Validation(format!(
            "status must be one of: {}",
            STATUSES.join(", ")
        )));
    }
    if from == to {
        return Ok(());
    }
    let allowed = matches!(
        (from, to),
        (STATUS_DRAFT, STATUS_ACTIVE)
            | (STATUS_DRAFT, STATUS_ARCHIVED)
            | (STATUS_ACTIVE, STATUS_DRAFT)
            | (STATUS_ACTIVE, STATUS_ARCHIVED)
            | (STATUS_ARCHIVED, STATUS_DRAFT)
    );
    if allowed {
        Ok(())
    } else {
        Err(AppError::Validation(format!(
            "cannot transition product status from {from} to {to}"
        )))
    }
}

/// Apply an inventory adjustment and return the new quantity.
/// Exactly one of `delta` / `new_quantity` drives the change; the
/// result can never drop below zero or below the reserved amount.
pub fn apply_adjustment(
    current: i64,
    reserved: i64,
    delta: Option<i64>,
    new_quantity: Option<i64>,
) -> AppResult<i64> {
    let next = match (delta, new_quantity) {
        (Some(d), None) => current + d,
        (None, Some(n)) => n,
        _ => {
            return Err(AppError::Validation(
                "provide exactly one of delta or newQuantity".into(),
            ))
        }
    };
    if next < 0 {
        return Err(AppError::Validation(
            "adjustment would make stock negative".into(),
        ));
    }
    if next < reserved {
        return Err(AppError::Validation(
            "adjustment would make stock lower than the reserved quantity".into(),
        ));
    }
    Ok(next)
}

/// Escape a user search string for use inside a MongoDB `$regex`.
pub fn regex_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        if "\\^$.|?*+()[]{}".contains(ch) {
            out.push('\\');
        }
        out.push(ch);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::products::model::{ProductVariant, Rating, Seo};
    use std::collections::BTreeMap;

    fn inv(quantity: i64, reserved: i64) -> Inventory {
        Inventory {
            quantity,
            reserved,
            track_inventory: true,
            low_stock_threshold: 0,
        }
    }

    fn product() -> Product {
        Product {
            id: None,
            name: "Mug".into(),
            slug: "mug".into(),
            description: String::new(),
            short_description: String::new(),
            category_id: mongodb::bson::oid::ObjectId::new(),
            sku: "MUG-1".into(),
            images: vec![],
            price: 1000,
            compare_at_price: None,
            currency: "USD".into(),
            has_variants: false,
            variants: vec![],
            inventory: inv(5, 0),
            attributes: BTreeMap::new(),
            tags: vec![],
            status: STATUS_DRAFT.into(),
            is_featured: false,
            seo: Seo::default(),
            rating: Rating::default(),
            in_stock: true,
            cj_product_id: None,
            cj_cost_cents: None,
            cj_last_synced_at: None,
            cj_auto_price: true,
            created_at: mongodb::bson::DateTime::now(),
            updated_at: mongodb::bson::DateTime::now(),
        }
    }

    #[test]
    fn prices_must_be_non_negative() {
        assert!(validate_prices(0, None).is_ok());
        assert!(validate_prices(1999, Some(2499)).is_ok());
        assert!(validate_prices(-1, None).is_err());
    }

    #[test]
    fn compare_at_must_exceed_price() {
        assert!(validate_prices(2499, Some(2499)).is_err());
        assert!(validate_prices(2499, Some(2000)).is_err());
        assert!(validate_prices(2499, Some(2500)).is_ok());
    }

    #[test]
    fn discount_percent_rounds_and_handles_absent() {
        assert_eq!(discount_percent(1999, Some(2499)), Some(20));
        assert_eq!(discount_percent(7500, Some(10000)), Some(25));
        assert_eq!(discount_percent(1000, None), None);
        assert_eq!(discount_percent(1000, Some(1000)), None);
    }

    #[test]
    fn activation_requires_image() {
        let p = product();
        let gaps = activation_gaps(&p);
        assert!(gaps.iter().any(|g| g.contains("image")), "gaps: {gaps:?}");
        let mut with_image = p.clone();
        with_image.images = vec![crate::modules::products::model::ProductImage {
            url: "https://cdn.example.com/mug.webp".into(),
            alt: "Mug".into(),
            is_primary: true,
            sort_order: 0,
        }];
        assert!(activation_gaps(&with_image).is_empty());
    }

    #[test]
    fn variant_product_stock_comes_from_variants() {
        let mut p = product();
        p.has_variants = true;
        p.inventory = inv(0, 0);
        p.variants = vec![ProductVariant {
            id: mongodb::bson::oid::ObjectId::new(),
            sku: "MUG-1-BLK".into(),
            name: "Black".into(),
            attributes: BTreeMap::new(),
            price: 1000,
            compare_at_price: None,
            inventory: inv(3, 0),
            is_active: true,
            cj_variant_id: None,
            cj_cost_cents: None,
        }];
        assert!(compute_in_stock(&p));
        p.variants[0].inventory = inv(3, 3);
        assert!(!compute_in_stock(&p));
    }

    #[test]
    fn untracked_inventory_is_always_in_stock() {
        let mut p = product();
        p.inventory = Inventory {
            quantity: 0,
            reserved: 0,
            track_inventory: false,
            low_stock_threshold: 0,
        };
        assert!(compute_in_stock(&p));
    }

    #[test]
    fn status_transitions() {
        assert!(validate_status_transition("draft", "active").is_ok());
        assert!(validate_status_transition("active", "archived").is_ok());
        assert!(validate_status_transition("archived", "draft").is_ok());
        assert!(validate_status_transition("archived", "active").is_err());
        assert!(validate_status_transition("draft", "published").is_err());
    }

    #[test]
    fn adjustment_math() {
        assert_eq!(apply_adjustment(10, 0, Some(-3), None).unwrap(), 7);
        assert_eq!(apply_adjustment(10, 0, None, Some(4)).unwrap(), 4);
        assert!(apply_adjustment(10, 0, Some(-11), None).is_err());
        assert!(apply_adjustment(10, 4, None, Some(3)).is_err());
        assert!(apply_adjustment(10, 0, Some(1), Some(2)).is_err());
        assert!(apply_adjustment(10, 0, None, None).is_err());
    }

    #[test]
    fn image_url_validation() {
        assert!(validate_image_url("https://cdn.example.com/a/b.webp").is_ok());
        assert!(validate_image_url("https://placehold.co/600x600.png?text=Mug").is_ok());
        assert!(validate_image_url("http://cdn.example.com/a.png").is_err());
        assert!(validate_image_url("https://cdn.example.com/a.txt").is_err());
        assert!(validate_image_url("https://picsum.photos/600").is_err());
    }
}
