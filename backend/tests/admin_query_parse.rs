//! Regression tests for the admin list endpoints returning 400 on
//! every paginated request (found live on Vercel, 2026-12-05).
//!
//! Root cause: the admin query structs embedded PaginationParams via
//! `#[serde(flatten)]`, and serde_urlencoded (axum's Query extractor)
//! cannot coerce numbers inside a flattened struct — parsing
//! "page=1&limit=20" failed with `invalid type: string "1", expected
//! u64`, so axum rejected the request with 400 before the handler
//! ran. The structs now carry page/limit as direct Option<u64>
//! fields (the same pattern as products' RawProductQuery) and build
//! PaginationParams via a `pagination()` helper.

use cartznz_backend::modules::orders::dto::AdminOrderQuery;
use cartznz_backend::modules::reviews::dto::AdminReviewQuery;
use cartznz_backend::modules::users::admin::AdminCustomerQuery;

#[test]
fn admin_orders_query_parses_pagination() {
    let q: AdminOrderQuery =
        serde_urlencoded::from_str("page=1&limit=20").expect("orders query must parse");
    assert_eq!(q.pagination().page(), 1);
    assert_eq!(q.pagination().limit(), 20);

    let q: AdminOrderQuery = serde_urlencoded::from_str("orderStatus=paid&page=2&limit=5")
        .expect("orders query with filters must parse");
    assert_eq!(q.order_status.as_deref(), Some("paid"));
    assert_eq!(q.pagination().page(), 2);
}

#[test]
fn admin_reviews_query_parses_pagination() {
    let q: AdminReviewQuery = serde_urlencoded::from_str("status=pending&page=1&limit=20")
        .expect("reviews query must parse");
    assert_eq!(q.status.as_deref(), Some("pending"));
    assert_eq!(q.pagination().limit(), 20);

    let q: AdminReviewQuery =
        serde_urlencoded::from_str("rating=5").expect("reviews rating filter must parse");
    assert_eq!(q.rating, Some(5));
}

#[test]
fn admin_customers_query_parses_pagination() {
    let q: AdminCustomerQuery =
        serde_urlencoded::from_str("page=1&limit=20").expect("customers query must parse");
    assert_eq!(q.pagination().page(), 1);

    let q: AdminCustomerQuery = serde_urlencoded::from_str("isActive=true&page=3")
        .expect("customers query with bool filter must parse");
    assert_eq!(q.is_active, Some(true));
    assert_eq!(q.pagination().page(), 3);
}

#[test]
fn admin_coupons_query_parses_pagination() {
    use cartznz_backend::modules::coupons::dto::AdminCouponQuery;
    let q: AdminCouponQuery =
        serde_urlencoded::from_str("page=1&limit=20").expect("coupons query must parse");
    assert_eq!(q.pagination().page(), 1);
    assert_eq!(q.pagination().limit(), 20);
}

#[test]
fn inventory_movements_query_parses_pagination() {
    use cartznz_backend::modules::inventory::dto::MovementsQuery;
    let q: MovementsQuery =
        serde_urlencoded::from_str("page=2&limit=10").expect("movements query must parse");
    assert_eq!(q.pagination().page(), 2);
    assert_eq!(q.pagination().limit(), 10);
}
