use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use dian_payroll::adjustment::{AdjustmentRequest, render_adjustment};
use dian_payroll::payroll::{PayrollRequest, render_payroll};

use crate::adjustment::{deletion, replacement};
use crate::payroll::{basic, complete};
use crate::support::{TIME, company, issuer};

const SIGNATURE_SLOT: &str = "<ext:ExtensionContent/>";

fn validate(xml: &str, schema: &str) {
    let signed = xml.replacen(
        SIGNATURE_SLOT,
        "<ext:ExtensionContent><ds:Signature/></ext:ExtensionContent>",
        1,
    );
    let xsd = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/xsd/payroll")
        .join(schema);
    let mut xmllint = Command::new("xmllint")
        .args(["--noout", "--schema"])
        .arg(xsd)
        .arg("-")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("xmllint from libxml2 validates XML schemas");
    xmllint
        .stdin
        .take()
        .expect("xmllint input")
        .write_all(signed.as_bytes())
        .expect("document sent to xmllint");
    let output = xmllint.wait_with_output().expect("xmllint finished");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn payroll(value: serde_json::Value) -> String {
    let company = company();
    let request: PayrollRequest = serde_json::from_value(value).expect("payroll request");
    render_payroll(&request, &issuer(&company), TIME)
        .expect("balanced payroll")
        .xml
}

fn adjustment(value: serde_json::Value) -> String {
    let company = company();
    let request: AdjustmentRequest = serde_json::from_value(value).expect("adjustment request");
    render_adjustment(&request, &issuer(&company), TIME)
        .expect("balanced adjustment")
        .xml
}

#[test]
fn complete_and_basic_payrolls_satisfy_the_dian_schema() {
    for request in [complete(), basic()] {
        let xml = payroll(request);
        assert!(xml.contains(SIGNATURE_SLOT));
        validate(&xml, "NominaIndividualElectronicaXSDV1.0.6.xsd");
    }
}

#[test]
fn replacement_and_deletion_notes_satisfy_the_dian_schema() {
    for request in [replacement(), deletion()] {
        validate(
            &adjustment(request),
            "NominaIndividualDeAjusteElectronicaXSDV1.0.6.xsd",
        );
    }
}
