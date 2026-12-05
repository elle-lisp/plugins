//! Elle crypto plugin: SHA-2 hashes, HMAC, HKDF, Ed25519 and ML-DSA
//! signatures, X25519 key agreement, ML-KEM key encapsulation, and
//! XChaCha20-Poly1305 and AES-256-GCM encryption.
//!
//! Uses the stable elle-plugin ABI. Can be compiled independently from elle.
//!
//! The code falls in two halves. Each family's primitives (`sha.rs`,
//! `curve25519.rs`, `aead.rs`, `ml_kem.rs`, `ml_dsa.rs`) read Elle values
//! through `call.rs` and name no crypto library. `backend/` computes, and
//! names no Elle value; `backend/mod.rs` says which library serves each
//! family.

#[macro_use]
mod call;

mod aead;
mod backend;
mod curve25519;
mod ml_dsa;
mod ml_kem;
mod sha;

use elle_plugin::EllePrimDef;

/// Every family's table, registered as one.
struct Tables(&'static [&'static [EllePrimDef]]);

impl Tables {
    fn iter(&self) -> impl Iterator<Item = &'static EllePrimDef> {
        self.0.iter().flat_map(|table| table.iter())
    }
}

static TABLES: Tables = Tables(&[
    sha::PRIMITIVES,
    curve25519::PRIMITIVES,
    aead::PRIMITIVES,
    ml_kem::PRIMITIVES,
    ml_dsa::PRIMITIVES,
]);

elle_plugin::define_plugin!("crypto/", &TABLES);
