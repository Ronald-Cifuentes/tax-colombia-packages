use roxmltree::Document;

use super::{
    REFERENCE_EXCLUSIVE, SECURITY_NAMESPACE, SIGNED_INFO_EXCLUSIVE, SoapSecurity,
    secure_soap_envelope, signed_info,
};
use crate::canonicalization::canonicalize;
use crate::credentials::{Credentials, verify_signature};
use crate::xmldsig::{NAMESPACE, decode_base64, digest};

const ENVELOPE: &str = "<soap:Envelope xmlns:soap=\"http://www.w3.org/2003/05/soap-envelope\" xmlns:wcf=\"http://wcf.dian.colombia\">\
     <soap:Header xmlns:wsa=\"http://www.w3.org/2005/08/addressing\">\
     <wsa:Action>http://wcf.dian.colombia/IWcfDianCustomerServices/GetStatus</wsa:Action>\
     <wsa:To xmlns:wsu=\"http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-wssecurity-utility-1.0.xsd\" wsu:Id=\"id-To\">\
     https://vpfe-hab.dian.gov.co/WcfDianCustomerServices.svc</wsa:To></soap:Header>\
     <soap:Body><wcf:GetStatus><wcf:trackId>8bb918b1</wcf:trackId></wcf:GetStatus></soap:Body></soap:Envelope>";

#[test]
fn signed_info_signs_the_destination_with_exclusive_canonicalization() {
    assert_eq!(
        signed_info("id-To", "VG8="),
        "<ds:SignedInfo><ds:CanonicalizationMethod Algorithm=\"http://www.w3.org/2001/10/xml-exc-c14n#\">\
         <ec:InclusiveNamespaces xmlns:ec=\"http://www.w3.org/2001/10/xml-exc-c14n#\" PrefixList=\"wsa soap wcf\"/>\
         </ds:CanonicalizationMethod>\
         <ds:SignatureMethod Algorithm=\"http://www.w3.org/2001/04/xmldsig-more#rsa-sha256\"/>\
         <ds:Reference URI=\"#id-To\"><ds:Transforms><ds:Transform Algorithm=\"http://www.w3.org/2001/10/xml-exc-c14n#\">\
         <ec:InclusiveNamespaces xmlns:ec=\"http://www.w3.org/2001/10/xml-exc-c14n#\" PrefixList=\"soap wcf\"/>\
         </ds:Transform></ds:Transforms>\
         <ds:DigestMethod Algorithm=\"http://www.w3.org/2001/04/xmlenc#sha256\"/><ds:DigestValue>VG8=</ds:DigestValue>\
         </ds:Reference></ds:SignedInfo>"
    );
}

#[test]
fn secured_envelope_signature_covers_the_destination() {
    let keystore = dian_test_credentials::modern();
    let credentials = Credentials::from_pkcs12(&keystore.pkcs12, &keystore.password)
        .expect("modern keystore opens");
    let security = SoapSecurity {
        credentials: &credentials,
        created: "2026-12-11T15:20:30.123Z",
        expires: "2026-12-11T15:21:30.123Z",
    };
    let secured = secure_soap_envelope(ENVELOPE, &security).expect("secured envelope");
    let document = Document::parse(&secured).expect("well-formed envelope");
    let element = |namespace: &str, name: &str| {
        document
            .descendants()
            .find(|node| node.has_tag_name((namespace, name)))
            .expect("element present")
    };
    let destination = element("http://www.w3.org/2005/08/addressing", "To");
    assert_eq!(
        element(NAMESPACE, "DigestValue").text(),
        Some(
            digest(
                canonicalize(destination, None, REFERENCE_EXCLUSIVE)
                    .expect("canonical destination")
                    .as_bytes()
            )
            .as_str()
        )
    );
    let canonical_signed_info = canonicalize(
        element(NAMESPACE, "SignedInfo"),
        None,
        SIGNED_INFO_EXCLUSIVE,
    )
    .expect("canonical signed info");
    let certificate = decode_base64(
        element(SECURITY_NAMESPACE, "BinarySecurityToken")
            .text()
            .unwrap_or_default(),
        "BinarySecurityToken",
    )
    .expect("certificate is base64");
    let signature = decode_base64(
        element(NAMESPACE, "SignatureValue")
            .text()
            .unwrap_or_default(),
        "SignatureValue",
    )
    .expect("signature is base64");
    assert_eq!(
        verify_signature(&certificate, canonical_signed_info.as_bytes(), &signature),
        Ok(())
    );
}
