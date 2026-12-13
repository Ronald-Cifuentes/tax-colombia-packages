use roxmltree::{Document, Node};
use serde_json::{Value, json};

use super::*;

const REPLACEMENT: &str =
    include_str!("../../tests/fixtures/apidian/payroll-adjust-note-replace.json");

fn apidian_accrued() -> Value {
    serde_json::from_str::<Value>(REPLACEMENT).expect("apidian request")["accrued"].clone()
}

fn earnings(accrued: Value) -> Earnings {
    serde_json::from_value(accrued).expect("earnings")
}

fn render(earnings: &Earnings) -> String {
    XmlWriter::document("Test", &[], |root| write_earnings(root, earnings))
}

fn children(xml: &str) -> Vec<String> {
    let document = Document::parse(xml).expect("well-formed XML");
    let earnings = document
        .descendants()
        .find(|node| node.has_tag_name("Devengados"))
        .expect("Devengados");
    earnings
        .children()
        .filter(Node::is_element)
        .map(|node| node.tag_name().name().to_owned())
        .collect()
}

#[test]
fn every_earning_of_the_apidian_example_adds_up() {
    assert_eq!(earnings(apidian_accrued()).total().fixed(2), "10640562.50");
}

#[test]
fn earnings_are_written_in_schema_order() {
    let mut accrued = apidian_accrued();
    accrued["salary_viatics"] = json!("10000");
    accrued["non_salary_viatics"] = json!(20000);
    accrued["refund"] = json!("30000.00");
    let xml = render(&earnings(accrued));
    assert_eq!(
        children(&xml),
        [
            "Basico",
            "Transporte",
            "HEDs",
            "HENs",
            "HRNs",
            "HEDDFs",
            "HRDDFs",
            "HENDFs",
            "HRNDFs",
            "Vacaciones",
            "Primas",
            "Cesantias",
            "Incapacidades",
            "Licencias",
            "Bonificaciones",
            "Auxilios",
            "HuelgasLegales",
            "OtrosConceptos",
            "Compensaciones",
            "BonoEPCTVs",
            "Comisiones",
            "PagosTerceros",
            "Anticipos",
            "Dotacion",
            "ApoyoSost",
            "Teletrabajo",
            "BonifRetiro",
            "Indemnizacion",
            "Reintegro"
        ]
    );
    for fragment in [
        r#"<Basico DiasTrabajados="30" SueldoTrabajado="750000.00"/>"#,
        r#"<Transporte AuxilioTransporte="109000.00" ViaticoManuAlojS="10000.00" ViaticoManuAlojNS="20000.00"/>"#,
        r#"<HED HoraInicio="2021-03-01T18:00:00" HoraFin="2021-03-01T19:00:00" Cantidad="1" Porcentaje="25.00" Pago="7812.50"/>"#,
        r#"<HRNDF HoraInicio="2021-03-01T21:00:00" HoraFin="2021-03-01T22:00:00" Cantidad="1" Porcentaje="110.00" Pago="13125.00"/>"#,
        concat!(
            r#"<Vacaciones><VacacionesComunes FechaInicio="2021-03-01" FechaFin="2021-03-10" Cantidad="10" Pago="500000.00"/>"#,
            r#"<VacacionesCompensadas Cantidad="5" Pago="250000.00"/></Vacaciones>"#
        ),
        r#"<Primas Cantidad="365" Pago="1500000.00" PagoNS="250000.00"/>"#,
        r#"<Cesantias Pago="1500000.00" Porcentaje="12.00" PagoIntereses="180000.00"/>"#,
        r#"<Incapacidad FechaInicio="2021-03-05" FechaFin="2021-03-10" Cantidad="5" Tipo="3" Pago="250000.00"/>"#,
        r#"<LicenciaNR FechaInicio="2021-03-11" FechaFin="2021-03-15" Cantidad="5"/></Licencias>"#,
        r#"<Bonificacion BonificacionS="100000.00"/><Bonificacion BonificacionS="95000.00" BonificacionNS="50000.00"/>"#,
        r#"<Auxilio AuxilioS="95000.00" AuxilioNS="50000.00"/>"#,
        r#"<HuelgaLegal FechaInicio="2021-03-01" FechaFin="2021-03-10" Cantidad="10"/>"#,
        r#"<OtroConcepto DescripcionConcepto="INGRESO POR OTROS CONCEPTOS" ConceptoS="35000.00" ConceptoNS="50000.00"/>"#,
        r#"<Compensacion CompensacionO="135000.00" CompensacionE="250000.00"/>"#,
        r#"<BonoEPCTV PagoS="135000.00" PagoNS="250000.00" PagoAlimentacionS="135000.00" PagoAlimentacionNS="250000.00"/>"#,
        "<Comisiones><Comision>135000.00</Comision><Comision>155000.00</Comision></Comisiones>",
        "<PagosTerceros><PagoTercero>155000.00</PagoTercero></PagosTerceros>",
        "<Anticipos><Anticipo>135000.00</Anticipo><Anticipo>50000.00</Anticipo></Anticipos>",
        "<Indemnizacion>135000.00</Indemnizacion><Reintegro>30000.00</Reintegro></Devengados>",
    ] {
        assert!(xml.contains(fragment), "{fragment} missing from {xml}");
    }
}

#[test]
fn a_basic_salary_alone_writes_only_basico() {
    let basic = earnings(json!({"worked_days": 15, "salary": 650_000, "accrued_total": "650000"}));
    let xml = render(&basic);
    assert_eq!(children(&xml), ["Basico"]);
    assert_eq!(basic.total().fixed(2), "650000.00");
}

#[test]
fn null_concepts_from_apidian_clients_mean_no_concepts() {
    let lean = earnings(json!({
        "worked_days": 30, "salary": "1000", "accrued_total": "1000", "transportation_allowance": null,
        "HEDs": null, "service_bonus": [], "severance": null, "non_paid_leave": [{"quantity": 2}]
    }));
    assert_eq!(children(&render(&lean)), ["Basico", "Licencias"]);
}

#[test]
fn unknown_surcharges_and_disabilities_are_rejected() {
    let mut accrued = apidian_accrued();
    accrued["HEDs"][0]["percentage"] = json!(8);
    let error = serde_json::from_value::<Earnings>(accrued).expect_err("unknown surcharge");
    assert!(
        error
            .to_string()
            .contains("'8' is not an id of type_overtime_surcharges")
    );
    let mut accrued = apidian_accrued();
    accrued["work_disabilities"][0]["type"] = json!(4);
    let error = serde_json::from_value::<Earnings>(accrued).expect_err("unknown disability");
    assert!(
        error
            .to_string()
            .contains("'4' is not an id of type_disabilities")
    );
}
