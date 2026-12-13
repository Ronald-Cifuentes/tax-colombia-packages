use dian::header::Moment;
use dian::parties::Company;
use dian::unique_code::Stamped;

use super::*;
use crate::printable_document::Resolution;
use crate::requests::RepresentationRequest;
use crate::templates::Template;

fn received() -> ReceivedInvoice {
    ReceivedInvoice {
        number: "FEPV1234".into(),
        uuid: "3c1d".into(),
        type_code: "01".into(),
        supplier_identification_number: "900765432".into(),
        supplier_name: "CLIENTE DEMO S.A.S.".into(),
        supplier_organization: "1",
        supplier_regime: "48",
        customer_identification_number: "900123456".into(),
        customer_name: "ORACLE TEST SAS".into(),
    }
}

fn printed(event_id: u32) -> PrintableDocument {
    let request: EventRequest =
        serde_json::from_str(&format!(r#"{{"event_id": {event_id}}}"#)).expect("event request");
    let company = Company {
        name: "ORACLE TEST SAS".into(),
        identification_number: "900123456".into(),
        type_liability_id: 14,
        ..Company::default()
    };
    let resolution = Resolution::default();
    let stamped = Stamped {
        xml: String::new(),
        code: "cude".into(),
        qr: "qr".into(),
    };
    let representation = RepresentationRequest::default();
    let context = Context {
        company: &company,
        resolution: &resolution,
        stamped: &stamped,
        today: Moment {
            date: "2026-12-11",
            time: "12:32:20",
        },
        template: Template::default(),
        representation: &representation,
    };
    event(&request, &received(), &context)
}

#[test]
fn events_name_the_supplier_of_the_received_invoice_as_receptor() {
    let document = printed(1);
    assert_eq!(document.kind, DocumentKind::Event);
    assert_eq!(document.issuer.company.identification_number, "900123456");
    assert_eq!(document.counterparty.name, "CLIENTE DEMO S.A.S.");
    assert_eq!(document.counterparty.identification_number, "900765432");
    let event = document.event.expect("catalogued event");
    assert_eq!(
        (event.code.as_str(), event.name.as_str()),
        ("030", "Acuse de recibo de Factura Electrónica de Venta")
    );
    let reference = document.billing_reference.expect("reference");
    assert_eq!(
        (reference.number.as_str(), reference.unique_code.as_str()),
        ("FEPV1234", "3c1d")
    );
    assert_eq!(
        (document.date.as_str(), document.time.as_str()),
        ("2026-12-11", "12:32:20")
    );
    assert_eq!(
        (document.unique_code.as_str(), document.qr_text.as_str()),
        ("cude", "qr")
    );
    assert!(document.notes.is_none());
}

#[test]
fn tacit_acceptance_is_addressed_to_the_dian_with_the_sworn_statement() {
    let document = printed(5);
    assert_eq!(document.counterparty.identification_number, "800197268");
    assert_eq!(
        document.counterparty.name,
        "Unidad Administrativa Especial Dirección de Impuestos y Aduanas Nacionales"
    );
    assert_eq!(document.event.expect("catalogued event").code, "034");
    let notes = document.notes.expect("sworn statement");
    assert!(
        notes.contains("el adquirente ORACLE TEST SAS identificado con NIT 900123456 no manifestó")
    );
}
