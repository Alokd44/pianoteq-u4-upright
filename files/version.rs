//! Static build info for Pianoteq U4 Upright.

pub const BUILD_VERSION: &str  = "v1.1.3";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "6c655d44c5df";
pub const BUILD_TIMESTAMP: u64 = 1779795703;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Pianoteq U4 Upright", BUILD_VERSION, BUILD_CHANNEL)
}
