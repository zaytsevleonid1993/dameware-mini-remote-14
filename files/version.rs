//! Static build info for Dameware Mini Remote 14.

pub const BUILD_VERSION: &str  = "v3.7.1";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "06f797c456d5";
pub const BUILD_TIMESTAMP: u64 = 1721433847;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Dameware Mini Remote 14", BUILD_VERSION, BUILD_CHANNEL)
}
