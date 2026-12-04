//! Ed25519 signatures and X25519 key agreement.

use elle_plugin::{EllePrimDef, SIG_ERROR};

use crate::backend::curve25519;

primitive!(prim_ed25519_public, "crypto/ed25519-public", |c| {
    let seed = c.array::<32>(0, "seed")?;
    Ok(c.out_bytes(&curve25519::ed25519_public(&seed)))
});

primitive!(prim_ed25519_sign, "crypto/ed25519-sign", |c| {
    let seed = c.array::<32>(0, "seed")?;
    let message = c.bytes(1, "message")?;
    Ok(c.out_bytes(&curve25519::ed25519_sign(&seed, &message)))
});

// A signature that does not check out is the false this answers, not a raise.
primitive!(prim_ed25519_verify, "crypto/ed25519-verify", |c| {
    let public = c.array::<32>(0, "public key")?;
    let message = c.bytes(1, "message")?;
    let signature = c.array::<64>(2, "signature")?;
    Ok(c.out_bool(curve25519::ed25519_verify(&public, &message, &signature)))
});

primitive!(prim_x25519_public, "crypto/x25519-public", |c| {
    let secret = c.array::<32>(0, "secret")?;
    Ok(c.out_bytes(&curve25519::x25519_public(&secret)))
});

primitive!(prim_x25519, "crypto/x25519", |c| {
    let secret = c.array::<32>(0, "secret")?;
    let public = c.array::<32>(1, "public key")?;
    match curve25519::x25519(&secret, &public) {
        Some(shared) => Ok(c.out_bytes(&shared)),
        None => Err(c.error(
            "value-error",
            "the public key has small order, so the shared secret is not secret",
        )),
    }
});

pub static PRIMITIVES: &[EllePrimDef] = &[
    EllePrimDef::exact(
        "crypto/ed25519-public", prim_ed25519_public, SIG_ERROR, 1,
        "The Ed25519 public key of a 32-byte seed. Returns 32 bytes.",
        "crypto",
        "(bytes->hex (crypto/ed25519-public seed))",
    ),
    EllePrimDef::exact(
        "crypto/ed25519-sign", prim_ed25519_sign, SIG_ERROR, 2,
        "Sign a message under a 32-byte Ed25519 seed. Takes (seed, message). Returns 64 bytes.",
        "crypto",
        "(bytes->hex (crypto/ed25519-sign seed \"message\"))",
    ),
    EllePrimDef::exact(
        "crypto/ed25519-verify", prim_ed25519_verify, SIG_ERROR, 3,
        "Verify an Ed25519 signature. Takes (public-key, message, signature). Returns a boolean.",
        "crypto",
        "(crypto/ed25519-verify pk \"message\" sig)",
    ),
    EllePrimDef::exact(
        "crypto/x25519-public", prim_x25519_public, SIG_ERROR, 1,
        "The X25519 public key of a 32-byte secret. Returns 32 bytes.",
        "crypto",
        "(bytes->hex (crypto/x25519-public secret))",
    ),
    EllePrimDef::exact(
        "crypto/x25519", prim_x25519, SIG_ERROR, 2,
        "The X25519 shared secret of a 32-byte secret and another side's 32-byte public key. Returns 32 bytes; a public key of small order is a value-error.",
        "crypto",
        "(bytes->hex (crypto/x25519 secret their-public))",
    ),
];
