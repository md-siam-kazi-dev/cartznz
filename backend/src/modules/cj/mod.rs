//! CJ Dropshipping supplier integration (v1).
//!
//! Admins connect CJ by saving an API key in the admin UI; the key
//! is stored encrypted in MongoDB (credentials.rs) and never exposed
//! again — status endpoints return only a masked tail. Catalog
//! operations (client.rs, service.rs) search CJ (optionally by CJ
//! category), preview products, import them as drafts at CJ cost +
//! 50%, and sync price/stock. Batch A added the CJ category tree
//! and warehouse list (cached in the client) and warehouse-accurate
//! stock: sync and the admin stock view read ONE
//! getInventoryByPid call per product. Batch B (fulfillment.rs)
//! added order fulfillment: freight quotes, CJ order creation, and
//! confirm + pay from the CJ balance — admin clicks only, nothing
//! automatic — with CJ status/tracking synced back onto the local
//! order. See docs/CJ_INTEGRATION.md.

pub mod client;
pub mod credentials;
pub mod dto;
pub mod fulfillment;
pub mod mapping;
pub mod routes;
pub mod service;
