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
