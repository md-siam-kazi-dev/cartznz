//! CJ Dropshipping supplier integration (v1).
//!
//! Admins connect CJ by saving an API key in the admin UI; the key
//! is stored encrypted in MongoDB (credentials.rs) and never exposed
//! again — status endpoints return only a masked tail. Catalog
//! operations (client.rs, service.rs) search CJ, preview products,
//! import them as drafts at CJ cost + 50%, and sync price/stock.
//! CJ order creation is phase 2 — see docs/CJ_INTEGRATION.md.

pub mod client;
pub mod credentials;
pub mod dto;
pub mod mapping;
pub mod routes;
pub mod service;
