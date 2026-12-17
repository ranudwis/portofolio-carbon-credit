//! `dataset_file` — the uploaded file behind a dataset.

use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

use super::StoreDef;

pub const STORE: StoreDef = StoreDef::new("dataset_file").with_indexes(&["dataset_id"]);

/// A row of `dataset_file`.
#[wasm_bindgen(getter_with_clone, js_name = DatasetFile)]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Model {
    pub id: String,
    pub dataset_id: String,
    /// Raw file contents. Stored as a `Uint8Array` in IndexedDB.
    pub file: Vec<u8>,
    pub format_version: String,
}

/// Columns of `dataset_file`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Column {
    Id,
    DatasetId,
    File,
    FormatVersion,
}

impl Column {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Id => "id",
            Self::DatasetId => "dataset_id",
            Self::File => "file",
            Self::FormatVersion => "format_version",
        }
    }
}

/// Relations of `dataset_file`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Relation {
    Dataset,
    DataHistory,
}

impl Relation {
    pub const fn to_table(self) -> &'static str {
        match self {
            Self::Dataset => "dataset",
            Self::DataHistory => "data_history",
        }
    }
}
