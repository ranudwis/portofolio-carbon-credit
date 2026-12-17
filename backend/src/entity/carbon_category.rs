//! `carbon_category` — durable capture, avoidance, nature-based removal, ...

use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

use super::StoreDef;

pub const STORE: StoreDef = StoreDef::new("carbon_category");

/// A row of `carbon_category`.
#[wasm_bindgen(getter_with_clone, js_name = CarbonCategory)]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Model {
    pub id: String,
    pub name: String,
}

/// Columns of `carbon_category`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Column {
    Id,
    Name,
}

impl Column {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Id => "id",
            Self::Name => "name",
        }
    }
}

/// Relations of `carbon_category`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Relation {
    TenantCarbonCategoryAccount,
    ProjectComponent,
}

impl Relation {
    pub const fn to_table(self) -> &'static str {
        match self {
            Self::TenantCarbonCategoryAccount => "tenant_carbon_category_account",
            Self::ProjectComponent => "project_component",
        }
    }
}
