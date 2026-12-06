//! Product-image storage (ARCHITECTURE.md section 12).
//!
//! Product images are never stored in MongoDB; the product stores
//! only the hosted URL. Two providers exist:
//!
//! - Cloudinary — the browser uploads directly to the provider with
//!   a short-lived signature issued by this backend
//!   (`ImageStorage::upload_signature`).
//! - ImgBB — the backend proxies the upload itself: the admin UI
//!   sends the image to this backend as base64 JSON and the backend
//!   posts it to ImgBB with the server-side API key, so the key never
//!   reaches the browser (`ImgbbStorage::upload`).
//!
//! When a provider's credentials are absent it reports
//! `IMAGE_STORAGE_NOT_CONFIGURED` (HTTP 501) — a signature is never
//! fabricated and an upload is never faked.

use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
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

// ---------------------------------------------------------------------------
// ImgBB (server-side upload proxy)
// ---------------------------------------------------------------------------

/// ImgBB upload endpoint (API v1).
const IMGBB_UPLOAD_URL: &str = "https://api.imgbb.com/1/upload";

/// Decoded-image size cap for backend-proxied uploads. ImgBB's free
/// plan accepts up to 32 MB; the backend caps at 10 MB so product
/// images stay a reasonable page weight. Base64 inflates 10 MB to
/// ~13.3 MB on the wire, inside the upload route's 16 MB body limit.
pub const MAX_IMAGE_BYTES: usize = 10 * 1024 * 1024;

/// A successfully hosted image, as returned to the admin UI.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UploadedImage {
    pub url: String,
    pub display_url: String,
    pub delete_url: String,
}

/// ImgBB provider: uploads are proxied through this backend so the
/// API key stays server-side.
pub struct ImgbbStorage {
    api_key: Option<String>,
}

impl ImgbbStorage {
    pub fn from_config(config: &AppConfig) -> Self {
        Self {
            api_key: config.imgbb_api_key.clone(),
        }
    }

    pub fn new(api_key: Option<String>) -> Self {
        Self { api_key }
    }

    pub fn is_configured(&self) -> bool {
        self.api_key.is_some()
    }

    /// Upload one image (base64, optionally a full data URL) to ImgBB
    /// and return its hosted URLs. The API key is sent only to ImgBB:
    /// it is never logged and never appears in error messages.
    pub async fn upload(&self, filename: &str, data_base64: &str) -> AppResult<UploadedImage> {
        let api_key = self.api_key.as_deref().ok_or_else(|| {
            AppError::StorageNotConfigured(
                "set IMGBB_API_KEY to enable product image uploads".into(),
            )
        })?;
        let bytes = decode_image_base64(data_base64)?;
        validate_image_bytes(&bytes)?;
        // Re-encode so ImgBB receives canonical base64 regardless of
        // data-URL prefixes or stray whitespace in the input.
        let encoded = BASE64.encode(&bytes);

        let mut form: Vec<(&str, &str)> = vec![("key", api_key), ("image", encoded.as_str())];
        if !filename.trim().is_empty() {
            form.push(("name", filename));
        }
        let http = reqwest::Client::new();
        let response = http
            .post(IMGBB_UPLOAD_URL)
            .form(&form)
            .send()
            .await
            .map_err(|e| {
                // reqwest errors carry the request URL, never the
                // form body, so the API key cannot leak into logs here.
                tracing::warn!("imgbb upload request failed: {e}");
                AppError::BadGateway(
                    "image upload failed: the storage provider could not be reached".into(),
                )
            })?;
        let body: serde_json::Value = response.json().await.map_err(|e| {
            tracing::warn!("imgbb upload returned an unreadable body: {e}");
            AppError::BadGateway(
                "image upload failed: the storage provider returned an unreadable response"
                    .into(),
            )
        })?;
        parse_imgbb_response(&body)
    }
}

/// Decode base64 image data, accepting an optional
/// `data:<mime>;base64,` prefix (FileReader.readAsDataURL output).
pub fn decode_image_base64(input: &str) -> AppResult<Vec<u8>> {
    let data = match input.trim().split_once(',') {
        Some((prefix, rest)) if prefix.starts_with("data:") && prefix.ends_with(";base64") => rest,
        _ => input.trim(),
    };
    BASE64
        .decode(data.trim())
        .map_err(|_| AppError::Validation("image data is not valid base64".into()))
}

