use base64::{Engine, engine::general_purpose::STANDARD};
use sha2::{Digest, Sha256};

use crate::canonicalization::{Canonicalization, canonicalize};
use crate::signature_error::SignatureError;
use crate::xml::{child, element_by_id, parse};

#[cfg(test)]
mod tests;

pub(crate) const NAMESPACE: &str = "http://www.w3.org/2000/09/xmldsig#";
pub(crate) const INCLUSIVE_CANONICALIZATION: &str =
    "http://www.w3.org/TR/2001/REC-xml-c14n-20010315";
pub(crate) const EXCLUSIVE_CANONICALIZATION: &str = "http://www.w3.org/2001/10/xml-exc-c14n#";
pub(crate) const ENVELOPED_SIGNATURE_TRANSFORM: &str =
    "http://www.w3.org/2000/09/xmldsig#enveloped-signature";
pub(crate) const RSA_SHA256: &str = "http://www.w3.org/2001/04/xmldsig-more#rsa-sha256";
pub(crate) const SHA256: &str = "http://www.w3.org/2001/04/xmlenc#sha256";

pub(crate) fn digest(octets: &[u8]) -> String {
    encode_base64(&Sha256::digest(octets))
}

pub(crate) fn digest_method_and_value(digest: &str) -> String {
    format!(r#"<ds:DigestMethod Algorithm="{SHA256}"/><ds:DigestValue>{digest}</ds:DigestValue>"#)
}

pub(crate) fn fingerprint(text: &str) -> String {
    let hex: String = Sha256::digest(text.as_bytes())
        .iter()
        .take(16)
        .flat_map(|byte| [byte >> 4, byte & 0x0f])
        .filter_map(|nibble| char::from_digit(u32::from(nibble), 16))
        .collect();
    format!(
        "{}-{}-{}-{}-{}",
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..]
    )
}

pub(crate) fn decode_base64(
    content: &str,
    element: &'static str,
) -> Result<Vec<u8>, SignatureError> {
    let compact: String = content.split_ascii_whitespace().collect();
    STANDARD
        .decode(compact)
        .map_err(|_| SignatureError::InvalidBase64(element))
}

pub(crate) fn encode_base64(octets: &[u8]) -> String {
    STANDARD.encode(octets)
}

pub(crate) fn canonical_signed_info(
    xml: &str,
    signature_id: &str,
    method: Canonicalization,
) -> Result<String, SignatureError> {
    let document = parse(xml)?;
    let signature = element_by_id(&document, signature_id)?;
    canonicalize(child(signature, NAMESPACE, "SignedInfo")?, None, method)
}
