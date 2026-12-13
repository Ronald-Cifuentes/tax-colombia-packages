use dian_signature::{Credentials, CredentialsError};
use dian_test_credentials::Keystore;

const LEAF_NOT_AFTER: i64 = 1_956_527_999;

fn open(keystore: &Keystore) -> Result<Credentials, CredentialsError> {
    Credentials::from_pkcs12(&keystore.pkcs12, &keystore.password)
}

#[test]
fn modern_and_legacy_keystores_expose_the_same_signing_certificate() {
    let modern = open(dian_test_credentials::modern()).expect("PBES2 AES-256 keystore opens");
    let legacy = open(dian_test_credentials::legacy()).expect("RC2-40 and 3DES keystore opens");
    assert_eq!(modern.certificate_base64(), legacy.certificate_base64());
    assert!(
        modern
            .certificate_base64()
            .starts_with("MIIEhTCCA22gAwIBAgIRAJxOOhK30F9hqOLEttjwobMw")
    );
    assert!(!modern.certificate_base64().contains(['\r', '\n']));
    assert_eq!(modern.valid_until(), LEAF_NOT_AFTER);
    assert_eq!(legacy.valid_until(), LEAF_NOT_AFTER);
}

#[test]
fn wrong_password_is_reported_by_the_keystore() {
    let keystore = dian_test_credentials::modern();
    assert_eq!(
        Credentials::from_pkcs12(&keystore.pkcs12, &format!("{}-", keystore.password)).err(),
        Some(CredentialsError::Keystore("MAC tag mismatch".to_owned()))
    );
}

#[test]
fn arbitrary_bytes_are_not_a_keystore() {
    assert!(matches!(
        Credentials::from_pkcs12(b"not a keystore", &dian_test_credentials::modern().password),
        Err(CredentialsError::Keystore(_))
    ));
}

#[test]
fn keystore_without_private_key_is_rejected() {
    assert_eq!(
        open(dian_test_credentials::certificates_only()).err(),
        Some(CredentialsError::MissingPrivateKey)
    );
}

#[test]
fn non_rsa_private_key_is_rejected() {
    assert_eq!(
        open(dian_test_credentials::elliptic_curve()).err(),
        Some(CredentialsError::UnsupportedPrivateKey)
    );
}

#[test]
fn certificates_outside_rfc_5280_are_rejected_anywhere_in_the_chain() {
    assert_eq!(
        open(dian_test_credentials::oversized_serial()).err(),
        Some(CredentialsError::InvalidCertificate)
    );
    assert_eq!(
        open(dian_test_credentials::oversized_issuer_serial()).err(),
        Some(CredentialsError::InvalidCertificate)
    );
}
