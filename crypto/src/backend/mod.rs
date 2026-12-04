//! The seam between the primitives and the libraries that compute them.
//!
//! This file names no library. It holds the types a primitive passes in:
//! which hash, which cipher, which parameter set, and the sizes the
//! standards fix for each. Each other file here implements one family over
//! one library, and is the only code that names that library:
//!
//! | File | Family | Library |
//! |------|--------|---------|
//! | `sha.rs` | SHA-2, HMAC, HKDF | RustCrypto `sha2`, `hmac`, `hkdf` |
//! | `curve25519.rs` | Ed25519, X25519 | dalek |
//! | `aead.rs` | XChaCha20-Poly1305, AES-256-GCM | RustCrypto `chacha20poly1305`, `aes-gcm` |
//! | `ml_kem.rs` | ML-KEM (FIPS 203) | `aws-lc-rs` |
//! | `ml_dsa.rs` | ML-DSA (FIPS 204) | `aws-lc-rs` |
//!
//! To move a family to another library, rewrite its file against the same
//! functions. A caller checks every length against the sizes here before it
//! calls in, so a backend may treat a wrong length as a bug.

pub mod aead;
pub mod curve25519;
pub mod ml_dsa;
pub mod ml_kem;
pub mod sha;

/// A library failed in a way the caller did not cause, such as a random
/// number generator that failed.
#[derive(Debug)]
pub struct Failed;

/// A key that has the right length but fails a check its standard requires.
#[derive(Debug)]
pub struct Rejected;

/// The SHA-2 functions, for a digest, an HMAC or an HKDF.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sha {
    Sha224,
    Sha256,
    Sha384,
    Sha512,
    Sha512_224,
    Sha512_256,
}

impl Sha {
    /// The digest's length in bytes.
    pub fn output_len(self) -> usize {
        match self {
            Sha::Sha224 | Sha::Sha512_224 => 28,
            Sha::Sha256 | Sha::Sha512_256 => 32,
            Sha::Sha384 => 48,
            Sha::Sha512 => 64,
        }
    }

    /// The most an HKDF over this hash expands to: 255 blocks (RFC 5869).
    pub fn hkdf_max(self) -> usize {
        255 * self.output_len()
    }
}

/// The authenticated ciphers. Each has a 16-byte tag.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Aead {
    XChaCha20Poly1305,
    Aes256Gcm,
}

impl Aead {
    pub fn key_len(self) -> usize {
        32
    }

    pub fn nonce_len(self) -> usize {
        match self {
            Aead::XChaCha20Poly1305 => 24,
            Aead::Aes256Gcm => 12,
        }
    }
}

/// A family's parameter sets, which a primitive's first argument names by
/// keyword.
pub trait ParamSet: Copy + 'static {
    /// Every set, in the order an error message lists them.
    const ALL: &'static [Self];

    /// The keyword that names the set, without its colon.
    fn name(self) -> &'static str;

    /// The set a keyword names.
    fn named(name: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|s| s.name() == name)
    }
}

/// The ML-KEM parameter sets, with the sizes of FIPS 203 Table 3.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MlKem {
    MlKem512,
    MlKem768,
    MlKem1024,
}

impl ParamSet for MlKem {
    const ALL: &'static [Self] = &[MlKem::MlKem512, MlKem::MlKem768, MlKem::MlKem1024];

    fn name(self) -> &'static str {
        match self {
            MlKem::MlKem512 => "ml-kem-512",
            MlKem::MlKem768 => "ml-kem-768",
            MlKem::MlKem1024 => "ml-kem-1024",
        }
    }
}

impl MlKem {
    pub fn public_len(self) -> usize {
        match self {
            MlKem::MlKem512 => 800,
            MlKem::MlKem768 => 1184,
            MlKem::MlKem1024 => 1568,
        }
    }

    /// The decapsulation key in its full form, which embeds the public key.
    pub fn secret_len(self) -> usize {
        match self {
            MlKem::MlKem512 => 1632,
            MlKem::MlKem768 => 2400,
            MlKem::MlKem1024 => 3168,
        }
    }

    pub fn ciphertext_len(self) -> usize {
        match self {
            MlKem::MlKem512 => 768,
            MlKem::MlKem768 => 1088,
            MlKem::MlKem1024 => 1568,
        }
    }
}

/// The ML-DSA parameter sets, with the sizes of FIPS 204 Table 2.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MlDsa {
    MlDsa44,
    MlDsa65,
    MlDsa87,
}

impl ParamSet for MlDsa {
    const ALL: &'static [Self] = &[MlDsa::MlDsa44, MlDsa::MlDsa65, MlDsa::MlDsa87];

    fn name(self) -> &'static str {
        match self {
            MlDsa::MlDsa44 => "ml-dsa-44",
            MlDsa::MlDsa65 => "ml-dsa-65",
            MlDsa::MlDsa87 => "ml-dsa-87",
        }
    }
}

impl MlDsa {
    /// Every set's seed is the 32-byte ξ of FIPS 204.
    pub const SEED_LEN: usize = 32;

    pub fn public_len(self) -> usize {
        match self {
            MlDsa::MlDsa44 => 1312,
            MlDsa::MlDsa65 => 1952,
            MlDsa::MlDsa87 => 2592,
        }
    }

    pub fn signature_len(self) -> usize {
        match self {
            MlDsa::MlDsa44 => 2420,
            MlDsa::MlDsa65 => 3309,
            MlDsa::MlDsa87 => 4627,
        }
    }
}
