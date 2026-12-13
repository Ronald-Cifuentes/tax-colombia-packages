use roxmltree::{Document, Node};
use serde_json::{Value, json};

use super::*;

const REPLACEMENT: &str =
    include_str!("../../tests/fixtures/apidian/payroll-adjust-note-replace.json");

fn apidian_deductions() -> Value {
    serde_json::from_str::<Value>(REPLACEMENT).expect("apidian request")["deductions"].clone()
}

fn deductions(value: Value) -> Deductions {
    serde_json::from_value(value).expect("deductions")
}

fn render(deductions: &Deductions) -> String {
    XmlWriter::document("Test", &[], |root| write_deductions(root, deductions))
}

fn children(xml: &str) -> Vec<String> {
    let document = Document::parse(xml).expect("well-formed XML");
    let deductions = document
        .descendants()
        .find(|node| node.has_tag_name("Deducciones"))
        .expect("Deducciones");
    deductions
        .children()
        .filter(Node::is_element)
        .map(|node| node.tag_name().name().to_owned())
        .collect()
}

#[test]
fn every_deduction_of_the_apidian_example_adds_up() {
    assert_eq!(
        deductions(apidian_deductions()).total().fixed(2),
        "1894000.00"
    );
}

#[test]
fn deductions_are_written_in_schema_order() {
    let xml = render(&deductions(apidian_deductions()));
    assert_eq!(
        children(&xml),
        [
            "Salud",
            "FondoPension",
            "FondoSP",
            "Sindicatos",
            "Sanciones",
            "Libranzas",
            "PagosTerceros",
            "Anticipos",
            "OtrasDeducciones",
            "PensionVoluntaria",
            "RetencionFuente",
            "AFC",
            "Cooperativa",
            "EmbargoFiscal",
            "PlanComplementarios",
            "Educacion",
            "Reintegro",
            "Deuda"
        ]
    );
    for fragment in [
        r#"<Salud Porcentaje="4.00" Deduccion="60000.00"/><FondoPension Porcentaje="4.00" Deduccion="60000.00"/>"#,
        r#"<FondoSP Porcentaje="4.00" DeduccionSP="60000.00" PorcentajeSub="0.00" DeduccionSub="30000.00"/>"#,
        r#"<Sindicatos><Sindicato Porcentaje="2.00" Deduccion="30000.00"/></Sindicatos>"#,
        r#"<Sanciones><Sancion SancionPublic="300000.00" SancionPriv="130000.00"/></Sanciones>"#,
        r#"<Libranzas><Libranza Descripcion="LIBRANZA POR PEDIDO NRO 34256 GRUPO EXITO" Deduccion="13000.00"/></Libranzas>"#,
        "<PagosTerceros><PagoTercero>155000.00</PagoTercero><PagoTercero>59000.00</PagoTercero></PagosTerceros>",
        "<Anticipos><Anticipo>255000.00</Anticipo><Anticipo>79000.00</Anticipo></Anticipos>",
        "<OtrasDeducciones><OtraDeduccion>133000.00</OtraDeduccion></OtrasDeducciones>",
        "<PensionVoluntaria>158000.00</PensionVoluntaria>",
        "<Reintegro>47000.00</Reintegro><Deuda>39000.00</Deuda></Deducciones>",
    ] {
        assert!(xml.contains(fragment), "{fragment} missing from {xml}");
    }
}

#[test]
fn health_and_pension_alone_write_only_their_groups() {
    let mandatory = deductions(json!({
        "eps_type_law_deductions_id": 1, "eps_deduction": "40000", "pension_type_law_deductions_id": 5,
        "pension_deduction": 40000, "fondossp_type_law_deductions_id": null, "deductions_total": "80000.00"
    }));
    assert_eq!(children(&render(&mandatory)), ["Salud", "FondoPension"]);
    assert_eq!(mandatory.total().fixed(2), "80000.00");
}

#[test]
fn unknown_law_deductions_are_rejected() {
    let mut value = apidian_deductions();
    value["eps_type_law_deductions_id"] = json!(10);
    let error = serde_json::from_value::<Deductions>(value).expect_err("unknown health rate");
    assert!(
        error
            .to_string()
            .contains("'10' is not an id of type_law_deductions")
    );
}
