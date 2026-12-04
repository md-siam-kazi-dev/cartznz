use anyhow::Context;
use tracing::info;

use cartznz_backend::{app, config::AppConfig, database, state::AppState};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "cartznz_backend=info,tower_http=info".into()),
        )
        .init();

    let config = AppConfig::from_env().context("invalid configuration")?;
    let db = database::connect(&config).await?;
    let addr = format!("{}:{}", config.server_host, config.server_port);
    let state = AppState::new(db, config);

    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .with_context(|| format!("failed to bind {addr}"))?;
    info!("Cartznz API listening on {addr}");
    axum::serve(listener, app::build_app(state)).await?;
    Ok(())
}
