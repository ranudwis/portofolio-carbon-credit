//! `tenant` endpoints.

use indexed_db_futures::prelude::*;
use wasm_bindgen::prelude::*;

use crate::db::connection;
use crate::entity::tenant;
use crate::error::to_js;

/// `GET /tenant`
#[wasm_bindgen(js_name = listTenants)]
pub async fn list_tenants() -> Result<Vec<tenant::Model>, JsValue> {
    let db = connection().await?;

    let tx = db.transaction(tenant::STORE.name).build().map_err(to_js)?;
    let store = tx.object_store(tenant::STORE.name).map_err(to_js)?;
    let mut rows: Vec<tenant::Model> = store
        .get_all::<tenant::Model>()
        .serde()
        .map_err(to_js)?
        .await
        .map_err(to_js)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(to_js)?;

    rows.sort_by(|a, b| {
        a.title
            .to_lowercase()
            .cmp(&b.title.to_lowercase())
            .then_with(|| a.id.cmp(&b.id))
    });

    Ok(rows)
}
