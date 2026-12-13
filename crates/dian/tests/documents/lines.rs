use dian::lines::{
    ChargeIdentification, InvoiceLine, LineContext, LineNumbering, write_invoice_lines,
};
use dian::ubl::XmlWriter;

#[test]
fn public_service_lines_number_their_costs_and_identify_items_by_ean13() {
    let line: InvoiceLine = serde_json::from_str(
        r#"{"unit_measure_id": 70, "invoiced_quantity": "1", "line_extension_amount": "10", "description": "Energía", "code": "7701234567890",
            "seller_code": "E-1", "type_item_identification_id": 2, "price_amount": "10", "base_quantity": "1",
            "allowance_charges": [{"charge_indicator": false, "allowance_charge_reason": "Subsidio", "amount": "1", "base_amount": "10"}]}"#,
    )
    .expect("line");
    let context = LineContext {
        currency: "COP",
        numbering: LineNumbering::Plain,
        charge_identification: ChargeIdentification::Plain,
        equivalent_document: true,
        public_services: true,
        support_document: false,
        service_contract_note: None,
    };
    let xml = XmlWriter::document("Root", &[], |root| {
        write_invoice_lines(root, context, &[line]);
    });
    assert!(xml.contains("<cbc:AccountingCostCode>1</cbc:AccountingCostCode>"));
    assert!(xml.contains(r#"<cbc:ID schemeName="1">1</cbc:ID>"#));
    assert!(xml.contains("<cbc:PackSizeNumeric>0</cbc:PackSizeNumeric><cac:SellersItemIdentification><cbc:ID>7701234567890</cbc:ID><cbc:ExtendedID>E-1</cbc:ExtendedID>"));
    assert!(xml.contains(
        r#"<cbc:ID schemeAgencyID="195" schemeID="010" schemeName="EAN13">7701234567890</cbc:ID>"#
    ));
}
