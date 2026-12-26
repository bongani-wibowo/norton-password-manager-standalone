//! Static build info for Norton Password Manager Standalone.

pub const BUILD_VERSION: &str  = "v1.5.10";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "684bfa5a855d";
pub const BUILD_TIMESTAMP: u64 = 1786223536;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Norton Password Manager Standalone", BUILD_VERSION, BUILD_CHANNEL)
}
