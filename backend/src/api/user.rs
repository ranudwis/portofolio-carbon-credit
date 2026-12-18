//! `user` endpoints.

use indexed_db_futures::prelude::*;
use indexed_db_futures::transaction::TransactionMode;
use wasm_bindgen::prelude::*;

use std::collections::HashSet;

use crate::db::connection;
use crate::entity::{group_role, tenant, user, user_group};
use crate::error::{api_error, to_js};

/// `GET /user/{id}`
#[wasm_bindgen(js_name = getUser)]
pub async fn get_user(id: String) -> Result<user::Model, JsValue> {
    let db = connection().await?;

    let tx = db.transaction(user::STORE.name).build().map_err(to_js)?;
    let store = tx.object_store(user::STORE.name).map_err(to_js)?;
    let row: Option<user::Model> = store.get(id).serde().map_err(to_js)?.await.map_err(to_js)?;

    row.ok_or_else(|| api_error(404, "user not found"))
}

/// `POST /user`
#[wasm_bindgen(js_name = createUser)]
pub async fn create_user(payload: JsValue) -> Result<user::Model, JsValue> {
    let row: user::Model = serde_wasm_bindgen::from_value(payload).map_err(to_js)?;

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

/// `GET /tenant/{tenant_id}/users`
#[wasm_bindgen(js_name = listUsers)]
pub async fn list_users(tenant_id: String) -> Result<Vec<user::Model>, JsValue> {
    let db = connection().await?;

    let tx = db
        .transaction([tenant::STORE.name, user::STORE.name])
        .build()
        .map_err(to_js)?;

    let tenant_store = tx.object_store(tenant::STORE.name).map_err(to_js)?;
    let found: Option<tenant::Model> = tenant_store
        .get(tenant_id.clone())
        .serde()
        .map_err(to_js)?
        .await
        .map_err(to_js)?;
    if found.is_none() {
        return Err(api_error(404, "tenant not found"));
    }

    let user_store = tx.object_store(user::STORE.name).map_err(to_js)?;
    let index = user_store.index("tenant_id").map_err(to_js)?;
    let mut rows: Vec<user::Model> = index
        .get_all::<user::Model>()
        .with_query(tenant_id)
        .serde()
        .map_err(to_js)?
        .await
        .map_err(to_js)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(to_js)?;

    rows.sort_by(|a, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then_with(|| a.username.cmp(&b.username))
    });

    Ok(rows)
}

/// `GET /user/{user_id}/roles` — the roles granted through the user's groups.
#[wasm_bindgen(js_name = listUserRoles)]
pub async fn list_user_roles(user_id: String) -> Result<Vec<String>, JsValue> {
    let db = connection().await?;

    let tx = db
        .transaction([user::STORE.name, user_group::STORE.name])
        .build()
        .map_err(to_js)?;

    let user_store = tx.object_store(user::STORE.name).map_err(to_js)?;
    let found: Option<user::Model> = user_store
        .get(user_id.clone())
        .serde()
        .map_err(to_js)?
        .await
        .map_err(to_js)?;
    if found.is_none() {
        return Err(api_error(404, "user not found"));
    }

    let membership_store = tx.object_store(user_group::STORE.name).map_err(to_js)?;
    let membership_index = membership_store.index("user_id").map_err(to_js)?;
    let memberships: Vec<user_group::Model> = membership_index
        .get_all::<user_group::Model>()
        .with_query(user_id)
        .serde()
        .map_err(to_js)?
        .await
        .map_err(to_js)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(to_js)?;

    let group_ids: HashSet<String> = memberships.into_iter().map(|row| row.group_id).collect();

    let role_tx = db
        .transaction(group_role::STORE.name)
        .build()
        .map_err(to_js)?;
    let role_store = role_tx
        .object_store(group_role::STORE.name)
        .map_err(to_js)?;
    let role_rows: Vec<group_role::Model> = role_store
        .get_all::<group_role::Model>()
        .serde()
        .map_err(to_js)?
        .await
        .map_err(to_js)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(to_js)?;

    let mut roles: Vec<String> = role_rows
        .into_iter()
        .filter(|row| group_ids.contains(&row.group_id))
        .map(|row| row.role.as_str().to_string())
        .collect();
    roles.sort();
    roles.dedup();

    Ok(roles)
}

/// `POST /login`
#[wasm_bindgen(js_name = login)]
pub async fn login(username: String) -> Result<user::Model, JsValue> {
    let db = connection().await?;

    let tx = db.transaction(user::STORE.name).build().map_err(to_js)?;
    let store = tx.object_store(user::STORE.name).map_err(to_js)?;
    let index = store.index("username").map_err(to_js)?;
    let row: Option<user::Model> = index
        .get(username)
        .serde()
        .map_err(to_js)?
        .await
        .map_err(to_js)?;

    row.ok_or_else(|| api_error(404, "user not found"))
}
