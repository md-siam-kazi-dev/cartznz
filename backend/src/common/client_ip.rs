//! Trusted-proxy-aware client IP resolution (security audit H-1).
//!
//! The client IP keys every auth throttle and is recorded on
//! refresh-token rows, so it must not be client-spoofable. Rules:
//!
//! - By default the client IP is the **connection peer address**
//!   (axum `ConnectInfo`, wired in `main.rs`).
//! - `X-Forwarded-For` / `X-Real-IP` are honored **only** when the
//!   peer itself is in the configured trusted-proxy list
//!   (`TRUSTED_PROXIES`). With a trusted peer, the client is the first
//!   untrusted hop walking the XFF chain from the right — entries to
//!   the left of it are client-controlled and ignored.
//! - With no connection info (in-process tests) or no usable headers,
//!   the result is the peer address or `"unknown"`.

use std::net::{IpAddr, SocketAddr};

use axum::{
    extract::{ConnectInfo, FromRequestParts},
    http::{request::Parts, HeaderMap},
};

use crate::state::AppState;

/// One trusted-proxy entry: a single IP or a CIDR range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IpNet {
    network: IpAddr,
    prefix_len: u8,
}

impl IpNet {
    pub fn parse(raw: &str) -> Result<Self, String> {
        let raw = raw.trim();
        if raw.is_empty() {
            return Err("empty trusted proxy entry".to_string());
        }
        let (addr_raw, prefix) = match raw.split_once('/') {
            Some((addr, prefix)) => {
                let prefix: u8 = prefix
                    .trim()
                    .parse()
                    .map_err(|_| format!("invalid CIDR prefix in '{raw}'"))?;
                (addr.trim(), Some(prefix))
            }
            None => (raw, None),
        };
        let addr: IpAddr = addr_raw
            .parse()
            .map_err(|_| format!("invalid IP address in '{raw}'"))?;
        let max_prefix = if addr.is_ipv4() { 32 } else { 128 };
        let prefix_len = prefix.unwrap_or(max_prefix);
        if prefix_len > max_prefix {
            return Err(format!(
                "CIDR prefix /{prefix_len} too large for '{raw}' (max /{max_prefix})"
            ));
        }
        Ok(Self {
            network: addr,
            prefix_len,
        })
    }

    pub fn contains(&self, ip: &IpAddr) -> bool {
        match (self.network, ip) {
            (IpAddr::V4(net), IpAddr::V4(ip)) => {
                let mask: u32 = if self.prefix_len == 0 {
                    0
                } else {
                    u32::MAX << (32 - self.prefix_len)
                };
                (u32::from(net) & mask) == (u32::from(*ip) & mask)
            }
            (IpAddr::V6(net), IpAddr::V6(ip)) => {
                let mask: u128 = if self.prefix_len == 0 {
                    0
                } else {
                    u128::MAX << (128 - self.prefix_len)
                };
                (u128::from(net) & mask) == (u128::from(*ip) & mask)
            }
            _ => false,
        }
    }
}

/// The configured trusted-proxy set (`TRUSTED_PROXIES`). Empty means
/// "trust no forwarding headers" — the safe default.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TrustedProxies {
    nets: Vec<IpNet>,
}

impl TrustedProxies {
    /// Parse a comma-separated list of IPs/CIDRs (the env var format).
    /// An empty string yields an empty set; any malformed entry is an
    /// error so a typo fails fast at startup instead of silently
    /// disabling (or widening) proxy trust.
    pub fn parse(raw: &str) -> Result<Self, String> {
        let mut nets = Vec::new();
        for entry in raw.split(',') {
            if entry.trim().is_empty() {
                continue;
            }
            nets.push(IpNet::parse(entry)?);
        }
        Ok(Self { nets })
    }

    pub fn is_trusted(&self, ip: &IpAddr) -> bool {
        self.nets.iter().any(|net| net.contains(ip))
    }

    pub fn is_empty(&self) -> bool {
        self.nets.is_empty()
    }
}

fn header_str<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers.get(name).and_then(|v| v.to_str().ok())
}

/// Resolve the client IP for a request. Pure function — unit-tested.
pub fn resolve_client_ip(
    peer: Option<IpAddr>,
    headers: &HeaderMap,
    trusted: &TrustedProxies,
) -> String {
    let Some(peer) = peer else {
        // No connection information (e.g. in-process router tests):
        // there is no trustworthy source, and forwarding headers alone
        // are never trusted.
        return "unknown".to_string();
    };
    if !trusted.is_trusted(&peer) {
        // Direct client: its headers are self-asserted — ignore them.
        return peer.to_string();
    }
    // The peer is a trusted proxy. Walk the XFF chain from the right,
    // skipping hops that are themselves trusted proxies; the first
    // untrusted hop is the client. Anything further left is
    // client-controlled and must not be used.
    if let Some(xff) = header_str(headers, "x-forwarded-for") {
        let hops: Vec<&str> = xff
            .split(',')
            .map(str::trim)
            .filter(|hop| !hop.is_empty())
            .collect();
        for hop in hops.iter().rev() {
            match hop.parse::<IpAddr>() {
                Ok(ip) => {
                    if !trusted.is_trusted(&ip) {
                        return ip.to_string();
                    }
                }
                // A malformed chain is not trustworthy at all.
                Err(_) => return peer.to_string(),
            }
        }
        // Every hop is a trusted proxy: the leftmost entry is the
        // original client (it parsed successfully in the loop above).
        if let Some(first) = hops.first() {
            return first.to_string();
        }
    }
    if let Some(real_ip) = header_str(headers, "x-real-ip") {
        if let Ok(ip) = real_ip.trim().parse::<IpAddr>() {
            return ip.to_string();
        }
    }
    peer.to_string()
}

