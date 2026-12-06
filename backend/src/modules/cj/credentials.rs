//! CJ Dropshipping credentials: the API key and the CJ access/refresh
//! tokens, stored server-side in MongoDB.
//!
//! The API key is entered by an admin in the admin UI (never an env
//! var, never sent to the frontend again). It is stored **encrypted
//! at rest**: AES-256-GCM with a key derived as SHA-256 of the
//! existing JWT_ACCESS_SECRET, so the database never holds the raw
//! key and no new secret env var is introduced. Only a masked form
//! (`••••` + last 4 characters) ever leaves this module.
//!
//! Storage follows the store-settings pattern: one document in the
//! `settings` collection with `key = "cj"`, holding the encrypted key
//! and the cached CJ tokens. Saving a new key (or removing it)
//! invalidates the cached tokens, so the next CJ call re-authenticates
//! with the current key.

use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Key, Nonce,
};
use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use mongodb::{
    bson::{doc, oid::ObjectId, DateTime},
    options::UpdateOptions,
    Collection,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::common::errors::{AppError, AppResult};

/// The `key` of the CJ credentials document in the settings
/// collection (the store settings document uses `key = "store"`).
pub const CJ_SETTINGS_KEY: &str = "cj";

const NONCE_BYTES: usize = 12;

/// AES-256-GCM cipher whose key is SHA-256(JWT_ACCESS_SECRET).
/// Rotating the JWT secret makes previously stored CJ keys
/// undecryptable; the admin then simply re-enters the CJ key in the
/// admin UI (the settings endpoint reports the state and PUT
/// overwrites unconditionally).
#[derive(Clone)]
pub struct CjCipher {
    cipher: Aes256Gcm,
}

impl CjCipher {
    pub fn from_jwt_secret(jwt_access_secret: &str) -> Self {
        let digest = Sha256::digest(jwt_access_secret.as_bytes());
        let key = Key::<Aes256Gcm>::from_slice(&digest);
        Self {
            cipher: Aes256Gcm::new(key),
        }
    }

    /// Encrypt to `base64(nonce || ciphertext)`.
    pub fn encrypt(&self, plaintext: &str) -> AppResult<String> {
        // A random nonce per encryption: UUIDv4 bytes are
        // cryptographically random; the first 12 serve as the nonce.
        let uuid = uuid::Uuid::new_v4();
        let nonce_bytes: [u8; NONCE_BYTES] = uuid.as_bytes()[..NONCE_BYTES]
            .try_into()
            .expect("uuid has at least 12 bytes");
        let nonce = Nonce::from_slice(&nonce_bytes);
        let ciphertext = self
            .cipher
            .encrypt(nonce, plaintext.as_bytes())
            .map_err(|_| AppError::Internal("CJ API key encryption failed".into()))?;
        let mut stored = nonce_bytes.to_vec();
        stored.extend_from_slice(&ciphertext);
        Ok(BASE64.encode(stored))
    }

    pub fn decrypt(&self, stored: &str) -> AppResult<String> {
        let raw = BASE64
            .decode(stored)
            .map_err(|_| AppError::Internal("stored CJ API key is unreadable".into()))?;
        if raw.len() <= NONCE_BYTES {
            return Err(AppError::Internal("stored CJ API key is unreadable".into()));
        }
        let (nonce_bytes, ciphertext) = raw.split_at(NONCE_BYTES);
        let plaintext = self
            .cipher
            .decrypt(Nonce::from_slice(nonce_bytes), ciphertext)
            .map_err(|_| {
                AppError::Internal(
                    "stored CJ API key could not be decrypted (JWT secret may have rotated)"
                        .into(),
                )
            })?;
        String::from_utf8(plaintext)
            .map_err(|_| AppError::Internal("stored CJ API key is unreadable".into()))
    }
}

/// Masked display form of an API key: bullets + last 4 characters.
/// This is the ONLY representation of the key any endpoint returns.
pub fn mask_api_key(api_key: &str) -> String {
    let tail: String = api_key
        .chars()
        .rev()
        .take(4)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    if api_key.chars().count() <= 4 {
        "••••".to_string()
    } else {
        format!("••••{tail}")
    }
}

/// The CJ credentials document (settings collection, key = "cj").
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CjCredentialsDoc {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub key: String,
    /// base64(nonce || AES-256-GCM ciphertext) of the CJ API key.
    pub encrypted_api_key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub access_token: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refresh_token: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub access_token_expires_at: Option<DateTime>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refresh_token_expires_at: Option<DateTime>,
    pub updated_at: DateTime,
}

/// MongoDB-backed store for the CJ credentials document.
#[derive(Clone)]
pub struct CjCredentialStore {
    collection: Collection<CjCredentialsDoc>,
    cipher: CjCipher,
}

impl CjCredentialStore {
    pub fn new(db: &mongodb::Database, cipher: CjCipher) -> Self {
        Self {
            collection: db.collection::<CjCredentialsDoc>("settings"),
            cipher,
        }
    }

    pub async fn load(&self) -> AppResult<Option<CjCredentialsDoc>> {
        Ok(self
            .collection
            .find_one(doc! { "key": CJ_SETTINGS_KEY })
            .await?)
    }

    /// The decrypted API key, or `None` when no key is stored.
    pub async fn api_key(&self) -> AppResult<Option<String>> {
        match self.load().await? {
            Some(doc) => Ok(Some(self.cipher.decrypt(&doc.encrypted_api_key)?)),
            None => Ok(None),
        }
    }

    pub async fn is_configured(&self) -> AppResult<bool> {
        Ok(self.load().await?.is_some())
    }

    /// Masked key for display, `None` when unconfigured (or when the
    /// stored key can no longer be decrypted — the document still
    /// counts as configured; PUT overwrites it).
    pub async fn masked_key(&self) -> AppResult<Option<String>> {
        match self.load().await? {
            Some(doc) => Ok(self
                .cipher
                .decrypt(&doc.encrypted_api_key)
                .ok()
                .map(|key| mask_api_key(&key))),
            None => Ok(None),
        }
    }

    /// Store a new API key (encrypted) and invalidate any cached CJ
    /// tokens, so the next CJ call authenticates with the new key.
    pub async fn save_api_key(&self, api_key: &str) -> AppResult<()> {
        let encrypted = self.cipher.encrypt(api_key)?;
        let options = UpdateOptions::builder().upsert(true).build();
        self.collection
            .update_one(
                doc! { "key": CJ_SETTINGS_KEY },
                doc! {
                    "$set": {
                        "encryptedApiKey": encrypted,
                        "accessToken": mongodb::bson::Bson::Null,
                        "refreshToken": mongodb::bson::Bson::Null,
                        "accessTokenExpiresAt": mongodb::bson::Bson::Null,
                        "refreshTokenExpiresAt": mongodb::bson::Bson::Null,
                        "updatedAt": DateTime::now(),
                    },
                    "$setOnInsert": { "key": CJ_SETTINGS_KEY },
                },
            )
            .with_options(options)
            .await?;
        Ok(())
    }

    /// Remove the key and the cached tokens entirely.
    pub async fn clear(&self) -> AppResult<()> {
        self.collection
            .delete_one(doc! { "key": CJ_SETTINGS_KEY })
            .await?;
        Ok(())
    }

    /// Cache freshly issued CJ tokens on the credentials document.
    pub async fn save_tokens(
        &self,
        access_token: String,
        refresh_token: Option<String>,
        access_expires_at: DateTime,
        refresh_expires_at: Option<DateTime>,
    ) -> AppResult<()> {
        let mut set = doc! {
            "accessToken": access_token,
            "accessTokenExpiresAt": access_expires_at,
            "updatedAt": DateTime::now(),
        };
        if let Some(token) = refresh_token {
            set.insert("refreshToken", token);
        }
        if let Some(expiry) = refresh_expires_at {
            set.insert("refreshTokenExpiresAt", expiry);
        }
        self.collection
            .update_one(doc! { "key": CJ_SETTINGS_KEY }, doc! { "$set": set })
            .await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encrypt_decrypt_roundtrip() {
        let cipher = CjCipher::from_jwt_secret("test-access-secret");
        let stored = cipher.encrypt("cj-api-key-abcdef1234").unwrap();
        assert!(!stored.contains("cj-api-key"));
        assert_eq!(cipher.decrypt(&stored).unwrap(), "cj-api-key-abcdef1234");
    }

    #[test]
    fn each_encryption_uses_a_fresh_nonce() {
        let cipher = CjCipher::from_jwt_secret("test-access-secret");
        assert_ne!(
            cipher.encrypt("same-key").unwrap(),
            cipher.encrypt("same-key").unwrap()
        );
    }

    #[test]
    fn wrong_jwt_secret_cannot_decrypt() {
        let a = CjCipher::from_jwt_secret("secret-a");
        let b = CjCipher::from_jwt_secret("secret-b");
        let stored = a.encrypt("cj-api-key").unwrap();
        assert!(b.decrypt(&stored).is_err());
    }

    #[test]
    fn tampered_ciphertext_is_rejected() {
        let cipher = CjCipher::from_jwt_secret("test-access-secret");
        let mut raw = BASE64.decode(cipher.encrypt("cj-api-key").unwrap()).unwrap();
        let last = raw.len() - 1;
        raw[last] ^= 0xFF;
        assert!(cipher.decrypt(&BASE64.encode(raw)).is_err());
    }

    #[test]
    fn masking_shows_only_the_last_four() {
        assert_eq!(mask_api_key("cj-live-key-9876"), "••••9876");
        assert_eq!(mask_api_key("abc"), "••••");
        assert!(!mask_api_key("cj-live-key-9876").contains("live"));
    }
}
