use dian_signature::{Credentials, SignatureError, SoapSecurity, secure_soap_envelope};

const ENVELOPE: &str = include_str!("fixtures/soap/get-status.xml");
const CREATED: &str = "2026-12-11T15:20:30.123Z";
const EXPIRES: &str = "2026-12-11T15:21:30.123Z";

fn secure(envelope: &str) -> Result<String, SignatureError> {
    let keystore = dian_test_credentials::modern();
    let credentials = Credentials::from_pkcs12(&keystore.pkcs12, &keystore.password)
        .expect("modern keystore opens");
    secure_soap_envelope(
        envelope,
        &SoapSecurity {
            credentials: &credentials,
            created: CREATED,
            expires: EXPIRES,
        },
    )
}

#[test]
fn secured_envelope_matches_the_xmlsec_verified_golden() {
    assert_eq!(
        secure(ENVELOPE),
        Ok(include_str!("fixtures/soap/get-status.secured.xml").to_owned())
    );
}

#[test]
fn security_header_follows_the_strict_layout() {
    let secured = secure(ENVELOPE).expect("secured envelope");
    let security = &secured[secured.find("<wsse:Security ").expect("security header")..];
    assert!(security.starts_with(
        "<wsse:Security xmlns:wsse=\"http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-wssecurity-secext-1.0.xsd\" \
         xmlns:wsu=\"http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-wssecurity-utility-1.0.xsd\" \
         soap:mustUnderstand=\"true\"><wsu:Timestamp wsu:Id=\"TS-"
    ));
    let position = |markup: &str| security.find(markup).expect("security header element");
    let timestamp = position(
        "<wsu:Created>2026-12-11T15:20:30.123Z</wsu:Created><wsu:Expires>2026-12-11T15:21:30.123Z</wsu:Expires>",
    );
    let token = position(
        "<wsse:BinarySecurityToken EncodingType=\"http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-soap-message-security-1.0#Base64Binary\" \
         ValueType=\"http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-x509-token-profile-1.0#X509v3\" wsu:Id=\"X509-",
    );
    let signature =
        position("<ds:Signature xmlns:ds=\"http://www.w3.org/2000/09/xmldsig#\" Id=\"SIG-");
    let destination_reference = position("<ds:Reference URI=\"#id-To\">");
    let token_reference = position("<wsse:SecurityTokenReference wsu:Id=\"STR-");
    assert!(timestamp < token && token < signature);
    assert!(signature < destination_reference && destination_reference < token_reference);
    assert!(security.ends_with("</wsse:Security></soap:Header><soap:Body><wcf:GetStatus><wcf:trackId>8bb918b19ba22a694f1da11c643b5e9de39adf60311cf179179e9b33381030bcd4c3c3f156c506ed5908f9276f5bd9b4</wcf:trackId></wcf:GetStatus></soap:Body></soap:Envelope>"));
}

#[test]
fn envelope_requires_a_prefixed_soap_header_with_an_identified_destination() {
    let without_header = "<soap:Envelope xmlns:soap=\"http://www.w3.org/2003/05/soap-envelope\"><soap:Body/></soap:Envelope>";
    let default_namespace =
        "<Envelope xmlns=\"http://www.w3.org/2003/05/soap-envelope\"><Header/><Body/></Envelope>";
    let without_destination = ENVELOPE.replace("wsa:To", "wsa:ReplyTo");
    let without_identifier = ENVELOPE.replace("wsu:Id=\"id-To\"", "");
    assert_eq!(
        secure(without_header),
        Err(SignatureError::MissingElement("Header"))
    );
    assert_eq!(
        secure(default_namespace),
        Err(SignatureError::MissingElement("Header"))
    );
    assert_eq!(
        secure(&without_destination),
        Err(SignatureError::MissingElement("To"))
    );
    assert_eq!(
        secure(&without_identifier),
        Err(SignatureError::MissingAttribute("Id"))
    );
    assert!(matches!(
        secure("<soap:Envelope"),
        Err(SignatureError::MalformedXml(_))
    ));
    assert_eq!(
        secure(&ENVELOPE.replace(
            "<soap:Envelope ",
            "<soap:Envelope xmlns:local=\"relative/path\" "
        )),
        Err(SignatureError::RelativeNamespace(
            "relative/path".to_owned()
        ))
    );
}
