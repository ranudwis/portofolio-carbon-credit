//! `account` — a ledger account; credits enter, move between accounts and are
//! retired.

use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

use super::StoreDef;

pub const STORE: StoreDef = StoreDef::new("account").with_indexes(&["tenant_id"]);

/// A row of `account`.
#[wasm_bindgen(getter_with_clone, js_name = Account)]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Model {
    pub id: String,
    pub tenant_id: String,
    pub title: String,
}

/// Columns of `account`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Column {
    Id,
    TenantId,
    Title,
}

impl Column {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Id => "id",
            Self::TenantId => "tenant_id",
            Self::Title => "title",
        }
    }
}

/// Relations of `account`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Relation {
    Tenant,
    AccountProjectComponent,
}

impl Relation {
    pub const fn to_table(self) -> &'static str {
        match self {
            Self::Tenant => "tenant",
            Self::AccountProjectComponent => "account_project_component",
        }
    }
}