/// Validate decoded image bytes: the size cap, and a real image
/// format (JPEG, PNG, GIF or WebP) detected from magic bytes — the
/// file name and any declared MIME type are never trusted.
pub fn validate_image_bytes(bytes: &[u8]) -> AppResult<()> {
    if bytes.len() > MAX_IMAGE_BYTES {
        return Err(AppError::Validation(format!(
            "image is too large: {} bytes (maximum {MAX_IMAGE_BYTES} bytes)",
            bytes.len()
        )));
    }
    if detect_image_format(bytes).is_none() {
        return Err(AppError::Validation(
            "unsupported image format: only JPEG, PNG, GIF and WebP images can be uploaded"
                .into(),
        ));
    }
    Ok(())
}

fn detect_image_format(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("jpeg")
    } else if bytes.starts_with(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]) {
        Some("png")
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        Some("gif")
    } else if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some("webp")
    } else {
        None
    }
}

/// Parse an ImgBB API response body into the hosted image URLs.
/// Pure (no I/O) so it can be unit-tested against recorded fixtures.
/// Provider failures map to 502 with ImgBB's own error message (their
/// messages never contain the API key).
pub fn parse_imgbb_response(body: &serde_json::Value) -> AppResult<UploadedImage> {
    if body.get("success").and_then(|v| v.as_bool()) == Some(true) {
        let data = body.get("data");
        let field = |key: &str| {
            data.and_then(|d| d.get(key))
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
        };
        if let (Some(url), Some(display_url), Some(delete_url)) = (
            field("url"),
            field("display_url"),
            field("delete_url"),
        ) {
            return Ok(UploadedImage {
                url: url.to_string(),
                display_url: display_url.to_string(),
                delete_url: delete_url.to_string(),
            });
        }
        return Err(AppError::BadGateway(
            "image upload failed: the storage provider returned an incomplete response".into(),
        ));
    }
    let error = body.get("error");
    let message = error
        .and_then(|e| e.get("message"))
        .and_then(|m| m.as_str())
        .filter(|s| !s.is_empty())
        .map(|s| s.chars().take(200).collect::<String>())
        .unwrap_or_else(|| "the storage provider rejected the upload".to_string());
    // ImgBB error 103 ("You have been forbidden to use this website") is
    // what it returns for images with a transparency (alpha) channel —
    // verified live 2026-12-06: transparent PNGs are refused while the
    // same image as JPEG or an opaque PNG uploads fine. Name the fix.
    let hint = if error.and_then(|e| e.get("code")).and_then(|c| c.as_i64()) == Some(103) {
        " — ImgBB refuses images with transparency; use a JPEG or a PNG without a transparent background"
    } else {
        ""
    };
    Err(AppError::BadGateway(format!(
        "image upload failed: {message}{hint}"
    )))
}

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

    // -- ImgBB ------------------------------------------------------

    /// A real 1x1 transparent PNG, base64-encoded.
    const TINY_PNG_B64: &str =
        "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";

    #[tokio::test]
    async fn unconfigured_imgbb_upload_returns_501_error() {
        let storage = ImgbbStorage::new(None);
        assert!(!storage.is_configured());
        let err = storage.upload("x.png", TINY_PNG_B64).await.unwrap_err();
        assert!(matches!(err, AppError::StorageNotConfigured(_)));
        assert_eq!(err.code(), "IMAGE_STORAGE_NOT_CONFIGURED");
        assert_eq!(err.status(), axum::http::StatusCode::NOT_IMPLEMENTED);
    }

    #[test]
    fn imgbb_success_response_parses() {
        let body = serde_json::json!({
            "data": {
                "id": "2wCYAaDR",
                "title": "example",
                "url": "https://i.ibb.co/2wCYAaDR/example.png",
                "display_url": "https://i.ibb.co/2wCYAaDR/example.png",
                "size": 1234,
                "expiration": "0",
                "image": {
                    "filename": "example.png",
                    "name": "example",
                    "mime": "image/png",
                    "extension": "png",
                    "url": "https://i.ibb.co/2wCYAaDR/example.png"
                },
                "delete_url": "https://ibb.co/2wCYAaDR/delete-token"
            },
            "success": true,
            "status": 200
        });
        let uploaded = parse_imgbb_response(&body).unwrap();
        assert_eq!(uploaded.url, "https://i.ibb.co/2wCYAaDR/example.png");
        assert_eq!(
            uploaded.display_url,
            "https://i.ibb.co/2wCYAaDR/example.png"
        );
        assert_eq!(
            uploaded.delete_url,
            "https://ibb.co/2wCYAaDR/delete-token"
        );
    }

    #[test]
    fn imgbb_error_response_maps_to_502_with_provider_message() {
        let body = serde_json::json!({
            "status_code": 400,
            "error": { "message": "Invalid API key", "code": 100 },
            "success": false
        });
        let err = parse_imgbb_response(&body).unwrap_err();
        assert!(matches!(err, AppError::BadGateway(_)));
        assert_eq!(err.status(), axum::http::StatusCode::BAD_GATEWAY);
        assert!(err.to_string().contains("Invalid API key"));
    }

    #[test]
    fn imgbb_forbidden_103_explains_the_transparency_rule() {
        // Live-verified ImgBB behavior: error 103 is returned for
        // images with a transparency channel; the surfaced message
        // must tell the admin what to change.
        let body = serde_json::json!({
            "status_code": 400,
            "error": { "message": "You have been forbidden to use this website.", "code": 103 },
            "success": false
        });
        let err = parse_imgbb_response(&body).unwrap_err();
        assert!(matches!(err, AppError::BadGateway(_)));
        assert!(err.to_string().contains("transparency"));
    }

    #[test]
    fn imgbb_incomplete_success_response_is_an_error() {
        // success=true but the hosted URLs are missing: never invent
        // a URL — report a provider failure instead.
        let body = serde_json::json!({
            "data": { "id": "2wCYAaDR" },
            "success": true,
            "status": 200
        });
        let err = parse_imgbb_response(&body).unwrap_err();
        assert!(matches!(err, AppError::BadGateway(_)));

        let body = serde_json::json!({ "success": false });
        let err = parse_imgbb_response(&body).unwrap_err();
        assert!(matches!(err, AppError::BadGateway(_)));
    }

    #[test]
    fn decode_accepts_raw_and_data_url_base64() {
        let raw = decode_image_base64(TINY_PNG_B64).unwrap();
        assert!(validate_image_bytes(&raw).is_ok());

        let data_url = format!("data:image/png;base64,{TINY_PNG_B64}");
        let from_url = decode_image_base64(&data_url).unwrap();
        assert_eq!(raw, from_url);
    }

    #[test]
    fn decode_rejects_invalid_base64() {
        let err = decode_image_base64("not!base64!").unwrap_err();
        assert!(matches!(err, AppError::Validation(_)));
        assert_eq!(err.status(), axum::http::StatusCode::UNPROCESSABLE_ENTITY);
    }

    #[test]
    fn validate_rejects_non_image_bytes() {
        let bytes = decode_image_base64("aGVsbG8gd29ybGQ=").unwrap(); // "hello world"
        let err = validate_image_bytes(&bytes).unwrap_err();
        assert!(matches!(err, AppError::Validation(_)));
    }

    #[test]
    fn validate_rejects_oversized_images() {
        let mut bytes = vec![0xFF, 0xD8, 0xFF]; // JPEG magic, oversized body
        bytes.resize(MAX_IMAGE_BYTES + 1, 0);
        let err = validate_image_bytes(&bytes).unwrap_err();
        assert!(matches!(err, AppError::Validation(_)));
        assert!(err.to_string().contains("too large"));
    }

    #[test]
    fn validate_accepts_jpeg_png_gif_webp_magic() {
        assert_eq!(detect_image_format(&[0xFF, 0xD8, 0xFF, 0xE0]), Some("jpeg"));
        assert_eq!(
            detect_image_format(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]),
            Some("png")
        );
        assert_eq!(detect_image_format(b"GIF89a...."), Some("gif"));
        assert_eq!(
            detect_image_format(b"RIFF\x00\x00\x00\x00WEBP"),
            Some("webp")
        );
        assert_eq!(detect_image_format(b"%PDF-1.7"), None);
        assert_eq!(detect_image_format(&[]), None);
    }
}
