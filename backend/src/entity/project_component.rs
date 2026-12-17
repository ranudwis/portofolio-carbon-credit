//! `project_component` — a GPS polygon inside a project, with its own carbon
//! category and source account.

use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

use super::{GeoPoint, StoreDef};

pub const STORE: StoreDef =
    StoreDef::new("project_component").with_indexes(&["project_id", "carbon_category_id"]);

/// A row of `project_component`.
#[wasm_bindgen(getter_with_clone, js_name = ProjectComponent)]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Model {
    pub id: String,
    pub project_id: String,
    pub carbon_category_id: String,
    pub source_account_id: String,
    pub name: String,
    /// GPS polygon ring, in order.
    pub area: Vec<GeoPoint>,
}

/// Columns of `project_component`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Column {
    Id,
    ProjectId,
    CarbonCategoryId,
    SourceAccountId,
    Name,
    Area,
}

impl Column {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Id => "id",
            Self::ProjectId => "project_id",
            Self::CarbonCategoryId => "carbon_category_id",
            Self::SourceAccountId => "source_account_id",
            Self::Name => "name",
            Self::Area => "area",
        }
    }
}

/// Relations of `project_component`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Relation {
    Project,
    CarbonCategory,
    SourceAccount,
    IssuanceProjectComponent,
}

impl Relation {
    pub const fn to_table(self) -> &'static str {
        match self {
            Self::Project => "project",
            Self::CarbonCategory => "carbon_category",
            Self::SourceAccount => "account",
            Self::IssuanceProjectComponent => "issuance_project_component",
        }
    }
}
