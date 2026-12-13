use dian::catalog;
use dian::extensions::Resolution;
use dian::header::{DocumentError, Issuer, Moment};
use dian::invoice::{InvoiceOperation, InvoiceRequest, render_invoice};
use dian::notes::{CreditNoteRequest, DebitNoteRequest, render_credit_note, render_debit_note};
use dian::parties::Company;
use serde_json::{Value, json};

const TODAY: Moment = Moment {
    date: "2026-12-11",
    time: "10:00:00",
};
const HEALTH_COLLECTION: &str = concat!(
    "<ext:UBLExtension><ext:ExtensionContent><CustomTagGeneral>",
    "<Name>Responsable</Name><Value>url www.minsalud.gov.co</Value>",
    "<Name>Tipo, identificador:año del acto administrativo</Name><Value>Resolución 0948:2026</Value>",
    "<Interoperabilidad><Group schemeName=\"Sector Salud\"><Collection schemeName=\"Usuario\">",
    "<AdditionalInformation><Name>CODIGO_PRESTADOR</Name><Value>1920304050</Value></AdditionalInformation>",
    "<AdditionalInformation><Name>MODALIDAD_PAGO</Name><Value schemeID=\"04\" schemeName=\"salud_modalidad_pago.gc\">Pago por evento</Value></AdditionalInformation>",
    "<AdditionalInformation><Name>COBERTURA_PLAN_BENEFICIOS</Name><Value schemeID=\"16\" schemeName=\"salud_cobertura.gc\">Plan de beneficios en salud financiado con UPC Contributivo</Value></AdditionalInformation>",
    "<AdditionalInformation><Name>NUMERO_CONTRATO</Name><Value></Value></AdditionalInformation>",
    "<AdditionalInformation><Name>NUMERO_POLIZA</Name><Value></Value></AdditionalInformation>",
    "<AdditionalInformation><Name>FACTURA_SIN_CONTRATO</Name><Value schemeID=\"07\" schemeName=\"salud_facturaSinContrato.gc\">ATENCION A PACIENTES PARTICULARES</Value></AdditionalInformation>",
    "</Collection></Group></Interoperabilidad></CustomTagGeneral></ext:ExtensionContent></ext:UBLExtension>",
);

fn user() -> Value {
    json!({
        "provider_code": "1920304050", "health_type_document_identification_id": 1, "identification_number": "A89008003",
        "health_contracting_payment_method_id": 4, "health_coverage_id": 16, "health_invoice_without_contract_id": 7
    })
}

fn health(operation: &Value, users: &[Value]) -> Value {
    json!({
        "invoice_period_start_date": "2026-12-01", "invoice_period_end_date": "2026-12-10",
        "health_type_operation_id": operation, "users_info": users
    })
}

fn invoice(health_fields: &Value) -> Result<String, DocumentError> {
    let company = Company::default();
    let issuer = Issuer {
        company: &company,
        software_id: "id",
        environment: catalog::type_environments().get(2).expect("environment"),
        currency: catalog::type_currencies().get(35).expect("currency"),
        catalog_url: "url",
    };
    let request: InvoiceRequest = serde_json::from_value(json!({
        "number": 1, "type_document_id": 1, "customer": {"identification_number": "1", "name": "A"},
        "prepaid_payment": {"idpayment": "1", "prepaid_payment_type_id": 1, "paidamount": "3300.00", "receiveddate": "2026-12-05"},
        "prepaid_payments": [{"idpayment": "2", "prepaid_payment_type_id": 2, "paidamount": "5800.00", "receiveddate": "2026-12-06"}],
        "health_fields": health_fields,
        "legal_monetary_totals": {"line_extension_amount": 0, "tax_exclusive_amount": 0, "tax_inclusive_amount": 0, "payable_amount": 0},
        "invoice_lines": []
    }))
    .expect("request");
    render_invoice(
        &request,
        InvoiceOperation::Standard,
        &issuer,
        &Resolution::default(),
        TODAY,
    )
}

fn note_issuer(company: &Company) -> Issuer<'_> {
    Issuer {
        company,
        software_id: "id",
        environment: catalog::type_environments().get(2).expect("environment"),
        currency: catalog::type_currencies().get(35).expect("currency"),
        catalog_url: "url",
    }
}

fn note_request(type_document_id: u32, lines: &str, totals: &str) -> Value {
    let mut request = json!({
        "number": 1, "type_document_id": type_document_id, "customer": {"identification_number": "1", "name": "A"},
        "invoice_period": {"start_date": "2026-01-01", "end_date": "2026-01-31"},
        "health_fields": health(&Value::Null, &[user()]),
    });
    request[totals] = json!({"line_extension_amount": 0, "tax_exclusive_amount": 0, "tax_inclusive_amount": 0, "payable_amount": 0});
    request[lines] = json!([]);
    request
}

