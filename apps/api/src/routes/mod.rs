pub mod auth;
pub mod health;
pub mod inquiries;
pub mod public;
pub mod sites;

use axum::http::HeaderMap;

/// Extracts a rate-limiter key preferring proxy-set `X-Real-IP` (cannot be
/// spoofed by a client behind Nginx) and falling back to the rightmost
/// `X-Forwarded-For` hop rather than the spoofable leftmost header value.
pub fn client_ip_key(headers: &HeaderMap, prefix: &str) -> String {
    let real_ip = headers
        .get("x-real-ip")
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let forwarded_ip = headers
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.rsplit(',').next())
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let ip = real_ip.or(forwarded_ip).unwrap_or("local");
    format!("{prefix}:{ip}")
}
