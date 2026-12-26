//! Static build info for Paintshop Pro 2024 Ultimate.

pub const BUILD_VERSION: &str  = "v4.7.5";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "ef6b5fa57b94";
pub const BUILD_TIMESTAMP: u64 = 1704864928;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Paintshop Pro 2024 Ultimate", BUILD_VERSION, BUILD_CHANNEL)
}