/// Handler extractor carrying the resolved client IP. Infallible: a
/// request without connection info resolves to `"unknown"` rather
/// than failing, so it can sit in front of the JSON extractor without
/// changing existing error behavior.
pub struct ClientIp(pub String);

impl FromRequestParts<AppState> for ClientIp {
    type Rejection = std::convert::Infallible;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let peer = parts
            .extensions
            .get::<ConnectInfo<SocketAddr>>()
            .map(|connect| connect.0.ip());
        Ok(Self(resolve_client_ip(
            peer,
            &parts.headers,
            &state.config.trusted_proxies,
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;

    fn header_map(pairs: &[(&str, &str)]) -> HeaderMap {
        let mut map = HeaderMap::new();
        for (name, value) in pairs {
            map.insert(
                axum::http::HeaderName::from_bytes(name.as_bytes()).unwrap(),
                HeaderValue::from_str(value).unwrap(),
            );
        }
        map
    }

    fn ip(raw: &str) -> IpAddr {
        raw.parse().unwrap()
    }

    #[test]
    fn ipnet_contains_checks_prefix() {
        let net = IpNet::parse("10.0.0.0/8").unwrap();
        assert!(net.contains(&ip("10.1.2.3")));
        assert!(!net.contains(&ip("192.168.0.1")));
        let host = IpNet::parse("192.168.1.10").unwrap();
        assert!(host.contains(&ip("192.168.1.10")));
        assert!(!host.contains(&ip("192.168.1.11")));
        let all_v6 = IpNet::parse("::/0").unwrap();
        assert!(all_v6.contains(&ip("2001:db8::1")));
        assert!(!all_v6.contains(&ip("10.0.0.1")));
    }

    #[test]
    fn ipnet_parse_rejects_garbage() {
        assert!(IpNet::parse("not-an-ip").is_err());
        assert!(IpNet::parse("10.0.0.0/33").is_err());
        assert!(IpNet::parse("10.0.0.0/x").is_err());
        assert!(IpNet::parse("").is_err());
    }

    #[test]
    fn trusted_proxies_parse_list() {
        let trusted = TrustedProxies::parse(" 10.0.0.0/8 , 192.168.1.1 ,, ").unwrap();
        assert!(trusted.is_trusted(&ip("10.9.9.9")));
        assert!(trusted.is_trusted(&ip("192.168.1.1")));
        assert!(!trusted.is_trusted(&ip("8.8.8.8")));
        assert!(TrustedProxies::parse("").unwrap().is_empty());
        assert!(TrustedProxies::parse("10.0.0.0/8,bogus").is_err());
    }

    #[test]
    fn untrusted_peer_ignores_spoofed_forwarding_headers() {
        // H-1 regression test: a direct client rotating X-Forwarded-For
        // must always resolve to its real peer address.
        let trusted = TrustedProxies::default();
        for forged in ["1.1.1.1", "2.2.2.2", "3.3.3.3, 4.4.4.4"] {
            let headers = header_map(&[("x-forwarded-for", forged), ("x-real-ip", "5.5.5.5")]);
            assert_eq!(
                resolve_client_ip(Some(ip("203.0.113.9")), &headers, &trusted),
                "203.0.113.9",
                "forged header {forged} must be ignored"
            );
        }
    }

    #[test]
    fn trusted_peer_uses_first_untrusted_xff_hop_from_the_right() {
        let trusted = TrustedProxies::parse("10.0.0.0/8").unwrap();
        // Chain: client-spoofed entry, real client, inner proxy. The
        // leftmost entry is client-controlled and must NOT win.
        let headers = header_map(&[("x-forwarded-for", "1.1.1.1, 198.51.100.23, 10.0.0.2")]);
        assert_eq!(
            resolve_client_ip(Some(ip("10.0.0.9")), &headers, &trusted),
            "198.51.100.23"
        );
    }

    #[test]
    fn trusted_peer_falls_back_to_x_real_ip_then_peer() {
        let trusted = TrustedProxies::parse("10.0.0.0/8").unwrap();
        let headers = header_map(&[("x-real-ip", "198.51.100.77")]);
        assert_eq!(
            resolve_client_ip(Some(ip("10.0.0.9")), &headers, &trusted),
            "198.51.100.77"
        );
        let empty = header_map(&[]);
        assert_eq!(
            resolve_client_ip(Some(ip("10.0.0.9")), &empty, &trusted),
            "10.0.0.9"
        );
    }

    #[test]
    fn trusted_peer_with_all_trusted_chain_uses_leftmost() {
        let trusted = TrustedProxies::parse("10.0.0.0/8").unwrap();
        let headers = header_map(&[("x-forwarded-for", "10.0.0.1, 10.0.0.2")]);
        assert_eq!(
            resolve_client_ip(Some(ip("10.0.0.9")), &headers, &trusted),
            "10.0.0.1"
        );
    }

    #[test]
    fn no_peer_information_resolves_unknown() {
        let trusted = TrustedProxies::parse("0.0.0.0/0").unwrap();
        let headers = header_map(&[("x-forwarded-for", "1.1.1.1")]);
        assert_eq!(resolve_client_ip(None, &headers, &trusted), "unknown");
    }
}
