//! `user` endpoints.

use indexed_db_futures::prelude::*;
use indexed_db_futures::transaction::TransactionMode;
use wasm_bindgen::prelude::*;

use crate::db::connection;
use crate::entity::user::{self, Model};
use crate::error::{api_error, to_js};

/// `GET /user/{id}`
#[wasm_bindgen(js_name = getUser)]
pub async fn get_user(id: String) -> Result<Model, JsValue> {
    let db = connection().await?;

    let tx = db.transaction(user::STORE.name).build().map_err(to_js)?;
    let store = tx.object_store(user::STORE.name).map_err(to_js)?;
    let row: Option<Model> = store.get(id).serde().map_err(to_js)?.await.map_err(to_js)?;

    row.ok_or_else(|| api_error(404, "user not found"))
}

/// `POST /user`
#[wasm_bindgen(js_name = createUser)]
pub async fn create_user(payload: JsValue) -> Result<Model, JsValue> {
    let row: Model = serde_wasm_bindgen::from_value(payload).map_err(to_js)?;

    let db = connection().await?;

    let tx = db
        .transaction(user::STORE.name)
        .with_mode(TransactionMode::Readwrite)
        .build()
        .map_err(to_js)?;
    let store = tx.object_store(user::STORE.name).map_err(to_js)?;

    store
        .add(&row)
        .serde()
        .map_err(to_js)?
        .await
        .map_err(to_js)?;
    tx.commit().await.map_err(to_js)?;

    Ok(row)
}
