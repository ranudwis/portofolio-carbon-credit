//! `tenant` — an organisation using the platform.

use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

use super::StoreDef;

pub const STORE: StoreDef = StoreDef::new("tenant");

/// A row of `tenant`.
#[wasm_bindgen(getter_with_clone, js_name = Tenant)]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Model {
    pub id: String,
    pub title: String,
    pub holding_account_id: String,
    pub retired_account_id: String,
}

/// Columns of `tenant`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Column {
    Id,
    Title,
    HoldingAccountId,
    RetiredAccountId,
}

impl Column {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Id => "id",
            Self::Title => "title",
            Self::HoldingAccountId => "holding_account_id",
            Self::RetiredAccountId => "retired_account_id",
        }
    }
}

/// Relations of `tenant`, as declared in `plan/entity.puml`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Relation {
    HoldingAccount,
    RetiredAccount,
    Project,
    User,
    Group,
    Dataset,
    Data,
    Report,
    Account,
}

impl Relation {
    pub const fn to_table(self) -> &'static str {
        match self {
            Self::HoldingAccount | Self::RetiredAccount => "account",
            Self::Project => "project",
            Self::User => "user",
            Self::Group => "group",
            Self::Dataset => "dataset",
            Self::Data => "data",
            Self::Report => "report",
            Self::Account => "account",
        }
    }
}
