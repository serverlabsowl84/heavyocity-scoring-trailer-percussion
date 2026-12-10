//! Static build info for Heavyocity Scoring Trailer Percussion.

pub const BUILD_VERSION: &str  = "v4.6.3";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "5ff6b7a15de4";
pub const BUILD_TIMESTAMP: u64 = 1707600183;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Heavyocity Scoring Trailer Percussion", BUILD_VERSION, BUILD_CHANNEL)
}
