//! `data_history` — immutable snapshots of a `data` row, sourced from a dataset
//! file.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

use super::{GeoPoint, StoreDef};

pub const STORE: StoreDef =
    StoreDef::new("data_history").with_indexes(&["data_id", "dataset_file_id"]);

/// Measurements recorded in `data_history`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Data {
    /// Later would contain sensor data.
    TreeVolume {
        volume: Decimal,
        area: Vec<GeoPoint>,
    },
}

/// A row of `data_history`.
#[wasm_bindgen(getter_with_clone, js_name = DataHistory)]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Model {
    pub id: String,
    /// Owning `data` row. Implied by the `data ||--o{ data_history` relation.
    pub data_id: String,
    pub dataset_file_id: String,
    /// The measured value. Not exposed directly to JavaScript: the typed enum
    /// has no wasm-bindgen representation.
    #[wasm_bindgen(skip)]
    pub data: Data,
    /// Creation time, ISO-8601.
    pub created: String,
}

/// Columns of `data_history`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Column {
    Id,
    DataId,
    DatasetFileId,
    Data,
    Created,
}

impl Column {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Id => "id",
            Self::DataId => "data_id",
            Self::DatasetFileId => "dataset_file_id",
            Self::Data => "data",
            Self::Created => "created",
        }
    }
}

/// Relations of `data_history`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Relation {
    Data,
    DatasetFile,
}

impl Relation {
    pub const fn to_table(self) -> &'static str {
        match self {
            Self::Data => "data",
            Self::DatasetFile => "dataset_file",
        }
    }
}
