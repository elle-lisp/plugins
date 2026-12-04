//! The `:no-verify` certificate verifier.

use rustls::crypto::CryptoProvider;
use rustls::SignatureScheme;

/// Accepts every server certificate. Selected by `:no-verify`, which the
/// docs restrict to development, and reachable only through rustls's
/// `dangerous()` builder.
#[derive(Debug)]
pub struct NoVerifier {
    /// The schemes the config's provider can verify, which the ClientHello
    /// advertises even though this verifier checks nothing.
    schemes: Vec<SignatureScheme>,
}

impl NoVerifier {
    pub fn new(provider: &CryptoProvider) -> Self {
        NoVerifier {
            schemes: provider.signature_verification_algorithms.supported_schemes(),
        }
    }
}

impl rustls::client::danger::ServerCertVerifier for NoVerifier {
    fn verify_server_cert(
        &self,
        _end_entity: &rustls::pki_types::CertificateDer<'_>,
        _intermediates: &[rustls::pki_types::CertificateDer<'_>],
        _server_name: &rustls::pki_types::ServerName<'_>,
        _ocsp: &[u8],
        _now: rustls::pki_types::UnixTime,
    ) -> Result<rustls::client::danger::ServerCertVerified, rustls::Error> {
        Ok(rustls::client::danger::ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        _message: &[u8],
        _cert: &rustls::pki_types::CertificateDer<'_>,
        _dss: &rustls::DigitallySignedStruct,
    ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
        Ok(rustls::client::danger::HandshakeSignatureValid::assertion())
    }

    fn verify_tls13_signature(
        &self,
        _message: &[u8],
        _cert: &rustls::pki_types::CertificateDer<'_>,
        _dss: &rustls::DigitallySignedStruct,
    ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
        Ok(rustls::client::danger::HandshakeSignatureValid::assertion())
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.schemes.clone()
    }
}
