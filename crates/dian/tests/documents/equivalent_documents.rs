use dian::invoice::{InvoiceOperation, InvoiceRequest, render_invoice};
use dian::notes::{CreditNoteRequest, DebitNoteRequest, render_credit_note, render_debit_note};
use dian::unique_code::{Stamp, sha384_hex, stamp};
use serde_json::json;

use crate::support::{
    SOFTWARE_ID, SOFTWARE_PIN, TESTING_CATALOG, equivalent_document, issuer, moment,
    oracle_company, render_equivalent, resolution,
};

fn point_of_sale() -> serde_json::Value {
    json!({
        "number": 1001, "type_document_id": 15, "date": "2025-10-01", "time": "12:00:00", "due_date": "2025-10-01", "postal_zone_code": "630001",
        "software_manufacturer": {"name": "Ana Gómez", "business_name": "SOFTWARE SAS", "software_name": "Caja Fácil"},
        "buyer_benefits": {"code": "222222222222", "name": "Consumidor Final", "points": "0"},
        "cash_information": {"plate_number": "CAJA-01", "location": "Piso 1", "cashier": "Luis", "cash_type": "Mostrador", "sales_code": "V-9", "subtotal": "10000.00"},
        "customer": {"identification_number": "222222222222", "name": "Consumidor Final", "email": "cliente@example.com"},
        "payment_form": {"payment_form_id": 1, "payment_method_id": 10},
        "allowance_charges": [{"discount_id": 4, "charge_indicator": false, "allowance_charge_reason": "Pronto pago", "amount": "0.00", "base_amount": "10000.00"}],
        "tax_totals": [{"tax_id": 1, "tax_amount": "1900.00", "percent": "19.00", "taxable_amount": "10000.00"}],
        "legal_monetary_totals": {"line_extension_amount": "10000.00", "tax_exclusive_amount": "10000.00", "tax_inclusive_amount": "11900.00", "payable_amount": "11900.00"},
        "invoice_lines": [{"unit_measure_id": 70, "invoiced_quantity": "1", "line_extension_amount": "10000.00", "description": "Café", "code": "CAFE",
            "type_item_identification_id": 4, "price_amount": "10000.00", "base_quantity": "1",
            "tax_totals": [{"tax_id": 1, "tax_amount": "1900.00", "taxable_amount": "10000.00", "percent": "19.00"}]}]
    })
}

