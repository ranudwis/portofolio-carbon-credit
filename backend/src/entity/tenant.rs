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
}

/// Columns of `tenant`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Column {
    Id,
    Title,
}

impl Column {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Id => "id",
            Self::Title => "title",
        }
    }
}

/// Relations of `tenant`, as declared in `plan/entity.puml`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Relation {
    TenantCarbonCategoryAccount,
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
            Self::TenantCarbonCategoryAccount => "tenant_carbon_category_account",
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
