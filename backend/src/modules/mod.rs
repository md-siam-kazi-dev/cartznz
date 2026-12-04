pub mod addresses;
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

use axum::Router;

use crate::state::AppState;

/// All business module routers, merged under /api/v1 by routes::api_router.
pub fn router() -> Router<AppState> {
    Router::new()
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
}