#[test]
fn point_of_sale_ticket_follows_the_equivalent_document_annex() {
    let request: InvoiceRequest = serde_json::from_value(point_of_sale()).expect("POS request");
    let company = oracle_company();
    let pos_resolution = resolution(15, "POS", Some("18760000015"), (1, 5000));
    let xml = render_invoice(
        &request,
        InvoiceOperation::Standard,
        &issuer(&company, SOFTWARE_ID, TESTING_CATALOG),
        &pos_resolution,
        moment("12:00:00"),
    )
    .expect("POS ticket");
    for expected in [
        "<sts:InvoiceAuthorization>18760000015</sts:InvoiceAuthorization>",
        "<cbc:ProfileID>DIAN 2.1: Documento Equivalente POS</cbc:ProfileID>",
        r#"<cbc:UUID schemeID="2" schemeName="CUDE-SHA384"/>"#,
        "<cbc:IssueTime>12:00:00-05:00</cbc:IssueTime><cbc:DueDate>2025-10-01</cbc:DueDate><cbc:InvoiceTypeCode>20</cbc:InvoiceTypeCode>",
        "<FabricanteSoftware><InformacionDelFabricanteDelSoftware><Name>NombreApellido</Name><Value>Ana Gómez</Value><Name>RazonSocial</Name><Value>SOFTWARE SAS</Value><Name>NombreSoftware</Name><Value>Caja Fácil</Value></InformacionDelFabricanteDelSoftware></FabricanteSoftware>",
        "<VeneficiosComprador><InformacionVeneficiosComprador><Name>Codigo</Name><Value>222222222222</Value><Name>NombresApellidos</Name><Value>Consumidor Final</Value><Name>Puntos</Name><Value>0</Value></InformacionVeneficiosComprador></VeneficiosComprador>",
        "<Name>UbicaciónCaja</Name><Value>Piso 1</Value>",
        "<Name>CódigoVenta</Name><Value>V-9</Value><Name>SubTotal</Name><Value>10000.00</Value>",
        "<cbc:PostalZone>630001</cbc:PostalZone>",
        r#"<cac:PartyIdentification><cbc:ID schemeName="13">222222222222</cbc:ID></cac:PartyIdentification>"#,
        "<cac:TaxScheme><cbc:ID>ZZ</cbc:ID><cbc:Name>No aplica</cbc:Name></cac:TaxScheme></cac:PartyTaxScheme><cac:Contact><cbc:ElectronicMail>cliente@example.com</cbc:ElectronicMail></cac:Contact>",
        "<cbc:AllowanceChargeReasonCode>00</cbc:AllowanceChargeReasonCode>",
    ] {
        assert!(xml.contains(expected), "missing {expected}");
    }
    assert!(!xml.contains("cac:PaymentTerms"));
    let stamped = stamp(
        &xml,
        &Stamp {
            software_id: SOFTWARE_ID,
            software_pin: SOFTWARE_PIN,
            technical_key: None,
        },
    )
    .expect("stamped");
    let composition = "POS10012025-10-0112:00:00-05:0010000.00011900.00040.00030.0011900.00900123456222222222222123452";
    assert_eq!(stamped.code, sha384_hex(composition));
}

