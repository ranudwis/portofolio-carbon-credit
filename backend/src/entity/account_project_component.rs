//! `account_project_component` — links an account to a project component so
//! credits held in the account can be traced back to their source.

use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

use super::StoreDef;

pub const STORE: StoreDef = StoreDef::new("account_project_component")
    .with_indexes(&["account_id", "project_component_id"]);

/// A row of `account_project_component`.
#[wasm_bindgen(getter_with_clone, js_name = AccountProjectComponent)]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Model {
    pub id: String,
    pub account_id: String,
    pub project_component_id: String,
}

/// Columns of `account_project_component`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Column {
    Id,
    AccountId,
    ProjectComponentId,
}

impl Column {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Id => "id",
            Self::AccountId => "account_id",
            Self::ProjectComponentId => "project_component_id",
        }
    }
}

/// Relations of `account_project_component`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Relation {
    Account,
    ProjectComponent,
    TransactionProjectComponent,
}

impl Relation {
    pub const fn to_table(self) -> &'static str {
        match self {
            Self::Account => "account",
            Self::ProjectComponent => "project_component",
            Self::TransactionProjectComponent => "transaction_project_component",
        }
    }
}
