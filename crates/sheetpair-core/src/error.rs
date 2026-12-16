use std::path::Path;

#[derive(Debug, thiserror::Error)]
pub enum CompareError {
    #[error("파일을 열 수 없습니다: {path} ({detail})")]
    Open { path: String, detail: String },
    #[error("시트를 읽을 수 없습니다: {path} / {sheet} ({detail})")]
    Sheet { path: String, sheet: String, detail: String },
    #[error("폴더를 읽을 수 없습니다: {path} ({detail})")]
    Folder { path: String, detail: String },
    #[error("보고서를 저장할 수 없습니다: {0}")]
    Report(String),
    #[error("사용자가 취소했습니다")]
    Cancelled,
}

impl CompareError {
    pub fn open(path: &Path, e: impl std::fmt::Display) -> Self {
        Self::Open { path: path.display().to_string(), detail: e.to_string() }
    }
    pub fn sheet(path: &Path, sheet: &str, e: impl std::fmt::Debug) -> Self {
        Self::Sheet { path: path.display().to_string(), sheet: sheet.to_string(), detail: format!("{e:?}") }
    }
    pub fn folder(path: &Path, e: impl std::fmt::Display) -> Self {
        Self::Folder { path: path.display().to_string(), detail: e.to_string() }
    }
}
