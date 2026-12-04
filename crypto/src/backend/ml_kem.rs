//! ML-KEM (FIPS 203) over `aws-lc-rs`.
//!
//! AWS-LC cannot derive a key pair from the 64-byte seed of FIPS 203, so the
//! secret key is the decapsulation key in its full form.

use aws_lc_rs::kem::{
    Algorithm, AlgorithmId, Ciphertext, DecapsulationKey, EncapsulationKey, ML_KEM_1024,
    ML_KEM_512, ML_KEM_768,
};

use super::{Failed, MlKem, Rejected};

pub struct KeyPair {
    pub public: Vec<u8>,
    pub secret: Vec<u8>,
}

pub struct Encapsulated {
    pub ciphertext: Vec<u8>,
    pub shared: Vec<u8>,
}

fn algorithm(set: MlKem) -> &'static Algorithm<AlgorithmId> {
    match set {
        MlKem::MlKem512 => &ML_KEM_512,
        MlKem::MlKem768 => &ML_KEM_768,
        MlKem::MlKem1024 => &ML_KEM_1024,
    }
}

/// A new key pair from fresh randomness.
pub fn keygen(set: MlKem) -> Result<KeyPair, Failed> {
    let secret = DecapsulationKey::generate(algorithm(set)).map_err(|_| Failed)?;
    let public = secret.encapsulation_key().map_err(|_| Failed)?;
    Ok(KeyPair {
        public: public.key_bytes().map_err(|_| Failed)?.as_ref().to_vec(),
        secret: secret.key_bytes().map_err(|_| Failed)?.as_ref().to_vec(),
    })
}

/// A ciphertext and its shared secret, from fresh randomness. The caller
/// checks the public key's length against `set.public_len()`.
///
/// AWS-LC imports a public key without the modulus check of FIPS 203 §7.2,
/// and runs it inside encapsulation. A random number generator that fails
/// aborts the process (AWS-LC's `ml_kem.c`), so an encapsulation of a key
/// of the right length fails only on that check.
pub fn encapsulate(set: MlKem, public: &[u8]) -> Result<Encapsulated, Rejected> {
    let key = EncapsulationKey::new(algorithm(set), public).map_err(|_| Rejected)?;
    let (ciphertext, shared) = key.encapsulate().map_err(|_| Rejected)?;
    Ok(Encapsulated {
        ciphertext: ciphertext.as_ref().to_vec(),
        shared: shared.as_ref().to_vec(),
    })
}

/// The shared secret a ciphertext carries. A changed ciphertext gives
/// another secret, not an error. The caller checks both lengths.
///
/// AWS-LC runs the hash check of FIPS 203 §7.3 inside decapsulation, so a
/// decapsulation with keys of the right length fails only on that check.
pub fn decapsulate(set: MlKem, secret: &[u8], ciphertext: &[u8]) -> Result<Vec<u8>, Rejected> {
    let key = DecapsulationKey::new(algorithm(set), secret).map_err(|_| Rejected)?;
    let shared = key
        .decapsulate(Ciphertext::from(ciphertext))
        .map_err(|_| Rejected)?;
    Ok(shared.as_ref().to_vec())
}
