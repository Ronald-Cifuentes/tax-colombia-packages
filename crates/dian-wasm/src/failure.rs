use std::fmt::Display;

#[derive(Debug, PartialEq, Eq)]
pub struct Failure(pub String);

impl<E: Display> From<E> for Failure {
    fn from(error: E) -> Self {
        Self(error.to_string())
    }
}

#[cfg(target_arch = "wasm32")]
impl From<Failure> for wasm_bindgen::JsValue {
    fn from(failure: Failure) -> Self {
        wasm_bindgen::JsError::new(&failure.0).into()
    }
}
