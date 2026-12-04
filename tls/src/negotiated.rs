//! The parameters a finished handshake agreed, under their IANA names.
//!
//! rustls spells some names its own way: `TLS13_AES_256_GCM_SHA384` for the
//! IANA `TLS_AES_256_GCM_SHA384`, `X25519` for `x25519`. Elle callers log and
//! compare these names, so they get the registry's spelling, which does not
//! move when the backend does. Each table lists what this plugin's backend
//! can negotiate; any other code point reads as four hex digits.

use rustls::{CipherSuite, CommonState, NamedGroup, ProtocolVersion};

/// What a completed handshake agreed.
#[derive(Debug, PartialEq)]
pub struct Negotiated {
    pub version: String,
    pub cipher_suite: String,
    /// None after a resumed TLS 1.2 handshake, which exchanges no key.
    pub key_exchange: Option<String>,
}

impl Negotiated {
    /// Read the agreed parameters off a connection whose handshake is
    /// complete. None when rustls has not agreed a version or a suite.
    pub fn of(_state: &CommonState) -> Option<Self> {
        None
    }
}

fn version_name(_version: ProtocolVersion) -> String {
    String::new()
}

fn suite_name(_suite: CipherSuite) -> String {
    String::new()
}

fn group_name(_group: NamedGroup) -> String {
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tls13_suite_loses_the_13_rustls_adds() {
        assert_eq!(
            suite_name(CipherSuite::TLS13_AES_256_GCM_SHA384),
            "TLS_AES_256_GCM_SHA384"
        );
    }

    #[test]
    fn a_group_reads_as_its_registry_name() {
        assert_eq!(group_name(NamedGroup::X25519), "x25519");
        assert_eq!(group_name(NamedGroup::secp256r1MLKEM768), "SecP256r1MLKEM768");
    }

    #[test]
    fn a_code_point_with_no_name_reads_as_hex() {
        assert_eq!(group_name(NamedGroup::Unknown(0x11ed)), "0x11ed");
        assert_eq!(version_name(ProtocolVersion::TLSv1_0), "0x0301");
    }
}
