//! Product-image storage (ARCHITECTURE.md section 12).
//!
//! Product images are never stored in MongoDB. The browser uploads
//! directly to the storage provider with a short-lived signature issued
//! by this backend; the product then stores only the resulting URL.
//!
//! The only provider is Cloudinary. When its credentials are absent the
//! provider reports `IMAGE_STORAGE_NOT_CONFIGURED` (HTTP 501) — a
//! signature is never fabricated.

use serde::Serialize;
use sha1::{Digest, Sha1};

use crate::{
    common::errors::{AppError, AppResult},
    config::AppConfig,
};

/// Parameters a browser needs for one signed direct upload.
#[derive(Debug, Clone, Serialize)]
pub struct UploadSignature {
    pub provider: String,
    pub cloud_name: String,
    pub api_key: String,
    pub timestamp: i64,
    pub signature: String,
    pub folder: String,
}

pub trait ImageStorage: Send + Sync {
    /// True when every credential the provider needs is configured.
    fn is_configured(&self) -> bool;

    /// Issue signed upload parameters, or
    /// `AppError::StorageNotConfigured` when the provider is not set up.
    fn upload_signature(&self) -> AppResult<UploadSignature>;
}

pub struct CloudinaryStorage {
    cloud_name: Option<String>,
    api_key: Option<String>,
    api_secret: Option<String>,
}

impl CloudinaryStorage {
    pub fn from_config(config: &AppConfig) -> Self {
        Self {
            cloud_name: config.cloudinary_cloud_name.clone(),
            api_key: config.cloudinary_api_key.clone(),
            api_secret: config.cloudinary_api_secret.clone(),
        }
    }

    pub fn new(
        cloud_name: Option<String>,
        api_key: Option<String>,
        api_secret: Option<String>,
    ) -> Self {
        Self {
            cloud_name,
            api_key,
            api_secret,
        }
    }
}

/// Cloudinary's signature: SHA-1 of the alphabetically sorted parameter
/// string with the API secret appended (documented Cloudinary scheme).
fn cloudinary_signature(params: &str, api_secret: &str) -> String {
    let mut hasher = Sha1::new();
    hasher.update(params.as_bytes());
    hasher.update(api_secret.as_bytes());
    format!("{:x}", hasher.finalize())
}

impl ImageStorage for CloudinaryStorage {
    fn is_configured(&self) -> bool {
        self.cloud_name.is_some() && self.api_key.is_some() && self.api_secret.is_some()
    }

    fn upload_signature(&self) -> AppResult<UploadSignature> {
        let (cloud_name, api_key, api_secret) = match (
            &self.cloud_name,
            &self.api_key,
            &self.api_secret,
        ) {
            (Some(c), Some(k), Some(s)) => (c.clone(), k.clone(), s.clone()),
            _ => {
                return Err(AppError::StorageNotConfigured(
                    "set CLOUDINARY_CLOUD_NAME, CLOUDINARY_API_KEY and CLOUDINARY_API_SECRET to enable product image uploads".into(),
                ))
            }
        };
        let timestamp = chrono::Utc::now().timestamp();
        let folder = "cartznz/products";
        let params = format!("folder={folder}&timestamp={timestamp}");
        let signature = cloudinary_signature(&params, &api_secret);
        Ok(UploadSignature {
            provider: "cloudinary".to_string(),
            cloud_name,
            api_key,
            timestamp,
            signature,
            folder: folder.to_string(),
        })
    }
}

/// Storage placeholder used when no provider is configured at all:
/// every operation reports the not-configured error.
pub struct NotConfiguredStorage;

impl ImageStorage for NotConfiguredStorage {
    fn is_configured(&self) -> bool {
        false
    }

    fn upload_signature(&self) -> AppResult<UploadSignature> {
        Err(AppError::StorageNotConfigured(
            "no image storage provider is configured".into(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unconfigured_cloudinary_returns_501_error() {
        let storage = CloudinaryStorage::new(None, None, None);
        assert!(!storage.is_configured());
        let err = storage.upload_signature().unwrap_err();
        assert!(matches!(err, AppError::StorageNotConfigured(_)));
        assert_eq!(err.code(), "IMAGE_STORAGE_NOT_CONFIGURED");
        assert_eq!(err.status(), axum::http::StatusCode::NOT_IMPLEMENTED);
    }

    #[test]
    fn partially_configured_is_still_unconfigured() {
        let storage = CloudinaryStorage::new(Some("demo".into()), None, Some("s".into()));
        assert!(!storage.is_configured());
        assert!(storage.upload_signature().is_err());
    }

    #[test]
    fn configured_cloudinary_signs_upload_params() {
        let storage = CloudinaryStorage::new(
            Some("demo".into()),
            Some("123456789".into()),
            Some("secret".into()),
        );
        assert!(storage.is_configured());
        let sig = storage.upload_signature().unwrap();
        assert_eq!(sig.provider, "cloudinary");
        assert_eq!(sig.cloud_name, "demo");
        assert_eq!(sig.folder, "cartznz/products");
        assert_eq!(sig.signature.len(), 40); // SHA-1 hex
    }

    #[test]
    fn not_configured_storage_always_errors() {
        assert!(!NotConfiguredStorage.is_configured());
        assert!(NotConfiguredStorage.upload_signature().is_err());
    }
}
