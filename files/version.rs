//! Static build info for Plogue Bidule.

pub const BUILD_VERSION: &str  = "v4.6.26";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "d3b01a8e1d00";
pub const BUILD_TIMESTAMP: u64 = 1758972840;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Plogue Bidule", BUILD_VERSION, BUILD_CHANNEL)
}
