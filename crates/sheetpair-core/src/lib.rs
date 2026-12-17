//! Excel folder comparison engine used by the desktop app and the `sheetpair-cli` CLI.
//!
//! ```no_run
//! use sheetpair_core::{pair_folders, compare_all, CompareOptions, PairingOptions};
//! use std::sync::atomic::AtomicBool;
//! let pairs = pair_folders("A".as_ref(), "B".as_ref(), &PairingOptions::default()).unwrap();
//! let (results, _cancelled) = compare_all(&pairs.pairs, &CompareOptions::default(), 4, &AtomicBool::new(false), |_| {});
//! ```

pub mod compare;
pub mod error;
pub mod excel;
pub mod i18n;
pub mod model;
pub mod options;
pub mod pairing;
pub mod reader;
pub mod report;
pub mod value;

pub use compare::{compare_all, compare_file, compare_sheets, compare_workbooks};
pub use error::CompareError;
pub use i18n::{Lang, Text};
pub use model::*;
pub use options::*;
pub use pairing::pair_folders;
pub use reader::{read_sheet_names, read_workbook};
