//! ML-KEM (FIPS 203) key encapsulation. The first argument of each
//! primitive names the parameter set: `:ml-kem-512`, `:ml-kem-768` or
//! `:ml-kem-1024`.

use elle_plugin::{EllePrimDef, SIG_ERROR};

use crate::backend::{ml_kem, MlKem};

primitive!(prim_keygen, "crypto/ml-kem-keygen", |c| {
    let set: MlKem = c.set(0)?;
    let pair = ml_kem::keygen(set).map_err(|e| c.failed(e))?;
    Ok(c.out_struct(&[
        ("public", c.out_bytes(&pair.public)),
        ("secret", c.out_bytes(&pair.secret)),
    ]))
});

primitive!(prim_encapsulate, "crypto/ml-kem-encapsulate", |c| {
    let set: MlKem = c.set(0)?;
    let public = c.sized(1, "public key", set.public_len())?;
    let sent = ml_kem::encapsulate(set, &public).map_err(|e| c.rejected(e, "the public key"))?;
    Ok(c.out_struct(&[
        ("ciphertext", c.out_bytes(&sent.ciphertext)),
        ("shared", c.out_bytes(&sent.shared)),
    ]))
});

// A changed ciphertext decapsulates to another secret (implicit rejection),
// so only the key can be refused here.
primitive!(prim_decapsulate, "crypto/ml-kem-decapsulate", |c| {
    let set: MlKem = c.set(0)?;
    let secret = c.sized(1, "secret key", set.secret_len())?;
    let ciphertext = c.sized(2, "ciphertext", set.ciphertext_len())?;
    let shared = ml_kem::decapsulate(set, &secret, &ciphertext)
        .map_err(|e| c.rejected(e, "the secret key"))?;
    Ok(c.out_bytes(&shared))
});

pub static PRIMITIVES: &[EllePrimDef] = &[
    EllePrimDef::exact(
        "crypto/ml-kem-keygen", prim_keygen, SIG_ERROR, 1,
        "A new ML-KEM key pair from fresh randomness. Takes (set), one of :ml-kem-512, :ml-kem-768 or :ml-kem-1024. Returns {:public :secret}.",
        "crypto",
        "(get (crypto/ml-kem-keygen :ml-kem-768) :public)",
    ),
    EllePrimDef::exact(
        "crypto/ml-kem-encapsulate", prim_encapsulate, SIG_ERROR, 2,
        "Encapsulate a fresh shared secret to an ML-KEM public key. Takes (set, public-key). Returns {:ciphertext :shared}; :shared is 32 bytes.",
        "crypto",
        "(crypto/ml-kem-encapsulate :ml-kem-768 their-public)",
    ),
    EllePrimDef::exact(
        "crypto/ml-kem-decapsulate", prim_decapsulate, SIG_ERROR, 3,
        "The 32-byte shared secret an ML-KEM ciphertext carries. Takes (set, secret-key, ciphertext). A changed ciphertext gives other bytes, not an error.",
        "crypto",
        "(crypto/ml-kem-decapsulate :ml-kem-768 (get pair :secret) ciphertext)",
    ),
];
