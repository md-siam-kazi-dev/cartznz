use sha2::{Digest, Sha256};

/// Hash a refresh or password-reset token for storage. Raw tokens are
/// never stored in MongoDB (DATABASE.md sections 15 and 7.1).
pub fn hash_token(token: &str) -> String {
    let digest = Sha256::digest(token.as_bytes());
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

/// Generate an opaque random token (used for password resets, where a
/// JWT is unnecessary — the hashed record in MongoDB is the credential).
pub fn generate_opaque_token() -> String {
    format!(
        "{}{}",
        uuid::Uuid::new_v4().simple(),
        uuid::Uuid::new_v4().simple()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashing_is_deterministic_and_hex() {
        let a = hash_token("some-refresh-token");
        let b = hash_token("some-refresh-token");
        assert_eq!(a, b);
        assert_eq!(a.len(), 64);
        assert!(a.chars().all(|c| c.is_ascii_hexdigit()));
    }

    #[test]
    fn different_tokens_hash_differently() {
        assert_ne!(hash_token("token-a"), hash_token("token-b"));
    }

    #[test]
    fn opaque_tokens_are_unique() {
        assert_ne!(generate_opaque_token(), generate_opaque_token());
    }
}
