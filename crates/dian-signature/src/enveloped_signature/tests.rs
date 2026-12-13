use super::signed_info;
use crate::xades::SignatureIds;

#[test]
fn signed_info_references_document_key_info_and_signed_properties() {
    let ids = SignatureIds {
        signature: "sig".to_owned(),
        reference: "sig-ref0".to_owned(),
        key_info: "sig-keyinfo".to_owned(),
        signed_properties: "sig-signedprops".to_owned(),
    };
    assert_eq!(
        signed_info(&ids, ["RG9j", "S2V5", "UHJv"]),
        "<ds:SignedInfo>\
         <ds:CanonicalizationMethod Algorithm=\"http://www.w3.org/TR/2001/REC-xml-c14n-20010315\"/>\
         <ds:SignatureMethod Algorithm=\"http://www.w3.org/2001/04/xmldsig-more#rsa-sha256\"/>\
         <ds:Reference Id=\"sig-ref0\" URI=\"\"><ds:Transforms>\
         <ds:Transform Algorithm=\"http://www.w3.org/2000/09/xmldsig#enveloped-signature\"/></ds:Transforms>\
         <ds:DigestMethod Algorithm=\"http://www.w3.org/2001/04/xmlenc#sha256\"/><ds:DigestValue>RG9j</ds:DigestValue>\
         </ds:Reference>\
         <ds:Reference URI=\"#sig-keyinfo\">\
         <ds:DigestMethod Algorithm=\"http://www.w3.org/2001/04/xmlenc#sha256\"/><ds:DigestValue>S2V5</ds:DigestValue>\
         </ds:Reference>\
         <ds:Reference Type=\"http://uri.etsi.org/01903#SignedProperties\" URI=\"#sig-signedprops\">\
         <ds:DigestMethod Algorithm=\"http://www.w3.org/2001/04/xmlenc#sha256\"/><ds:DigestValue>UHJv</ds:DigestValue>\
         </ds:Reference></ds:SignedInfo>"
    );
}
