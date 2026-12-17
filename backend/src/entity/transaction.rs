//! `transaction` — a double-entry move of credits between two accounts.

use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

use super::StoreDef;

pub const STORE: StoreDef = StoreDef::new("transaction").with_indexes(&["debit_to", "credit_from"]);

/// A row of `transaction`.
#[wasm_bindgen(getter_with_clone, js_name = Transaction)]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Model {
    pub id: String,
    /// Account credited by this transaction.
    pub debit_to: String,
    /// Account debited by this transaction.
    pub credit_from: String,
    pub amount: f64,
    /// Creation time, ISO-8601.
    pub created: String,
}

/// Columns of `transaction`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Column {
    Id,
    DebitTo,
    CreditFrom,
    Amount,
    Created,
}

impl Column {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Id => "id",
            Self::DebitTo => "debit_to",
            Self::CreditFrom => "credit_from",
            Self::Amount => "amount",
            Self::Created => "created",
        }
    }
}

/// Relations of `transaction`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Relation {
    DebitTo,
    CreditFrom,
    IssuanceProjectComponent,
}

impl Relation {
    pub const fn to_table(self) -> &'static str {
        match self {
            Self::DebitTo | Self::CreditFrom => "account",
            Self::IssuanceProjectComponent => "issuance_project_component",
        }
    }
}
