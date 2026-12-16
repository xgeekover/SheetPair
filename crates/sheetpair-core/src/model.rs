//! Result types sent to the UI (camelCase JSON) and written to reports.

use serde::{Deserialize, Serialize};

use crate::i18n::Text;
use crate::options::CompareMode;
use crate::value::CellKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Status {
    Same,
    Different,
    LeftOnly,
    RightOnly,
    Error,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileEntry {
    pub path: String,
    pub size: u64,
    /// Unix epoch milliseconds.
    pub modified_ms: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FilePair {
    /// Stable id: the normalised relative path used for pairing.
    pub key: String,
    /// Relative path as found on disk (left side preferred).
    pub name: String,
    pub left: Option<FileEntry>,
    pub right: Option<FileEntry>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PairingResult {
    pub left_root: String,
    pub right_root: String,
    pub pairs: Vec<FilePair>,
    /// Names that collide after normalisation (e.g. `A.xlsx` and `a.xlsx` with
    /// case-insensitive matching). Only the first one is paired.
    pub warnings: Vec<Text>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CellValue {
    pub text: String,
    pub kind: CellKind,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CellDiff {
    /// Column index (0-based) on the left side; letter is for display.
    pub col: usize,
    pub col_letter: String,
    /// Header name of the column, when a header row exists.
    pub column_name: Option<String>,
    pub left: CellValue,
    pub right: CellValue,
}

/// A row on one side, with its Excel row number.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RowRef {
    pub row: usize,
    pub values: Vec<CellValue>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RowDiff {
    pub left_row: usize,
    pub right_row: usize,
    /// How the two rows were paired: same position, same key, or best match.
    pub paired_by: PairedBy,
    /// Only the differing cells.
    pub cells: Vec<CellDiff>,
    /// Full rows (in column-plan order) so the UI can show context.
    pub left_values: Vec<CellValue>,
    pub right_values: Vec<CellValue>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum PairedBy {
    Position,
    Key,
    Similarity,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SheetStats {
    pub left_rows: usize,
    pub right_rows: usize,
    pub left_cols: usize,
    pub right_cols: usize,
    /// Data rows (after the header block) present on both sides.
    pub matched_rows: usize,
    pub modified_rows: usize,
    pub left_only_rows: usize,
    pub right_only_rows: usize,
    pub header_diffs: usize,
    /// Total differing cells across header and modified rows.
    pub cell_diffs: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ColumnIssue {
    pub side: Side,
    pub name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Side {
    Left,
    Right,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SheetResult {
    pub name: String,
    pub right_name: Option<String>,
    pub status: Status,
    pub mode: CompareMode,
    pub stats: SheetStats,
    /// Header names (left side) used to label columns in the UI.
    pub columns: Vec<String>,
    pub header_diffs: Vec<RowDiff>,
    pub modified_rows: Vec<RowDiff>,
    pub left_only_rows: Vec<RowRef>,
    pub right_only_rows: Vec<RowRef>,
    /// Columns that exist on only one side (only with header alignment).
    pub column_issues: Vec<ColumnIssue>,
    /// Key/ignore column specs that could not be resolved.
    pub warnings: Vec<Text>,
    /// More differences exist than `maxDiffsPerSheet`; counts are still exact.
    pub truncated: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileResult {
    pub key: String,
    pub name: String,
    pub status: Status,
    pub left_path: Option<String>,
    pub right_path: Option<String>,
    pub identical_bytes: bool,
    pub sheets: Vec<SheetResult>,
    pub error: Option<Text>,
    pub elapsed_ms: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RunSummary {
    pub files: usize,
    pub same: usize,
    pub different: usize,
    pub left_only: usize,
    pub right_only: usize,
    pub errors: usize,
    pub elapsed_ms: u64,
}

impl RunSummary {
    pub fn from_results(results: &[FileResult], elapsed_ms: u64) -> Self {
        let mut s = RunSummary { files: results.len(), elapsed_ms, ..Default::default() };
        for r in results {
            match r.status {
                Status::Same => s.same += 1,
                Status::Different => s.different += 1,
                Status::LeftOnly => s.left_only += 1,
                Status::RightOnly => s.right_only += 1,
                Status::Error => s.errors += 1,
            }
        }
        s
    }
}
