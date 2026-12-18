//! `transaction` — a logical move of credits, itemised per project component by
//! `transaction_project_component`.

use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

use super::StoreDef;

pub const STORE: StoreDef = StoreDef::new("transaction");

/// A row of `transaction`.
#[wasm_bindgen(getter_with_clone, js_name = Transaction)]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Model {
    pub id: String,
    /// Creation time, ISO-8601.
    pub created: String,
}

/// Columns of `transaction`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Column {
    Id,
    Created,
}

impl Column {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Id => "id",
            Self::Created => "created",
        }
    }
}

/// Relations of `transaction`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Relation {
    IssuanceProjectComponent,
    TransactionProjectComponent,
}

impl Relation {
    pub const fn to_table(self) -> &'static str {
        match self {
            Self::IssuanceProjectComponent => "issuance_project_component",
            Self::TransactionProjectComponent => "transaction_project_component",
        }
    }
}
