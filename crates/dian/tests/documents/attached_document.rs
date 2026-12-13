use dian::attached_document::{Container, render_attached_document};
use dian::catalog;
use dian::header::{DocumentError, Issuer, Moment};
use dian::parties::Company;

const DOCUMENT: &str = r#"<Invoice xmlns:cbc="urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2"><cbc:ID>FE1</cbc:ID></Invoice>"#;

fn render(document: &str, application_response: &str) -> Result<String, DocumentError> {
    let company = Company::default();
    let issuer = Issuer {
        company: &company,
        software_id: "id",
        environment: catalog::type_environments().get(2).expect("environment"),
        currency: catalog::type_currencies().get(35).expect("currency"),
        catalog_url: "url",
    };
    let container = Container {
        document,
        application_response,
        code: "cufe",
    };
    render_attached_document(
        &container,
        &issuer,
        None,
        Moment {
            date: "2026-12-11",
            time: "10:00:00",
        },
    )
}

#[test]
fn containers_without_receiver_omit_the_receiver_party() {
    let xml = render(DOCUMENT, "<ApplicationResponse/>").expect("attached document");
    assert!(!xml.contains("ReceiverParty"));
    assert!(xml.contains("<cbc:ParentDocumentID>FE1</cbc:ParentDocumentID>"));
    assert!(xml.contains("<cbc:Description><![CDATA[<ApplicationResponse/>]]></cbc:Description>"));
}

#[test]
fn malformed_or_unnumbered_documents_are_rejected() {
    assert!(matches!(
        render("<Invoice>", "<ApplicationResponse/>"),
        Err(DocumentError::Malformed(_))
    ));
    assert!(matches!(
        render(DOCUMENT, "<ApplicationResponse>"),
        Err(DocumentError::Malformed(_))
    ));
    assert_eq!(
        render("<Invoice/>", "<ApplicationResponse/>").err(),
        Some(DocumentError::Missing("cbc:ID"))
    );
}

#[test]
fn validation_date_and_time_come_from_the_dian_application_response() {
    let response = r#"<ApplicationResponse xmlns:cbc="urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2"><cbc:IssueDate>2026-12-11</cbc:IssueDate><cbc:IssueTime>10:16:00-05:00</cbc:IssueTime></ApplicationResponse>"#;
    let xml = render(DOCUMENT, response).expect("attached document");
    assert!(xml.contains("<cbc:ValidationDate>2026-12-11</cbc:ValidationDate><cbc:ValidationTime>10:16:00-05:00</cbc:ValidationTime>"));
}
