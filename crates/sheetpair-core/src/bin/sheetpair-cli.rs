//! Headless CLI for batch/CI use. Exit code: 0 = all same, 1 = differences, 2 = error.
//!
//! sheetpair-cli <A-folder> <B-folder> [--mode exact|unordered] [--header N] [--key col,...]
//!       [--ignore col,...] [--recursive] [--report out.xlsx] [--json] [--options opts.json] [--lang ko|en]
//!       [--excel]
//!
//! `--excel` (Windows only) reads the files through an installed Microsoft Excel, for
//! files only Excel can open such as DRM-protected ones; the report is saved through Excel too.
//!
//! Messages and the report use `--lang`, or the system locale (LANG) when it is not given.

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use sheetpair_core::report::{mode_label, status_label, summary_line, write_report, ReportMeta};
use sheetpair_core::*;

fn usage(lang: Lang) -> ExitCode {
    let msg = match lang {
        Lang::Ko => {
            "사용법: sheetpair-cli <A폴더> <B폴더> [--mode exact|unordered] [--header N] [--key 컬럼,...]\n\
             \x20             [--ignore 컬럼,...] [--recursive] [--report out.xlsx] [--json] [--options opts.json] [--lang ko|en]\n\
             \x20             [--excel]  (Windows: Microsoft Excel로 파일 읽기)"
        }
        Lang::En => {
            "Usage: sheetpair-cli <A-folder> <B-folder> [--mode exact|unordered] [--header N] [--key col,...]\n\
             \x20      [--ignore col,...] [--recursive] [--report out.xlsx] [--json] [--options opts.json] [--lang ko|en]\n\
             \x20      [--excel]  (Windows: read files with Microsoft Excel)"
        }
    };
    eprintln!("{msg}");
    ExitCode::from(2)
}

/// `--lang` must be known before any message is printed, so look for it first.
fn lang_arg(args: &[String]) -> Lang {
    args.iter()
        .position(|a| a == "--lang")
        .and_then(|i| args.get(i + 1))
        .map(|v| Lang::from_tag(v))
        .unwrap_or_else(Lang::from_env)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = lang_arg(&args);
    let l = |ko: &'static str, en: &'static str| if lang == Lang::Ko { ko } else { en };
    let mut pos = Vec::new();
    let mut o = CompareOptions::default();
    let mut po = PairingOptions::default();
    let (mut report, mut json, mut excel) = (None::<PathBuf>, false, false);
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        let mut val = || it.next();
        match a.as_str() {
            "--mode" => match val().as_deref() {
                Some("exact") => o.mode = CompareMode::Exact,
                Some("unordered") => o.mode = CompareMode::Unordered,
                _ => return usage(lang),
            },
            "--header" => match val().and_then(|v| v.parse().ok()) {
                Some(n) => o.header_row = n,
                None => return usage(lang),
            },
            "--key" => o.key_columns = val().unwrap_or_default().split(',').map(str::to_string).collect(),
            "--ignore" => o.ignore_columns = val().unwrap_or_default().split(',').map(str::to_string).collect(),
            "--recursive" => po.recursive = true,
            "--report" => report = val().map(PathBuf::from),
            "--json" => json = true,
            "--excel" => excel = true,
            "--lang" => {
                if !matches!(val().as_deref(), Some("ko" | "en")) {
                    return usage(lang);
                }
            }
            "--options" => {
                let Some(p) = val() else { return usage(lang) };
                match std::fs::read_to_string(&p).map_err(|e| e.to_string()).and_then(|s| serde_json::from_str(&s).map_err(|e| e.to_string())) {
                    Ok(v) => o = v,
                    Err(e) => {
                        eprintln!("{}: {e}", l("옵션 파일 오류", "Options file error"));
                        return ExitCode::from(2);
                    }
                }
            }
            "-h" | "--help" => return usage(lang),
            _ if a.starts_with("--") => return usage(lang),
            _ => pos.push(PathBuf::from(a)),
        }
    }
    let [left, right] = pos.as_slice() else { return usage(lang) };
    // After `--options`, so the flag wins whatever order they come in.
    if excel {
        o.read_engine = ReadEngine::Excel;
    }
    let t0 = Instant::now();
    let pairing = match pair_folders(left, right, &po) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{}", e.text().get(lang));
            return ExitCode::from(2);
        }
    };
    for w in &pairing.warnings {
        eprintln!("{}: {}", l("경고", "Warning"), w.get(lang));
    }
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let (results, _) = compare_all(&pairing.pairs, &o, threads, &AtomicBool::new(false), |_| {});
    let summary = RunSummary::from_results(&results, t0.elapsed().as_millis() as u64);

    if json {
        println!("{}", serde_json::json!({ "summary": summary, "results": results }));
    } else {
        println!("{}: {}", l("모드", "Mode"), mode_label(o.mode, lang));
        for r in &results {
            let err = r.error.as_ref().map(|e| format!(" - {}", e.get(lang))).unwrap_or_default();
            println!("[{}] {}{err}", status_label(r.status, lang), r.name);
            for s in r.sheets.iter().filter(|s| s.status != Status::Same) {
                let st = &s.stats;
                let (m, lo, ro, h) = (st.modified_rows, st.left_only_rows, st.right_only_rows, st.header_diffs);
                let detail = match lang {
                    Lang::Ko => format!("변경 {m}행, A만 {lo}행, B만 {ro}행, 헤더 {h}셀"),
                    Lang::En => format!("{m} changed rows, {lo} only in A, {ro} only in B, {h} header cells"),
                };
                println!("    - {} : {} ({detail})", s.name, status_label(s.status, lang));
            }
        }
        println!("{}", summary_line(&summary, lang));
    }
    if let Some(p) = report {
        let meta = ReportMeta {
            left_root: &pairing.left_root,
            right_root: &pairing.right_root,
            mode: o.mode,
            generated_at: "",
            app_version: env!("CARGO_PKG_VERSION"),
            lang,
        };
        let write = |path: &std::path::Path| write_report(path, &meta, &results, &summary);
        let saved = match o.read_engine {
            ReadEngine::Builtin => write(&p),
            ReadEngine::Excel => excel::save_via_excel(&p, write),
        };
        if let Err(e) = saved {
            eprintln!("{}", e.text().get(lang));
            return ExitCode::from(2);
        }
        eprintln!("{}: {}", l("보고서 저장", "Report saved"), p.display());
    }
    if summary.errors > 0 {
        ExitCode::from(2)
    } else if summary.same == summary.files {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}
