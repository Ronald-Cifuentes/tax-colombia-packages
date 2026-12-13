use dian::taxes::{TaxTotal, write_tax_totals, write_withholding_tax_totals};
use dian::ubl::XmlWriter;

fn render(write: impl FnOnce(&mut XmlWriter)) -> String {
    XmlWriter::document("Root", &[], write)
}

fn taxes(json: &str) -> Vec<TaxTotal> {
    serde_json::from_str(json).expect("tax totals")
}

#[test]
fn fixed_value_taxes_report_their_unit_measure_and_per_unit_amount() {
    let totals = taxes(
        r#"[{"tax_id": 10, "tax_amount": "100", "taxable_amount": "0", "unit_measure_id": 70, "base_unit_measure": "2", "per_unit_amount": "50"}]"#,
    );
    let xml = render(|root| write_tax_totals(root, "COP", &totals));
    assert!(xml.contains(r#"<cbc:BaseUnitMeasure unitCode="94">2.000000</cbc:BaseUnitMeasure><cbc:PerUnitAmount currencyID="COP">50.00</cbc:PerUnitAmount>"#));
}

#[test]
fn other_taxes_take_their_scheme_name_from_the_request() {
    let totals = taxes(
        r#"[{"tax_id": 15, "tax_name": "Estampilla", "tax_amount": "10", "taxable_amount": "100", "percent": "10"}]"#,
    );
    let xml = render(|root| write_tax_totals(root, "COP", &totals));
    assert!(xml.contains("<cbc:ID>ZZ</cbc:ID><cbc:Name>Estampilla</cbc:Name>"));
}

#[test]
fn fixed_value_withholdings_replace_the_taxable_amount_by_units() {
    let totals = taxes(
        r#"[{"tax_id": 2, "tax_amount": "30", "unit_measure_id": 70, "base_unit_measure": "3", "per_unit_amount": "10"}]"#,
    );
    let xml = render(|root| write_withholding_tax_totals(root, "USD", &totals));
    assert!(xml.contains(r#"<cbc:BaseUnitMeasure unitCode="94">3.000000</cbc:BaseUnitMeasure><cbc:PerUnitAmount currencyID="USD">10.000</cbc:PerUnitAmount>"#));
    assert!(!xml.contains("TaxableAmount"));
}
