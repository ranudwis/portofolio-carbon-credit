//! Entities mirrored from `plan/entity.puml`.
//!
//! One module per entity, SeaORM style: a `Model` row type, a `Column` enum and
//! a `Relation` enum. Each module also exposes a [`StoreDef`] describing the
//! IndexedDB object store it lives in, and [`ALL`] lists them in creation order.
//!
//! IndexedDB is a key-value store, so there are no joins: relations are just
//! foreign-key fields, exposed here as a `Relation` enum so the intent from the
//! diagram stays visible in code.

use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

pub mod account;
pub mod account_project_component;
pub mod carbon_category;
pub mod data;
pub mod data_history;
pub mod dataset;
pub mod dataset_file;
pub mod group;
pub mod group_role;
pub mod issuance;
pub mod issuance_project_component;
pub mod project;
pub mod project_component;
pub mod report;
pub mod tenant;
pub mod transaction;
pub mod transaction_project_component;
pub mod user;
pub mod user_group;

pub use account::Model as Account;
pub use account_project_component::Model as AccountProjectComponent;
pub use carbon_category::Model as CarbonCategory;
pub use data::Model as Data;
pub use data_history::Model as DataHistory;
pub use dataset::Model as Dataset;
pub use dataset_file::Model as DatasetFile;
pub use group::Model as Group;
pub use group_role::Model as GroupRole;
pub use issuance::Model as Issuance;
pub use issuance_project_component::Model as IssuanceProjectComponent;
pub use project::Model as Project;
pub use project_component::Model as ProjectComponent;
pub use report::Model as Report;
pub use tenant::Model as Tenant;
pub use transaction::Model as Transaction;
pub use transaction_project_component::Model as TransactionProjectComponent;
pub use user::Model as User;
pub use user_group::Model as UserGroup;

/// A GPS coordinate, used by `project_component.area`.
#[wasm_bindgen]
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GeoPoint {
    pub lat: f64,
    pub lng: f64,
}

/// Description of an IndexedDB object store.
#[derive(Debug, Clone, Copy)]
pub struct StoreDef {
    /// Object store name, matching its table in `plan/entity.puml`.
    pub name: &'static str,
    /// In-line key path. Every entity uses its `id` column.
    pub key_path: &'static str,
    /// Secondary indexes, used for lookups by foreign key.
    pub indexes: &'static [&'static str],
    /// Secondary indexes that must reject duplicate values.
    pub unique_indexes: &'static [&'static str],
}

impl StoreDef {
    /// Define a store keyed by `id`, with no secondary indexes.
    pub const fn new(name: &'static str) -> Self {
        Self {
            name,
            key_path: "id",
            indexes: &[],
            unique_indexes: &[],
        }
    }

    /// Add non-unique secondary indexes.
    pub const fn with_indexes(self, indexes: &'static [&'static str]) -> Self {
        Self {
            name: self.name,
            key_path: self.key_path,
            indexes,
            unique_indexes: self.unique_indexes,
        }
    }

    /// Add unique secondary indexes.
    pub const fn with_unique_indexes(self, indexes: &'static [&'static str]) -> Self {
        Self {
            name: self.name,
            key_path: self.key_path,
            indexes: self.indexes,
            unique_indexes: indexes,
        }
    }
}

/// Every object store, in creation order.
pub const ALL: &[StoreDef] = &[
    tenant::STORE,
    project::STORE,
    carbon_category::STORE,
    project_component::STORE,
    user::STORE,
    group::STORE,
    group_role::STORE,
    user_group::STORE,
    dataset::STORE,
    dataset_file::STORE,
    data::STORE,
    data_history::STORE,
    report::STORE,
    account::STORE,
    account_project_component::STORE,
    issuance::STORE,
    issuance_project_component::STORE,
    transaction::STORE,
    transaction_project_component::STORE,
];
