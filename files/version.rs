//! Static build info for East West Hollywood Choirs Opus.

pub const BUILD_VERSION: &str  = "v3.0.0";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "92f0d2034a6e";
pub const BUILD_TIMESTAMP: u64 = 1743525869;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "East West Hollywood Choirs Opus", BUILD_VERSION, BUILD_CHANNEL)
}
