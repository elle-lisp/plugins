//! ML-DSA (FIPS 204) signatures. The first argument of each primitive
//! names the parameter set: `:ml-dsa-44`, `:ml-dsa-65` or `:ml-dsa-87`.

use elle_plugin::{EllePrimDef, SIG_ERROR};

use crate::backend::{ml_dsa, MlDsa};

primitive!(prim_public, "crypto/ml-dsa-public", |c| {
    let set: MlDsa = c.set(0)?;
    let seed = c.sized(1, "seed", MlDsa::SEED_LEN)?;
    let public = ml_dsa::public(set, &seed).map_err(|e| c.failed(e))?;
    Ok(c.out_bytes(&public))
});

primitive!(prim_sign, "crypto/ml-dsa-sign", |c| {
    let set: MlDsa = c.set(0)?;
    let seed = c.sized(1, "seed", MlDsa::SEED_LEN)?;
    let message = c.bytes(2, "message")?;
    let signature = ml_dsa::sign(set, &seed, &message).map_err(|e| c.failed(e))?;
    Ok(c.out_bytes(&signature))
});

// A signature that does not check out is the false this answers, not a raise.
primitive!(prim_verify, "crypto/ml-dsa-verify", |c| {
    let set: MlDsa = c.set(0)?;
    let public = c.sized(1, "public key", set.public_len())?;
    let message = c.bytes(2, "message")?;
    let signature = c.sized(3, "signature", set.signature_len())?;
    Ok(c.out_bool(ml_dsa::verify(set, &public, &message, &signature)))
});

pub static PRIMITIVES: &[EllePrimDef] = &[
    EllePrimDef::exact(
        "crypto/ml-dsa-public", prim_public, SIG_ERROR, 2,
        "The ML-DSA public key of a 32-byte seed. Takes (set, seed), the set one of :ml-dsa-44, :ml-dsa-65 or :ml-dsa-87.",
        "crypto",
        "(crypto/ml-dsa-public :ml-dsa-65 seed)",
    ),
    EllePrimDef::exact(
        "crypto/ml-dsa-sign", prim_sign, SIG_ERROR, 3,
        "Sign a message under a 32-byte ML-DSA seed, hedged with fresh randomness. Takes (set, seed, message).",
        "crypto",
        "(crypto/ml-dsa-sign :ml-dsa-65 seed \"message\")",
    ),
    EllePrimDef::exact(
        "crypto/ml-dsa-verify", prim_verify, SIG_ERROR, 4,
        "Verify an ML-DSA signature. Takes (set, public-key, message, signature). Returns a boolean.",
        "crypto",
        "(crypto/ml-dsa-verify :ml-dsa-65 pk \"message\" sig)",
    ),
];
