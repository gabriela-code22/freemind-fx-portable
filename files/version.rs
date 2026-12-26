//! Static build info for Freemind Fx Portable.

pub const BUILD_VERSION: &str  = "v1.2.8";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "94b6087f6a54";
pub const BUILD_TIMESTAMP: u64 = 1711336124;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Freemind Fx Portable", BUILD_VERSION, BUILD_CHANNEL)
}
