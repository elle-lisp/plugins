//! The `:profile` option: the versions, key exchange groups and cipher
//! suites a config allows. tls/AGENTS.md holds the table each arm builds.

use rustls::crypto::aws_lc_rs::{self, cipher_suite, kx_group};
use rustls::crypto::CryptoProvider;
use rustls::{SupportedCipherSuite, SupportedProtocolVersion, DEFAULT_VERSIONS};

static TLS13_ONLY: &[&SupportedProtocolVersion] = &[&rustls::version::TLS13];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Profile {
    /// The hybrid first, then the classical groups; TLS 1.3 and 1.2.
    #[default]
    Default,
    /// TLS 1.3 and groups with ML-KEM only.
    PostQuantum,
    /// TLS 1.3, ML-KEM-1024 and AES-256-GCM only.
    Cnsa2,
}

impl Profile {
    /// The keyword names a profile goes by, as an error message lists them.
    pub const NAMES: &'static str = ":default, :post-quantum or :cnsa2";

    /// The profile a keyword names, without its colon.
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "default" => Some(Profile::Default),
            "post-quantum" => Some(Profile::PostQuantum),
            "cnsa2" => Some(Profile::Cnsa2),
            _ => None,
        }
    }

    /// The aws-lc-rs provider, cut down to the groups and suites this
    /// profile allows.
    pub fn provider(self) -> CryptoProvider {
        let base = aws_lc_rs::default_provider();
        match self {
            Profile::Default => base,
            Profile::PostQuantum => CryptoProvider {
                kx_groups: vec![
                    kx_group::X25519MLKEM768,
                    kx_group::SECP256R1MLKEM768,
                    kx_group::MLKEM768,
                    kx_group::MLKEM1024,
                ],
                cipher_suites: base
                    .cipher_suites
                    .iter()
                    .copied()
                    .filter(|s| matches!(s, SupportedCipherSuite::Tls13(_)))
                    .collect(),
                ..base
            },
            Profile::Cnsa2 => CryptoProvider {
                kx_groups: vec![kx_group::MLKEM1024],
                cipher_suites: vec![cipher_suite::TLS13_AES_256_GCM_SHA384],
                ..base
            },
        }
    }

    /// The protocol versions this profile allows.
    pub fn versions(self) -> &'static [&'static SupportedProtocolVersion] {
        match self {
            Profile::Default => DEFAULT_VERSIONS,
            Profile::PostQuantum | Profile::Cnsa2 => TLS13_ONLY,
        }
    }
}
