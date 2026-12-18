//! `reset` endpoint.

use wasm_bindgen::prelude::*;

use crate::api::seed;
use crate::db;

/// `POST /reset` — delete the local database, recreate its schema, and re-seed
/// demo data.
#[wasm_bindgen(js_name = resetDatabase)]
pub async fn reset_database() -> Result<(), JsValue> {
    db::delete_database().await?;
    seed::seed().await
}
