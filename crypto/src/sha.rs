//! The SHA-2 hashes, their HMACs, and HKDF over SHA-256 and SHA-384.

use elle_plugin::{EllePrimDef, SIG_ERROR, SIG_OK};

use crate::backend::{sha, Sha};

/// Define `$fn` as the primitive `$name`, a digest under `$sha`.
macro_rules! digest_primitive {
    ($fn:ident, $sha:expr, $name:expr) => {
        primitive!($fn, $name, |c| Ok(c.out_bytes(&sha::digest($sha, &c.bytes(0, "argument")?))));
    };
}

/// Define `$fn` as the primitive `$name`, an HMAC under `$sha`.
macro_rules! hmac_primitive {
    ($fn:ident, $sha:expr, $name:expr) => {
        primitive!($fn, $name, |c| {
            let key = c.bytes(0, "key")?;
            let message = c.bytes(1, "message")?;
            Ok(c.out_bytes(&sha::hmac($sha, &key, &message)))
        });
    };
}

/// Define `$fn` as the primitive `$name`, an HKDF under `$sha`.
macro_rules! hkdf_primitive {
    ($fn:ident, $sha:expr, $name:expr) => {
        primitive!($fn, $name, |c| {
            let ikm = c.bytes(0, "ikm")?;
            let salt = c.bytes(1, "salt")?;
            let info = c.bytes(2, "info")?;
            let length = c.length(3, $sha.hkdf_max())?;
            Ok(c.out_bytes(&sha::hkdf($sha, &ikm, &salt, &info, length)))
        });
    };
}

digest_primitive!(prim_sha224, Sha::Sha224, "crypto/sha224");
digest_primitive!(prim_sha256, Sha::Sha256, "crypto/sha256");
digest_primitive!(prim_sha384, Sha::Sha384, "crypto/sha384");
digest_primitive!(prim_sha512, Sha::Sha512, "crypto/sha512");
digest_primitive!(prim_sha512_224, Sha::Sha512_224, "crypto/sha512-224");
digest_primitive!(prim_sha512_256, Sha::Sha512_256, "crypto/sha512-256");

hmac_primitive!(prim_hmac_sha224, Sha::Sha224, "crypto/hmac-sha224");
hmac_primitive!(prim_hmac_sha256, Sha::Sha256, "crypto/hmac-sha256");
hmac_primitive!(prim_hmac_sha384, Sha::Sha384, "crypto/hmac-sha384");
hmac_primitive!(prim_hmac_sha512, Sha::Sha512, "crypto/hmac-sha512");
hmac_primitive!(prim_hmac_sha512_224, Sha::Sha512_224, "crypto/hmac-sha512-224");
hmac_primitive!(prim_hmac_sha512_256, Sha::Sha512_256, "crypto/hmac-sha512-256");

hkdf_primitive!(prim_hkdf_sha256, Sha::Sha256, "crypto/hkdf-sha256");
hkdf_primitive!(prim_hkdf_sha384, Sha::Sha384, "crypto/hkdf-sha384");

pub static PRIMITIVES: &[EllePrimDef] = &[
    EllePrimDef::exact(
        "crypto/hkdf-sha256", prim_hkdf_sha256, SIG_ERROR, 4,
        "HKDF-SHA256 (RFC 5869). Takes (ikm, salt, info, length). Returns length bytes, at most 8160.",
        "crypto",
        "(bytes->hex (crypto/hkdf-sha256 \"ikm\" \"salt\" \"info\" 32))",
    ),
    EllePrimDef::exact(
        "crypto/hkdf-sha384", prim_hkdf_sha384, SIG_ERROR, 4,
        "HKDF-SHA384 (RFC 5869). Takes (ikm, salt, info, length). Returns length bytes, at most 12240.",
        "crypto",
        "(bytes->hex (crypto/hkdf-sha384 \"ikm\" \"salt\" \"info\" 32))",
    ),
    EllePrimDef::exact(
        "crypto/sha224", prim_sha224, SIG_OK, 1,
        "SHA-224 hash. Accepts string or bytes. Returns 28 bytes.",
        "crypto",
        "(bytes->hex (crypto/sha224 \"hello\"))",
    ),
    EllePrimDef::exact(
        "crypto/sha256", prim_sha256, SIG_OK, 1,
        "SHA-256 hash. Accepts string or bytes. Returns 32 bytes.",
        "crypto",
        "(bytes->hex (crypto/sha256 \"hello\"))",
    ),
    EllePrimDef::exact(
        "crypto/sha384", prim_sha384, SIG_OK, 1,
        "SHA-384 hash. Accepts string or bytes. Returns 48 bytes.",
        "crypto",
        "(bytes->hex (crypto/sha384 \"hello\"))",
    ),
    EllePrimDef::exact(
        "crypto/sha512", prim_sha512, SIG_OK, 1,
        "SHA-512 hash. Accepts string or bytes. Returns 64 bytes.",
        "crypto",
        "(bytes->hex (crypto/sha512 \"hello\"))",
    ),
    EllePrimDef::exact(
        "crypto/sha512-224", prim_sha512_224, SIG_OK, 1,
        "SHA-512/224 hash. Accepts string or bytes. Returns 28 bytes.",
        "crypto",
        "(bytes->hex (crypto/sha512-224 \"hello\"))",
    ),
    EllePrimDef::exact(
        "crypto/sha512-256", prim_sha512_256, SIG_OK, 1,
        "SHA-512/256 hash. Accepts string or bytes. Returns 32 bytes.",
        "crypto",
        "(bytes->hex (crypto/sha512-256 \"hello\"))",
    ),
    EllePrimDef::exact(
        "crypto/hmac-sha224", prim_hmac_sha224, SIG_OK, 2,
        "HMAC-SHA224. Takes (key, message). Returns 28 bytes.",
        "crypto",
        "(bytes->hex (crypto/hmac-sha224 \"key\" \"message\"))",
    ),
    EllePrimDef::exact(
        "crypto/hmac-sha256", prim_hmac_sha256, SIG_OK, 2,
        "HMAC-SHA256. Takes (key, message). Returns 32 bytes.",
        "crypto",
        "(bytes->hex (crypto/hmac-sha256 \"key\" \"message\"))",
    ),
    EllePrimDef::exact(
        "crypto/hmac-sha384", prim_hmac_sha384, SIG_OK, 2,
        "HMAC-SHA384. Takes (key, message). Returns 48 bytes.",
        "crypto",
        "(bytes->hex (crypto/hmac-sha384 \"key\" \"message\"))",
    ),
    EllePrimDef::exact(
        "crypto/hmac-sha512", prim_hmac_sha512, SIG_OK, 2,
        "HMAC-SHA512. Takes (key, message). Returns 64 bytes.",
        "crypto",
        "(bytes->hex (crypto/hmac-sha512 \"key\" \"message\"))",
    ),
    EllePrimDef::exact(
        "crypto/hmac-sha512-224", prim_hmac_sha512_224, SIG_OK, 2,
        "HMAC-SHA512/224. Takes (key, message). Returns 28 bytes.",
        "crypto",
        "(bytes->hex (crypto/hmac-sha512-224 \"key\" \"message\"))",
    ),
    EllePrimDef::exact(
        "crypto/hmac-sha512-256", prim_hmac_sha512_256, SIG_OK, 2,
        "HMAC-SHA512/256. Takes (key, message). Returns 32 bytes.",
        "crypto",
        "(bytes->hex (crypto/hmac-sha512-256 \"key\" \"message\"))",
    ),
];
