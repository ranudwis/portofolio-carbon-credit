//! `user` — a member of a tenant.

use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

use super::StoreDef;

pub const STORE: StoreDef = StoreDef::new("user")
    .with_indexes(&["tenant_id"])
    .with_unique_indexes(&["username"]);

/// A row of `user`.
#[wasm_bindgen(getter_with_clone, js_name = User)]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Model {
    pub id: String,
    pub tenant_id: String,
    pub name: String,
    pub username: String,
}

/// Columns of `user`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Column {
    Id,
    TenantId,
    Name,
    Username,
}

impl Column {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Id => "id",
            Self::TenantId => "tenant_id",
            Self::Name => "name",
            Self::Username => "username",
        }
    }
}

/// Relations of `user`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Relation {
    Tenant,
    UserGroup,
}

impl Relation {
    pub const fn to_table(self) -> &'static str {
        match self {
            Self::Tenant => "tenant",
            Self::UserGroup => "user_group",
        }
    }
}
