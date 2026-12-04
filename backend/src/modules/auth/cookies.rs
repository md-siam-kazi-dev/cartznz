use axum::http::{header, HeaderMap, HeaderValue};

use crate::config::AppConfig;

pub const ACCESS_COOKIE: &str = "access_token";
pub const REFRESH_COOKIE: &str = "refresh_token";

fn same_site(config: &AppConfig) -> &'static str {
    match config.cookie_same_site.as_str() {
        "strict" => "Strict",
        "none" => "None",
        _ => "Lax",
    }
}

fn build(config: &AppConfig, name: &str, value: &str, max_age_secs: u64) -> HeaderValue {
    let mut cookie = format!(
        "{name}={value}; Path=/; HttpOnly; Max-Age={max_age_secs}; SameSite={}",
        same_site(config)
    );
    if config.cookie_secure {
        cookie.push_str("; Secure");
    }
    HeaderValue::from_str(&cookie).expect("cookie value is header-safe")
}

pub fn access_cookie(config: &AppConfig, token: &str) -> HeaderValue {
    build(config, ACCESS_COOKIE, token, config.access_token_expiry)
}

pub fn refresh_cookie(config: &AppConfig, token: &str) -> HeaderValue {
    build(config, REFRESH_COOKIE, token, config.refresh_token_expiry)
}

pub fn clear_cookie(config: &AppConfig, name: &str) -> HeaderValue {
    build(config, name, "", 0)
}

/// Read one cookie value from the request's Cookie header.
pub fn get_cookie(headers: &HeaderMap, name: &str) -> Option<String> {
    let raw = headers.get(header::COOKIE)?.to_str().ok()?;
    for part in raw.split(';') {
        let part = part.trim();
        if let Some((key, value)) = part.split_once('=') {
            if key.trim() == name {
                return Some(value.trim().to_string());
            }
        }
    }
    None
}

/// Append both auth cookies to a response.
pub fn set_auth_cookies(headers: &mut HeaderMap, config: &AppConfig, access: &str, refresh: &str) {
    headers.append(header::SET_COOKIE, access_cookie(config, access));
    headers.append(header::SET_COOKIE, refresh_cookie(config, refresh));
}

pub fn clear_auth_cookies(headers: &mut HeaderMap, config: &AppConfig) {
    headers.append(header::SET_COOKIE, clear_cookie(config, ACCESS_COOKIE));
    headers.append(header::SET_COOKIE, clear_cookie(config, REFRESH_COOKIE));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::test_config;

    #[test]
    fn auth_cookies_are_httponly_with_configured_samesite() {
        let config = test_config();
        let value = access_cookie(&config, "token123").to_str().unwrap().to_string();
        assert!(value.contains("HttpOnly"), "{value}");
        assert!(value.contains("SameSite=Lax"), "{value}");
        assert!(value.contains("Path=/"), "{value}");
        // Dev/test config: Secure off.
        assert!(!value.contains("Secure"), "{value}");
    }

    #[test]
    fn secure_flag_is_emitted_when_configured() {
        let mut config = test_config();
        config.cookie_secure = true;
        let value = refresh_cookie(&config, "token123").to_str().unwrap().to_string();
        assert!(value.contains("; Secure"), "{value}");
        assert!(value.contains("HttpOnly"), "{value}");
    }
}
