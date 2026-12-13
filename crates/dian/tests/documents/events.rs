use dian::catalog;
use dian::events::{EventRequest, ReceivedInvoice, render_event};
use dian::header::{DocumentError, Issuer, Moment};
use dian::parties::Company;

const CAC: &str = "urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2";
const CBC: &str = "urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2";

const RESPONSE: &str = "<ApplicationResponse></ApplicationResponse>";

fn invoice(body: &str) -> String {
    format!(
        r#"<Invoice xmlns="urn:oasis:names:specification:ubl:schema:xsd:Invoice-2" xmlns:cac="{CAC}" xmlns:cbc="{CBC}">{body}</Invoice>"#
    )
}

fn attached(contents: &[&str]) -> String {
    let descriptions = contents
        .iter()
        .map(|content| ["<Description><![CDATA[", content, "]]></Description>"].concat())
        .collect::<String>();
    format!("<AttachedDocument>{descriptions}</AttachedDocument>")
}

const UNPREFIXED: &str = r#"<cbc:ID>77</cbc:ID><cbc:UUID>cufe</cbc:UUID><cbc:InvoiceTypeCode>01</cbc:InvoiceTypeCode>
    <cac:AccountingSupplierParty><cbc:AdditionalAccountID>2</cbc:AdditionalAccountID><cac:Party><cac:PartyTaxScheme>
    <cbc:RegistrationName>VENDEDOR</cbc:RegistrationName><cbc:CompanyID>AB12</cbc:CompanyID><cbc:TaxLevelCode listName="No">R-99-PN</cbc:TaxLevelCode>
    </cac:PartyTaxScheme></cac:Party></cac:AccountingSupplierParty>
    <cac:AccountingCustomerParty><cac:Party><cac:PartyTaxScheme><cbc:RegistrationName>COMPRADOR</cbc:RegistrationName>
    <cbc:CompanyID>900123456</cbc:CompanyID></cac:PartyTaxScheme></cac:Party></cac:AccountingCustomerParty>"#;

fn read(contents: &[&str]) -> Result<ReceivedInvoice, DocumentError> {
    ReceivedInvoice::from_attached_document(&attached(contents))
}

#[test]
fn unprefixed_invoices_are_numbered_by_their_id_and_default_the_regime() {
    let received = read(&[RESPONSE, &invoice(UNPREFIXED)]).expect("received invoice");
    assert_eq!(
        (
            received.number.as_str(),
            received.supplier_organization,
            received.supplier_regime
        ),
        ("77", "2", "48")
    );
    assert_eq!(received.customer_name, "COMPRADOR");
}

#[test]
fn attached_documents_must_embed_an_invoice_and_its_application_response() {
    assert!(matches!(
        ReceivedInvoice::from_attached_document("<AttachedDocument>"),
        Err(DocumentError::Malformed(_))
    ));
    assert_eq!(
        ReceivedInvoice::from_attached_document("<Invoice/>").err(),
        Some(DocumentError::Missing("AttachedDocument"))
    );
    assert_eq!(
        read(&[&invoice(UNPREFIXED)]).err(),
        Some(DocumentError::Missing("ApplicationResponse"))
    );
    assert_eq!(
        read(&[RESPONSE]).err(),
        Some(DocumentError::Missing("Invoice"))
    );
    assert!(matches!(
        read(&[RESPONSE, "<Invoice><broken></Invoice>"]),
        Err(DocumentError::Malformed(_))
    ));
}

#[test]
fn embedded_invoices_must_carry_the_referenced_data() {
    let unknown_organization = UNPREFIXED.replace(
        ">2</cbc:AdditionalAccountID>",
        ">9</cbc:AdditionalAccountID>",
    );
    assert_eq!(
        read(&[RESPONSE, &invoice(&unknown_organization)]).err(),
        Some(DocumentError::Missing("cbc:AdditionalAccountID"))
    );
    let without_uuid = UNPREFIXED.replace("<cbc:UUID>cufe</cbc:UUID>", "");
    assert_eq!(
        read(&[RESPONSE, &invoice(&without_uuid)]).err(),
        Some(DocumentError::Missing("cbc:UUID"))
    );
}

#[test]
fn events_reject_unknown_codes_and_suffix_resent_identifiers() {
    let received = read(&[RESPONSE, &invoice(UNPREFIXED)]).expect("received invoice");
    let company = Company::default();
    let issuer = Issuer {
        company: &company,
        software_id: "id",
        environment: catalog::type_environments().get(2).expect("environment"),
        currency: catalog::type_currencies().get(35).expect("currency"),
        catalog_url: "url",
    };
    let today = Moment {
        date: "2026-12-11",
        time: "10:00:07",
    };
    let request = |json: &str| serde_json::from_str::<EventRequest>(json).expect("event request");
    let render = |json: &str| render_event(&request(json), &received, &issuer, today);
    assert_eq!(
        render(r#"{"event_id": 99}"#).err(),
        Some(DocumentError::UnknownEvent(99))
    );
    assert_eq!(
        render(r#"{"event_id": 2, "type_rejection_id": 99}"#).err(),
        Some(DocumentError::UnknownRejection(99))
    );
    let resent = render(r#"{"event_id": 1, "resend_consecutive": true}"#).expect("event");
    assert!(resent.contains("<cbc:ID>AB1277030-7</cbc:ID>"));
    assert!(
        resent.contains(r#"schemeID="" schemeName="13" schemeVersionID="2">AB12</cbc:CompanyID>"#)
    );
}
