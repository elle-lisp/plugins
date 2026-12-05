//! XChaCha20-Poly1305 and AES-256-GCM over the RustCrypto
//! `chacha20poly1305` and `aes-gcm` crates.

use aes_gcm::Aes256Gcm;
use chacha20poly1305::aead::{self, AeadCore, KeyInit, Nonce, Payload};
use chacha20poly1305::XChaCha20Poly1305;

use super::Aead;

/// The ciphertext of `plaintext`, followed by its 16-byte tag. The caller
/// checks the key and nonce against `alg.key_len()` and `alg.nonce_len()`.
pub fn seal(alg: Aead, key: &[u8], nonce: &[u8], plaintext: &[u8], aad: &[u8]) -> Vec<u8> {
    match alg {
        Aead::XChaCha20Poly1305 => seal_with::<XChaCha20Poly1305>(key, nonce, plaintext, aad),
        Aead::Aes256Gcm => seal_with::<Aes256Gcm>(key, nonce, plaintext, aad),
    }
}

/// The plaintext, or `None` when the ciphertext does not authenticate under
/// the key, the nonce and the associated data.
pub fn open(alg: Aead, key: &[u8], nonce: &[u8], ciphertext: &[u8], aad: &[u8]) -> Option<Vec<u8>> {
    match alg {
        Aead::XChaCha20Poly1305 => open_with::<XChaCha20Poly1305>(key, nonce, ciphertext, aad),
        Aead::Aes256Gcm => open_with::<Aes256Gcm>(key, nonce, ciphertext, aad),
    }
}

fn seal_with<C: KeyInit + aead::Aead>(
    key: &[u8],
    nonce: &[u8],
    msg: &[u8],
    aad: &[u8],
) -> Vec<u8> {
    let (cipher, nonce) = keyed::<C>(key, nonce);
    cipher
        .encrypt(&nonce, Payload { msg, aad })
        .expect("sealing into a Vec cannot run out of room")
}

fn open_with<C: KeyInit + aead::Aead>(
    key: &[u8],
    nonce: &[u8],
    msg: &[u8],
    aad: &[u8],
) -> Option<Vec<u8>> {
    let (cipher, nonce) = keyed::<C>(key, nonce);
    cipher.decrypt(&nonce, Payload { msg, aad }).ok()
}

fn keyed<C: KeyInit + AeadCore>(key: &[u8], nonce: &[u8]) -> (C, Nonce<C>) {
    let cipher = C::new_from_slice(key).expect("the caller checks the key's length");
    let nonce = Nonce::<C>::try_from(nonce).expect("the caller checks the nonce's length");
    (cipher, nonce)
}
