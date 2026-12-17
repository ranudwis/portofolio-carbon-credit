//! `dataset` — a named upload of measured data.

use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

use super::StoreDef;

pub const STORE: StoreDef = StoreDef::new("dataset").with_indexes(&["tenant_id"]);

/// A row of `dataset`.
#[wasm_bindgen(getter_with_clone, js_name = Dataset)]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Model {
    pub id: String,
    pub tenant_id: String,
    pub name: String,
    /// Creation time, ISO-8601.
    pub created: String,
}

/// Columns of `dataset`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Column {
    Id,
    TenantId,
    Name,
    Created,
}

impl Column {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Id => "id",
            Self::TenantId => "tenant_id",
            Self::Name => "name",
            Self::Created => "created",
        }
    }
}

/// Relations of `dataset`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Relation {
    Tenant,
    DatasetFile,
}

impl Relation {
    pub const fn to_table(self) -> &'static str {
        match self {
            Self::Tenant => "tenant",
            Self::DatasetFile => "dataset_file",
        }
    }
}
