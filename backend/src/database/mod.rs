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

    let movements = db.collection::<mongodb::bson::Document>("inventory_movements");
    movements
        .create_index(
            IndexModel::builder()
                .keys(doc! { "productId": 1, "createdAt": -1 })
                .build(),
        )
        .await
        .context("inventory_movements.product index")?;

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

    Ok(())
}
