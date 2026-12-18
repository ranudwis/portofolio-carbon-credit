//! `group_role` — a role granted to a group.

use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

use super::StoreDef;

pub const STORE: StoreDef = StoreDef::new("group_role").with_indexes(&["group_id"]);

/// A permission granted to a group.
#[wasm_bindgen]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Role {
    Analytic,
    ReportCreate,
    CreditMoveToOtherTenant,
    CreditRetire,
    IssuanceCreate,
    ProjectComponentManage,
}

impl Role {
    /// Every role, in declaration order.
    pub const ALL: [Role; 6] = [
        Role::Analytic,
        Role::ReportCreate,
        Role::CreditMoveToOtherTenant,
        Role::CreditRetire,
        Role::IssuanceCreate,
        Role::ProjectComponentManage,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Analytic => "Analytic",
            Self::ReportCreate => "ReportCreate",
            Self::CreditMoveToOtherTenant => "CreditMoveToOtherTenant",
            Self::CreditRetire => "CreditRetire",
            Self::IssuanceCreate => "IssuanceCreate",
            Self::ProjectComponentManage => "ProjectComponentManage",
        }
    }
}

/// A row of `group_role`.
#[wasm_bindgen(getter_with_clone, js_name = GroupRole)]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Model {
    pub id: String,
    pub group_id: String,
    #[wasm_bindgen(skip)]
    pub role: Role,
}

/// Columns of `group_role`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Column {
    Id,
    GroupId,
    Role,
}

impl Column {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Id => "id",
            Self::GroupId => "group_id",
            Self::Role => "role",
        }
    }
}

/// Relations of `group_role`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Relation {
    Group,
}

impl Relation {
    pub const fn to_table(self) -> &'static str {
        match self {
            Self::Group => "group",
        }
    }
}
