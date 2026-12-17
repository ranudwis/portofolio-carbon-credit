//! `data` — a measurement, versioned over time by `data_history`.

use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

use super::StoreDef;

pub const STORE: StoreDef = StoreDef::new("data").with_indexes(&["tenant_id", "effective_at"]);

/// A row of `data`.
#[wasm_bindgen(getter_with_clone, js_name = Data)]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Model {
    pub id: String,
    pub tenant_id: String,
    /// When the measurement applies, ISO-8601.
    pub effective_at: String,
}

/// Columns of `data`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Column {
    Id,
    TenantId,
    EffectiveAt,
}

impl Column {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Id => "id",
            Self::TenantId => "tenant_id",
            Self::EffectiveAt => "effective_at",
        }
    }
}

/// Relations of `data`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Relation {
    Tenant,
    DataHistory,
}

impl Relation {
    pub const fn to_table(self) -> &'static str {
        match self {
            Self::Tenant => "tenant",
            Self::DataHistory => "data_history",
        }
    }
}
