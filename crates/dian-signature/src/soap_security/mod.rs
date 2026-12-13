use crate::canonicalization::{Canonicalization, canonicalize};
use crate::credentials::Credentials;
use crate::signature_error::SignatureError;
use crate::xml::{append_child, child, escape, parse, prefix, qualified_name};
use crate::xmldsig::{
    EXCLUSIVE_CANONICALIZATION, NAMESPACE, RSA_SHA256, canonical_signed_info, digest,
    digest_method_and_value, fingerprint,
};

#[cfg(test)]
mod tests;

const ENVELOPE_NAMESPACE: &str = "http://www.w3.org/2003/05/soap-envelope";
const ADDRESSING_NAMESPACE: &str = "http://www.w3.org/2005/08/addressing";
const SECURITY_NAMESPACE: &str =
    "http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-wssecurity-secext-1.0.xsd";
const UTILITY_NAMESPACE: &str =
    "http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-wssecurity-utility-1.0.xsd";
const BASE64_BINARY: &str = "http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-soap-message-security-1.0#Base64Binary";
const X509_TOKEN: &str =
    "http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-x509-token-profile-1.0#X509v3";
const REFERENCE_INCLUSIVE_PREFIXES: [&str; 2] = ["soap", "wcf"];
const SIGNED_INFO_INCLUSIVE_PREFIXES: [&str; 3] = ["wsa", "soap", "wcf"];
const REFERENCE_EXCLUSIVE: Canonicalization =
    Canonicalization::Exclusive(&REFERENCE_INCLUSIVE_PREFIXES);
const SIGNED_INFO_EXCLUSIVE: Canonicalization =
    Canonicalization::Exclusive(&SIGNED_INFO_INCLUSIVE_PREFIXES);

pub struct SoapSecurity<'a> {
    pub credentials: &'a Credentials,
    pub created: &'a str,
    pub expires: &'a str,
}

struct SecurityIds {
    timestamp: String,
    token: String,
    signature: String,
    key_info: String,
    token_reference: String,
}

impl SecurityIds {
    fn derive(envelope: &str) -> Self {
        let fingerprint = fingerprint(envelope);
        Self {
            timestamp: format!("TS-{fingerprint}"),
            token: format!("X509-{fingerprint}"),
            signature: format!("SIG-{fingerprint}"),
            key_info: format!("KI-{fingerprint}"),
            token_reference: format!("STR-{fingerprint}"),
        }
    }
}

pub fn secure_soap_envelope(
    envelope: &str,
    security: &SoapSecurity,
) -> Result<String, SignatureError> {
    let document = parse(envelope)?;
    let header = child(document.root_element(), ENVELOPE_NAMESPACE, "Header")?;
    let envelope_prefix =
        prefix(qualified_name(header)).ok_or(SignatureError::MissingElement("Header"))?;
    let to = child(header, ADDRESSING_NAMESPACE, "To")?;
    let to_id = to
        .attribute((UTILITY_NAMESPACE, "Id"))
        .ok_or(SignatureError::MissingAttribute("Id"))?;
    let to_digest = digest(canonicalize(to, None, REFERENCE_EXCLUSIVE)?.as_bytes());
    let ids = SecurityIds::derive(envelope);
    let signed_info = signed_info(&escape(to_id), &to_digest);
    let certificate = security.credentials.certificate_base64();
    let created = escape(security.created);
    let expires = escape(security.expires);
    let assemble = |signature_value: &str| {
        let element = format!(
            "<wsse:Security xmlns:wsse=\"{SECURITY_NAMESPACE}\" xmlns:wsu=\"{UTILITY_NAMESPACE}\" {envelope_prefix}:mustUnderstand=\"true\">\
             <wsu:Timestamp wsu:Id=\"{}\"><wsu:Created>{created}</wsu:Created><wsu:Expires>{expires}</wsu:Expires></wsu:Timestamp>\
             <wsse:BinarySecurityToken EncodingType=\"{BASE64_BINARY}\" ValueType=\"{X509_TOKEN}\" wsu:Id=\"{}\">{certificate}</wsse:BinarySecurityToken>\
             <ds:Signature xmlns:ds=\"{NAMESPACE}\" Id=\"{}\">{signed_info}<ds:SignatureValue>{signature_value}</ds:SignatureValue>\
             <ds:KeyInfo Id=\"{}\"><wsse:SecurityTokenReference wsu:Id=\"{}\"><wsse:Reference URI=\"#{}\" ValueType=\"{X509_TOKEN}\"/></wsse:SecurityTokenReference></ds:KeyInfo>\
             </ds:Signature></wsse:Security>",
            ids.timestamp, ids.token, ids.signature, ids.key_info, ids.token_reference, ids.token
        );
        append_child(header, &element)
    };
    let unsigned_xml = assemble("");
    let canonical = canonical_signed_info(&unsigned_xml, &ids.signature, SIGNED_INFO_EXCLUSIVE)?;
    let signature_value = security.credentials.sign(canonical.as_bytes())?;
    Ok(assemble(&signature_value))
}

fn signed_info(to_id: &str, to_digest: &str) -> String {
    let signed_info_prefixes = SIGNED_INFO_INCLUSIVE_PREFIXES.join(" ");
    let reference_prefixes = REFERENCE_INCLUSIVE_PREFIXES.join(" ");
    let digest = digest_method_and_value(to_digest);
    format!(
        "<ds:SignedInfo><ds:CanonicalizationMethod Algorithm=\"{EXCLUSIVE_CANONICALIZATION}\">\
         <ec:InclusiveNamespaces xmlns:ec=\"{EXCLUSIVE_CANONICALIZATION}\" PrefixList=\"{signed_info_prefixes}\"/></ds:CanonicalizationMethod>\
         <ds:SignatureMethod Algorithm=\"{RSA_SHA256}\"/>\
         <ds:Reference URI=\"#{to_id}\"><ds:Transforms><ds:Transform Algorithm=\"{EXCLUSIVE_CANONICALIZATION}\">\
         <ec:InclusiveNamespaces xmlns:ec=\"{EXCLUSIVE_CANONICALIZATION}\" PrefixList=\"{reference_prefixes}\"/></ds:Transform></ds:Transforms>\
         {digest}</ds:Reference></ds:SignedInfo>"
    )
}
