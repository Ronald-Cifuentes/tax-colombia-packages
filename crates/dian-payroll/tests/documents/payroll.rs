use dian::unique_code::sha384_hex;
use dian_payroll::payroll::{PayrollRequest, render_payroll};
use dian_payroll::totals::TotalsError;
use serde_json::{Value, json};

use crate::support::{
    CATALOG_URL, PAYROLL, REPLACEMENT, SOFTWARE_ID, SOFTWARE_PIN, TIME, attributes, balanced,
    children, company, cune, issuer, json, map, text,
};

fn request(value: Value) -> PayrollRequest {
    serde_json::from_value(value).expect("payroll request")
}

pub fn complete() -> Value {
    let replacement = json(REPLACEMENT);
    let mut payroll = json(PAYROLL);
    payroll["accrued"] = replacement["accrued"].clone();
    payroll["deductions"] = replacement["deductions"].clone();
    payroll["accrued"]["accrued_total"] = json!("10640562.50");
    payroll["deductions"]["deductions_total"] = json!("1894000.00");
    payroll["period"]["retirement_date"] = json!("2021-07-31");
    payroll["worker"]["middle_name"] = json!("MARIA");
    payroll["rounding"] = json!("0.00");
    payroll
}

pub fn basic() -> Value {
    let mut payroll = balanced(PAYROLL, "865000.00", "120000.00");
    let object = payroll.as_object_mut().expect("request");
    for optional in ["novelty", "prefix", "worker_code", "notes"] {
        object.remove(optional);
    }
    payroll["payment"] = json!({"payment_method_id": 10});
    payroll
}

#[test]
fn the_apidian_example_breaks_the_devengados_total_rule() {
    let company = company();
    let error = render_payroll(&request(json(PAYROLL)), &issuer(&company), TIME)
        .expect_err("859000 is not 750000 + 115000");
    assert_eq!(
        error,
        TotalsError {
            element: "DevengadosTotal",
            reported: "859000.00".into(),
            computed: "865000.00".into()
        }
    );
}

#[test]
fn a_complete_payroll_follows_the_schema_sequence() {
    let company = company();
    let stamped =
        render_payroll(&request(complete()), &issuer(&company), TIME).expect("balanced payroll");
    assert_eq!(
        children(&stamped.xml, &[]),
        [
            "UBLExtensions",
            "Novedad",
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
            "Redondeo",
            "DevengadosTotal",
            "DeduccionesTotal",
            "ComprobanteTotal"
        ]
    );
    assert_eq!(text(&stamped.xml, &["DevengadosTotal"]), "10640562.50");
    assert_eq!(text(&stamped.xml, &["DeduccionesTotal"]), "1894000.00");
    assert_eq!(text(&stamped.xml, &["ComprobanteTotal"]), "8746562.50");
    assert_eq!(text(&stamped.xml, &["Redondeo"]), "0.00");
}

#[test]
fn header_groups_come_from_the_request_and_the_issuer() {
    let company = company();
    let stamped = render_payroll(
        &request(balanced(PAYROLL, "865000.00", "120000.00")),
        &issuer(&company),
        TIME,
    )
    .expect("balanced payroll");
    let xml = &stamped.xml;
    assert_eq!(text(xml, &["Novedad"]), "false");
    assert_eq!(attributes(xml, &["Novedad"]), map(&[("CUNENov", "")]));
    assert_eq!(
        attributes(xml, &["Periodo"]),
        map(&[
            ("FechaIngreso", "2018-10-10"),
            ("FechaLiquidacionInicio", "2021-07-01"),
            ("FechaLiquidacionFin", "2021-07-31"),
            ("TiempoLaborado", "785.00"),
            ("FechaGen", "2021-07-28"),
        ])
    );
    assert_eq!(
        attributes(xml, &["NumeroSecuenciaXML"]),
        map(&[
            ("CodigoTrabajador", "41946692"),
            ("Prefijo", "NI"),
            ("Consecutivo", "100051"),
            ("Numero", "NI100051")
        ])
    );
    assert_eq!(
        attributes(xml, &["LugarGeneracionXML"]),
        map(&[
            ("Pais", "CO"),
            ("DepartamentoEstado", "63"),
            ("MunicipioCiudad", "63001"),
            ("Idioma", "es")
        ])
    );
    assert_eq!(
        attributes(xml, &["ProveedorXML"]),
        map(&[
            ("RazonSocial", "ORACLE TEST SAS"),
            ("PrimerApellido", "TEST"),
            ("SegundoApellido", "SAS"),
            ("PrimerNombre", "ORACLE"),
            ("NIT", "900123456"),
            ("DV", "8"),
            ("SoftwareID", SOFTWARE_ID),
            (
                "SoftwareSC",
                &sha384_hex(&[SOFTWARE_ID, SOFTWARE_PIN, "NI100051"].concat())
            ),
        ])
    );
    let general = attributes(xml, &["InformacionGeneral"]);
    assert_eq!(
        general,
        map(&[
            (
                "Version",
                "V1.0: Documento Soporte de Pago de Nómina Electrónica"
            ),
            ("Ambiente", "2"),
            ("TipoXML", "102"),
            ("CUNE", &stamped.code),
            ("EncripCUNE", "CUNE-SHA384"),
            ("FechaGen", "2021-07-28"),
            ("HoraGen", "10:15:30-05:00"),
            ("PeriodoNomina", "4"),
            ("TipoMoneda", "COP"),
            ("TRM", "1"),
        ])
    );
    assert_eq!(
        text(xml, &["Notas"]),
        "PRUEBA DE ENVIO DE NOMINA ELECTRONICA"
    );
    assert_eq!(
        attributes(xml, &["Empleador"])["Direccion"],
        "CALLE 1 # 2-3"
    );
}

