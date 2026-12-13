use std::fmt;

use getrandom::SysRng;
use p12_keystore::{KeyStore, Pkcs12ImportPolicy};
use rsa::pkcs1v15::{Signature, SigningKey, VerifyingKey};
use rsa::pkcs8::DecodePrivateKey;
use rsa::rand_core::TryCryptoRng;
use rsa::signature::{RandomizedSigner, SignatureEncoding, Verifier};
use rsa::{PrivateKey, PublicKey};
use sha2::Sha256;
use x509_cert::Certificate;
use x509_cert::der::Decode;
use x509_cert::der::referenced::OwnedToRef;

use crate::signature_error::SignatureError;
use crate::xmldsig::{digest, encode_base64};

#[cfg(test)]
mod tests;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CredentialsError {
    Keystore(String),
    MissingPrivateKey,
    UnsupportedPrivateKey,
    InvalidCertificate,
}

impl fmt::Display for CredentialsError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Keystore(reason) => {
                write!(formatter, "PKCS#12 keystore cannot be opened: {reason}")
            }
            Self::MissingPrivateKey => {
                formatter.write_str("PKCS#12 keystore has no private key bound to a certificate")
            }
            Self::UnsupportedPrivateKey => {
                formatter.write_str("PKCS#12 private key is not an RSA key")
            }
            Self::InvalidCertificate => {
                formatter.write_str("PKCS#12 certificate is not a valid X.509 certificate")
            }
        }
    }
}

impl std::error::Error for CredentialsError {}

pub(crate) struct CertificateReference {
    pub(crate) digest: String,
    pub(crate) issuer_name: String,
    pub(crate) serial_number: String,
}

impl CertificateReference {
    fn from_der(der: &[u8]) -> Result<Self, CredentialsError> {
        let certificate = decode_certificate(der)?;
        Ok(Self {
            digest: digest(der),
            issuer_name: certificate.tbs_certificate().issuer().to_string(),
            serial_number: decimal(certificate.tbs_certificate().serial_number().as_bytes()),
        })
    }
}

pub struct Credentials {
    signing_key: SigningKey<Sha256>,
    certificate_base64: String,
    chain: Vec<CertificateReference>,
    valid_until: i64,
}

impl Credentials {
    pub fn from_pkcs12(bytes: &[u8], password: &str) -> Result<Self, CredentialsError> {
        let keystore = KeyStore::from_pkcs12(bytes, password, Pkcs12ImportPolicy::Strict)
            .map_err(|error| CredentialsError::Keystore(error.to_string()))?;
        let (key_chain, leaf) = keystore
            .private_key_chain()
            .and_then(|(_, key_chain)| key_chain.certs().first().map(|leaf| (key_chain, leaf)))
            .ok_or(CredentialsError::MissingPrivateKey)?;
        let private_key = PrivateKey::from_pkcs8_der(key_chain.key().as_der())
            .map_err(|_| CredentialsError::UnsupportedPrivateKey)?;
        let valid_until = decode_certificate(leaf.as_der())?
            .tbs_certificate()
            .validity()
            .not_after
            .to_unix_duration()
            .as_secs()
            .cast_signed();
        let chain = key_chain
            .certs()
            .iter()
            .map(|certificate| CertificateReference::from_der(certificate.as_der()))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            signing_key: SigningKey::new(private_key),
            certificate_base64: encode_base64(leaf.as_der()),
            chain,
            valid_until,
        })
    }

    #[must_use]
    pub fn certificate_base64(&self) -> String {
        self.certificate_base64.clone()
    }

    #[must_use]
    pub fn valid_until(&self) -> i64 {
        self.valid_until
    }

    pub(crate) fn chain(&self) -> &[CertificateReference] {
        &self.chain
    }

    pub(crate) fn sign(&self, message: &[u8]) -> Result<String, SignatureError> {
        self.sign_with(&mut SysRng, message)
    }

    fn sign_with<R: TryCryptoRng + ?Sized>(
        &self,
        randomness: &mut R,
        message: &[u8],
    ) -> Result<String, SignatureError> {
        self.signing_key
            .try_sign_with_rng(randomness, message)
            .map(|signature| encode_base64(&signature.to_bytes()))
            .map_err(|_| SignatureError::Signing)
    }
}

pub(crate) fn verify_signature(
    certificate: &[u8],
    message: &[u8],
    signature: &[u8],
) -> Result<(), SignatureError> {
    let public_key = Certificate::from_der(certificate)
        .ok()
        .and_then(|decoded| {
            PublicKey::try_from(
                decoded
                    .tbs_certificate()
                    .subject_public_key_info()
                    .owned_to_ref(),
            )
            .ok()
        })
        .ok_or(SignatureError::InvalidCertificate)?;
    Signature::try_from(signature)
        .and_then(|signature| VerifyingKey::<Sha256>::new(public_key).verify(message, &signature))
        .map_err(|_| SignatureError::InvalidSignature)
}

fn decode_certificate(der: &[u8]) -> Result<Certificate, CredentialsError> {
    Certificate::from_der(der).map_err(|_| CredentialsError::InvalidCertificate)
}

fn decimal(big_endian: &[u8]) -> String {
    let mut digits: Vec<u32> = vec![0];
    for byte in big_endian {
        let mut carry = u32::from(*byte);
        for digit in &mut digits {
            let value = *digit * 256 + carry;
            *digit = value % 10;
            carry = value / 10;
        }
        while carry > 0 {
            digits.push(carry % 10);
            carry /= 10;
        }
    }
    digits
        .iter()
        .rev()
        .filter_map(|digit| char::from_digit(*digit, 10))
        .collect()
}
