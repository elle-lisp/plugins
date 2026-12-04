//! ML-DSA (FIPS 204) over `aws-lc-rs`: pure ML-DSA with an empty context
//! string, signed hedged, with fresh randomness each time.

use aws_lc_rs::signature::{
    KeyPair, PqdsaKeyPair, PqdsaSigningAlgorithm, PqdsaVerificationAlgorithm, UnparsedPublicKey,
    ML_DSA_44, ML_DSA_44_SIGNING, ML_DSA_65, ML_DSA_65_SIGNING, ML_DSA_87, ML_DSA_87_SIGNING,
};

use super::{Failed, MlDsa};

fn signing(set: MlDsa) -> &'static PqdsaSigningAlgorithm {
    match set {
        MlDsa::MlDsa44 => &ML_DSA_44_SIGNING,
        MlDsa::MlDsa65 => &ML_DSA_65_SIGNING,
        MlDsa::MlDsa87 => &ML_DSA_87_SIGNING,
    }
}

fn verifying(set: MlDsa) -> &'static PqdsaVerificationAlgorithm {
    match set {
        MlDsa::MlDsa44 => &ML_DSA_44,
        MlDsa::MlDsa65 => &ML_DSA_65,
        MlDsa::MlDsa87 => &ML_DSA_87,
    }
}

/// The key pair a seed derives. The caller checks the seed's length
/// against `MlDsa::SEED_LEN`.
fn key_pair(set: MlDsa, seed: &[u8]) -> Result<PqdsaKeyPair, Failed> {
    PqdsaKeyPair::from_seed(signing(set), seed).map_err(|_| Failed)
}

pub fn public(set: MlDsa, seed: &[u8]) -> Result<Vec<u8>, Failed> {
    Ok(key_pair(set, seed)?.public_key().as_ref().to_vec())
}

pub fn sign(set: MlDsa, seed: &[u8], message: &[u8]) -> Result<Vec<u8>, Failed> {
    let mut signature = vec![0u8; set.signature_len()];
    let written = key_pair(set, seed)?
        .sign(message, &mut signature)
        .map_err(|_| Failed)?;
    signature.truncate(written);
    Ok(signature)
}

/// Whether `signature` is valid for `message` under `public`. A public key
/// that does not decode verifies nothing. The caller checks both lengths.
pub fn verify(set: MlDsa, public: &[u8], message: &[u8], signature: &[u8]) -> bool {
    UnparsedPublicKey::new(verifying(set), public)
        .verify(message, signature)
        .is_ok()
}
