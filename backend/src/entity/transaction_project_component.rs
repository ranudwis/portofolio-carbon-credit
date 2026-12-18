//! `transaction_project_component` — one project-component line of a
//! transaction, moving credits between two account-project-component rows.

use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

use super::StoreDef;

pub const STORE: StoreDef = StoreDef::new("transaction_project_component").with_indexes(&[
    "transaction_id",
    "debit_to",
    "credit_from",
]);

/// A row of `transaction_project_component`.
#[wasm_bindgen(getter_with_clone, js_name = TransactionProjectComponent)]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Model {
    pub id: String,
    pub transaction_id: String,
    /// `account_project_component` credited by this line.
    pub debit_to: String,
    /// `account_project_component` debited by this line.
    pub credit_from: String,
    pub amount: f64,
}

/// Columns of `transaction_project_component`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Column {
    Id,
    TransactionId,
    DebitTo,
    CreditFrom,
    Amount,
}

impl Column {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Id => "id",
            Self::TransactionId => "transaction_id",
            Self::DebitTo => "debit_to",
            Self::CreditFrom => "credit_from",
            Self::Amount => "amount",
        }
    }
}

/// Relations of `transaction_project_component`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Relation {
    Transaction,
    DebitTo,
    CreditFrom,
}

impl Relation {
    pub const fn to_table(self) -> &'static str {
        match self {
            Self::Transaction => "transaction",
            Self::DebitTo | Self::CreditFrom => "account_project_component",
        }
    }
}
