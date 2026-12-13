use dian_signature::{Credentials, EnvelopedSignature};
use serde::Deserialize;
use serde_json::json;

use crate::Failure;

#[derive(Deserialize)]
struct Keystore {
    password: String,
}

#[derive(Deserialize)]
struct SigningRequest {
    xml: String,
    password: String,
    extension_content_position: usize,
    signing_time: String,
    claimed_role: String,
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen)]
pub fn credentials(request: &str, pkcs12: &[u8]) -> Result<String, Failure> {
    let keystore: Keystore = serde_json::from_str(request)?;
    let credentials = Credentials::from_pkcs12(pkcs12, &keystore.password)?;
    Ok(json!({ "certificate": credentials.certificate_base64(), "valid_until": credentials.valid_until() }).to_string())
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen(js_name = signDocument))]
pub fn sign_document(request: &str, pkcs12: &[u8]) -> Result<String, Failure> {
    let request: SigningRequest = serde_json::from_str(request)?;
    let credentials = Credentials::from_pkcs12(pkcs12, &request.password)?;
    let signature = EnvelopedSignature {
        credentials: &credentials,
        extension_content_position: request.extension_content_position,
        signing_time: &request.signing_time,
        claimed_role: &request.claimed_role,
    };
    Ok(dian_signature::sign_document(&request.xml, &signature)?)
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen(js_name = verifyDocument))]
pub fn verify_document(xml: &str) -> Result<(), Failure> {
    Ok(dian_signature::verify_document(xml)?)
}
