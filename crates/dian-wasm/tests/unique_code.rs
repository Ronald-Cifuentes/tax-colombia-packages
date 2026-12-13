mod support;

use dian::unique_code::{self, Stamp};
use dian_wasm::Failure;
use dian_wasm::documents::{credit_note, invoice};
use dian_wasm::unique_code::stamp;
use serde_json::{Value, json};

const APIDIAN_CUFE: &str = "af8eaffc8985ba3c76ed45c8ca6999b19486b00f191ec9c5fc61293aabb9a9ffd0b213e5c96e3e45542123714ebff359";
const SOFTWARE_ID: &str = "a3b1c2d4-0000-4000-8000-000000000001";
const PIN: &str = "12345";

fn stamped(xml: &str, technical_key: Option<&str>) -> Value {
    let request = json!({ "xml": xml, "software_id": SOFTWARE_ID, "software_pin": PIN, "technical_key": technical_key });
    serde_json::from_str(&stamp(&request.to_string()).expect("stamped document"))
        .expect("stamp output")
}

#[test]
fn invoice_cufe_and_qr_match_the_ones_apidian_computed() {
    let xml = invoice(&support::rendering("invoice").to_string()).expect("rendered invoice");
    let output = stamped(&xml, Some("fc8eac422eba16e22ffd8c6f94b3f40a6e38162c"));
    assert_eq!(output["code"], APIDIAN_CUFE);
    assert_eq!(
        output["qr"],
        format!(
            "https://catalogo-vpfe-hab.dian.gov.co/document/searchqr?documentkey={APIDIAN_CUFE}"
        )
    );
    assert!(
        output["xml"]
            .as_str()
            .expect("xml")
            .contains(&format!(">{APIDIAN_CUFE}</cbc:UUID>"))
    );
}

#[test]
fn notes_are_stamped_with_the_software_pin_like_the_engine() {
    let xml =
        credit_note(&support::rendering("credit_note").to_string()).expect("rendered credit note");
    let engine = unique_code::stamp(
        &xml,
        &Stamp {
            software_id: SOFTWARE_ID,
            software_pin: PIN,
            technical_key: None,
        },
    )
    .expect("engine stamp");
    assert_eq!(stamped(&xml, None)["code"], engine.code);
}

#[test]
fn stamping_errors_are_reported() {
    assert_eq!(
        stamp("{}"),
        Err(Failure("missing field `xml` at line 1 column 2".to_owned()))
    );
    let request = json!({ "xml": "<Invoice/>", "software_id": SOFTWARE_ID, "software_pin": PIN });
    assert_eq!(
        stamp(&request.to_string()),
        Err(Failure("the document has no cbc:ID".to_owned()))
    );
}
