mod xmlsec;

use dian_signature::{
    Credentials, EnvelopedSignature, SignatureError, sign_document, verify_document,
};

const INVOICE: &str = include_str!("fixtures/documents/invoice.xml");
const SIGNED_INVOICE: &str = include_str!("fixtures/documents/invoice.signed.xml");
const PAYROLL: &str = include_str!("fixtures/documents/payroll.xml");
const SIGNING_TIME: &str = "2026-12-11T10:20:30.123-05:00";
const KEY_INFO_REFERENCE: &str = "<ds:Reference URI=\"#xmldsig-";

fn sign(
    xml: &str,
    extension_content_position: usize,
    claimed_role: &str,
) -> Result<String, SignatureError> {
    let keystore = dian_test_credentials::modern();
    let credentials = Credentials::from_pkcs12(&keystore.pkcs12, &keystore.password)
        .expect("modern keystore opens");
    sign_document(
        xml,
        &EnvelopedSignature {
            credentials: &credentials,
            extension_content_position,
            signing_time: SIGNING_TIME,
            claimed_role,
        },
    )
}

fn signed_invoice() -> String {
    sign(INVOICE, 1, "supplier").expect("signed invoice")
}

fn without_key_info_reference(signed: &str) -> String {
    let start = signed.find(KEY_INFO_REFERENCE).expect("key info reference");
    let end = start
        + signed[start..]
            .find("</ds:Reference>")
            .expect("reference end")
        + "</ds:Reference>".len();
    [&signed[..start], &signed[end..]].concat()
}

fn with_certificate(signed: &str, certificate: &str) -> String {
    let start =
        signed.find("<ds:X509Certificate>").expect("certificate") + "<ds:X509Certificate>".len();
    let end = signed
        .find("</ds:X509Certificate>")
        .expect("certificate end");
    [&signed[..start], certificate, &signed[end..]].concat()
}

#[test]
fn signed_invoice_matches_the_xmlsec_verified_golden_and_verifies() {
    let signed = signed_invoice();
    assert_eq!(signed, SIGNED_INVOICE);
    assert_eq!(verify_document(&signed), Ok(()));
}

#[test]
fn xmlsec1_verifies_the_signed_goldens_and_rejects_a_changed_document() {
    assert_eq!(xmlsec::verify("invoice", SIGNED_INVOICE), Ok(()));
    assert_eq!(
        xmlsec::verify(
            "payroll",
            include_str!("fixtures/documents/payroll.signed.xml")
        ),
        Ok(())
    );
    let changed = SIGNED_INVOICE.replacen("<cbc:ID>", "<cbc:ID>0", 1);
    assert!(xmlsec::verify("changed", &changed).is_err());
}

#[test]
fn signed_payroll_keeps_its_default_namespace_and_verifies() {
    let signed = sign(PAYROLL, 0, "supplier").expect("signed payroll");
    assert_eq!(
        signed,
        include_str!("fixtures/documents/payroll.signed.xml")
    );
    assert_eq!(verify_document(&signed), Ok(()));
}

#[test]
fn signature_is_appended_inside_the_requested_extension_content() {
    let signed = signed_invoice();
    let signature_start = signed.find("<ds:Signature ").expect("signature");
    assert!(
        signed[..signature_start].ends_with("<ext:UBLExtension>\n      <ext:ExtensionContent>")
    );
    assert!(signed[signature_start..].contains(
        "</ds:Signature></ext:ExtensionContent>\n    </ext:UBLExtension>\n  </ext:UBLExtensions>"
    ));
    assert_eq!(signed.matches("<ds:Signature ").count(), 1);
}

#[test]
fn extension_content_position_must_exist() {
    assert_eq!(
        sign(INVOICE, 2, "supplier"),
        Err(SignatureError::MissingElement("ExtensionContent"))
    );
}

#[test]
fn malformed_documents_are_rejected() {
    assert!(matches!(
        sign("<Invoice>", 0, "supplier"),
        Err(SignatureError::MalformedXml(_))
    ));
    assert!(matches!(
        verify_document("<Invoice>"),
        Err(SignatureError::MalformedXml(_))
    ));
}

#[test]
fn unsigned_documents_do_not_verify() {
    assert_eq!(
        verify_document(INVOICE),
        Err(SignatureError::MissingElement("Signature"))
    );
}

#[test]
fn modified_content_breaks_the_document_digest() {
    let tampered = signed_invoice().replacen("119000.00", "119001.00", 1);
    assert_eq!(
        verify_document(&tampered),
        Err(SignatureError::DigestMismatch(String::new()))
    );
}

#[test]
fn modified_signed_properties_break_their_digest() {
    let tampered = signed_invoice().replace(">supplier<", ">third party<");
    assert!(matches!(
        verify_document(&tampered),
        Err(SignatureError::DigestMismatch(uri)) if uri.ends_with("-signedprops")
    ));
}

#[test]
fn modified_signature_value_is_rejected() {
    let signed = signed_invoice();
    let position =
        signed.find("<ds:SignatureValue>").expect("signature value") + "<ds:SignatureValue>".len();
    let replacement = if signed[position..].starts_with('A') {
        "B"
    } else {
        "A"
    };
    let tampered = [&signed[..position], replacement, &signed[position + 1..]].concat();
    assert_eq!(
        verify_document(&tampered),
        Err(SignatureError::InvalidSignature)
    );
}

#[test]
fn claimed_role_is_escaped_and_signed() {
    let signed = sign(INVOICE, 1, "third & party").expect("signed invoice");
    assert!(signed.contains("<xades:ClaimedRole>third &amp; party</xades:ClaimedRole>"));
    assert_eq!(verify_document(&signed), Ok(()));
}

