use anyhow::Context;
use mongodb::{bson::doc, Client, Database};
use tracing::warn;

use crate::config::AppConfig;

/// Connect to MongoDB. A failed ping at startup is logged, not fatal:
/// `/ready` reports live database availability per-request.
pub async fn connect(config: &AppConfig) -> anyhow::Result<Database> {
    let client = Client::with_uri_str(&config.mongodb_uri)
        .await
        .context("failed to create MongoDB client")?;
    let db = client.database(&config.mongodb_database);
    if let Err(err) = ping(&db).await {
        warn!("MongoDB ping failed at startup (server may still be starting): {err}");
    }
    Ok(db)
}

pub async fn ping(db: &Database) -> anyhow::Result<()> {
    db.run_command(doc! { "ping": 1 })
        .await
        .context("MongoDB ping failed")?;
    Ok(())
}

/// Create the indexes the application relies on (idempotent — safe to
/// run on every startup). Users: unique email, partial unique phone
/// (DATABASE.md sections 5/22). Refresh/reset tokens: unique token hash,
/// family lookup, and TTL expiry cleanup (section 15).
pub async fn init_indexes(db: &Database) -> anyhow::Result<()> {
    use mongodb::{bson::doc, IndexModel};

    let users = db.collection::<mongodb::bson::Document>("users");
    users
        .create_index(
            IndexModel::builder()
                .keys(doc! { "email": 1 })
                .options(
                    mongodb::options::IndexOptions::builder()
                        .unique(true)
                        .build(),
                )
                .build(),
        )
        .await
        .context("users.email index")?;
    users
        .create_index(
            IndexModel::builder()
                .keys(doc! { "phone": 1 })
                .options(
                    mongodb::options::IndexOptions::builder()
                        .unique(true)
                        .partial_filter_expression(doc! { "phone": { "$type": "string" } })
                        .build(),
                )
                .build(),
        )
        .await
        .context("users.phone index")?;
    users
        .create_index(
            IndexModel::builder()
                .keys(doc! { "role": 1, "isActive": 1 })
                .build(),
        )
        .await
        .context("users.role index")?;

    let refresh = db.collection::<mongodb::bson::Document>("refresh_tokens");
    refresh
        .create_index(
            IndexModel::builder()
                .keys(doc! { "tokenHash": 1 })
                .options(
                    mongodb::options::IndexOptions::builder()
                        .unique(true)
                        .build(),
                )
                .build(),
        )
        .await
        .context("refresh_tokens.tokenHash index")?;
    refresh
        .create_index(
            IndexModel::builder()
                .keys(doc! { "familyId": 1 })
                .build(),
        )
        .await
        .context("refresh_tokens.familyId index")?;
    refresh
        .create_index(
            IndexModel::builder()
                .keys(doc! { "userId": 1 })
                .build(),
        )
        .await
        .context("refresh_tokens.userId index")?;
    refresh
        .create_index(
            IndexModel::builder()
                .keys(doc! { "expiresAt": 1 })
                .options(
                    mongodb::options::IndexOptions::builder()
                        .expire_after(std::time::Duration::from_secs(0))
                        .build(),
                )
                .build(),
        )
        .await
        .context("refresh_tokens.expiresAt TTL index")?;

    // --- Catalog (Phase 3): categories, products, inventory movements ---
    // DATABASE.md sections 6, 7 and 22. Variant SKU uniqueness is NOT an
    // index: a multikey unique index on `variants.sku` cannot guarantee
    // cross-document uniqueness reliably — it is enforced in the product
    // service layer instead.
    let categories = db.collection::<mongodb::bson::Document>("categories");
    categories
        .create_index(
            IndexModel::builder()
                .keys(doc! { "slug": 1 })
                .options(
                    mongodb::options::IndexOptions::builder()
                        .unique(true)
                        .build(),
                )
                .build(),
        )
        .await
        .context("categories.slug index")?;
    categories
        .create_index(
            IndexModel::builder()
                .keys(doc! { "parentId": 1, "isActive": 1, "sortOrder": 1 })
                .build(),
        )
        .await
        .context("categories.parent index")?;

    let products = db.collection::<mongodb::bson::Document>("products");
    for (keys, unique, label) in [
        (doc! { "slug": 1 }, true, "products.slug index"),
        (doc! { "sku": 1 }, true, "products.sku index"),
        (doc! { "categoryId": 1, "status": 1 }, false, "products.category index"),
        (doc! { "status": 1, "isFeatured": 1 }, false, "products.featured index"),
        (doc! { "createdAt": -1 }, false, "products.createdAt index"),
        (doc! { "price": 1 }, false, "products.price index"),
        (doc! { "rating.average": -1 }, false, "products.rating index"),
        (doc! { "tags": 1 }, false, "products.tags index"),
    ] {
        let model = if unique {
            IndexModel::builder()
                .keys(keys)
                .options(
                    mongodb::options::IndexOptions::builder()
                        .unique(true)
                        .build(),
                )
                .build()
        } else {
            IndexModel::builder().keys(keys).build()
        };
        products.create_index(model).await.context(label)?;
    }

    // CJ Dropshipping imports: one Cartznz product per CJ product.
    // Sparse + partial on string values so manually created products
    // (no cjProductId field / null) never collide.
    products
        .create_index(
            IndexModel::builder()
                .keys(doc! { "cjProductId": 1 })
                .options(
                    mongodb::options::IndexOptions::builder()
                        .unique(true)
                        .sparse(true)
                        .partial_filter_expression(
                            doc! { "cjProductId": { "$type": "string" } },
                        )
                        .build(),
                )
                .build(),
        )
        .await
        .context("products.cjProductId index")?;

    let movements = db.collection::<mongodb::bson::Document>("inventory_movements");
    movements
        .create_index(
            IndexModel::builder()
                .keys(doc! { "productId": 1, "createdAt": -1 })
                .build(),
        )
        .await
        .context("inventory_movements.product index")?;

    // --- Shopping (Phase 4): carts, wishlists, addresses, orders,
    // payments, counters, coupon redemptions, stripe events ---
    // DATABASE.md sections 8–12, 20 and 22.
    let carts = db.collection::<mongodb::bson::Document>("carts");
    carts
        .create_index(
            IndexModel::builder()
                .keys(doc! { "userId": 1 })
                .options(
                    mongodb::options::IndexOptions::builder()
                        .unique(true)
                        .build(),
                )
                .build(),
        )
        .await
        .context("carts.userId index")?;

    let wishlists = db.collection::<mongodb::bson::Document>("wishlists");
    wishlists
        .create_index(
            IndexModel::builder()
                .keys(doc! { "userId": 1 })
                .options(
                    mongodb::options::IndexOptions::builder()
                        .unique(true)
                        .build(),
                )
                .build(),
        )
        .await
        .context("wishlists.userId index")?;

    let addresses = db.collection::<mongodb::bson::Document>("addresses");
    addresses
        .create_index(
            IndexModel::builder()
                .keys(doc! { "userId": 1, "isDefault": 1 })
                .build(),
        )
        .await
        .context("addresses.user index")?;

    let orders = db.collection::<mongodb::bson::Document>("orders");
    for (keys, unique, label) in [
        (doc! { "orderNumber": 1 }, true, "orders.orderNumber index"),
        (doc! { "userId": 1, "createdAt": -1 }, false, "orders.user index"),
        (
            doc! { "orderStatus": 1, "createdAt": -1 },
            false,
            "orders.status index",
        ),
        (doc! { "paymentStatus": 1 }, false, "orders.paymentStatus index"),
        (
            doc! { "userId": 1, "idempotencyKey": 1 },
            true,
            "orders.idempotency index",
        ),
    ] {
        let model = if unique {
            IndexModel::builder()
                .keys(keys)
                .options(
                    mongodb::options::IndexOptions::builder()
                        .unique(true)
                        .build(),
                )
                .build()
        } else {
            IndexModel::builder().keys(keys).build()
        };
        orders.create_index(model).await.context(label)?;
    }

    let payments = db.collection::<mongodb::bson::Document>("payments");
    payments
        .create_index(
            IndexModel::builder()
                .keys(doc! { "orderId": 1, "createdAt": -1 })
                .build(),
        )
        .await
        .context("payments.order index")?;
    payments
        .create_index(
            IndexModel::builder()
                .keys(doc! { "providerTransactionId": 1 })
                .options(
                    mongodb::options::IndexOptions::builder()
                        .unique(true)
                        .partial_filter_expression(
                            doc! { "providerTransactionId": { "$type": "string" } },
                        )
                        .build(),
                )
                .build(),
        )
        .await
        .context("payments.providerTransactionId index")?;

    let redemptions = db.collection::<mongodb::bson::Document>("coupon_redemptions");
    redemptions
        .create_index(
            IndexModel::builder()
                .keys(doc! { "couponId": 1, "userId": 1, "orderId": 1 })
                .options(
                    mongodb::options::IndexOptions::builder()
                        .unique(true)
                        .build(),
                )
                .build(),
        )
        .await
        .context("coupon_redemptions.compound index")?;
    redemptions
        .create_index(
            IndexModel::builder()
                .keys(doc! { "orderId": 1 })
                .build(),
        )
        .await
        .context("coupon_redemptions.order index")?;

    let stripe_events = db.collection::<mongodb::bson::Document>("stripe_events");
    stripe_events
        .create_index(
            IndexModel::builder()
                .keys(doc! { "eventId": 1 })
                .options(
                    mongodb::options::IndexOptions::builder()
                        .unique(true)
                        .build(),
                )
                .build(),
        )
        .await
        .context("stripe_events.eventId index")?;

    let resets = db.collection::<mongodb::bson::Document>("password_reset_tokens");
    resets
        .create_index(
            IndexModel::builder()
                .keys(doc! { "tokenHash": 1 })
                .options(
                    mongodb::options::IndexOptions::builder()
                        .unique(true)
                        .build(),
                )
                .build(),
        )
        .await
        .context("password_reset_tokens.tokenHash index")?;
    resets
        .create_index(
            IndexModel::builder()
                .keys(doc! { "expiresAt": 1 })
                .options(
                    mongodb::options::IndexOptions::builder()
                        .expire_after(std::time::Duration::from_secs(0))
                        .build(),
                )
                .build(),
        )
        .await
        .context("password_reset_tokens.expiresAt TTL index")?;

    // --- Reviews, coupons, audit logs (Phase 5) ---
    // DATABASE.md sections 13, 14, 17 and 22.
    let reviews = db.collection::<mongodb::bson::Document>("reviews");
    reviews
        .create_index(
            IndexModel::builder()
                .keys(doc! { "productId": 1, "status": 1, "createdAt": -1 })
                .build(),
        )
        .await
        .context("reviews.product_status_created index")?;
    reviews
        .create_index(
            IndexModel::builder()
                .keys(doc! { "productId": 1, "userId": 1 })
                .options(
                    mongodb::options::IndexOptions::builder()
                        .unique(true)
                        .build(),
                )
                .build(),
        )
        .await
        .context("reviews.product_user unique index")?;

    let coupons = db.collection::<mongodb::bson::Document>("coupons");
    coupons
        .create_index(
            IndexModel::builder()
                .keys(doc! { "code": 1 })
                .options(
                    mongodb::options::IndexOptions::builder()
                        .unique(true)
                        .build(),
                )
                .build(),
        )
        .await
        .context("coupons.code unique index")?;

    // --- Rate limiting (security Batch 1) ---
    // Counters are keyed by the document `_id` (the limiter key), so
    // the only index needed is TTL cleanup of expired windows.
    let rate_limits = db.collection::<mongodb::bson::Document>("rate_limits");
    rate_limits
        .create_index(
            IndexModel::builder()
                .keys(doc! { "expiresAt": 1 })
                .options(
                    mongodb::options::IndexOptions::builder()
                        .expire_after(std::time::Duration::from_secs(0))
                        .build(),
                )
                .build(),
        )
        .await
        .context("rate_limits.expiresAt TTL index")?;

    let audit_logs = db.collection::<mongodb::bson::Document>("audit_logs");
    audit_logs
        .create_index(
            IndexModel::builder()
                .keys(doc! { "actorId": 1, "createdAt": -1 })
                .build(),
        )
        .await
        .context("audit_logs.actor_created index")?;
    audit_logs
        .create_index(
            IndexModel::builder()
                .keys(doc! { "entityType": 1, "entityId": 1 })
                .build(),
        )
        .await
        .context("audit_logs.entity index")?;

    // --- CJ fulfillments (Batch B) ---
    // One fulfillment record per local order; the CJ order id is
    // indexed for support lookups from CJ's side.
    let cj_fulfillments = db.collection::<mongodb::bson::Document>("cj_fulfillments");
    cj_fulfillments
        .create_index(
            IndexModel::builder()
                .keys(doc! { "orderId": 1 })
                .options(
                    mongodb::options::IndexOptions::builder()
                        .unique(true)
                        .build(),
                )
                .build(),
        )
        .await
        .context("cj_fulfillments.order unique index")?;
    cj_fulfillments
        .create_index(
            IndexModel::builder()
                .keys(doc! { "cjOrderId": 1 })
                .build(),
        )
        .await
        .context("cj_fulfillments.cjOrder index")?;

    // --- Blog ---
    // Unique slugs everywhere; the public reads filter by status +
    // publish/schedule dates and join on the id arrays.
    let blog_posts = db.collection::<mongodb::bson::Document>("blog_posts");
    blog_posts
        .create_index(
            IndexModel::builder()
                .keys(doc! { "slug": 1 })
                .options(
                    mongodb::options::IndexOptions::builder()
                        .unique(true)
                        .build(),
                )
                .build(),
        )
        .await
        .context("blog_posts.slug unique index")?;
    blog_posts
        .create_index(
            IndexModel::builder()
                .keys(doc! { "status": 1, "publishedAt": -1 })
                .build(),
        )
        .await
        .context("blog_posts.status+published index")?;
    blog_posts
        .create_index(
            IndexModel::builder()
                .keys(doc! { "status": 1, "scheduledAt": 1 })
                .build(),
        )
        .await
        .context("blog_posts.status+scheduled index")?;
    blog_posts
        .create_index(
            IndexModel::builder()
                .keys(doc! { "categoryIds": 1 })
                .build(),
        )
        .await
        .context("blog_posts.categoryIds index")?;
    blog_posts
        .create_index(
            IndexModel::builder()
                .keys(doc! { "tagIds": 1 })
                .build(),
        )
        .await
        .context("blog_posts.tagIds index")?;
    blog_posts
        .create_index(
            IndexModel::builder()
                .keys(doc! { "relatedProductIds": 1 })
                .build(),
        )
        .await
        .context("blog_posts.relatedProductIds index")?;
    blog_posts
        .create_index(
            IndexModel::builder()
                .keys(doc! { "viewCount": -1 })
                .build(),
        )
        .await
        .context("blog_posts.viewCount index")?;

    let blog_categories = db.collection::<mongodb::bson::Document>("blog_categories");
    blog_categories
        .create_index(
            IndexModel::builder()
                .keys(doc! { "slug": 1 })
                .options(
                    mongodb::options::IndexOptions::builder()
                        .unique(true)
                        .build(),
                )
                .build(),
        )
        .await
        .context("blog_categories.slug unique index")?;

    let blog_tags = db.collection::<mongodb::bson::Document>("blog_tags");
    blog_tags
        .create_index(
            IndexModel::builder()
                .keys(doc! { "slug": 1 })
                .options(
                    mongodb::options::IndexOptions::builder()
                        .unique(true)
                        .build(),
                )
                .build(),
        )
        .await
        .context("blog_tags.slug unique index")?;

    Ok(())
}
