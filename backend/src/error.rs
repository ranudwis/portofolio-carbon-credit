//! Errors shared by the simulated endpoints.
//!
//! Every exported endpoint returns `Result<JsValue, JsValue>`: `Ok` becomes the
//! resolved value and `Err` becomes a rejected promise, standing in for an HTTP
//! response body and a non-2xx status respectively.

use wasm_bindgen::JsValue;

/// Turn any Rust error into a rejection value.
pub fn to_js(err: impl std::fmt::Debug) -> JsValue {
    JsValue::from_str(&format!("{err:?}"))
}

/// Build a rejection value shaped like an HTTP error:
/// `{ status: 404, message: "user not found" }`.
pub fn api_error(status: u16, message: &str) -> JsValue {
    let error = js_sys::Object::new();

    let _ = js_sys::Reflect::set(&error, &"status".into(), &status.into());
    let _ = js_sys::Reflect::set(&error, &"message".into(), &JsValue::from_str(message));

    error.into()
}
