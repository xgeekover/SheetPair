//! Settings and history persisted as JSON in the OS app-config/app-data dirs:
//! Windows `%APPDATA%\dev.sheetpair.desktop\`, macOS
//! `~/Library/Application Support/dev.sheetpair.desktop/`.
//! Writes go to a temp file first and are renamed, so a crash never leaves a
//! half-written settings file behind.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use sheetpair_core::{CompareMode, CompareOptions, PairingOptions, RunSummary};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct UiSettings {
    /// "system" | "dark" | "light"
    pub theme: String,
    /// UI language: "system" | "ko" | "en". Applied live, no restart.
    pub language: String,
    pub remember_folders: bool,
    pub last_left: String,
    pub last_right: String,
    pub history_limit: usize,
    /// Show leading/trailing spaces as `·` in diff cells.
    pub show_whitespace: bool,
    /// Hide files whose result is "same" in the sidebar by default.
    pub hide_same_files: bool,
    /// Open the first differing file automatically when a run finishes.
    pub open_first_diff: bool,
}

impl Default for UiSettings {
    fn default() -> Self {
        Self {
            theme: "system".into(),
            language: "system".into(),
            remember_folders: true,
            last_left: String::new(),
            last_right: String::new(),
            history_limit: 30,
            show_whitespace: true,
            hide_same_files: false,
            open_first_diff: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct PerformanceSettings {
    /// Files compared in parallel. 0 = number of CPU cores (max 8).
    pub parallelism: usize,
}

impl PerformanceSettings {
    pub fn effective_parallelism(&self) -> usize {
        if self.parallelism > 0 {
            self.parallelism.min(64)
        } else {
            std::thread::available_parallelism().map_or(4, |n| n.get()).min(8)
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct AppSettings {
    pub compare: CompareOptions,
    pub pairing: PairingOptions,
    pub ui: UiSettings,
    pub performance: PerformanceSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    pub id: String,
    pub at_ms: i64,
    pub left_root: String,
    pub right_root: String,
    pub mode: CompareMode,
    pub summary: RunSummary,
}

pub struct Store {
    settings_path: PathBuf,
    history_path: PathBuf,
    settings: Mutex<AppSettings>,
    history: Mutex<Vec<HistoryEntry>>,
}

impl Store {
    pub fn load(app: &AppHandle) -> Result<Self, Box<dyn std::error::Error>> {
        let cfg = app.path().app_config_dir()?;
        let data = app.path().app_data_dir()?;
        std::fs::create_dir_all(&cfg)?;
        std::fs::create_dir_all(&data)?;
        let settings_path = cfg.join("settings.json");
        let history_path = data.join("history.json");
        // A corrupt file must not stop the app from starting: fall back to defaults
        // and keep the broken file for inspection.
        let settings = match std::fs::read_to_string(&settings_path) {
            Ok(t) => serde_json::from_str(&t).unwrap_or_else(|_| {
                let _ = std::fs::rename(&settings_path, cfg.join("settings.broken.json"));
                AppSettings::default()
            }),
            Err(_) => AppSettings::default(),
        };
        let history = std::fs::read_to_string(&history_path)
            .ok()
            .and_then(|t| serde_json::from_str::<Vec<HistoryEntry>>(&t).ok())
            .unwrap_or_default();
        Ok(Self { settings_path, history_path, settings: Mutex::new(settings), history: Mutex::new(history) })
    }

    pub fn settings(&self) -> AppSettings {
        self.settings.lock().map(|s| s.clone()).unwrap_or_default()
    }

    pub fn save_settings(&self, mut s: AppSettings) -> std::io::Result<AppSettings> {
        sanitize(&mut s);
        write_atomic(&self.settings_path, &serde_json::to_vec_pretty(&s)?)?;
        if let Ok(mut g) = self.settings.lock() {
            *g = s.clone();
        }
        Ok(s)
    }

    pub fn history(&self) -> Vec<HistoryEntry> {
        self.history.lock().map(|h| h.clone()).unwrap_or_default()
    }

    pub fn push_history(&self, e: HistoryEntry, limit: usize) -> std::io::Result<()> {
        let snapshot = {
            let mut h = self.history.lock().map_err(|_| std::io::Error::other("lock"))?;
            h.insert(0, e);
            h.truncate(limit.max(1));
            h.clone()
        };
        write_atomic(&self.history_path, &serde_json::to_vec_pretty(&snapshot)?)
    }

    pub fn clear_history(&self) -> std::io::Result<()> {
        if let Ok(mut h) = self.history.lock() {
            h.clear();
        }
        write_atomic(&self.history_path, b"[]")
    }
}

/// Clamp values a hand-edited or imported file could get wrong.
fn sanitize(s: &mut AppSettings) {
    let c = &mut s.compare;
    c.normalize.number_precision = c.normalize.number_precision.min(15);
    c.similarity_threshold = c.similarity_threshold.clamp(0.0, 1.0);
    c.max_diffs_per_sheet = c.max_diffs_per_sheet.clamp(10, 100_000);
    c.key_columns.retain(|k| !k.trim().is_empty());
    c.ignore_columns.retain(|k| !k.trim().is_empty());
    s.pairing.extensions = s
        .pairing
        .extensions
        .iter()
        .map(|e| e.trim().trim_start_matches('.').to_lowercase())
        .filter(|e| !e.is_empty())
        .collect();
    if s.pairing.extensions.is_empty() {
        s.pairing.extensions = PairingOptions::default().extensions;
    }
    if !["system", "dark", "light"].contains(&s.ui.theme.as_str()) {
        s.ui.theme = "system".into();
    }
    if !["system", "ko", "en"].contains(&s.ui.language.as_str()) {
        s.ui.language = "system".into();
    }
    s.ui.history_limit = s.ui.history_limit.clamp(1, 500);
    if !s.ui.remember_folders {
        s.ui.last_left.clear();
        s.ui.last_right.clear();
    }
}

fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_theme_and_language_fall_back_to_system() {
        let mut s = AppSettings::default();
        s.ui.theme = "neon".into();
        s.ui.language = "fr".into();
        sanitize(&mut s);
        assert_eq!((s.ui.theme.as_str(), s.ui.language.as_str()), ("system", "system"));

        for (theme, lang) in [("dark", "ko"), ("light", "en")] {
            let mut s = AppSettings::default();
            s.ui.theme = theme.into();
            s.ui.language = lang.into();
            sanitize(&mut s);
            assert_eq!((s.ui.theme.as_str(), s.ui.language.as_str()), (theme, lang));
        }
    }

    #[test]
    fn settings_from_older_versions_get_a_language() {
        // 1.0.0 settings files have no `language` field.
        let s: AppSettings = serde_json::from_str(r#"{"ui":{"theme":"dark"}}"#).unwrap();
        assert_eq!(s.ui.theme, "dark");
        assert_eq!(s.ui.language, "system");
    }
}
