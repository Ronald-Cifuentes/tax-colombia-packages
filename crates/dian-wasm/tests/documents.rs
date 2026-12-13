mod support;

use dian_wasm::Failure;
use dian_wasm::documents::{
    aiu_invoice, attached_document, credit_note, debit_note, event, invoice, mandate_invoice, rips,
    transport_invoice,
};
use dian_wasm::signature::sign_document;
use serde_json::{Value, json};

type Renderer = fn(&str) -> Result<String, Failure>;

#[test]
fn invoice_carries_the_issuer_the_resolution_and_the_environment() {
    let xml = invoice(&support::rendering("invoice").to_string()).expect("rendered invoice");
    assert!(xml.starts_with("<?xml"));
    assert!(xml.contains("<cbc:ID>SETP990000001</cbc:ID>"));
    assert!(xml.contains("<cbc:ProfileExecutionID>2</cbc:ProfileExecutionID>"));
    assert!(xml.contains(">a3b1c2d4-0000-4000-8000-000000000001</sts:SoftwareID>"));
    assert!(xml.contains(
        ">https://catalogo-vpfe-hab.dian.gov.co/document/searchqr?documentkey=-----CUFECUDE-----<"
    ));
    assert!(xml.contains(">900123456</cbc:CompanyID>"));
}

#[test]
fn each_invoice_operation_has_its_default_customization() {
    let input = support::rendering("invoice").to_string();
    let renderers: [(Renderer, &str); 4] = [
        (invoice, "10"),
        (aiu_invoice, "09"),
        (mandate_invoice, "11"),
        (transport_invoice, "12"),
    ];
    for (render, customization) in renderers {
        let xml = render(&input).expect("rendered invoice");
        assert!(xml.contains(&format!(
            "<cbc:CustomizationID>{customization}</cbc:CustomizationID>"
        )));
    }
}

#[test]
fn every_document_type_of_the_invoice_renderer_is_reachable() {
    for type_document_id in [1, 2, 3, 11, 12, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24] {
        let mut input = support::rendering("point_of_sale");
        input["request"]["type_document_id"] = type_document_id.into();
        input["resolution"]["type_document_id"] = type_document_id.into();
        let code = dian::catalog::type_documents()
            .get(type_document_id)
            .expect("document type")
            .code;
        let xml = invoice(&input.to_string()).expect("rendered document");
        assert!(xml.contains(&format!(
            "<cbc:InvoiceTypeCode>{code}</cbc:InvoiceTypeCode>"
        )));
    }
    let point_of_sale =
        invoice(&support::rendering("point_of_sale").to_string()).expect("POS ticket");
    assert!(
        point_of_sale
            .contains("<cbc:ProfileID>DIAN 2.1: Documento Equivalente POS</cbc:ProfileID>")
    );
}

#[test]
fn every_note_type_is_reachable() {
    let notes: [(Renderer, &str, &[u32]); 2] = [
        (credit_note, "credit_note", &[4, 13, 26]),
        (debit_note, "debit_note", &[5, 25]),
    ];
    for (render, document, types) in notes {
        for type_document_id in types {
            let mut input = support::rendering(document);
            input["request"]["type_document_id"] = (*type_document_id).into();
            assert!(
                render(&input.to_string()).is_ok(),
                "{document} {type_document_id}"
            );
        }
    }
}

#[test]
fn credit_and_debit_notes_are_rendered() {
    let credit =
        credit_note(&support::rendering("credit_note").to_string()).expect("rendered credit note");
    assert!(credit.contains("<CreditNote "));
    assert!(credit.contains("<cbc:ID>NC1</cbc:ID>"));
    let debit =
        debit_note(&support::rendering("debit_note").to_string()).expect("rendered debit note");
    assert!(debit.contains("<DebitNote "));
    assert!(debit.contains("<cbc:ID>ND1</cbc:ID>"));
}

#[test]
fn malformed_input_is_reported() {
    assert_eq!(
        invoice("{}"),
        Err(Failure(
            "missing field `issuer` at line 1 column 2".to_owned()
        ))
    );
}

#[test]
fn unknown_catalog_identifiers_are_reported() {
    let mut input = support::rendering("invoice");
    input["issuer"]["type_currency_id"] = 0.into();
    assert_eq!(
        invoice(&input.to_string()),
        Err(Failure("unknown type_currency_id 0".to_owned()))
    );
    input["issuer"]["type_environment_id"] = 9.into();
    assert_eq!(
        invoice(&input.to_string()),
        Err(Failure("unknown type_environment_id 9".to_owned()))
    );
}

#[test]
fn engine_errors_are_reported() {
    let mut input = support::rendering("invoice");
    input["request"]["type_document_id"] = 99.into();
    assert_eq!(
        invoice(&input.to_string()),
        Err(Failure(
            "The API does not support the type of document '99'".to_owned()
        ))
    );
}

