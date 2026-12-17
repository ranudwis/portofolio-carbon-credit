//! `issuance` — credits produced by a report.

use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

use super::StoreDef;

pub const STORE: StoreDef = StoreDef::new("issuance").with_indexes(&["report_id"]);

/// A row of `issuance`.
#[wasm_bindgen(getter_with_clone, js_name = Issuance)]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Model {
    pub id: String,
    pub report_id: String,
}

/// Columns of `issuance`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Column {
    Id,
    ReportId,
}

impl Column {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Id => "id",
            Self::ReportId => "report_id",
        }
    }
}

/// Relations of `issuance`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Relation {
    Report,
    IssuanceProjectComponent,
}

impl Relation {
    pub const fn to_table(self) -> &'static str {
        match self {
            Self::Report => "report",
            Self::IssuanceProjectComponent => "issuance_project_component",
        }
    }
}
