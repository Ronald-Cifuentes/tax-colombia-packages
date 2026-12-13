use serde_json::{Value, json};

pub fn fixture() -> Value {
    let mut fixture: Value = serde_json::from_str(include_str!("../fixtures/documents.json"))
        .expect("documents fixture");
    fixture["signature"]["password"] = dian_test_credentials::modern().password.as_str().into();
    fixture
}

pub fn rendering(document: &str) -> Value {
    let fixture = fixture();
    json!({
        "issuer": fixture["issuer"],
        "today": fixture["today"],
        "resolution": fixture[document]["resolution"],
        "request": fixture[document]["request"],
    })
}
