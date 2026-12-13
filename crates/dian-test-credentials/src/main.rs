use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::json;

fn main() -> std::io::Result<()> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or_else(|| std::io::Error::other("usage: dian-test-credentials <keystore.json>"))?;
    let keystore = dian_test_credentials::modern();
    let document = json!({
        "password": keystore.password,
        "pkcs12": STANDARD.encode(&keystore.pkcs12),
    });
    std::fs::write(path, document.to_string())
}
