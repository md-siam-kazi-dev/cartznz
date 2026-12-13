pub mod addresses;
pub mod audit;
pub mod auth;
pub mod users;
pub mod products;
pub mod categories;
pub mod cart;
pub mod orders;
pub mod inventory;
pub mod reviews;
pub mod coupons;
pub mod payments;
pub mod analytics;
pub mod wishlist;
pub mod notifications;
pub mod settings;
pub mod cj;
pub mod blog;
pub mod automation;

use axum::Router;

use crate::state::AppState;

/// All business module routers, merged under /api/v1 by routes::api_router.
pub fn router() -> Router<AppState> {
    Router::new()
        .merge(audit::routes::router())
        .merge(addresses::routes::router())
        .merge(auth::routes::router())
        .merge(users::routes::router())
        .merge(products::routes::router())
        .merge(categories::routes::router())
        .merge(cart::routes::router())
        .merge(orders::routes::router())
        .merge(inventory::routes::router())
        .merge(reviews::routes::router())
        .merge(coupons::routes::router())
        .merge(payments::routes::router())
        .merge(analytics::routes::router())
        .merge(wishlist::routes::router())
        .merge(notifications::routes::router())
        .merge(settings::routes::router())
        .merge(cj::routes::router())
        .merge(blog::routes::router())
        .merge(automation::routes::router())
}

#[cfg(test)]
mod tests {
    /// Building the full router must not panic: this guards against
    /// conflicting wildcard names and duplicate routes across modules
    /// (a startup-time failure mode that compilation cannot catch).
    #[test]
    fn full_router_builds() {
        let _router = super::router();
    }
}
