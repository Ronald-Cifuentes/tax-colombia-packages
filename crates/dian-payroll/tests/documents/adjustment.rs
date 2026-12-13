use dian_payroll::adjustment::{AdjustmentRequest, Note, render_adjustment};
use dian_payroll::totals::TotalsError;
use serde_json::{Value, json};

use crate::support::{
    DELETION, REPLACEMENT, TIME, attributes, balanced, children, company, cune, issuer, json, map,
    text,
};

fn request(value: Value) -> AdjustmentRequest {
    serde_json::from_value(value).expect("adjustment request")
}

pub fn replacement() -> Value {
    balanced(REPLACEMENT, "10640562.50", "1894000.00")
}

pub fn deletion() -> Value {
    let mut deletion = json(DELETION);
    deletion["worker_code"] = json!("41946692");
    deletion
}

#[test]
fn the_apidian_replacement_example_breaks_the_devengados_total_rule() {
    let company = company();
    let error = render_adjustment(&request(json(REPLACEMENT)), &issuer(&company), TIME)
        .expect_err("unbalanced example");
    assert_eq!(
        error,
        TotalsError {
            element: "DevengadosTotal",
            reported: "5145562.50".into(),
            computed: "10640562.50".into()
        }
    );
}

#[test]
fn a_replacement_wraps_a_whole_payroll_in_reemplazar() {
    let company = company();
    let adjustment = request(replacement());
    assert!(matches!(adjustment.note, Note::Replace(_)));
    let stamped =
        render_adjustment(&adjustment, &issuer(&company), TIME).expect("balanced replacement");
    let xml = &stamped.xml;
    assert_eq!(
        children(xml, &[]),
        ["UBLExtensions", "TipoNota", "Reemplazar"]
    );
    assert_eq!(text(xml, &["TipoNota"]), "1");
    assert_eq!(
        children(xml, &["Reemplazar"]),
        [
            "ReemplazandoPredecesor",
            "Periodo",
            "NumeroSecuenciaXML",
            "LugarGeneracionXML",
            "ProveedorXML",
            "CodigoQR",
            "InformacionGeneral",
            "Notas",
            "Empleador",
            "Trabajador",
            "Pago",
            "FechasPagos",
            "Devengados",
            "Deducciones",
            "DevengadosTotal",
            "DeduccionesTotal",
            "ComprobanteTotal"
        ]
    );
    assert_eq!(
        attributes(xml, &["Reemplazar", "ReemplazandoPredecesor"]),
        map(&[
            ("NumeroPred", "1"),
            (
                "CUNEPred",
                "df06457cc64437d243d7c406f28471d08e623a160a0266fced43fe57b9a7601de0cdfd33fd3d374f726cc48fbaaf8468"
            ),
            ("FechaGenPred", "2021-07-28"),
        ])
    );
    let general = attributes(xml, &["Reemplazar", "InformacionGeneral"]);
    assert_eq!(
        general["Version"],
        "V1.0: Nota de Ajuste de Documento Soporte de Pago de Nómina Electrónica"
    );
    assert_eq!(
        (
            general["TipoXML"].as_str(),
            general["PeriodoNomina"].as_str(),
            general["TRM"].as_str()
        ),
        ("103", "4", "1")
    );
    assert_eq!(text(xml, &["Reemplazar", "ComprobanteTotal"]), "8746562.50");
    let expected = cune(
        xml,
        &["Reemplazar"],
        ["10640562.50", "1894000.00", "8746562.50", "41946692"],
    );
    assert_eq!(
        (general["CUNE"].as_str(), stamped.code.as_str()),
        (expected.as_str(), expected.as_str())
    );
}

#[test]
fn a_deletion_carries_only_the_issuance_groups_and_zero_figures() {
    let company = company();
    let adjustment = request(deletion());
    assert!(matches!(adjustment.note, Note::Delete));
    let stamped = render_adjustment(&adjustment, &issuer(&company), TIME).expect("deletion");
    let xml = &stamped.xml;
    assert_eq!(text(xml, &["TipoNota"]), "2");
    assert_eq!(
        children(xml, &["Eliminar"]),
        [
            "EliminandoPredecesor",
            "NumeroSecuenciaXML",
            "LugarGeneracionXML",
            "ProveedorXML",
            "CodigoQR",
            "InformacionGeneral",
            "Notas",
            "Empleador"
        ]
    );
    assert_eq!(
        attributes(xml, &["Eliminar", "NumeroSecuenciaXML"]),
        map(&[
            ("Prefijo", "NA"),
            ("Consecutivo", "100003"),
            ("Numero", "NA100003")
        ])
    );
    let general = attributes(xml, &["Eliminar", "InformacionGeneral"]);
    assert!(
        !["PeriodoNomina", "TipoMoneda", "TRM"]
            .iter()
            .any(|name| general.contains_key(*name))
    );
    let expected = cune(xml, &["Eliminar"], ["0.00", "0.00", "0.00", "0"]);
    assert_eq!(
        (general["CUNE"].as_str(), stamped.code.as_str()),
        (expected.as_str(), expected.as_str())
    );
}

#[test]
fn a_replacement_needs_every_payroll_group() {
    for group in [
        "worker",
        "payment",
        "payment_dates",
        "accrued",
        "deductions",
    ] {
        let mut incomplete = replacement();
        incomplete[group] = Value::Null;
        let error = serde_json::from_value::<AdjustmentRequest>(incomplete)
            .expect_err("incomplete replacement");
        assert!(
            error
                .to_string()
                .contains(&format!("a Reemplazar adjustment note requires {group}")),
            "{error}"
        );
    }
}

#[test]
fn only_the_annex_note_types_are_accepted() {
    let mut unknown = deletion();
    unknown["type_note"] = json!(3);
    let error =
        serde_json::from_value::<AdjustmentRequest>(unknown).expect_err("unknown note type");
    assert!(
        error
            .to_string()
            .contains("'3' is not a type of payroll adjustment note")
    );
}