#[test]
fn settlement_groups_come_from_the_worker_payment_and_concepts() {
    let company = company();
    let stamped =
        render_payroll(&request(complete()), &issuer(&company), TIME).expect("balanced payroll");
    let xml = &stamped.xml;
    assert_eq!(
        attributes(xml, &["Trabajador"]),
        map(&[
            ("TipoTrabajador", "01"),
            ("SubTipoTrabajador", "00"),
            ("AltoRiesgoPension", "false"),
            ("TipoDocumento", "13"),
            ("NumeroDocumento", "41946692"),
            ("PrimerApellido", "CARDONA"),
            ("SegundoApellido", "VILLADA"),
            ("PrimerNombre", "ELIZABETH"),
            ("OtrosNombres", "MARIA"),
            ("LugarTrabajoPais", "CO"),
            ("LugarTrabajoDepartamentoEstado", "63"),
            ("LugarTrabajoMunicipioCiudad", "63130"),
            ("LugarTrabajoDireccion", "BRR LIMONAR MZ 6 CS 3 ET 1"),
            ("SalarioIntegral", "false"),
            ("TipoContrato", "1"),
            ("Sueldo", "1500000.00"),
            ("CodigoTrabajador", "41946692"),
        ])
    );
    assert_eq!(
        attributes(xml, &["Pago"]),
        map(&[
            ("Forma", "1"),
            ("Metodo", "10"),
            ("Banco", "BANCO DAVIVIENDA"),
            ("TipoCuenta", "AHORROS"),
            ("NumeroCuenta", "126070603280")
        ])
    );
    assert_eq!(text(xml, &["FechasPagos", "FechaPago"]), "2021-03-10");
    assert_eq!(attributes(xml, &["Periodo"])["FechaRetiro"], "2021-07-31");
    assert_eq!(children(xml, &["Devengados"]).len(), 28);
    assert_eq!(children(xml, &["Deducciones"]).len(), 18);
}

#[test]
fn cune_security_code_and_qr_follow_the_annex() {
    let company = company();
    let stamped = render_payroll(
        &request(balanced(PAYROLL, "865000.00", "120000.00")),
        &issuer(&company),
        TIME,
    )
    .expect("balanced payroll");
    let expected = cune(
        &stamped.xml,
        &[],
        ["865000.00", "120000.00", "745000.00", "41946692"],
    );
    assert_eq!(stamped.code, expected);
    assert_eq!(
        stamped.qr,
        format!("{CATALOG_URL}/document/searchqr?documentkey={expected}")
    );
    assert_eq!(text(&stamped.xml, &["CodigoQR"]), stamped.qr);
}

#[test]
fn optional_header_data_is_left_out_when_absent() {
    let company = company();
    let stamped =
        render_payroll(&request(basic()), &issuer(&company), TIME).expect("balanced payroll");
    let xml = &stamped.xml;
    assert_eq!(
        attributes(xml, &["NumeroSecuenciaXML"]),
        map(&[("Consecutivo", "100051"), ("Numero", "100051")])
    );
    assert_eq!(
        attributes(xml, &["Pago"]),
        map(&[("Forma", "1"), ("Metodo", "10")])
    );
    assert!(!attributes(xml, &["Trabajador"]).contains_key("CodigoTrabajador"));
    assert_eq!(
        children(xml, &[])[1..4],
        ["Periodo", "NumeroSecuenciaXML", "LugarGeneracionXML"]
    );
    assert!(!children(xml, &[]).contains(&"Notas".to_owned()));
}

#[test]
fn catalog_ids_outside_the_annex_tables_are_rejected() {
    for (pointer, id, catalog) in [
        ("/payroll_period_id", 7, "payroll_periods"),
        ("/worker/type_worker_id", 17, "type_workers"),
        ("/worker/sub_type_worker_id", 3, "sub_type_workers"),
        (
            "/worker/payroll_type_document_identification_id",
            12,
            "payroll_type_document_identifications",
        ),
        ("/worker/municipality_id", 99_999, "municipalities"),
        ("/worker/type_contract_id", 6, "type_contracts"),
        ("/payment/payment_method_id", 78, "payment_methods"),
    ] {
        let mut payroll = json(PAYROLL);
        *payroll.pointer_mut(pointer).expect("field") = json!(id);
        let error = serde_json::from_value::<PayrollRequest>(payroll).expect_err("unknown id");
        assert!(
            error
                .to_string()
                .contains(&format!("'{id}' is not an id of {catalog}")),
            "{error}"
        );
    }
}

#[test]
fn primas_and_cesantias_take_a_single_item() {
    let mut payroll = complete();
    payroll["accrued"]["severance"] = json!([
        {"payment": "1", "percentage": "12", "interest_payment": "1"},
        {"payment": "1", "percentage": "12", "interest_payment": "1"}
    ]);
    let error = serde_json::from_value::<PayrollRequest>(payroll).expect_err("two severance items");
    assert!(error.to_string().contains("expected at most one item"));
}
