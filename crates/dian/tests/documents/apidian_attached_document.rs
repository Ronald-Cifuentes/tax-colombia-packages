use dian::attached_document::{Container, render_attached_document};
use dian::parties::Customer;

use crate::support::{SOFTWARE_ID, TESTING_CATALOG, issuer, moment, normalized, oracle_company};

#[test]
fn attached_document_matches_apidian() {
    let request: serde_json::Value = serde_json::from_str(include_str!(
        "../fixtures/apidian/invoice-contingency-4/request.json"
    ))
    .expect("apidian request");
    let customer: Customer = serde_json::from_value(request["customer"].clone()).expect("customer");
    let company = oracle_company();
    let container = Container {
        document: include_str!("../fixtures/apidian/attached-document/signed-document.xml"),
        application_response: include_str!(
            "../fixtures/apidian/attached-document/application-response.xml"
        ),
        code: "9c467d1ba5db3ffd1369c53333c7c2536ead194c24b4ccedfec3f53545bba1be22454d114df50564f64e69f8377f5954",
    };
    let rendered = render_attached_document(
        &container,
        &issuer(&company, SOFTWARE_ID, TESTING_CATALOG),
        Some(&customer.party()),
        moment("12:29:57"),
    )
    .expect("attached document");
    assert_eq!(
        normalized(&rendered),
        normalized(include_str!(
            "../fixtures/apidian/attached-document/unsigned.xml"
        ))
    );
}