#[test]
fn health_invoices_carry_the_collection_between_dian_and_signature_extensions() {
    let xml = invoice(&health(&json!(1), &[user(), user()])).expect("invoice");
    let collection = xml.find(HEALTH_COLLECTION).expect("health collection");
    assert!(
        xml[..collection]
            .ends_with("</sts:DianExtensions></ext:ExtensionContent></ext:UBLExtension>")
    );
    assert!(xml[collection + HEALTH_COLLECTION.len()..].starts_with(
        "<ext:UBLExtension><ext:ExtensionContent/></ext:UBLExtension></ext:UBLExtensions>"
    ));
    assert!(xml.contains("<cbc:CustomizationID>SS-CUFE</cbc:CustomizationID>"));
    assert!(xml.contains("<cbc:LineCountNumeric>0</cbc:LineCountNumeric><cac:InvoicePeriod><cbc:StartDate>2026-12-01</cbc:StartDate><cbc:EndDate>2026-12-10</cbc:EndDate></cac:InvoicePeriod>"));
    assert!(xml.contains("<cac:PrepaidPayment><cbc:ID schemeID=\"01\">1</cbc:ID>"));
    assert!(xml.contains("<cac:PrepaidPayment><cbc:ID schemeID=\"02\">2</cbc:ID>"));
}

#[test]
fn collection_invoices_to_the_patient_omit_the_health_extension() {
    let xml = invoice(&health(&json!(5), &[])).expect("invoice");
    assert!(!xml.contains("CustomTagGeneral"));
    assert!(xml.contains("<cbc:CustomizationID>SS-Recaudo</cbc:CustomizationID>"));
    assert!(xml.contains("<cac:InvoicePeriod>"));
}

#[test]
fn health_invoices_reject_incomplete_or_contradictory_data() {
    let mut other = user();
    other["health_coverage_id"] = json!(17);
    let mut uncovered = user();
    uncovered["health_coverage_id"] = json!(99);
    let mut unpaid = user();
    unpaid["health_contracting_payment_method_id"] = Value::Null;
    let mut unexplained = user();
    unexplained["health_invoice_without_contract_id"] = json!(10);
    let cases = [
        (
            health(&Value::Null, &[user()]),
            DocumentError::Missing("health type operation"),
        ),
        (
            health(&json!(8), &[user()]),
            DocumentError::UnknownEntry("health type operation", 8),
        ),
        (
            health(&json!(1), &[]),
            DocumentError::Missing("health users"),
        ),
        (
            health(&json!(1), &[user(), other]),
            DocumentError::Inconsistent("health users"),
        ),
        (
            health(&json!(1), &[uncovered]),
            DocumentError::UnknownEntry("health coverage", 99),
        ),
        (
            health(&json!(1), &[unpaid]),
            DocumentError::Missing("health contracting payment method"),
        ),
        (
            health(&json!(1), &[unexplained]),
            DocumentError::UnknownEntry("health invoice without contract", 10),
        ),
    ];
    for (fields, error) in cases {
        assert_eq!(invoice(&fields).err(), Some(error));
    }
}

#[test]
fn health_notes_carry_the_collection_and_a_single_health_invoice_period() {
    let company = Company::default();
    let issuer = note_issuer(&company);
    let credit: CreditNoteRequest = serde_json::from_value(note_request(
        4,
        "credit_note_lines",
        "legal_monetary_totals",
    ))
    .expect("credit note");
    let debit: DebitNoteRequest = serde_json::from_value(note_request(
        5,
        "debit_note_lines",
        "requested_monetary_totals",
    ))
    .expect("debit note");
    for xml in [
        render_credit_note(&credit, &issuer, &Resolution::default(), TODAY).expect("credit note"),
        render_debit_note(&debit, &issuer, &Resolution::default(), TODAY).expect("debit note"),
    ] {
        assert!(xml.contains(HEALTH_COLLECTION));
        assert_eq!(xml.matches("<cac:InvoicePeriod>").count(), 1);
        assert!(xml.contains("<cac:InvoicePeriod><cbc:StartDate>2026-12-01</cbc:StartDate>"));
    }
}

#[test]
fn contracted_health_invoices_omit_the_reason_for_billing_without_a_contract() {
    let mut contracted = user();
    contracted["health_invoice_without_contract_id"] = Value::Null;
    contracted["contract_number"] = json!("CT-2026");
    let xml = invoice(&health(&json!(1), &[contracted])).expect("invoice");
    assert!(xml.contains(concat!(
        "<AdditionalInformation><Name>NUMERO_CONTRATO</Name><Value>CT-2026</Value></AdditionalInformation>",
        "<AdditionalInformation><Name>NUMERO_POLIZA</Name><Value></Value></AdditionalInformation></Collection>",
    )));
    assert!(!xml.contains("FACTURA_SIN_CONTRATO"));
}
