//! `group` — a permission group inside a tenant.

use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

use super::StoreDef;

pub const STORE: StoreDef = StoreDef::new("group").with_indexes(&["tenant_id"]);

/// A row of `group`.
#[wasm_bindgen(getter_with_clone, js_name = Group)]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Model {
    pub id: String,
    pub tenant_id: String,
    pub title: String,
}

/// Columns of `group`.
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

/// Relations of `group`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Relation {
    Tenant,
    GroupRole,
    UserGroup,
}

impl Relation {
    pub const fn to_table(self) -> &'static str {
        match self {
            Self::Tenant => "tenant",
            Self::GroupRole => "group_role",
            Self::UserGroup => "user_group",
        }
    }
}
