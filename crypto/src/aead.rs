//! XChaCha20-Poly1305 and AES-256-GCM: seal and open.

use elle_plugin::{EllePrimDef, SIG_ERROR};

use crate::backend::{aead, Aead};
use crate::call::{Answer, Call};

/// The four arguments of a seal or an open, checked for `alg`.
struct Sealing {
    key: Vec<u8>,
    nonce: Vec<u8>,
    message: Vec<u8>,
    aad: Vec<u8>,
}

impl Sealing {
    /// Read (key, nonce, message, aad); `message` names the third.
    fn read(c: &Call, alg: Aead, message: &str) -> Answer<Sealing> {
        Ok(Sealing {
            key: c.sized(0, "key", alg.key_len())?,
            nonce: c.sized(1, "nonce", alg.nonce_len())?,
            message: c.bytes(2, message)?,
            aad: c.bytes(3, "aad")?,
        })
    }
}

/// Define `$seal` and `$open` as the primitives `$seal_name` and
/// `$open_name` under `$alg`.
macro_rules! aead_primitives {
    ($alg:expr, $seal:ident, $seal_name:expr, $open:ident, $open_name:expr) => {
        primitive!($seal, $seal_name, |c| {
            let s = Sealing::read(c, $alg, "plaintext")?;
            Ok(c.out_bytes(&aead::seal($alg, &s.key, &s.nonce, &s.message, &s.aad)))
        });

        // A ciphertext that does not authenticate is the nil this answers,
        // not a raise, as ed25519-verify answers false.
        primitive!($open, $open_name, |c| {
            let s = Sealing::read(c, $alg, "ciphertext")?;
            Ok(match aead::open($alg, &s.key, &s.nonce, &s.message, &s.aad) {
                Some(plaintext) => c.out_bytes(&plaintext),
                None => c.out_nil(),
            })
        });
    };
}

aead_primitives!(
    Aead::XChaCha20Poly1305,
    prim_xchacha20poly1305_seal, "crypto/xchacha20poly1305-seal",
    prim_xchacha20poly1305_open, "crypto/xchacha20poly1305-open"
);

aead_primitives!(
    Aead::Aes256Gcm,
    prim_aes256gcm_seal, "crypto/aes256gcm-seal",
    prim_aes256gcm_open, "crypto/aes256gcm-open"
);

pub static PRIMITIVES: &[EllePrimDef] = &[
    EllePrimDef::exact(
        "crypto/xchacha20poly1305-seal", prim_xchacha20poly1305_seal, SIG_ERROR, 4,
        "Encrypt with XChaCha20-Poly1305. Takes (key, nonce, plaintext, aad): a 32-byte key and a 24-byte nonce. Returns the ciphertext followed by its 16-byte tag.",
        "crypto",
        "(crypto/xchacha20poly1305-seal key nonce \"message\" \"\")",
    ),
    EllePrimDef::exact(
        "crypto/xchacha20poly1305-open", prim_xchacha20poly1305_open, SIG_ERROR, 4,
        "Decrypt with XChaCha20-Poly1305. Takes (key, nonce, ciphertext, aad). Returns the plaintext, or nil when the ciphertext does not authenticate.",
        "crypto",
        "(crypto/xchacha20poly1305-open key nonce sealed \"\")",
    ),
    EllePrimDef::exact(
        "crypto/aes256gcm-seal", prim_aes256gcm_seal, SIG_ERROR, 4,
        "Encrypt with AES-256-GCM. Takes (key, nonce, plaintext, aad): a 32-byte key and a 12-byte nonce, never reused under one key. Returns the ciphertext followed by its 16-byte tag.",
        "crypto",
        "(crypto/aes256gcm-seal key nonce \"message\" \"\")",
    ),
    EllePrimDef::exact(
        "crypto/aes256gcm-open", prim_aes256gcm_open, SIG_ERROR, 4,
        "Decrypt with AES-256-GCM. Takes (key, nonce, ciphertext, aad). Returns the plaintext, or nil when the ciphertext does not authenticate.",
        "crypto",
        "(crypto/aes256gcm-open key nonce sealed \"\")",
    ),
];