#[test]
fn only_the_dian_algorithms_are_accepted() {
    let signed = signed_invoice();
    for (algorithm, replacement) in [
        (
            "http://www.w3.org/TR/2001/REC-xml-c14n-20010315",
            "http://www.w3.org/2006/12/xml-c14n11",
        ),
        (
            "http://www.w3.org/2001/04/xmldsig-more#rsa-sha256",
            "http://www.w3.org/2001/04/xmldsig-more#rsa-sha512",
        ),
        (
            "http://www.w3.org/2000/09/xmldsig#enveloped-signature",
            "http://www.w3.org/2001/10/xml-exc-c14n#",
        ),
        (
            "http://www.w3.org/2001/04/xmlenc#sha256",
            "http://www.w3.org/2001/04/xmlenc#sha512",
        ),
    ] {
        assert_eq!(
            verify_document(&signed.replacen(algorithm, replacement, 1)),
            Err(SignatureError::UnsupportedAlgorithm(replacement.to_owned()))
        );
    }
}

#[test]
fn references_must_resolve_inside_the_document() {
    let signed = signed_invoice();
    assert!(matches!(
        verify_document(&signed.replacen(KEY_INFO_REFERENCE, "<ds:Reference URI=\"#missing-", 1)),
        Err(SignatureError::UnresolvedReference(id)) if id.starts_with("missing-")
    ));
    assert_eq!(
        verify_document(&signed.replacen("URI=\"\"", "URI=\"https://example.com/invoice.xml\"", 1)),
        Err(SignatureError::UnresolvedReference(
            "https://example.com/invoice.xml".to_owned()
        ))
    );
}

#[test]
fn signature_structure_is_required() {
    let signed = signed_invoice();
    assert_eq!(
        verify_document(&signed.replace("ds:SignedInfo", "ds:SignedData")),
        Err(SignatureError::MissingElement("SignedInfo"))
    );
    assert_eq!(
        verify_document(&signed.replacen(" URI=\"\"", "", 1)),
        Err(SignatureError::MissingAttribute("URI"))
    );
}

#[test]
fn relative_namespace_uris_cannot_be_signed_or_verified() {
    let relative = INVOICE.replace("<Invoice ", "<Invoice xmlns:local=\"relative/path\" ");
    assert_eq!(
        sign(&relative, 1, "supplier"),
        Err(SignatureError::RelativeNamespace(
            "relative/path".to_owned()
        ))
    );
    let signed = signed_invoice();
    assert_eq!(
        verify_document(&signed.replace("<Invoice ", "<Invoice xmlns:local=\"relative/path\" ")),
        Err(SignatureError::RelativeNamespace(
            "relative/path".to_owned()
        ))
    );
    assert_eq!(
        verify_document(&signed.replace(
            "<ds:SignedInfo>",
            "<ds:SignedInfo xmlns:local=\"relative/path\">"
        )),
        Err(SignatureError::RelativeNamespace(
            "relative/path".to_owned()
        ))
    );
}

#[test]
fn signed_info_must_declare_its_algorithms() {
    let signed = signed_invoice();
    for (element, renamed) in [
        ("ds:CanonicalizationMethod", "CanonicalizationMethod"),
        ("ds:SignatureMethod", "SignatureMethod"),
        ("ds:DigestMethod", "DigestMethod"),
    ] {
        assert_eq!(
            verify_document(&signed.replacen(&format!("<{element} "), "<ds:Unknown ", 1)),
            Err(SignatureError::MissingElement(renamed))
        );
    }
    assert_eq!(
        verify_document(&signed.replacen(
            "<ds:CanonicalizationMethod Algorithm=",
            "<ds:CanonicalizationMethod Method=",
            1
        )),
        Err(SignatureError::MissingAttribute("Algorithm"))
    );
}

#[test]
fn signature_value_must_be_present_and_base64() {
    let signed = signed_invoice();
    assert_eq!(
        verify_document(&signed.replace("ds:SignatureValue", "ds:SignatureData")),
        Err(SignatureError::MissingElement("SignatureValue"))
    );
    assert_eq!(
        verify_document(&signed.replace("<ds:SignatureValue>", "<ds:SignatureValue>*")),
        Err(SignatureError::InvalidBase64("SignatureValue"))
    );
}

#[test]
fn digest_values_must_be_base64() {
    let signed = signed_invoice();
    let start = signed.find("<ds:DigestValue>").expect("digest value") + "<ds:DigestValue>".len();
    let tampered = [&signed[..start], "*", &signed[start..]].concat();
    assert_eq!(
        verify_document(&tampered),
        Err(SignatureError::InvalidBase64("DigestValue"))
    );
}

#[test]
fn key_info_must_embed_the_certificate() {
    let unreferenced = without_key_info_reference(&signed_invoice());
    assert_eq!(
        verify_document(&unreferenced.replace("ds:X509Data", "ds:X509Chain")),
        Err(SignatureError::MissingElement("X509Data"))
    );
    assert_eq!(
        verify_document(&unreferenced.replace("ds:KeyInfo", "ds:KeyName")),
        Err(SignatureError::MissingElement("KeyInfo"))
    );
}

#[test]
fn embedded_certificate_must_be_an_rsa_certificate() {
    let unreferenced = without_key_info_reference(&signed_invoice());
    assert_eq!(
        verify_document(&with_certificate(&unreferenced, "*")),
        Err(SignatureError::InvalidBase64("X509Certificate"))
    );
    assert_eq!(
        verify_document(&with_certificate(&unreferenced, "AAAA")),
        Err(SignatureError::InvalidCertificate)
    );
}