fn signed_invoice() -> String {
    let fixture = support::fixture();
    let xml = invoice(&support::rendering("invoice").to_string()).expect("rendered invoice");
    let mut signing = fixture["signature"].clone();
    signing["xml"] = xml.into();
    sign_document(
        &signing.to_string(),
        &dian_test_credentials::modern().pkcs12,
    )
    .expect("signed invoice")
}

fn attachment(receiver: &Value) -> Value {
    let fixture = support::fixture();
    json!({
        "issuer": fixture["issuer"],
        "today": fixture["today"],
        "document": signed_invoice(),
        "application_response": fixture["application_response"],
        "code": "af8eaffc",
        "receiver": receiver,
    })
}

#[test]
fn attached_document_wraps_the_signed_invoice_and_its_validation() {
    let customer = support::fixture()["invoice"]["request"]["customer"].clone();
    let xml = attached_document(&attachment(&customer).to_string()).expect("attached document");
    assert!(xml.contains("<AttachedDocument "));
    assert!(xml.contains("<cbc:ID>af8eaffc</cbc:ID>"));
    assert!(xml.contains("CLIENTE DEMO S.A.S."));
    assert!(
        attached_document(&attachment(&Value::Null).to_string())
            .expect("attached document without receiver")
            .contains("<AttachedDocument ")
    );
}

#[test]
fn events_and_radian_events_are_rendered_from_an_attached_document() {
    let fixture = support::fixture();
    let attached =
        attached_document(&attachment(&Value::Null).to_string()).expect("attached document");
    let render = |request: &Value| {
        let input = json!({ "issuer": fixture["issuer"], "today": fixture["today"], "request": request, "attached_document": attached });
        event(&input.to_string()).expect("rendered event")
    };
    for event_id in 1..=7 {
        let code = dian::catalog::events().get(event_id).expect("event").code;
        assert!(
            render(&json!({ "event_id": event_id }))
                .contains(&format!(">{code}</cbc:ResponseCode>"))
        );
    }
    let aval = render(&fixture["radian_event"]);
    assert!(aval.contains(">035</cbc:ResponseCode>"));
    assert!(aval.contains("<cbc:ID>AVAL-1</cbc:ID>"));
}

#[test]
fn event_errors_are_reported() {
    let fixture = support::fixture();
    let attached =
        attached_document(&attachment(&Value::Null).to_string()).expect("attached document");
    let mut input = json!({ "issuer": fixture["issuer"], "today": fixture["today"], "request": { "event_id": 99 }, "attached_document": attached });
    assert_eq!(
        event(&input.to_string()),
        Err(Failure("No query results for the event '99'".to_owned()))
    );
    input["issuer"]["type_environment_id"] = 0.into();
    assert_eq!(
        event(&input.to_string()),
        Err(Failure("unknown type_environment_id 0".to_owned()))
    );
    input["attached_document"] = "<Invoice/>".into();
    assert_eq!(
        event(&input.to_string()),
        Err(Failure("the document has no AttachedDocument".to_owned()))
    );
    assert_eq!(
        event("{}"),
        Err(Failure(
            "missing field `issuer` at line 1 column 2".to_owned()
        ))
    );
}

#[test]
fn attached_document_errors_are_reported() {
    let mut input = attachment(&Value::Null);
    input["document"] = "<Invoice>".into();
    assert!(
        attached_document(&input.to_string())
            .expect_err("malformed document")
            .0
            .starts_with("the document is not well-formed XML")
    );
    input["issuer"]["type_currency_id"] = 0.into();
    assert_eq!(
        attached_document(&input.to_string()),
        Err(Failure("unknown type_currency_id 0".to_owned()))
    );
    assert_eq!(
        attached_document("{}"),
        Err(Failure(
            "missing field `issuer` at line 1 column 2".to_owned()
        ))
    );
}

#[test]
fn rips_wrap_the_health_users_of_an_invoice_or_its_notes() {
    let usuarios = json!([{ "tipoDocumentoIdentificacion": "CC", "numDocumentoIdentificacion": "1020304050" }]);
    let invoice: Value = serde_json::from_str(
        &rips(&json!({ "obligated": "900123456", "invoice": "SETP990000001", "request": { "usuarios": usuarios } }).to_string())
            .expect("invoice RIPS"),
    )
    .expect("RIPS JSON");
    assert_eq!(invoice["numDocumentoIdObligado"], "900123456");
    assert_eq!(invoice["numFactura"], "SETP990000001");
    assert_eq!(invoice["tipoNota"], Value::Null);
    assert_eq!(invoice["usuarios"], usuarios);
    for (kind, code) in [("credit", "NC"), ("debit", "ND")] {
        let input = json!({ "obligated": "900123456", "invoice": "SETP990000001", "note": { "kind": kind, "number": "1" }, "request": { "usuarios": [] } });
        let note: Value =
            serde_json::from_str(&rips(&input.to_string()).expect("note RIPS")).expect("RIPS JSON");
        assert_eq!(note["tipoNota"], code);
        assert_eq!(note["numNota"], "1");
    }
    assert_eq!(
        rips("{}"),
        Err(Failure(
            "missing field `obligated` at line 1 column 2".to_owned()
        ))
    );
}
