//! Seed the first administrator account.
//!
//! Usage:
//!   ADMIN_EMAIL=you@example.com ADMIN_PASSWORD='...' ADMIN_NAME='Your Name' \
//!     cargo run --bin seed_admin
//!
//! The password is read from the environment only — never hardcode one.
//! If a user with ADMIN_EMAIL already exists, nothing is changed (an
//! existing customer account is NOT promoted silently; the command
//! fails instead so the situation is handled deliberately).
use anyhow::{bail, Context};
use mongodb::bson::DateTime;

use cartznz_backend::{
    config::AppConfig,
    database,
    modules::{
        auth::password::hash_password,
        users::{
            model::{normalize_email, User, ROLE_ADMIN},
            repository::UserRepository,
        },
    },
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = AppConfig::from_env().context("invalid configuration")?;

    let email_raw = std::env::var("ADMIN_EMAIL").context("ADMIN_EMAIL must be set")?;
    let password = std::env::var("ADMIN_PASSWORD").context("ADMIN_PASSWORD must be set")?;
    let name = std::env::var("ADMIN_NAME").unwrap_or_else(|_| "Admin".to_string());
    if password.len() < 8 {
        bail!("ADMIN_PASSWORD must be at least 8 characters");
    }
    let email = normalize_email(&email_raw);

    let db = database::connect(&config).await?;
    database::ping(&db).await.context("MongoDB is not reachable")?;
    database::init_indexes(&db).await?;

    let repo = UserRepository::new(&db);
    if let Some(existing) = repo.find_by_email(&email).await? {
        if existing.role == ROLE_ADMIN {
            println!("admin already exists for {email}; nothing to do");
            return Ok(());
        }
        bail!("a non-admin user already exists for {email}; refusing to promote it automatically");
    }

    let password_hash = hash_password(&config, &password)?;
    let now = DateTime::now();
    let admin = User {
        id: None,
        name,
        email: email.clone(),
        phone: None,
        password_hash,
        role: ROLE_ADMIN.to_string(),
        is_email_verified: true,
        is_phone_verified: false,
        is_active: true,
        last_login_at: None,
        created_at: now,
        updated_at: now,
    };
    repo.insert(&admin).await?;
    println!("admin account created for {email}");
    Ok(())
}
