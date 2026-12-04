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
    pub fn of(state: &CommonState) -> Option<Self> {
        Some(Negotiated {
            version: version_name(state.protocol_version()?),
            cipher_suite: suite_name(state.negotiated_cipher_suite()?.suite()),
            key_exchange: state
                .negotiated_key_exchange_group()
                .map(|group| group_name(group.name())),
        })
    }
}

fn hex(code: u16) -> String {
    format!("0x{:04x}", code)
}

fn version_name(version: ProtocolVersion) -> String {
    match version {
        ProtocolVersion::TLSv1_2 => "TLSv1.2".into(),
        ProtocolVersion::TLSv1_3 => "TLSv1.3".into(),
        other => hex(u16::from(other)),
    }
}

fn suite_name(suite: CipherSuite) -> String {
    let name = match suite {
        CipherSuite::TLS13_AES_256_GCM_SHA384 => "TLS_AES_256_GCM_SHA384",
        CipherSuite::TLS13_AES_128_GCM_SHA256 => "TLS_AES_128_GCM_SHA256",
        CipherSuite::TLS13_CHACHA20_POLY1305_SHA256 => "TLS_CHACHA20_POLY1305_SHA256",
        CipherSuite::TLS_ECDHE_ECDSA_WITH_AES_256_GCM_SHA384 => {
            "TLS_ECDHE_ECDSA_WITH_AES_256_GCM_SHA384"
        }
        CipherSuite::TLS_ECDHE_ECDSA_WITH_AES_128_GCM_SHA256 => {
            "TLS_ECDHE_ECDSA_WITH_AES_128_GCM_SHA256"
        }
        CipherSuite::TLS_ECDHE_ECDSA_WITH_CHACHA20_POLY1305_SHA256 => {
            "TLS_ECDHE_ECDSA_WITH_CHACHA20_POLY1305_SHA256"
        }
        CipherSuite::TLS_ECDHE_RSA_WITH_AES_256_GCM_SHA384 => {
            "TLS_ECDHE_RSA_WITH_AES_256_GCM_SHA384"
        }
        CipherSuite::TLS_ECDHE_RSA_WITH_AES_128_GCM_SHA256 => {
            "TLS_ECDHE_RSA_WITH_AES_128_GCM_SHA256"
        }
        CipherSuite::TLS_ECDHE_RSA_WITH_CHACHA20_POLY1305_SHA256 => {
            "TLS_ECDHE_RSA_WITH_CHACHA20_POLY1305_SHA256"
        }
        other => return hex(u16::from(other)),
    };
    name.into()
}

fn group_name(group: NamedGroup) -> String {
    let name = match group {
        NamedGroup::X25519 => "x25519",
        NamedGroup::secp256r1 => "secp256r1",
        NamedGroup::secp384r1 => "secp384r1",
        NamedGroup::X25519MLKEM768 => "X25519MLKEM768",
        NamedGroup::secp256r1MLKEM768 => "SecP256r1MLKEM768",
        NamedGroup::MLKEM768 => "MLKEM768",
        NamedGroup::MLKEM1024 => "MLKEM1024",
        other => return hex(u16::from(other)),
    };
    name.into()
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
