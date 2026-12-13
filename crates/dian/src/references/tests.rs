use super::*;

fn render(write: impl FnOnce(&mut XmlWriter)) -> String {
    XmlWriter::document("Root", &[], write)
}

#[test]
fn billing_references_carry_the_referenced_document_type_when_given() {
    let reference = BillingReference {
        number: Text("POS1".into()),
        uuid: Text("abc".into()),
        issue_date: Text("2026-12-01".into()),
        type_document_id: None,
    };
    let xml = render(|root| write_billing_reference(root, &reference, "CUDE-SHA384", Some("20")));
    assert!(xml.contains(r#"<cbc:UUID schemeName="CUDE-SHA384">abc</cbc:UUID><cbc:IssueDate>2026-12-01</cbc:IssueDate><cbc:DocumentTypeCode>20</cbc:DocumentTypeCode>"#));
}

#[test]
fn discrepancies_resolve_their_description_from_the_catalog() {
    let discrepancy = Discrepancy::resolve(
        Identifier(2),
        catalog::debit_note_discrepancy_responses(),
        None,
    )
    .expect("known reason");
    let xml = render(|root| write_discrepancy_response(root, &discrepancy));
    assert!(xml.contains("<cac:DiscrepancyResponse><cbc:ResponseCode>2</cbc:ResponseCode><cbc:Description>Gastos por cobrar</cbc:Description>"));
    let unknown = Discrepancy::resolve(
        Identifier(9),
        catalog::credit_note_discrepancy_responses_sd(),
        None,
    );
    assert_eq!(
        unknown.err(),
        Some(DocumentError::UnknownDiscrepancyResponse(9))
    );
}

#[test]
fn additional_document_references_omit_a_missing_identifier() {
    let reference = AdditionalDocumentReference {
        id: None,
        date: Some(Text("2026-12-01".into())),
        type_document_id: None,
    };
    let xml = render(|root| write_additional_document_reference(root, &reference));
    assert!(xml.contains("<cac:AdditionalDocumentReference><cbc:IssueDate>2026-12-01</cbc:IssueDate></cac:AdditionalDocumentReference>"));
}

#[test]
fn additional_document_references_name_their_document_and_type() {
    let reference = AdditionalDocumentReference {
        id: Some(Text("ORD-1".into())),
        date: None,
        type_document_id: Some(Identifier(1)),
    };
    let xml = render(|root| write_additional_document_reference(root, &reference));
    assert!(xml.contains("<cac:AdditionalDocumentReference><cbc:ID>ORD-1</cbc:ID><cbc:DocumentTypeCode>01</cbc:DocumentTypeCode></cac:AdditionalDocumentReference>"));
}

#[test]
fn discrepancies_name_the_corrected_document_when_given() {
    let corrected = BillingReference {
        number: Text("SETP990000101".into()),
        uuid: Text("abc".into()),
        issue_date: Text("2026-12-01".into()),
        type_document_id: None,
    };
    let discrepancy = Discrepancy::resolve(
        Identifier(2),
        catalog::debit_note_discrepancy_responses(),
        Some(&corrected),
    )
    .expect("known reason");
    let xml = render(|root| write_discrepancy_response(root, &discrepancy));
    assert!(xml.contains("<cac:DiscrepancyResponse><cbc:ReferenceID>SETP990000101</cbc:ReferenceID><cbc:ResponseCode>2</cbc:ResponseCode>"));
}
