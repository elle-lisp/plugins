//! SHA-2, HMAC and HKDF over the RustCrypto `sha2`, `hmac` and `hkdf` crates.

use ::sha2::{Digest, Sha224, Sha256, Sha384, Sha512, Sha512_224, Sha512_256};
use hkdf::Hkdf;
use hmac::{Mac, SimpleHmac};

use super::Sha;

/// Evaluate `$body` with `$d` naming the RustCrypto type of a `Sha`.
macro_rules! with_sha {
    ($sha:expr, $d:ident => $body:expr) => {
        match $sha {
            Sha::Sha224 => { type $d = Sha224; $body }
            Sha::Sha256 => { type $d = Sha256; $body }
            Sha::Sha384 => { type $d = Sha384; $body }
            Sha::Sha512 => { type $d = Sha512; $body }
            Sha::Sha512_224 => { type $d = Sha512_224; $body }
            Sha::Sha512_256 => { type $d = Sha512_256; $body }
        }
    };
}

pub fn digest(sha: Sha, data: &[u8]) -> Vec<u8> {
    with_sha!(sha, D => D::digest(data).to_vec())
}

pub fn hmac(sha: Sha, key: &[u8], message: &[u8]) -> Vec<u8> {
    with_sha!(sha, D => {
        let mut mac = <SimpleHmac<D> as Mac>::new_from_slice(key)
            .expect("HMAC accepts a key of any length");
        mac.update(message);
        mac.finalize().into_bytes().to_vec()
    })
}

/// HKDF (RFC 5869): extract from `ikm` under `salt`, then expand under
/// `info` to `length` bytes. The caller keeps `length` within
/// `sha.hkdf_max()`. An empty salt keys HMAC with no bytes, which HMAC pads
/// to the string of zeros RFC 5869 names as the salt when none is given.
pub fn hkdf(sha: Sha, ikm: &[u8], salt: &[u8], info: &[u8], length: usize) -> Vec<u8> {
    let mut okm = vec![0u8; length];
    with_sha!(sha, D => Hkdf::<D, SimpleHmac<D>>::new(Some(salt), ikm)
        .expand(info, &mut okm)
        .expect("the caller keeps length within 255 blocks"));
    okm
}
