use roxmltree::{Document, Node};
use sha2::{Digest, Sha256};

use crate::canonicalization::{Canonicalization, canonicalize};
use crate::credentials::{Credentials, verify_signature};
use crate::signature_error::SignatureError;
use crate::xades::{self, SIGNED_PROPERTIES_TYPE, SignatureIds};
use crate::xml::{append_child, attribute, child, element_by_id, parse};
use crate::xmldsig::{
    ENVELOPED_SIGNATURE_TRANSFORM, INCLUSIVE_CANONICALIZATION, NAMESPACE, RSA_SHA256, SHA256,
    canonical_signed_info, decode_base64, digest, digest_method_and_value,
};

#[cfg(test)]
mod tests;

const INCLUSIVE: Canonicalization = Canonicalization::Inclusive;
const EXTENSION_COMPONENTS_NAMESPACE: &str =
    "urn:oasis:names:specification:ubl:schema:xsd:CommonExtensionComponents-2";

pub struct EnvelopedSignature<'a> {
    pub credentials: &'a Credentials,
    pub extension_content_position: usize,
    pub signing_time: &'a str,
    pub claimed_role: &'a str,
}

pub fn sign_document(xml: &str, signature: &EnvelopedSignature) -> Result<String, SignatureError> {
    let document = parse(xml)?;
    let extension_content = document
        .descendants()
        .filter(|node| node.has_tag_name((EXTENSION_COMPONENTS_NAMESPACE, "ExtensionContent")))
        .nth(signature.extension_content_position)
        .ok_or(SignatureError::MissingElement("ExtensionContent"))?;
    let ids = SignatureIds::derive(xml);
    let key_info = format!(
        "<ds:KeyInfo Id=\"{}\"><ds:X509Data><ds:X509Certificate>{}</ds:X509Certificate></ds:X509Data></ds:KeyInfo>",
        ids.key_info,
        signature.credentials.certificate_base64()
    );
    let object = xades::object(
        &ids,
        signature.credentials,
        signature.signing_time,
        signature.claimed_role,
    );
    let assemble = |signed_info: &str, signature_value: &str| {
        let element = format!(
            "<ds:Signature xmlns:ds=\"{NAMESPACE}\" Id=\"{}\">{signed_info}<ds:SignatureValue>{signature_value}</ds:SignatureValue>{key_info}{object}</ds:Signature>",
            ids.signature
        );
        append_child(extension_content, &element)
    };
    let draft_xml = assemble(&signed_info(&ids, ["", "", ""]), "");
    let draft = parse(&draft_xml)?;
    let digests = [
        canonical_digest(draft.root(), Some(element_by_id(&draft, &ids.signature)?))?,
        canonical_digest(element_by_id(&draft, &ids.key_info)?, None)?,
        canonical_digest(element_by_id(&draft, &ids.signed_properties)?, None)?,
    ];
    let complete_signed_info = signed_info(&ids, digests.each_ref().map(String::as_str));
    let unsigned_xml = assemble(&complete_signed_info, "");
    let canonical = canonical_signed_info(&unsigned_xml, &ids.signature, INCLUSIVE)?;
    let signature_value = signature.credentials.sign(canonical.as_bytes())?;
    Ok(assemble(&complete_signed_info, &signature_value))
}

pub fn verify_document(xml: &str) -> Result<(), SignatureError> {
    let document = parse(xml)?;
    let signature = document
        .descendants()
        .find(|node| node.has_tag_name((NAMESPACE, "Signature")))
        .ok_or(SignatureError::MissingElement("Signature"))?;
    let signed_info = child(signature, NAMESPACE, "SignedInfo")?;
    require_algorithm(
        child(signed_info, NAMESPACE, "CanonicalizationMethod")?,
        INCLUSIVE_CANONICALIZATION,
    )?;
    require_algorithm(
        child(signed_info, NAMESPACE, "SignatureMethod")?,
        RSA_SHA256,
    )?;
    for reference in signed_info
        .children()
        .filter(|node| node.has_tag_name((NAMESPACE, "Reference")))
    {
        verify_reference(&document, signature, reference)?;
    }
    let x509_data = child(
        child(signature, NAMESPACE, "KeyInfo")?,
        NAMESPACE,
        "X509Data",
    )?;
    let certificate = base64_child(x509_data, "X509Certificate")?;
    let signature_value = base64_child(signature, "SignatureValue")?;
    let canonical_signed_info = canonicalize(signed_info, None, INCLUSIVE)?;
    verify_signature(
        &certificate,
        canonical_signed_info.as_bytes(),
        &signature_value,
    )
}

fn signed_info(ids: &SignatureIds, digests: [&str; 3]) -> String {
    let [document, key_info, signed_properties] = digests.map(digest_method_and_value);
    format!(
        "<ds:SignedInfo><ds:CanonicalizationMethod Algorithm=\"{INCLUSIVE_CANONICALIZATION}\"/>\
         <ds:SignatureMethod Algorithm=\"{RSA_SHA256}\"/>\
         <ds:Reference Id=\"{}\" URI=\"\"><ds:Transforms><ds:Transform Algorithm=\"{ENVELOPED_SIGNATURE_TRANSFORM}\"/></ds:Transforms>{document}</ds:Reference>\
         <ds:Reference URI=\"#{}\">{key_info}</ds:Reference>\
         <ds:Reference Type=\"{SIGNED_PROPERTIES_TYPE}\" URI=\"#{}\">{signed_properties}</ds:Reference></ds:SignedInfo>",
        ids.reference, ids.key_info, ids.signed_properties
    )
}

fn canonical_digest(apex: Node, omitted: Option<Node>) -> Result<String, SignatureError> {
    Ok(digest(canonicalize(apex, omitted, INCLUSIVE)?.as_bytes()))
}

fn verify_reference(
    document: &Document,
    signature: Node,
    reference: Node,
) -> Result<(), SignatureError> {
    let uri = attribute(reference, "URI")?;
    let mut omitted = None;
    for transform in reference
        .descendants()
        .filter(|node| node.has_tag_name((NAMESPACE, "Transform")))
    {
        require_algorithm(transform, ENVELOPED_SIGNATURE_TRANSFORM)?;
        omitted = Some(signature);
    }
    require_algorithm(child(reference, NAMESPACE, "DigestMethod")?, SHA256)?;
    let target = match uri.strip_prefix('#') {
        Some(id) => element_by_id(document, id)?,
        None if uri.is_empty() => document.root(),
        None => return Err(SignatureError::UnresolvedReference(uri.to_owned())),
    };
    let expected = base64_child(reference, "DigestValue")?;
    let canonical = canonicalize(target, omitted, INCLUSIVE)?;
    if Sha256::digest(canonical.as_bytes()).as_slice() == expected.as_slice() {
        Ok(())
    } else {
        Err(SignatureError::DigestMismatch(uri.to_owned()))
    }
}

fn require_algorithm(element: Node, expected: &str) -> Result<(), SignatureError> {
    let algorithm = attribute(element, "Algorithm")?;
    if algorithm == expected {
        Ok(())
    } else {
        Err(SignatureError::UnsupportedAlgorithm(algorithm.to_owned()))
    }
}

fn base64_child(parent: Node, name: &'static str) -> Result<Vec<u8>, SignatureError> {
    decode_base64(
        child(parent, NAMESPACE, name)?.text().unwrap_or_default(),
        name,
    )
}
