use super::{SignatureIds, object};
use crate::credentials::Credentials;

#[test]
fn ids_follow_the_dian_naming_and_derive_from_the_document() {
    let ids = SignatureIds::derive("");
    assert_eq!(
        ids.signature,
        "xmldsig-e3b0c442-98fc-1c14-9afb-f4c8996fb924"
    );
    assert_eq!(
        ids.reference,
        "xmldsig-e3b0c442-98fc-1c14-9afb-f4c8996fb924-ref0"
    );
    assert_eq!(
        ids.key_info,
        "xmldsig-e3b0c442-98fc-1c14-9afb-f4c8996fb924-keyinfo"
    );
    assert_eq!(
        ids.signed_properties,
        "xmldsig-e3b0c442-98fc-1c14-9afb-f4c8996fb924-signedprops"
    );
}

#[test]
fn qualifying_properties_carry_time_chain_policy_and_role() {
    let keystore = dian_test_credentials::modern();
    let credentials = Credentials::from_pkcs12(&keystore.pkcs12, &keystore.password)
        .expect("modern keystore opens");
    let issuer = "EMAIL=raiz@pruebas.example,1.3.6.1.4.1.23267.2.3=#0c09393030313233343536,CN=AC Raíz de Pruebas,\
                  OU=NIT 900123456-7,O=Pruebas\\, Certificación &amp; Firma S.A.,L=Bogotá D.C.,ST=Distrito Capital,C=CO";
    let expected = format!(
        "<ds:Object><xades:QualifyingProperties xmlns:xades=\"http://uri.etsi.org/01903/v1.3.2#\" Target=\"#sig\">\
         <xades:SignedProperties Id=\"sig-signedprops\"><xades:SignedSignatureProperties>\
         <xades:SigningTime>2026-12-11T10:20:30.123-05:00</xades:SigningTime>\
         <xades:SigningCertificate>\
         <xades:Cert><xades:CertDigest><ds:DigestMethod Algorithm=\"http://www.w3.org/2001/04/xmlenc#sha256\"/>\
         <ds:DigestValue>LzIybC7BdIfA16CKET0fZSFXDEjHBFNXSVTpQMAH1rY=</ds:DigestValue></xades:CertDigest>\
         <xades:IssuerSerial><ds:X509IssuerName>{issuer}</ds:X509IssuerName>\
         <ds:X509SerialNumber>207765744360164193575767489385585484211</ds:X509SerialNumber></xades:IssuerSerial></xades:Cert>\
         <xades:Cert><xades:CertDigest><ds:DigestMethod Algorithm=\"http://www.w3.org/2001/04/xmlenc#sha256\"/>\
         <ds:DigestValue>FLUskIWxA88jlRXU4PqFWF/juDbgQH2dKWxSWcIEBHU=</ds:DigestValue></xades:CertDigest>\
         <xades:IssuerSerial><ds:X509IssuerName>{issuer}</ds:X509IssuerName>\
         <ds:X509SerialNumber>1</ds:X509SerialNumber></xades:IssuerSerial></xades:Cert>\
         </xades:SigningCertificate>\
         <xades:SignaturePolicyIdentifier><xades:SignaturePolicyId><xades:SigPolicyId>\
         <xades:Identifier>https://facturaelectronica.dian.gov.co/politicadefirma/v2/politicadefirmav2.pdf</xades:Identifier>\
         </xades:SigPolicyId><xades:SigPolicyHash><ds:DigestMethod Algorithm=\"http://www.w3.org/2001/04/xmlenc#sha256\"/>\
         <ds:DigestValue>dMoMvtcG5aIzgYo0tIsSQeVJBDnUnfSOfBpxXrmor0Y=</ds:DigestValue></xades:SigPolicyHash>\
         </xades:SignaturePolicyId></xades:SignaturePolicyIdentifier>\
         <xades:SignerRole><xades:ClaimedRoles><xades:ClaimedRole>third &amp; party</xades:ClaimedRole></xades:ClaimedRoles></xades:SignerRole>\
         </xades:SignedSignatureProperties></xades:SignedProperties></xades:QualifyingProperties></ds:Object>"
    );
    let ids = SignatureIds {
        signature: "sig".to_owned(),
        reference: "sig-ref0".to_owned(),
        key_info: "sig-keyinfo".to_owned(),
        signed_properties: "sig-signedprops".to_owned(),
    };
    assert_eq!(
        object(
            &ids,
            &credentials,
            "2026-12-11T10:20:30.123-05:00",
            "third & party"
        ),
        expected
    );
}
