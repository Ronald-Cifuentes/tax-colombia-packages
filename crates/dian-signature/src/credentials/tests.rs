use p12_keystore::{KeyStore, Pkcs12ImportPolicy};
use rsa::rand_core::{TryCryptoRng, TryRng};

use super::{Credentials, CredentialsError, decimal, verify_signature};
use crate::signature_error::SignatureError;
use crate::xmldsig::decode_base64;

const ISSUER_NAME: &str = "EMAIL=raiz@pruebas.example,1.3.6.1.4.1.23267.2.3=#0c09393030313233343536,\
     CN=AC Raíz de Pruebas,OU=NIT 900123456-7,O=Pruebas\\, Certificación & Firma S.A.,\
     L=Bogotá D.C.,ST=Distrito Capital,C=CO";

struct ExhaustedRandomness;

impl TryRng for ExhaustedRandomness {
    type Error = getrandom::Error;

    fn try_next_u32(&mut self) -> Result<u32, Self::Error> {
        Err(getrandom::Error::UNSUPPORTED)
    }

    fn try_next_u64(&mut self) -> Result<u64, Self::Error> {
        Err(getrandom::Error::UNSUPPORTED)
    }

    fn try_fill_bytes(&mut self, _: &mut [u8]) -> Result<(), Self::Error> {
        Err(getrandom::Error::UNSUPPORTED)
    }
}

impl TryCryptoRng for ExhaustedRandomness {}

fn credentials() -> Credentials {
    let keystore = dian_test_credentials::modern();
    Credentials::from_pkcs12(&keystore.pkcs12, &keystore.password).expect("modern keystore opens")
}

fn leaf_certificate() -> Vec<u8> {
    decode_base64(&credentials().certificate_base64(), "X509Certificate")
        .expect("certificate is base64")
}

#[test]
fn serial_numbers_are_rendered_in_decimal() {
    assert_eq!(decimal(&[]), "0");
    assert_eq!(decimal(&[0x00]), "0");
    assert_eq!(decimal(&[0x01, 0x00]), "256");
    assert_eq!(
        decimal(&[
            0x00, 0x9c, 0x4e, 0x3a, 0x12, 0xb7, 0xd0, 0x5f, 0x61, 0xa8, 0xe2, 0xc4, 0xb6, 0xd8,
            0xf0, 0xa1, 0xb3
        ]),
        "207765744360164193575767489385585484211"
    );
    assert_eq!(
        decimal(&[0xff; 20]),
        "1461501637330902918203684832716283019655932542975"
    );
}

#[test]
fn chain_lists_leaf_then_issuer_with_digest_issuer_and_serial() {
    let credentials = credentials();
    let chain: Vec<(&str, &str, &str)> = credentials
        .chain()
        .iter()
        .map(|reference| {
            (
                reference.digest.as_str(),
                reference.issuer_name.as_str(),
                reference.serial_number.as_str(),
            )
        })
        .collect();
    assert_eq!(
        chain,
        [
            (
                "LzIybC7BdIfA16CKET0fZSFXDEjHBFNXSVTpQMAH1rY=",
                ISSUER_NAME,
                "207765744360164193575767489385585484211"
            ),
            (
                "FLUskIWxA88jlRXU4PqFWF/juDbgQH2dKWxSWcIEBHU=",
                ISSUER_NAME,
                "1"
            ),
        ]
    );
}

#[test]
fn signatures_verify_with_the_leaf_certificate() {
    let signature = credentials().sign(b"SignedInfo").expect("signature");
    let signature = decode_base64(&signature, "SignatureValue").expect("signature is base64");
    assert_eq!(
        verify_signature(&leaf_certificate(), b"SignedInfo", &signature),
        Ok(())
    );
    assert_eq!(
        verify_signature(&leaf_certificate(), b"Tampered", &signature),
        Err(SignatureError::InvalidSignature)
    );
    assert_eq!(
        verify_signature(&leaf_certificate(), b"SignedInfo", &[0; 4096]),
        Err(SignatureError::InvalidSignature)
    );
}

#[test]
fn signing_fails_without_blinding_randomness() {
    assert_eq!(
        credentials().sign_with(&mut ExhaustedRandomness, b"SignedInfo"),
        Err(SignatureError::Signing)
    );
}

#[test]
fn verification_requires_an_rsa_certificate() {
    let elliptic_curve = dian_test_credentials::elliptic_curve();
    let keystore = KeyStore::from_pkcs12(
        &elliptic_curve.pkcs12,
        &elliptic_curve.password,
        Pkcs12ImportPolicy::Strict,
    )
    .expect("elliptic curve keystore opens");
    let (_, chain) = keystore.private_key_chain().expect("key chain");
    let elliptic_curve_certificate = chain.certs()[0].as_der();
    assert_eq!(
        verify_signature(elliptic_curve_certificate, b"m", b"s"),
        Err(SignatureError::InvalidCertificate)
    );
    assert_eq!(
        verify_signature(b"not a certificate", b"m", b"s"),
        Err(SignatureError::InvalidCertificate)
    );
}

#[test]
fn credential_errors_describe_their_cause() {
    let messages = [
        (
            CredentialsError::Keystore("MAC tag mismatch".to_owned()),
            "PKCS#12 keystore cannot be opened: MAC tag mismatch",
        ),
        (
            CredentialsError::MissingPrivateKey,
            "PKCS#12 keystore has no private key bound to a certificate",
        ),
        (
            CredentialsError::UnsupportedPrivateKey,
            "PKCS#12 private key is not an RSA key",
        ),
        (
            CredentialsError::InvalidCertificate,
            "PKCS#12 certificate is not a valid X.509 certificate",
        ),
    ];
    for (error, message) in messages {
        assert_eq!(error.to_string(), message);
    }
}
