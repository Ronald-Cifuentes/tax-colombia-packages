use dian::extensions::{DianExtensions, Resolution, write_extensions};
use dian::parties::Company;
use dian::ubl::XmlWriter;

#[test]
fn providers_without_nit_or_citizenship_card_name_their_identification_scheme() {
    let provider = Company {
        identification_number: "AB123".into(),
        type_document_identification_id: 7,
        ..Company::default()
    }
    .party();
    let extensions = DianExtensions {
        resolution: None,
        provider: &provider,
        software_id: "id",
        qr_code: "qr",
        supplement: None,
    };
    let xml = XmlWriter::document("Root", &[], |root| write_extensions(root, &extensions));
    assert!(xml.contains(r#"schemeAgencyName="CO, DIAN (Dirección de Impuestos y Aduanas Nacionales)" schemeName="41">AB123</sts:ProviderID>"#));
    assert!(!xml.contains("sts:InvoiceControl"));
}

#[test]
fn authorized_ranges_without_a_prefix_omit_it() {
    let provider = Company::default().party();
    let resolution = Resolution {
        type_document_id: 1,
        resolution: Some("18760000001".into()),
        from: 1,
        to: 5000,
        ..Resolution::default()
    };
    let extensions = DianExtensions {
        resolution: Some(&resolution),
        provider: &provider,
        software_id: "id",
        qr_code: "qr",
        supplement: None,
    };
    let xml = XmlWriter::document("Root", &[], |root| write_extensions(root, &extensions));
    assert!(xml.contains(
        "<sts:AuthorizedInvoices><sts:From>1</sts:From><sts:To>5000</sts:To></sts:AuthorizedInvoices>"
    ));
}
