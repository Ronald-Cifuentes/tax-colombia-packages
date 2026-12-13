use std::fmt::Write;
use std::process::Command;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use dian_test_credentials::Keystore;
use p12_keystore::{KeyStore, Pkcs12ImportPolicy};
use serde_json::Value;
use sha2::{Digest, Sha256};

const BINARY: &str = env!("CARGO_BIN_EXE_dian-test-credentials");

fn scenarios() -> [(&'static str, &'static Keystore); 7] {
    [
        ("modern", dian_test_credentials::modern()),
        ("legacy", dian_test_credentials::legacy()),
        ("elliptic curve", dian_test_credentials::elliptic_curve()),
        (
            "certificates only",
            dian_test_credentials::certificates_only(),
        ),
        (
            "oversized serial",
            dian_test_credentials::oversized_serial(),
        ),
        (
            "oversized issuer serial",
            dian_test_credentials::oversized_issuer_serial(),
        ),
        ("expired", dian_test_credentials::expired()),
    ]
}

fn chain(keystore: &Keystore) -> Option<Vec<Vec<u8>>> {
    KeyStore::from_pkcs12(
        &keystore.pkcs12,
        &keystore.password,
        Pkcs12ImportPolicy::Strict,
    )
    .expect("keystore opens with its password")
    .private_key_chain()
    .map(|(_, chain)| {
        chain
            .certs()
            .iter()
            .map(|certificate| certificate.as_der().to_vec())
            .collect()
    })
}

fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .fold(String::new(), |mut text, byte| {
            write!(text, "{byte:02x}").expect("writing to a string");
            text
        })
}

#[test]
fn scenarios_hold_the_expected_chains() {
    let modern = chain(dian_test_credentials::modern()).expect("modern chain");
    assert_eq!(modern.len(), 2);
    assert_eq!(chain(dian_test_credentials::legacy()), Some(modern.clone()));
    assert_eq!(chain(dian_test_credentials::certificates_only()), None);
    for keystore in [
        dian_test_credentials::elliptic_curve(),
        dian_test_credentials::oversized_serial(),
        dian_test_credentials::expired(),
    ] {
        let certificates = chain(keystore).expect("key chain");
        assert_ne!(certificates[0], modern[0]);
        assert_eq!(certificates[1], modern[1]);
    }
    let foreign = chain(dian_test_credentials::oversized_issuer_serial()).expect("key chain");
    assert!(
        foreign
            .iter()
            .all(|certificate| !modern.contains(certificate))
    );
}

#[test]
fn every_run_produces_the_same_keystores() {
    let digests: Vec<(&str, String)> = scenarios()
        .into_iter()
        .map(|(name, keystore)| (name, sha256(&keystore.pkcs12)))
        .collect();
    let pinned = [
        (
            "modern",
            "26f7ebf6b9ef61ce3d4d8fe88b372cb48781c7eae96978d89b0d5e6fdadff871",
        ),
        (
            "legacy",
            "df12d30ef3d5aca01a91486950418252b01468eb8550fabc65cbae7acea6f4bd",
        ),
        (
            "elliptic curve",
            "24b6f91244c73f44043344c129e7f71600e8d07325c32c2652690f27b7a2b4fe",
        ),
        (
            "certificates only",
            "5e6376e0942005cd5dd3fca0cf539d269570ff99b2eca111bdc4db3a13d4c6d3",
        ),
        (
            "oversized serial",
            "fbd4a90f1ebd4ec6e8830d77da5cb901c67c85f8ec9129d6108e51498d334cfd",
        ),
        (
            "oversized issuer serial",
            "8df131506452d0ecc02b1e711b2779f21ebba9b95d901c93c474ec2d012fdc3e",
        ),
        (
            "expired",
            "eb5b1e2827436ef43a0814b3c857db9eebdc7676f4207b96b166f469683cacc2",
        ),
    ];
    assert_eq!(
        digests,
        pinned.map(|(name, digest)| (name, digest.to_owned()))
    );
}

#[test]
fn the_binary_writes_the_modern_keystore_for_other_runtimes() {
    let path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("modern-keystore.json");
    let status = Command::new(BINARY)
        .arg(&path)
        .status()
        .expect("binary runs");
    assert!(status.success());
    let written: Value =
        serde_json::from_slice(&std::fs::read(&path).expect("keystore document")).expect("JSON");
    std::fs::remove_file(&path).expect("keystore document removed");
    let keystore = dian_test_credentials::modern();
    assert_eq!(written["password"], keystore.password.as_str());
    assert_eq!(
        STANDARD
            .decode(written["pkcs12"].as_str().expect("base64 keystore"))
            .expect("base64"),
        keystore.pkcs12
    );
}

#[test]
fn the_binary_requires_an_output_path() {
    let output = Command::new(BINARY).output().expect("binary runs");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("usage: dian-test-credentials"));
}

#[test]
fn random_secrets_are_fresh_hexadecimal_values() {
    let secret = dian_test_credentials::random_secret();
    assert_eq!(secret.len(), 64);
    assert!(secret.bytes().all(|byte| byte.is_ascii_hexdigit()));
    assert_ne!(secret, dian_test_credentials::random_secret());
}
