#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen(js_name = checkDigit))]
#[must_use]
pub fn check_digit(identification_number: &str) -> Option<u32> {
    dian::parties::check_digit(identification_number)
}
