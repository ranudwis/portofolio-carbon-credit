//! IndexedDB connection and schema management.
//!
//! The backend has no server: every endpoint talks to IndexedDB through this
//! module. [`connection`] opens the database lazily on first use, runs
//! [`upgrade`] when the schema version changes, and caches the handle in a
//! `thread_local` so later calls reuse it.
//!
//! wasm is single-threaded, but JS handles are `!Send`, so a plain `static`
//! cannot hold a [`Database`]; `thread_local` is the wasm-safe equivalent.

use std::cell::RefCell;

use indexed_db_futures::database::Database;
use indexed_db_futures::prelude::*;
use indexed_db_futures::KeyPath;
use wasm_bindgen::JsValue;

use crate::entity::{self, StoreDef};

/// Name of the IndexedDB database.
pub const DB_NAME: &str = "carbon";

/// Schema version. Bump this whenever `entity::ALL` changes shape.
pub const DB_VERSION: u8 = 2;

thread_local! {
    static CONNECTION: RefCell<Option<Database>> = const { RefCell::new(None) };
}

/// Return the shared database connection, opening it on first call.
///
/// Endpoints should call this instead of opening the database themselves: the
/// handle is cloned (it is just a JS reference), so no `RefCell` borrow is held
/// across an `.await`.
pub async fn connection() -> Result<Database, JsValue> {
    if let Some(db) = CONNECTION.with(|cell| cell.borrow().clone()) {
        return Ok(db);
    }

    let db = Database::open(DB_NAME)
        .with_version(DB_VERSION)
        .with_on_upgrade_needed(|event, db| upgrade(event.old_version(), db))
        .await
        .map_err(crate::error::to_js)?;

    CONNECTION.with(|cell| *cell.borrow_mut() = Some(db.clone()));
    Ok(db)
}

/// Close and delete the database, clearing the cached connection so the next
/// caller opens (and upgrades) a fresh database.
pub async fn delete_database() -> Result<(), JsValue> {
    let existing = CONNECTION.with(|cell| cell.borrow_mut().take());
    if let Some(db) = existing {
        db.delete()
            .map_err(crate::error::to_js)?
            .await
            .map_err(crate::error::to_js)?;
    } else {
        Database::delete_by_name(DB_NAME)
            .map_err(crate::error::to_js)?
            .await
            .map_err(crate::error::to_js)?;
    }
    Ok(())
}

/// Bring the database schema up to date.
///
/// Called from the `upgradeneeded` handler. Instead of listing stores per
/// version, it walks [`entity::ALL`] and creates whatever is missing, so the
/// body is idempotent: adding an entity needs only a new module, an entry in
/// `ALL`, and a [`DB_VERSION`] bump. `_old_version` is there for future data
/// migrations, which do need to branch on the version they start from.
///
/// Indexes are created together with their store. Adding an index to a store
/// that already exists needs its own migration, because creating one outside
/// the `versionchange` transaction fails and this crate does not expose that
/// transaction's object stores.
pub fn upgrade(_old_version: f64, db: Database) -> indexed_db_futures::Result<()> {
    let existing: Vec<String> = db.object_store_names().collect();

    for def in entity::ALL {
        if !existing.iter().any(|name| name.as_str() == def.name) {
            create_store(&db, def)?;
        }
    }

    Ok(())
}

fn create_store(db: &Database, def: &StoreDef) -> indexed_db_futures::Result<()> {
    let store = db
        .create_object_store(def.name)
        .with_key_path(KeyPath::from(def.key_path))
        .build()?;

    for name in def.indexes {
        store.create_index(*name, KeyPath::from(*name)).build()?;
    }

    for name in def.unique_indexes {
        store
            .create_index(*name, KeyPath::from(*name))
            .with_unique(true)
            .build()?;
    }

    Ok(())
}
