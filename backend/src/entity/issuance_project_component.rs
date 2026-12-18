//! `issuance_project_component` — the amount an issuance gives one project
//! component, its source account, and the transaction that moves it.

use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

use super::StoreDef;

pub const STORE: StoreDef = StoreDef::new("issuance_project_component").with_indexes(&[
    "issuance_id",
    "project_component_id",
    "account_id",
]);

/// A row of `issuance_project_component`.
#[wasm_bindgen(getter_with_clone, js_name = IssuanceProjectComponent)]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Model {
    pub id: String,
    pub issuance_id: String,
    pub project_component_id: String,
    pub amount: f64,
    pub account_id: String,
    pub is_issued: bool,
    pub transaction_id: Option<String>,
}

/// Columns of `issuance_project_component`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Column {
    Id,
    IssuanceId,
    ProjectComponentId,
    Amount,
    AccountId,
    IsIssued,
    TransactionId,
}

impl Column {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Id => "id",
            Self::IssuanceId => "issuance_id",
            Self::ProjectComponentId => "project_component_id",
            Self::Amount => "amount",
            Self::AccountId => "account_id",
            Self::IsIssued => "is_issued",
            Self::TransactionId => "transaction_id",
        }
    }
}

/// Relations of `issuance_project_component`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Relation {
    Issuance,
    ProjectComponent,
    Account,
    Transaction,
}

impl Relation {
    pub const fn to_table(self) -> &'static str {
        match self {
            Self::Issuance => "issuance",
            Self::ProjectComponent => "project_component",
            Self::Account => "account",
            Self::Transaction => "transaction",
        }
    }
}
