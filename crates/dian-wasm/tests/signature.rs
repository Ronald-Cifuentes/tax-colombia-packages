mod support;
#[path = "../../dian-signature/tests/xmlsec/mod.rs"]
mod xmlsec;

use dian_wasm::Failure;
use dian_wasm::documents::invoice;
use dian_wasm::signature::{credentials, sign_document, verify_document};
use serde_json::{Value, json};

fn pkcs12() -> &'static [u8] {
    &dian_test_credentials::modern().pkcs12
}

fn keystore_request(password: &str) -> String {
    json!({ "password": password }).to_string()
}

fn signing(xml: &str) -> Value {
    let mut request = support::fixture()["signature"].clone();
    request["xml"] = xml.into();
    request
}

#[test]
fn credentials_expose_the_signing_certificate() {
    let password = &dian_test_credentials::modern().password;
    let output: Value = serde_json::from_str(
        &credentials(&keystore_request(password), pkcs12()).expect("credentials"),
    )
    .expect("credentials output");
    assert!(
        output["certificate"]
            .as_str()
            .expect("certificate")
            .starts_with("MIIEhTCCA22g")
    );
    assert_eq!(output["valid_until"], 1_956_527_999_i64);
}

#[test]
fn signed_invoice_verifies() {
    let xml = invoice(&support::rendering("invoice").to_string()).expect("rendered invoice");
    let signed = sign_document(&signing(&xml).to_string(), pkcs12()).expect("signed invoice");
    assert!(signed.contains("<xades:SigningTime>2026-12-11T10:15:30-05:00</xades:SigningTime>"));
    assert_eq!(verify_document(&signed), Ok(()));
}

#[test]
fn invoices_signed_by_apidian_verify_as_xmlsec1_verifies_them() {
    let signed =
        include_str!("../../dian/tests/fixtures/apidian/attached-document/signed-document.xml");
    assert_eq!(xmlsec::verify("apidian", signed), Ok(()));
    assert_eq!(verify_document(signed), Ok(()));
    let changed = signed.replacen("<cbc:ID>", "<cbc:ID>0", 1);
    assert!(xmlsec::verify("apidian-changed", &changed).is_err());
    assert!(verify_document(&changed).is_err());
}

#[test]
fn signature_errors_are_reported() {
    assert_eq!(
        credentials("{}", pkcs12()),
        Err(Failure(
            "missing field `password` at line 1 column 2".to_owned()
        ))
    );
    assert_eq!(
        credentials(
            &keystore_request(&format!("{}-", dian_test_credentials::modern().password)),
            pkcs12()
        ),
        Err(Failure(
            "PKCS#12 keystore cannot be opened: MAC tag mismatch".to_owned()
        ))
    );
    assert_eq!(
        sign_document("{}", pkcs12()),
        Err(Failure("missing field `xml` at line 1 column 2".to_owned()))
    );
    let mut request = signing("<Invoice/>");
    request["password"] = format!("{}-", dian_test_credentials::modern().password).into();
    assert!(sign_document(&request.to_string(), pkcs12()).is_err());
    assert_eq!(
        sign_document(&signing("<Invoice/>").to_string(), pkcs12()),
        Err(Failure("missing element ExtensionContent".to_owned()))
    );
    assert_eq!(
        verify_document("<Invoice/>"),
        Err(Failure("missing element Signature".to_owned()))
    );
}
