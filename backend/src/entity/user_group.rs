//! `user_group` — membership of a user in a group.

use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

use super::StoreDef;

pub const STORE: StoreDef = StoreDef::new("user_group").with_indexes(&["group_id", "user_id"]);

/// A row of `user_group`.
#[wasm_bindgen(getter_with_clone, js_name = UserGroup)]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Model {
    pub id: String,
    pub group_id: String,
    pub user_id: String,
}

/// Columns of `user_group`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Column {
    Id,
    GroupId,
    UserId,
}

impl Column {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Id => "id",
            Self::GroupId => "group_id",
            Self::UserId => "user_id",
        }
    }
}

/// Relations of `user_group`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Relation {
    Group,
    User,
}

impl Relation {
    pub const fn to_table(self) -> &'static str {
        match self {
            Self::Group => "group",
            Self::User => "user",
        }
    }
}
