use super::{decode_base64, digest, digest_method_and_value, encode_base64, fingerprint};
use crate::signature_error::SignatureError;

#[test]
fn digest_is_base64_sha256() {
    assert_eq!(
        digest(b"abc"),
        "ungWv48Bz+pBQUDeXa4iI7ADYaOWF3qctBD/YfIAFa0="
    );
}

#[test]
fn digest_method_and_value_declare_sha256() {
    assert_eq!(
        digest_method_and_value("AA=="),
        r#"<ds:DigestMethod Algorithm="http://www.w3.org/2001/04/xmlenc#sha256"/><ds:DigestValue>AA==</ds:DigestValue>"#
    );
}

#[test]
fn fingerprint_is_a_uuid_shaped_prefix_of_the_sha256() {
    assert_eq!(fingerprint(""), "e3b0c442-98fc-1c14-9afb-f4c8996fb924");
}

#[test]
fn base64_round_trips_and_ignores_whitespace() {
    assert_eq!(encode_base64(b"DIAN"), "RElBTg==");
    assert_eq!(
        decode_base64(" RElB\r\n\tTg== ", "DigestValue"),
        Ok(b"DIAN".to_vec())
    );
    assert_eq!(
        decode_base64("not base64!", "DigestValue"),
        Err(SignatureError::InvalidBase64("DigestValue"))
    );
}
