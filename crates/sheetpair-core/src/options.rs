//! User-facing options. Every field has a serde default so that a settings
//! file written by an older version still loads after new options are added.

use serde::{Deserialize, Serialize};

/// How rows of two sheets are matched.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum CompareMode {
    /// Row N is compared with row N, cell by cell (완전 동일 모드).
    Exact,
    /// Rows are treated as a multiset; order is ignored (순서 무관 모드).
    #[default]
    Unordered,
}

/// How sheets of a file pair are matched.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum SheetMatch {
    #[default]
    ByName,
    ByIndex,
}

/// What a duplicated row means in order-insensitive mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum DuplicatePolicy {
    /// Row counts must match (A,A,B vs A,B,B is a difference). Like `EXCEPT ALL`.
    #[default]
    CountSensitive,
    /// Only the set of distinct rows matters (A,A,B vs A,B is equal). Like `EXCEPT`.
    IgnoreCount,
}

/// How workbooks are read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum ReadEngine {
    /// SheetPair parses the file itself. Fast and works everywhere.
    #[default]
    Builtin,
    /// Windows only: an invisible, installed Microsoft Excel opens each file
    /// read-only and SheetPair takes the cell values from it. For files that
    /// only Excel can open, such as documents protected by company DRM that
    /// lets Excel decrypt them. Slower: one file at a time.
    Excel,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NormalizeOptions {
    /// Strip leading/trailing whitespace of text cells.
    pub trim: bool,
    /// Collapse internal runs of whitespace (incl. CR/LF/tab) into one space.
    pub collapse_whitespace: bool,
    /// Compare text case-insensitively.
    pub case_insensitive: bool,
    /// Treat an empty-string cell (or whitespace-only after trim) like a blank cell.
    pub empty_equals_blank: bool,
    /// Decimal places numbers are rounded to before comparison (0..=15).
    pub number_precision: u8,
    /// Treat text that parses as a number ("001" stays text unless this is on) as a number.
    pub numeric_text_as_number: bool,
    /// Treat text that looks like an ISO date/time as a date value.
    pub date_text_as_date: bool,
    /// Treat `TRUE`/`FALSE` text (any case) as booleans.
    pub bool_text_as_bool: bool,
}

impl Default for NormalizeOptions {
    fn default() -> Self {
        Self {
            trim: true,
            collapse_whitespace: false,
            case_insensitive: false,
            empty_equals_blank: true,
            number_precision: 9,
            numeric_text_as_number: false,
            date_text_as_date: false,
            bool_text_as_bool: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CompareOptions {
    pub mode: CompareMode,
    /// The first `header_row` rows (1-based, 0 = no header) are the header block.
    /// They are always compared positionally and excluded from row matching.
    pub header_row: u32,
    pub sheet_match: SheetMatch,
    pub sheet_name_case_insensitive: bool,
    /// Reorder the right sheet's columns to the left sheet's header names before comparing.
    pub align_columns_by_header: bool,
    /// Key columns (header name, column letter like `B`, or `#3`). In unordered
    /// mode, unmatched rows sharing a key are shown as "modified" with cell diffs.
    pub key_columns: Vec<String>,
    /// Columns excluded from comparison (header name, letter or `#n`).
    pub ignore_columns: Vec<String>,
    pub duplicate_policy: DuplicatePolicy,
    /// In unordered mode without key columns, pair leftover rows by similarity
    /// so the result shows *which cells* changed instead of only missing/extra rows.
    pub pair_similar_rows: bool,
    /// Minimum ratio (0..1) of equal cells for two rows to be paired as "modified".
    pub similarity_threshold: f32,
    pub ignore_empty_rows: bool,
    /// Skip workbooks whose bytes are identical (they cannot differ).
    pub fast_path_identical_bytes: bool,
    /// Stop collecting diff details after this many per sheet (counting continues).
    pub max_diffs_per_sheet: usize,
    pub normalize: NormalizeOptions,
    /// Who opens the files: SheetPair itself or Microsoft Excel (Windows only).
    pub read_engine: ReadEngine,
}

impl Default for CompareOptions {
    fn default() -> Self {
        Self {
            mode: CompareMode::Unordered,
            header_row: 1,
            sheet_match: SheetMatch::ByName,
            sheet_name_case_insensitive: false,
            align_columns_by_header: false,
            key_columns: Vec::new(),
            ignore_columns: Vec::new(),
            duplicate_policy: DuplicatePolicy::CountSensitive,
            pair_similar_rows: true,
            similarity_threshold: 0.5,
            ignore_empty_rows: true,
            fast_path_identical_bytes: true,
            max_diffs_per_sheet: 2000,
            normalize: NormalizeOptions::default(),
            read_engine: ReadEngine::Builtin,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PairingOptions {
    /// Lower-case extensions without the dot.
    pub extensions: Vec<String>,
    /// Match `Report.xlsx` with `report.XLSX` (Windows semantics).
    pub case_insensitive_names: bool,
    /// Walk sub-folders and pair by relative path.
    pub recursive: bool,
    /// Skip Excel lock files (`~$name.xlsx`) and hidden files.
    pub ignore_temp_files: bool,
    /// Pair by file name without extension, so `a.xls` pairs with `a.xlsx`.
    pub ignore_extension: bool,
}

impl Default for PairingOptions {
    fn default() -> Self {
        Self {
            extensions: ["xlsx", "xlsm", "xls", "xlsb", "ods"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
            case_insensitive_names: true,
            recursive: false,
            ignore_temp_files: true,
            ignore_extension: false,
        }
    }
}
