//! `report` — a capped, reproducible computation over a period.

use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

use super::StoreDef;

pub const STORE: StoreDef = StoreDef::new("report").with_indexes(&["tenant_id", "period_end"]);

/// Algorithms that turn measured data into carbon credits.
#[wasm_bindgen]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AlgorithmVersion {
    /// For this portfolio we assume the volume is the same as the biomass, then
    /// multiply it by 0.5 to get carbon stock, then again with 3.67 CO2 to
    /// carbon ratio.
    DummySum,
}

impl AlgorithmVersion {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::DummySum => "DummySum",
        }
    }
}

/// A row of `report`.
#[wasm_bindgen(getter_with_clone, js_name = Report)]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Model {
    pub id: String,
    pub tenant_id: String,
    /// Inclusive period start, `YYYY-MM-DD`.
    pub period_start: String,
    /// Inclusive period end, `YYYY-MM-DD`.
    pub period_end: String,
    #[wasm_bindgen(skip)]
    pub algorithm_version: AlgorithmVersion,
    /// Creation time, ISO-8601.
    pub created: String,
}

/// Columns of `report`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Column {
    Id,
    TenantId,
    PeriodStart,
    PeriodEnd,
    AlgorithmVersion,
    Created,
}

impl Column {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Id => "id",
            Self::TenantId => "tenant_id",
            Self::PeriodStart => "period_start",
            Self::PeriodEnd => "period_end",
            Self::AlgorithmVersion => "algorithm_version",
            Self::Created => "created",
        }
    }
}

/// Relations of `report`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Relation {
    Tenant,
    Issuance,
}

impl Relation {
    pub const fn to_table(self) -> &'static str {
        match self {
            Self::Tenant => "tenant",
            Self::Issuance => "issuance",
        }
    }
}
