//! Tauri shell: settings/history persistence, background compare runs with
//! progress events, report export and app information. All comparison logic
//! lives in the `sheetpair-core` crate. Nothing here touches the network.

mod settings;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use sheetpair_core::report::{write_report, ReportMeta};
use sheetpair_core::{
    compare_all, compare_file, excel, pair_folders, tx, CompareMode, CompareOptions, FileEntry, FilePair, FileResult,
    Lang, PairingOptions, PairingResult, ReadEngine, RunSummary, Text,
};
use serde::Serialize;
use settings::{AppSettings, HistoryEntry, Store};
use tauri::{AppHandle, Emitter, Manager, State};

/// Results of the most recent run, kept for export and for "open file".
struct LastRun {
    pairing: PairingResult,
    results: Vec<FileResult>,
    summary: RunSummary,
    mode: CompareMode,
    /// Files read through Excel are saved through Excel too (see `export_report`).
    read_engine: ReadEngine,
}

#[derive(Default)]
struct RunState {
    running: AtomicBool,
    /// Cancel flag of the current run (replaced on every start).
    cancel: Mutex<Arc<AtomicBool>>,
    last: Mutex<Option<LastRun>>,
}

/// Errors reach the UI as `{ ko, en }` so they show in the active language.
type CmdResult<T> = Result<T, Text>;

/// OS/library errors have no translation; the same text is used for both languages.
fn err(e: impl std::fmt::Display) -> Text {
    let s = e.to_string();
    Text::new(s.clone(), s)
}

fn now_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
}

// ───────────────────────────── settings & history ─────────────────────────────

#[tauri::command]
fn load_settings(store: State<'_, Store>) -> AppSettings {
    store.settings()
}

#[tauri::command]
fn save_settings(store: State<'_, Store>, settings: AppSettings) -> CmdResult<AppSettings> {
    store.save_settings(settings).map_err(err)
}

#[tauri::command]
fn reset_settings(store: State<'_, Store>) -> CmdResult<AppSettings> {
    store.save_settings(AppSettings::default()).map_err(err)
}

#[tauri::command]
fn export_settings(store: State<'_, Store>, path: PathBuf) -> CmdResult<()> {
    let json = serde_json::to_string_pretty(&store.settings()).map_err(err)?;
    std::fs::write(path, json).map_err(err)
}

#[tauri::command]
fn import_settings(store: State<'_, Store>, path: PathBuf) -> CmdResult<AppSettings> {
    let text = std::fs::read_to_string(&path).map_err(err)?;
    let parsed: AppSettings = serde_json::from_str(&text).map_err(|e| tx!("설정 파일 형식이 올바르지 않습니다: {e}", "The settings file is not valid: {e}"))?;
    store.save_settings(parsed).map_err(err)
}

#[tauri::command]
fn load_history(store: State<'_, Store>) -> Vec<HistoryEntry> {
    store.history()
}

#[tauri::command]
fn clear_history(store: State<'_, Store>) -> CmdResult<()> {
    store.clear_history().map_err(err)
}

// ───────────────────────────── compare runs ─────────────────────────────

