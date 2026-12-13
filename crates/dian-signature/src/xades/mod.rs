use std::fmt::Write;

use crate::credentials::Credentials;
use crate::xml::escape;
use crate::xmldsig::{digest_method_and_value, fingerprint};

#[cfg(test)]
mod tests;

pub(crate) const SIGNED_PROPERTIES_TYPE: &str = "http://uri.etsi.org/01903#SignedProperties";
const NAMESPACE: &str = "http://uri.etsi.org/01903/v1.3.2#";
const POLICY_IDENTIFIER: &str =
    "https://facturaelectronica.dian.gov.co/politicadefirma/v2/politicadefirmav2.pdf";
const POLICY_DIGEST: &str = "dMoMvtcG5aIzgYo0tIsSQeVJBDnUnfSOfBpxXrmor0Y=";

pub(crate) struct SignatureIds {
    pub(crate) signature: String,
    pub(crate) reference: String,
    pub(crate) key_info: String,
    pub(crate) signed_properties: String,
}

impl SignatureIds {
    pub(crate) fn derive(document: &str) -> Self {
        let signature = format!("xmldsig-{}", fingerprint(document));
        Self {
            reference: format!("{signature}-ref0"),
            key_info: format!("{signature}-keyinfo"),
            signed_properties: format!("{signature}-signedprops"),
            signature,
        }
    }
}

pub(crate) fn object(
    ids: &SignatureIds,
    credentials: &Credentials,
    signing_time: &str,
    claimed_role: &str,
) -> String {
    let signature = &ids.signature;
    let signed_properties = &ids.signed_properties;
    let signing_time = escape(signing_time);
    let certificates = signing_certificates(credentials);
    let policy_hash = digest_method_and_value(POLICY_DIGEST);
    let claimed_role = escape(claimed_role);
    format!(
        "<ds:Object><xades:QualifyingProperties xmlns:xades=\"{NAMESPACE}\" Target=\"#{signature}\">\
         <xades:SignedProperties Id=\"{signed_properties}\"><xades:SignedSignatureProperties>\
         <xades:SigningTime>{signing_time}</xades:SigningTime>\
         <xades:SigningCertificate>{certificates}</xades:SigningCertificate>\
         <xades:SignaturePolicyIdentifier><xades:SignaturePolicyId>\
         <xades:SigPolicyId><xades:Identifier>{POLICY_IDENTIFIER}</xades:Identifier></xades:SigPolicyId>\
         <xades:SigPolicyHash>{policy_hash}</xades:SigPolicyHash>\
         </xades:SignaturePolicyId></xades:SignaturePolicyIdentifier>\
         <xades:SignerRole><xades:ClaimedRoles><xades:ClaimedRole>{claimed_role}</xades:ClaimedRole></xades:ClaimedRoles></xades:SignerRole>\
         </xades:SignedSignatureProperties></xades:SignedProperties></xades:QualifyingProperties></ds:Object>"
    )
}

fn signing_certificates(credentials: &Credentials) -> String {
    credentials
        .chain()
        .iter()
        .fold(String::new(), |mut certificates, certificate| {
            let digest = digest_method_and_value(&certificate.digest);
            let issuer_name = escape(&certificate.issuer_name);
            let serial_number = &certificate.serial_number;
            let _ = write!(
                certificates,
                "<xades:Cert><xades:CertDigest>{digest}</xades:CertDigest><xades:IssuerSerial>\
             <ds:X509IssuerName>{issuer_name}</ds:X509IssuerName>\
             <ds:X509SerialNumber>{serial_number}</ds:X509SerialNumber>\
             </xades:IssuerSerial></xades:Cert>"
            );
            certificates
        })
}
