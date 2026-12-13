use dian::unique_code::{self, Stamp, Stamped};
use serde::Deserialize;

use crate::Failure;
use crate::json::{Json, objects};

#[derive(Deserialize)]
struct StampRequest {
    xml: String,
    software_id: String,
    software_pin: String,
    technical_key: Option<String>,
}

objects! {
    Stamped { xml, code, qr }
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen)]
pub fn stamp(request: &str) -> Result<String, Failure> {
    let request: StampRequest = serde_json::from_str(request)?;
    let stamp = Stamp {
        software_id: &request.software_id,
        software_pin: &request.software_pin,
        technical_key: request.technical_key.as_deref(),
    };
    Ok(unique_code::stamp(&request.xml, &stamp)?.json().to_string())
}