#[test]
fn point_of_sale_buyers_identified_by_nit_carry_their_check_digit() {
    let mut value = point_of_sale();
    value["customer"] = json!({"identification_number": "900765432", "dv": "6", "name": "CLIENTE SAS", "phone": "3104567890", "type_document_identification_id": 6, "type_organization_id": 1});
    let request: InvoiceRequest = serde_json::from_value(value).expect("POS request");
    let company = oracle_company();
    let xml = render_invoice(
        &request,
        InvoiceOperation::Standard,
        &issuer(&company, SOFTWARE_ID, TESTING_CATALOG),
        &resolution(15, "POS", Some("18760000015"), (1, 5000)),
        moment("12:00:00"),
    )
    .expect("POS ticket");
    assert!(xml.contains(r#"<cbc:ID schemeName="31" schemeID="6">900765432</cbc:ID>"#));
    assert!(xml.contains("<cac:Contact><cbc:Telephone>3104567890</cbc:Telephone></cac:Contact>"));
}

fn adjustment(
    lines: &str,
    totals: &str,
    type_document_id: u32,
    referenced: u32,
) -> serde_json::Value {
    json!({
        "number": 1, "type_document_id": type_document_id, "date": "2025-10-02", "time": "09:00:00", "is_eqdoc": true, "discrepancyresponsecode": 2,
        "billing_reference": {"number": "POS1001", "uuid": "pos-cude", "issue_date": "2025-10-01", "type_document_id": referenced},
        "customer": {"identification_number": "222222222222", "name": "Consumidor Final"},
        totals: {"line_extension_amount": "0.00", "tax_exclusive_amount": "0.00", "tax_inclusive_amount": "0.00", "payable_amount": "0.00"},
        lines: []
    })
}

#[test]
fn equivalent_adjustment_notes_reference_the_equivalent_document() {
    let company = oracle_company();
    let credit: CreditNoteRequest = serde_json::from_value(adjustment(
        "credit_note_lines",
        "legal_monetary_totals",
        26,
        15,
    ))
    .expect("credit adjustment");
    let xml = render_credit_note(
        &credit,
        &issuer(&company, SOFTWARE_ID, TESTING_CATALOG),
        &resolution(26, "NCQ", None, (1, 100)),
        moment("09:00:00"),
    )
    .expect("credit adjustment");
    for expected in [
        "<cbc:CustomizationID>20</cbc:CustomizationID><cbc:ProfileID>DIAN 2.1: Nota de ajuste crédito al documento equivalente</cbc:ProfileID>",
        "<cbc:CreditNoteTypeCode>94</cbc:CreditNoteTypeCode>",
        "<cbc:ResponseCode>2</cbc:ResponseCode><cbc:Description>Anulación del documento equivalente electrónico</cbc:Description>",
        r#"<cbc:UUID schemeName="CUDE-SHA384">pos-cude</cbc:UUID><cbc:IssueDate>2025-10-01</cbc:IssueDate><cbc:DocumentTypeCode>20</cbc:DocumentTypeCode>"#,
    ] {
        assert!(xml.contains(expected), "missing {expected}");
    }
    let debit: DebitNoteRequest = serde_json::from_value(adjustment(
        "debit_note_lines",
        "requested_monetary_totals",
        25,
        18,
    ))
    .expect("debit adjustment");
    let xml = render_debit_note(
        &debit,
        &issuer(&company, SOFTWARE_ID, TESTING_CATALOG),
        &resolution(25, "NDQ", None, (1, 100)),
        moment("09:00:00"),
    )
    .expect("debit adjustment");
    for expected in [
        "<cbc:CustomizationID>321</cbc:CustomizationID><cbc:ProfileID>DIAN 2.1: Nota de ajuste débito al documento equivalente</cbc:ProfileID>",
        "<cbc:ResponseCode>2</cbc:ResponseCode><cbc:Description>Gastos por cobrar</cbc:Description>",
        "<cbc:DocumentTypeCode>32</cbc:DocumentTypeCode>",
    ] {
        assert!(xml.contains(expected), "missing {expected}");
    }
}

#[test]
fn every_equivalent_document_type_of_the_annex_is_rendered() {
    let annex = [
        (15, "20", "DIAN 2.1: Documento Equivalente POS"),
        (16, "25", "DIAN 2.1: Boleta de ingreso a cine"),
        (
            17,
            "27",
            "DIAN 2.1: Boleta de ingreso a espectáculos públicos",
        ),
        (
            18,
            "32",
            "DIAN 2.1: Documento en juegos localizados y no localizados - relación diaria de control de ventas",
        ),
        (
            19,
            "35",
            "DIAN 2.1: Documento Equivalente Tiquete de Transporte Terrestre de Pasajeros",
        ),
        (
            20,
            "40",
            "DIAN 2.1: Documento Equivalente para el cobro de Peajes",
        ),
        (21, "45", "DIAN 2.1: Extracto"),
        (
            22,
            "50",
            "DIAN 2.1: Documento equivalente – Tiquete o boleto aéreo de pasajeros",
        ),
        (
            23,
            "55",
            "DIAN 2.1: Comprobante de liquidación de operaciones expedido por Bolsa de Valores y operaciones de la bolsa agropecuaria y de otros commodities",
        ),
        (24, "60", "DIAN 2.1: Documento Equivalente SPD"),
    ];
    for (type_document_id, code, profile) in annex {
        let xml = render_equivalent(equivalent_document(type_document_id), "DEE");
        for expected in [
            format!("<cbc:ProfileID>{profile}</cbc:ProfileID>"),
            format!("<cbc:InvoiceTypeCode>{code}</cbc:InvoiceTypeCode>"),
            r#"<cbc:UUID schemeID="2" schemeName="CUDE-SHA384"/>"#.to_owned(),
            "<FabricanteSoftware>".to_owned(),
        ] {
            assert!(
                xml.contains(&expected),
                "{type_document_id} misses {expected}"
            );
        }
        assert_eq!(
            xml.contains("sts:InvoiceControl"),
            type_document_id == 15,
            "{type_document_id} numbering control"
        );
    }
}
