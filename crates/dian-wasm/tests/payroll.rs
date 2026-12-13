use dian_wasm::Failure;
use dian_wasm::payroll::{payroll, payroll_adjustment};
use serde_json::{Value, json};

fn input(document: &str, adjust: impl FnOnce(&mut Value)) -> String {
    let fixture: Value =
        serde_json::from_str(include_str!("fixtures/documents.json")).expect("documents fixture");
    let mut issuer = fixture["issuer"].clone();
    issuer["software_pin"] = fixture["payroll"]["software_pin"].clone();
    let mut request = fixture[document]["request"].clone();
    adjust(&mut request);
    json!({ "issuer": issuer, "time": fixture["payroll"]["time"], "request": request }).to_string()
}

fn stamped(output: &str) -> Value {
    serde_json::from_str(output).expect("stamped payroll")
}

#[test]
fn payroll_is_rendered_with_its_cune() {
    let output = stamped(&payroll(&input("payroll", |_| ())).expect("payroll"));
    let code = output["code"].as_str().expect("CUNE");
    assert_eq!(code.len(), 96);
    assert!(output["qr"].as_str().expect("QR").contains(code));
    assert!(
        output["xml"]
            .as_str()
            .expect("XML")
            .contains("<NominaIndividual ")
    );
}

#[test]
fn payroll_deletion_is_rendered_as_an_adjustment() {
    let output =
        stamped(&payroll_adjustment(&input("payroll_adjustment", |_| ())).expect("adjustment"));
    assert!(
        output["xml"]
            .as_str()
            .expect("XML")
            .contains("<NominaIndividualDeAjuste ")
    );
}

#[test]
fn payroll_errors_are_reported() {
    let unbalanced = |request: &mut Value| request["accrued"]["accrued_total"] = "859000.00".into();
    assert!(
        payroll(&input("payroll", unbalanced))
            .expect_err("unbalanced payroll")
            .0
            .starts_with("DevengadosTotal 859000.00 differs")
    );
    let replacement = |request: &mut Value| {
        *request = serde_json::from_str(include_str!(
            "../../dian-payroll/tests/fixtures/apidian/payroll-adjust-note-replace.json"
        ))
        .expect("apidian replacement");
    };
    assert!(
        payroll_adjustment(&input("payroll_adjustment", replacement))
            .expect_err("unbalanced replacement")
            .0
            .starts_with("DevengadosTotal")
    );
    let mut unknown: Value = serde_json::from_str(&input("payroll", |_| ())).expect("input");
    unknown["issuer"]["type_environment_id"] = 0.into();
    assert_eq!(
        payroll(&unknown.to_string()),
        Err(Failure("unknown type_environment_id 0".to_owned()))
    );
    let mut unknown_adjustment: Value =
        serde_json::from_str(&input("payroll_adjustment", |_| ())).expect("input");
    unknown_adjustment["issuer"]["type_environment_id"] = 0.into();
    assert_eq!(
        payroll_adjustment(&unknown_adjustment.to_string()),
        Err(Failure("unknown type_environment_id 0".to_owned()))
    );
    assert_eq!(
        payroll_adjustment("{}"),
        Err(Failure(
            "missing field `issuer` at line 1 column 2".to_owned()
        ))
    );
}
