use dian::catalog;
use dian::extensions::Resolution;
use dian::header::{DocumentError, Issuer, Moment};
use dian::notes::{CreditNoteRequest, render_credit_note};
use dian::parties::Company;

fn credit_note(type_document_id: u32, extra: &serde_json::Value) -> CreditNoteRequest {
    let mut request = serde_json::json!({
        "number": 1, "type_document_id": type_document_id, "customer": {"identification_number": "AB1", "name": "A"},
        "legal_monetary_totals": {"line_extension_amount": 0, "tax_exclusive_amount": 0, "tax_inclusive_amount": 0, "payable_amount": 0},
        "credit_note_lines": []
    });
    request
        .as_object_mut()
        .expect("object")
        .extend(extra.as_object().expect("object").clone());
    serde_json::from_value(request).expect("credit note")
}

fn render(request: &CreditNoteRequest) -> Result<String, DocumentError> {
    let company = Company::default();
    let issuer = Issuer {
        company: &company,
        software_id: "id",
        environment: catalog::type_environments().get(2).expect("environment"),
        currency: catalog::type_currencies().get(35).expect("currency"),
        catalog_url: "url",
    };
    render_credit_note(
        request,
        &issuer,
        &Resolution::default(),
        Moment {
            date: "2026-12-11",
            time: "10:00:00",
        },
    )
}

#[test]
fn notes_render_only_their_own_document_types() {
    for unsupported in [1, 5, 999] {
        assert_eq!(
            render(&credit_note(unsupported, &serde_json::json!({}))).err(),
            Some(DocumentError::UnknownDocumentType(unsupported))
        );
    }
}

#[test]
fn unknown_discrepancy_reasons_are_rejected() {
    let request = credit_note(4, &serde_json::json!({"discrepancyresponsecode": 7}));
    assert_eq!(
        render(&request).err(),
        Some(DocumentError::UnknownDiscrepancyResponse(7))
    );
}

#[test]
fn credit_notes_reference_orders_and_additional_documents_and_recompute_the_check_digit() {
    let request = credit_note(
        4,
        &serde_json::json!({
            "order_reference": {"id_order": "OC-1"},
            "additional_document_reference": {"id": "REM-1"},
            "is_eqdoc": true,
            "billing_reference": {"number": "POS1", "uuid": "cude", "issue_date": "2026-12-01"}
        }),
    );
    let xml = render(&request).expect("credit note");
    assert!(xml.contains("<cac:OrderReference><cbc:ID>OC-1</cbc:ID>"));
    assert!(xml.contains(
        "<cac:AdditionalDocumentReference><cbc:ID>REM-1</cbc:ID></cac:AdditionalDocumentReference>"
    ));
    assert!(xml.contains(r#"<cbc:UUID schemeName="CUDE-SHA384">cude</cbc:UUID>"#));
    assert!(xml.contains(r#"schemeID="" schemeName="13">AB1</cbc:CompanyID>"#));
}

#[test]
fn notes_without_billing_reference_omit_it() {
    let xml = render(&credit_note(4, &serde_json::json!({}))).expect("credit note");
    assert!(!xml.contains("cac:BillingReference"));
}
