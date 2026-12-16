//! Headless CLI for batch/CI use. Exit code: 0 = all same, 1 = differences, 2 = error.
//!
//! sheetpair-cli <A폴더> <B폴더> [--mode exact|unordered] [--header N] [--key 컬럼,...]
//!       [--ignore 컬럼,...] [--recursive] [--report out.xlsx] [--json] [--options opts.json]

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use sheetpair_core::report::{mode_label, status_label, write_report, ReportMeta};
use sheetpair_core::*;

fn usage() -> ExitCode {
    eprintln!(
        "사용법: sheetpair-cli <A폴더> <B폴더> [--mode exact|unordered] [--header N] [--key 컬럼,...]\n\
         \x20             [--ignore 컬럼,...] [--recursive] [--report out.xlsx] [--json] [--options opts.json]"
    );
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut pos = Vec::new();
    let mut o = CompareOptions::default();
    let mut po = PairingOptions::default();
    let (mut report, mut json) = (None::<PathBuf>, false);
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        let mut val = || it.next();
        match a.as_str() {
            "--mode" => match val().as_deref() {
                Some("exact") => o.mode = CompareMode::Exact,
                Some("unordered") => o.mode = CompareMode::Unordered,
                _ => return usage(),
            },
            "--header" => match val().and_then(|v| v.parse().ok()) {
                Some(n) => o.header_row = n,
                None => return usage(),
            },
            "--key" => o.key_columns = val().unwrap_or_default().split(',').map(str::to_string).collect(),
            "--ignore" => o.ignore_columns = val().unwrap_or_default().split(',').map(str::to_string).collect(),
            "--recursive" => po.recursive = true,
            "--report" => report = val().map(PathBuf::from),
            "--json" => json = true,
            "--options" => {
                let Some(p) = val() else { return usage() };
                match std::fs::read_to_string(&p).map_err(|e| e.to_string()).and_then(|s| serde_json::from_str(&s).map_err(|e| e.to_string())) {
                    Ok(v) => o = v,
                    Err(e) => {
                        eprintln!("옵션 파일 오류: {e}");
                        return ExitCode::from(2);
                    }
                }
            }
            "-h" | "--help" => return usage(),
            _ if a.starts_with("--") => return usage(),
            _ => pos.push(PathBuf::from(a)),
        }
    }
    let [left, right] = pos.as_slice() else { return usage() };
    let t0 = Instant::now();
    let pairing = match pair_folders(left, right, &po) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    for w in &pairing.warnings {
        eprintln!("경고: {w}");
    }
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let (results, _) = compare_all(&pairing.pairs, &o, threads, &AtomicBool::new(false), |_| {});
    let summary = RunSummary::from_results(&results, t0.elapsed().as_millis() as u64);

    if json {
        println!("{}", serde_json::json!({ "summary": summary, "results": results }));
    } else {
        println!("모드: {}", mode_label(o.mode));
        for r in &results {
            println!("[{}] {}{}", status_label(r.status), r.name, r.error.as_ref().map(|e| format!(" - {e}")).unwrap_or_default());
            for s in r.sheets.iter().filter(|s| s.status != Status::Same) {
                let st = &s.stats;
                println!(
                    "    - {} : {} (변경 {}행, A만 {}행, B만 {}행, 헤더 {}셀)",
                    s.name, status_label(s.status), st.modified_rows, st.left_only_rows, st.right_only_rows, st.header_diffs
                );
            }
        }
        println!(
            "파일 {} · 일치 {} · 불일치 {} · A만 {} · B만 {} · 오류 {} · {}ms",
            summary.files, summary.same, summary.different, summary.left_only, summary.right_only, summary.errors, summary.elapsed_ms
        );
    }
    if let Some(p) = report {
        let meta = ReportMeta {
            left_root: &pairing.left_root,
            right_root: &pairing.right_root,
            mode: o.mode,
            generated_at: "",
            app_version: env!("CARGO_PKG_VERSION"),
        };
        if let Err(e) = write_report(&p, &meta, &results, &summary) {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
        eprintln!("보고서 저장: {}", p.display());
    }
    if summary.errors > 0 {
        ExitCode::from(2)
    } else if summary.same == summary.files {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}
