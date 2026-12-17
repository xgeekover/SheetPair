use std::path::Path;

use crate::i18n::Text;
use crate::tx;

#[derive(Debug, thiserror::Error)]
pub enum CompareError {
    #[error("cannot open file: {path} ({detail})")]
    Open { path: String, detail: String },
    #[error("cannot read sheet: {path} / {sheet} ({detail})")]
    Sheet { path: String, sheet: String, detail: String },
    #[error("cannot read folder: {path} ({detail})")]
    Folder { path: String, detail: Text },
    #[error("cannot read file with Excel: {path} ({detail})")]
    Excel { path: String, detail: Text },
    #[error("cannot save report: {0}")]
    Report(String),
    #[error("cancelled by user")]
    Cancelled,
}

impl CompareError {
    pub fn open(path: &Path, e: impl std::fmt::Display) -> Self {
        Self::Open { path: path.display().to_string(), detail: e.to_string() }
    }
    pub fn sheet(path: &Path, sheet: &str, e: impl std::fmt::Debug) -> Self {
        Self::Sheet { path: path.display().to_string(), sheet: sheet.to_string(), detail: format!("{e:?}") }
    }
    /// `detail` from the OS (io::Error) is the same in both languages.
    pub fn folder(path: &Path, e: impl std::fmt::Display) -> Self {
        let d = e.to_string();
        Self::Folder { path: path.display().to_string(), detail: Text::new(d.clone(), d) }
    }
    pub fn folder_text(path: &Path, detail: Text) -> Self {
        Self::Folder { path: path.display().to_string(), detail }
    }

    /// The message in both languages, for the UI and reports.
    pub fn text(&self) -> Text {
        match self {
            Self::Open { path, detail } => tx!("파일을 열 수 없습니다: {path} ({detail})", "Cannot open file: {path} ({detail})"),
            Self::Sheet { path, sheet, detail } => {
                tx!("시트를 읽을 수 없습니다: {path} / {sheet} ({detail})", "Cannot read sheet: {path} / {sheet} ({detail})")
            }
            Self::Folder { path, detail } => {
                let (dk, de) = (&detail.ko, &detail.en);
                tx!("폴더를 읽을 수 없습니다: {path} ({dk})", "Cannot read folder: {path} ({de})")
            }
            Self::Excel { path, detail } => {
                let (dk, de) = (&detail.ko, &detail.en);
                tx!("엑셀로 파일을 읽을 수 없습니다: {path} ({dk})", "Excel couldn't read the file: {path} ({de})")
            }
            Self::Report(e) => tx!("보고서를 저장할 수 없습니다: {e}", "Cannot save report: {e}"),
            Self::Cancelled => Text::new("사용자가 취소했습니다", "Cancelled by user"),
        }
    }
}
