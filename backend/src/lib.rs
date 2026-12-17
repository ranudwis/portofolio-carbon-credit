//! Carbon backend, compiled to WebAssembly.
//!
//! There is no server: this crate simulates an API that runs in the browser,
//! with IndexedDB as its database. See [`api`] for the exported endpoints and
//! [`entity`] for the schema declared in `plan/entity.puml`.

pub mod algorithm;
pub mod api;
mod error;
mod utils;

pub mod db;
pub mod entity;

use wasm_bindgen::prelude::*;

/// Runs once when the wasm module is instantiated.
#[wasm_bindgen(start)]
pub fn start() {
    utils::set_panic_hook();
}
