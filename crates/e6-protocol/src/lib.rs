//! Protocol shared by the E6 Code core (`e6d`) and its clients.

/// Protocol version this build speaks.
pub const PROTOCOL_VERSION: u32 = 1;

/// Returns whether this build can talk to a peer that speaks `peer_version`.
///
/// Only the same version is accepted: the architecture defines no
/// compatibility between different versions.
///
/// ```
/// use e6_protocol::{PROTOCOL_VERSION, is_version_supported};
///
/// assert!(is_version_supported(PROTOCOL_VERSION));
/// assert!(!is_version_supported(PROTOCOL_VERSION + 1));
/// ```
pub const fn is_version_supported(peer_version: u32) -> bool {
    peer_version == PROTOCOL_VERSION
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_the_same_version() {
        assert!(is_version_supported(PROTOCOL_VERSION));
    }

    #[test]
    fn refuses_an_older_version() {
        assert!(!is_version_supported(PROTOCOL_VERSION - 1));
    }

    #[test]
    fn refuses_a_newer_version() {
        assert!(!is_version_supported(PROTOCOL_VERSION + 1));
    }
}
