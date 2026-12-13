mod support;

use dian_pdf::printable_document::PrintableDocument;
use dian_wasm::Failure;
use dian_wasm::documents::{attached_document, invoice};
use dian_wasm::graphic_representation::{
    credit_note_pdf, debit_note_pdf, event_pdf, invoice_pdf, payroll_adjustment_pdf, payroll_pdf,
    pdf,
};
use dian_wasm::signature::sign_document;
use serde_json::{Value, json};

const LOGO: &[u8] = include_bytes!("fixtures/logo.png");

type Printer =
    fn(&str, Option<Vec<u8>>, Option<Vec<u8>>, Option<Vec<u8>>) -> Result<Vec<u8>, Failure>;

fn stamped() -> Value {
    json!({ "xml": "", "code": "af8eaffc", "qr": "https://catalogo-vpfe-hab.dian.gov.co/document/searchqr?documentkey=af8eaffc" })
}

fn printing(document: &str) -> Value {
    let fixture = support::fixture();
    json!({
        "company": fixture["issuer"]["company"],
        "resolution": fixture["printing"]["resolution"],
        "stamped": stamped(),
        "today": fixture["today"],
        "template": fixture["printing"]["template"],
        "representation": fixture["printing"]["representation"],
        "request": fixture[document]["request"],
    })
}

fn payroll_printing(document: &str) -> Value {
    let fixture = support::fixture();
    json!({
        "company": fixture["issuer"]["company"],
        "stamped": stamped(),
        "time": fixture["payroll"]["time"],
        "software_id": fixture["issuer"]["software_id"],
        "request": fixture[document]["request"],
    })
}

fn event_printing() -> Value {
    let fixture = support::fixture();
    let mut signing = fixture["signature"].clone();
    signing["xml"] = invoice(&support::rendering("invoice").to_string())
        .expect("invoice")
        .into();
    let signed = sign_document(
        &signing.to_string(),
        &dian_test_credentials::modern().pkcs12,
    )
    .expect("signed invoice");
    let attachment = json!({ "issuer": fixture["issuer"], "today": fixture["today"], "document": signed, "application_response": fixture["application_response"], "code": "af8eaffc" });
    let mut input = printing("event");
    input["request"] = fixture["radian_event"].clone();
    input["attached_document"] = attached_document(&attachment.to_string())
        .expect("attached document")
        .into();
    input
}

fn printed(printer: Printer, input: &Value) -> Vec<u8> {
    let bytes = printer(
        &input.to_string(),
        Some(LOGO.to_vec()),
        Some(LOGO.to_vec()),
        Some(LOGO.to_vec()),
    )
    .expect("printed document");
    assert!(bytes.starts_with(b"%PDF-"));
    bytes
}

#[test]
fn printable_documents_are_typeset_by_the_engine() {
    let document = json!({ "kind": "invoice", "resolution": {} });
    let printable: PrintableDocument =
        serde_json::from_value(document.clone()).expect("printable document");
    let engine = dian_pdf::render(&printable).expect("typeset document");
    assert_eq!(pdf(&document.to_string(), None, None, None), Ok(engine));
}

#[test]
fn images_reach_the_typesetter() {
    let input = printing("invoice");
    let plain = invoice_pdf(&input.to_string(), None, None, None).expect("plain invoice");
    assert_ne!(printed(invoice_pdf, &input), plain);
}

#[test]
fn every_request_level_document_is_printed() {
    let documents: [(Printer, Value); 6] = [
        (invoice_pdf, printing("invoice")),
        (invoice_pdf, printing("point_of_sale")),
        (credit_note_pdf, printing("credit_note")),
        (debit_note_pdf, printing("debit_note")),
        (payroll_pdf, payroll_printing("payroll")),
        (
            payroll_adjustment_pdf,
            payroll_printing("payroll_adjustment"),
        ),
    ];
    for (printer, input) in documents {
        printed(printer, &input);
    }
    printed(event_pdf, &event_printing());
}

#[test]
fn printing_errors_are_reported() {
    let malformed = Err(Failure(
        "EOF while parsing an object at line 1 column 1".to_owned(),
    ));
    let printers: [Printer; 7] = [
        pdf,
        invoice_pdf,
        credit_note_pdf,
        debit_note_pdf,
        event_pdf,
        payroll_pdf,
        payroll_adjustment_pdf,
    ];
    for printer in printers {
        assert_eq!(printer("{", None, None, None), malformed);
    }
    let unencodable = json!({ "qr_text": "x".repeat(10_000) });
    assert!(
        pdf(&unencodable.to_string(), None, None, None)
            .expect_err("QR text too long")
            .0
            .starts_with("the QR text cannot be encoded")
    );
    let mut orphan = event_printing();
    orphan["attached_document"] = "<Invoice/>".into();
    assert_eq!(
        event_pdf(&orphan.to_string(), None, None, None),
        Err(Failure("the document has no AttachedDocument".to_owned()))
    );
}