#[tauri::command]
fn scan_folders(left: PathBuf, right: PathBuf, pairing: PairingOptions) -> CmdResult<PairingResult> {
    pair_folders(&left, &right, &pairing).map_err(|e| e.text())
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct PairedEvent {
    run_id: u64,
    pairing: PairingResult,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct FileEvent<'a> {
    run_id: u64,
    result: &'a FileResult,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct DoneEvent {
    run_id: u64,
    summary: RunSummary,
    cancelled: bool,
    error: Option<Text>,
}

/// Starts a run on a background thread and returns its id immediately.
/// Progress arrives as `compare://paired`, `compare://file`, `compare://done`.
#[tauri::command]
// Tauri injects app/state/store; the rest mirror the frontend call.
#[allow(clippy::too_many_arguments)]
fn start_compare(
    app: AppHandle,
    state: State<'_, Arc<RunState>>,
    store: State<'_, Store>,
    left: PathBuf,
    right: PathBuf,
    options: CompareOptions,
    pairing: PairingOptions,
    run_id: u64,
) -> CmdResult<u64> {
    if state.running.swap(true, Ordering::SeqCst) {
        return Err(Text::new("이미 비교가 진행 중입니다", "A comparison is already running"));
    }
    // The frontend picks the id before invoking, so it never misses early events of this run.
    let cancel = Arc::new(AtomicBool::new(false));
    let state_arc: Arc<RunState> = Arc::clone(&state);
    let prepared = (|| -> CmdResult<()> {
        *state.cancel.lock().map_err(err)? = Arc::clone(&cancel);
        *state.last.lock().map_err(err)? = None;
        Ok(())
    })();
    if let Err(e) = prepared {
        state.running.store(false, Ordering::SeqCst);
        return Err(e);
    }
    let cfg = store.settings();
    let parallelism = cfg.performance.effective_parallelism();
    let history_limit = cfg.ui.history_limit;

    std::thread::Builder::new()
        .name(format!("compare-run-{run_id}"))
        .spawn(move || {
            let t0 = Instant::now();
            let finish = |summary: RunSummary, cancelled: bool, error: Option<Text>| {
                let _ = app.emit("compare://done", DoneEvent { run_id, summary, cancelled, error });
                state_arc.running.store(false, Ordering::SeqCst);
            };
            let pairing_res = match pair_folders(&left, &right, &pairing) {
                Ok(p) => p,
                Err(e) => return finish(RunSummary::default(), false, Some(e.text())),
            };
            let _ = app.emit("compare://paired", PairedEvent { run_id, pairing: pairing_res.clone() });
            let (results, cancelled) = compare_all(&pairing_res.pairs, &options, parallelism, &cancel, |r| {
                let _ = app.emit("compare://file", FileEvent { run_id, result: r });
            });
            let summary = RunSummary::from_results(&results, t0.elapsed().as_millis() as u64);
            if !cancelled {
                let entry = HistoryEntry {
                    id: format!("{}-{run_id}", now_ms()),
                    at_ms: now_ms(),
                    left_root: pairing_res.left_root.clone(),
                    right_root: pairing_res.right_root.clone(),
                    mode: options.mode,
                    summary: summary.clone(),
                };
                if let Some(store) = app.try_state::<Store>() {
                    let _ = store.push_history(entry, history_limit);
                }
            }
            if let Ok(mut last) = state_arc.last.lock() {
                *last = Some(LastRun {
                    pairing: pairing_res,
                    results,
                    summary: summary.clone(),
                    mode: options.mode,
                    read_engine: options.read_engine,
                });
            }
            finish(summary, cancelled, None);
        })
        .map_err(|e| {
            state.running.store(false, Ordering::SeqCst);
            err(e)
        })?;
    Ok(run_id)
}

#[tauri::command]
fn cancel_compare(state: State<'_, Arc<RunState>>) {
    if let Ok(c) = state.cancel.lock() {
        c.store(true, Ordering::SeqCst);
    }
}

/// Re-compare a single file pair (e.g. after the user fixed a file), with
/// possibly different options. Updates the stored last run.
#[tauri::command]
async fn compare_one(state: State<'_, Arc<RunState>>, key: String, options: CompareOptions) -> CmdResult<FileResult> {
    let pair: FilePair = {
        let last = state.last.lock().map_err(err)?;
        let run = last.as_ref().ok_or_else(|| Text::new("비교 결과가 없습니다", "There are no comparison results"))?;
        let p = run
            .pairing
            .pairs
            .iter()
            .find(|p| p.key == key)
            .ok_or_else(|| Text::new("파일을 찾을 수 없습니다", "File not found"))?;
        refresh_entry(p)
    };
    let result = tauri::async_runtime::spawn_blocking(move || compare_file(&pair, &options)).await.map_err(err)?;
    if let Ok(mut last) = state.last.lock()
        && let Some(run) = last.as_mut() {
            if let Some(slot) = run.results.iter_mut().find(|r| r.key == result.key) {
                *slot = result.clone();
            }
            run.summary = RunSummary::from_results(&run.results, run.summary.elapsed_ms);
        }
    Ok(result)
}

fn refresh_entry(p: &FilePair) -> FilePair {
    let upd = |e: &Option<FileEntry>| {
        e.as_ref().and_then(|e| {
            let m = std::fs::metadata(&e.path).ok()?;
            Some(FileEntry { path: e.path.clone(), size: m.len(), modified_ms: e.modified_ms })
        })
    };
    FilePair { key: p.key.clone(), name: p.name.clone(), left: upd(&p.left), right: upd(&p.right) }
}

// Off the main thread: with Excel saving the report this takes seconds and
// would otherwise freeze the window.
#[tauri::command(async)]
fn export_report(state: State<'_, Arc<RunState>>, app: AppHandle, path: PathBuf, generated_at: String, lang: Lang) -> CmdResult<()> {
    let last = state.last.lock().map_err(err)?;
    let run = last.as_ref().ok_or_else(|| Text::new("내보낼 비교 결과가 없습니다", "There are no results to export"))?;
    let version = app.package_info().version.to_string();
    let meta = ReportMeta {
        left_root: &run.pairing.left_root,
        right_root: &run.pairing.right_root,
        mode: run.mode,
        generated_at: &generated_at,
        app_version: &version,
        lang,
    };
    let write = |p: &Path| write_report(p, &meta, &run.results, &run.summary);
    match run.read_engine {
        ReadEngine::Builtin => write(&path),
        // The files came out of Excel (possibly from DRM-protected documents), so
        // the report goes back in through Excel: that way a company DRM agent sees
        // an Excel save and can apply its policy, instead of SheetPair writing an
        // unprotected file next to protected ones.
        ReadEngine::Excel => excel::save_via_excel(&path, write),
    }
    .map_err(|e| e.text())
}

fn only_run_files() -> Text {
    Text::new("비교 결과에 포함된 파일만 열 수 있습니다", "Only files from the comparison results can be opened")
}

/// Only paths that belong to the last run may be opened, so a compromised
/// page could not use this command to launch arbitrary files.
fn is_known_path(state: &RunState, path: &Path) -> bool {
    let Ok(last) = state.last.lock() else { return false };
    let Some(run) = last.as_ref() else { return false };
    run.pairing.pairs.iter().any(|p| {
        [&p.left, &p.right].into_iter().flatten().any(|e| Path::new(&e.path) == path)
    })
}

#[tauri::command]
fn open_file(state: State<'_, Arc<RunState>>, path: PathBuf) -> CmdResult<()> {
    if !is_known_path(&state, &path) {
        return Err(only_run_files());
    }
    tauri_plugin_opener::open_path(&path, None::<&str>).map_err(err)
}

#[tauri::command]
fn reveal_file(state: State<'_, Arc<RunState>>, path: PathBuf) -> CmdResult<()> {
    if !is_known_path(&state, &path) {
        return Err(only_run_files());
    }
    tauri_plugin_opener::reveal_item_in_dir(&path).map_err(err)
}

// ───────────────────────────── about ─────────────────────────────

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AppInfo {
    name: String,
    version: String,
    identifier: String,
    tauri_version: &'static str,
    webview_version: Option<String>,
    os: &'static str,
    arch: &'static str,
    target: &'static str,
    rustc: &'static str,
    commit: &'static str,
    debug_build: bool,
    /// Whether "read files with Microsoft Excel" can work in this build (Windows).
    excel_reader: bool,
    license_text: &'static str,
    config_dir: Option<String>,
}

#[tauri::command]
fn app_info(app: AppHandle) -> AppInfo {
    let pi = app.package_info();
    AppInfo {
        name: pi.name.clone(),
        version: pi.version.to_string(),
        identifier: app.config().identifier.clone(),
        tauri_version: tauri::VERSION,
        webview_version: tauri::webview_version().ok(),
        os: std::env::consts::OS,
        arch: std::env::consts::ARCH,
        target: env!("BUILD_TARGET"),
        rustc: env!("BUILD_RUSTC"),
        commit: env!("BUILD_COMMIT"),
        debug_build: cfg!(debug_assertions),
        excel_reader: excel::AVAILABLE,
        license_text: include_str!("../../LICENSE"),
        config_dir: app.path().app_config_dir().ok().map(|p| p.display().to_string()),
    }
}

/// Generated by `scripts/gen-licenses.mjs` (npm + cargo dependency notices).
#[tauri::command]
fn third_party_licenses() -> &'static str {
    include_str!("../../licenses/third-party.json")
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let store = Store::load(app.handle())?;
            app.manage(store);
            app.manage(Arc::new(RunState::default()));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            load_settings,
            save_settings,
            reset_settings,
            export_settings,
            import_settings,
            load_history,
            clear_history,
            scan_folders,
            start_compare,
            cancel_compare,
            compare_one,
            export_report,
            open_file,
            reveal_file,
            app_info,
            third_party_licenses,
        ])
        .run(tauri::generate_context!())
        .expect("error while running SheetPair");
}
