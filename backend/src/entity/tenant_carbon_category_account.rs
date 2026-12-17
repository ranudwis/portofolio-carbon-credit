//! `tenant_carbon_category_account` — the holding and retired accounts a tenant
//! owns per carbon category.

use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

use super::StoreDef;

pub const STORE: StoreDef = StoreDef::new("tenant_carbon_category_account")
    .with_indexes(&["tenant_id", "carbon_category_id"]);

/// A row of `tenant_carbon_category_account`.
#[wasm_bindgen(getter_with_clone, js_name = TenantCarbonCategoryAccount)]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Model {
    pub id: String,
    pub tenant_id: String,
    pub carbon_category_id: String,
    pub holding_account_id: String,
    pub retired_account_id: String,
}

/// Columns of `tenant_carbon_category_account`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Column {
    Id,
    TenantId,
    CarbonCategoryId,
    HoldingAccountId,
    RetiredAccountId,
}

impl Column {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Id => "id",
            Self::TenantId => "tenant_id",
            Self::CarbonCategoryId => "carbon_category_id",
            Self::HoldingAccountId => "holding_account_id",
            Self::RetiredAccountId => "retired_account_id",
        }
    }
}

/// Relations of `tenant_carbon_category_account`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Relation {
    Tenant,
    CarbonCategory,
    HoldingAccount,
    RetiredAccount,
}

impl Relation {
    pub const fn to_table(self) -> &'static str {
        match self {
            Self::Tenant => "tenant",
            Self::CarbonCategory => "carbon_category",
            Self::HoldingAccount => "account",
            Self::RetiredAccount => "account",
        }
    }
}
