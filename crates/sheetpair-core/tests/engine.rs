mod common;

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use common::*;
use sheetpair_core::*;
use tempfile::TempDir;

const ROWS: &[(f64, &str, f64)] = &[(1.0, "Bolt", 10.0), (2.0, "Nut", 20.0), (3.0, "Washer", 30.0), (4.0, "Gear", 40.0)];
const SHUFFLED: &[(f64, &str, f64)] = &[(3.0, "Washer", 30.0), (1.0, "Bolt", 10.0), (4.0, "Gear", 40.0), (2.0, "Nut", 20.0)];

struct Fx {
    _dir: TempDir,
    a: PathBuf,
    b: PathBuf,
}

fn fx() -> Fx {
    let dir = tempfile::tempdir().unwrap();
    let (a, b) = (dir.path().join("A"), dir.path().join("B"));
    std::fs::create_dir_all(&a).unwrap();
    std::fs::create_dir_all(&b).unwrap();
    Fx { _dir: dir, a, b }
}

fn opts(mode: CompareMode) -> CompareOptions {
    CompareOptions { mode, ..Default::default() }
}

/// Compare one pair of single-file folders and return the first file result.
fn run_one(left: &[SheetSpec<'_>], right: &[SheetSpec<'_>], o: &CompareOptions) -> FileResult {
    let f = fx();
    write_xlsx(&f.a.join("t.xlsx"), left);
    write_xlsx(&f.b.join("t.xlsx"), right);
    run(&f.a, &f.b, o).remove(0)
}

fn run(a: &Path, b: &Path, o: &CompareOptions) -> Vec<FileResult> {
    let p = pair_folders(a, b, &PairingOptions::default()).unwrap();
    compare_all(&p.pairs, o, 2, &AtomicBool::new(false), |_| {}).0
}

// ───────────────────────────── modes ─────────────────────────────

#[test]
fn identical_content_is_same_in_both_modes() {
    for mode in [CompareMode::Exact, CompareMode::Unordered] {
        let mut o = opts(mode);
        o.fast_path_identical_bytes = false; // force a real compare
        let r = run_one(&[("S", table(ROWS))], &[("S", table(ROWS))], &o);
        assert_eq!(r.status, Status::Same, "{mode:?}");
        assert_eq!(r.sheets[0].stats.matched_rows, 4);
    }
}

#[test]
fn shuffled_rows_same_unordered_different_exact() {
    let r = run_one(&[("S", table(ROWS))], &[("S", table(SHUFFLED))], &opts(CompareMode::Unordered));
    assert_eq!(r.status, Status::Same);

    let r = run_one(&[("S", table(ROWS))], &[("S", table(SHUFFLED))], &opts(CompareMode::Exact));
    assert_eq!(r.status, Status::Different);
    let s = &r.sheets[0];
    assert_eq!(s.stats.modified_rows, 4);
    // Row numbers are Excel row numbers (header is row 1).
    assert_eq!(s.modified_rows[0].left_row, 2);
    assert_eq!(s.modified_rows[0].cells[0].col_letter, "A");
}

#[test]
fn unordered_detects_changed_cell_by_similarity() {
    let mut changed = SHUFFLED.to_vec();
    changed[2] = (4.0, "Gear", 41.0);
    let r = run_one(&[("S", table(ROWS))], &[("S", table(&changed))], &opts(CompareMode::Unordered));
    let s = &r.sheets[0];
    assert_eq!(r.status, Status::Different);
    assert_eq!((s.stats.matched_rows, s.stats.modified_rows, s.stats.left_only_rows, s.stats.right_only_rows), (3, 1, 0, 0));
    let m = &s.modified_rows[0];
    assert_eq!((m.left_row, m.right_row, m.paired_by), (5, 4, PairedBy::Similarity));
    assert_eq!(m.cells.len(), 1);
    assert_eq!(m.cells[0].column_name.as_deref(), Some("QTY"));
    assert_eq!((m.cells[0].left.text.as_str(), m.cells[0].right.text.as_str()), ("40", "41"));
}

#[test]
fn unordered_without_similarity_reports_missing_and_extra() {
    let mut changed = SHUFFLED.to_vec();
    changed[2] = (4.0, "Gear", 41.0);
    let mut o = opts(CompareMode::Unordered);
    o.pair_similar_rows = false;
    let r = run_one(&[("S", table(ROWS))], &[("S", table(&changed))], &o);
    let s = &r.sheets[0];
    assert_eq!((s.stats.left_only_rows, s.stats.right_only_rows), (1, 1));
    assert_eq!(s.left_only_rows[0].row, 5);
    assert_eq!(s.right_only_rows[0].values[2].text, "41");
}

#[test]
fn key_columns_pair_rows_and_show_cell_diffs() {
    let mut changed = SHUFFLED.to_vec();
    changed[0] = (3.0, "Spacer", 99.0); // 2 of 3 cells differ -> similarity would fail
    let mut o = opts(CompareMode::Unordered);
    o.key_columns = vec!["ID".into()];
    let r = run_one(&[("S", table(ROWS))], &[("S", table(&changed))], &o);
    let s = &r.sheets[0];
    assert_eq!(s.stats.modified_rows, 1);
    assert_eq!(s.modified_rows[0].paired_by, PairedBy::Key);
    assert_eq!(s.modified_rows[0].cells.len(), 2);
    // Key spec by column letter works too.
    o.key_columns = vec!["a".into()];
    let r = run_one(&[("S", table(ROWS))], &[("S", table(&changed))], &o);
    assert_eq!(r.sheets[0].modified_rows[0].paired_by, PairedBy::Key);
    // Unknown key column is a warning, not a failure.
    o.key_columns = vec!["NOPE".into()];
    let r = run_one(&[("S", table(ROWS))], &[("S", table(&changed))], &o);
    assert_eq!(r.sheets[0].warnings.len(), 1);
}

#[test]
fn duplicate_policy() {
    let l = &[(1.0, "A", 1.0), (1.0, "A", 1.0), (2.0, "B", 2.0)];
    let r = &[(2.0, "B", 2.0), (1.0, "A", 1.0), (2.0, "B", 2.0)];
    let mut o = opts(CompareMode::Unordered);
    o.pair_similar_rows = false;
    let res = run_one(&[("S", table(l))], &[("S", table(r))], &o);
    let st = &res.sheets[0].stats;
    assert_eq!((st.matched_rows, st.left_only_rows, st.right_only_rows), (2, 1, 1));

    o.duplicate_policy = DuplicatePolicy::IgnoreCount;
    let res = run_one(&[("S", table(l))], &[("S", table(r))], &o);
    assert_eq!(res.status, Status::Same);
}

#[test]
fn exact_mode_extra_rows_are_one_sided() {
    let r = run_one(&[("S", table(&ROWS[..2]))], &[("S", table(ROWS))], &opts(CompareMode::Exact));
    let s = &r.sheets[0];
    assert_eq!((s.stats.matched_rows, s.stats.right_only_rows), (2, 2));
    assert_eq!(s.right_only_rows.iter().map(|r| r.row).collect::<Vec<_>>(), vec![4, 5]);
}

#[test]
fn header_is_compared_separately() {
    let mut right = table(SHUFFLED);
    right[0][2] = s("QUANTITY");
    let r = run_one(&[("S", table(ROWS))], &[("S", right)], &opts(CompareMode::Unordered));
    let sh = &r.sheets[0];
    assert_eq!(r.status, Status::Different);
    assert_eq!((sh.stats.header_diffs, sh.stats.matched_rows), (1, 4));
    assert_eq!(sh.header_diffs[0].cells[0].right.text, "QUANTITY");

    // Without a header row the header line is just another data row.
    let mut o = opts(CompareMode::Unordered);
    o.header_row = 0;
    o.pair_similar_rows = false;
    let mut right = table(SHUFFLED);
    right[0][2] = s("QUANTITY");
    let r = run_one(&[("S", table(ROWS))], &[("S", right)], &o);
    assert_eq!(r.sheets[0].stats.left_only_rows, 1);
}

#[test]
fn align_columns_by_header() {
    let left = table(ROWS);
    // Same data, columns in a different order: QTY, ID, NAME
    let right: Vec<Vec<V>> = left.iter().map(|r| vec![r[2].clone(), r[0].clone(), r[1].clone()]).collect();
    let mut o = opts(CompareMode::Unordered);
    o.pair_similar_rows = false;
    assert_eq!(run_one(&[("S", left.clone())], &[("S", right.clone())], &o).status, Status::Different);
    o.align_columns_by_header = true;
    assert_eq!(run_one(&[("S", left.clone())], &[("S", right.clone())], &o).status, Status::Same);

    // A column only on one side is reported.
    let mut right2 = right.clone();
    right2[0].push(s("EXTRA"));
    let r = run_one(&[("S", left)], &[("S", right2)], &o);
    assert_eq!(r.status, Status::Different);
    assert_eq!(r.sheets[0].column_issues.len(), 1);
    assert_eq!(r.sheets[0].column_issues[0].side, Side::Right);
}

#[test]
fn ignore_columns() {
    let mut changed = ROWS.to_vec();
    changed[1].2 = 999.0;
    let mut o = opts(CompareMode::Exact);
    o.ignore_columns = vec!["qty".into()]; // header match is case-insensitive
    assert_eq!(run_one(&[("S", table(ROWS))], &[("S", table(&changed))], &o).status, Status::Same);
    o.ignore_columns = vec!["#3".into()];
    assert_eq!(run_one(&[("S", table(ROWS))], &[("S", table(&changed))], &o).status, Status::Same);
}

// ───────────────────────────── values ─────────────────────────────

#[test]
fn number_vs_text_and_trim() {
    let left = vec![vec![s("K"), s("V")], vec![s("a "), n(1.0)], vec![s("b"), V::D(2024, 1, 31)]];
    let right = vec![vec![s("K"), s("V")], vec![s("a"), s("1")], vec![s("b"), V::D(2024, 1, 31)]];
    let mut o = opts(CompareMode::Exact);
    let r = run_one(&[("S", left.clone())], &[("S", right.clone())], &o);
    let sh = &r.sheets[0];
    assert_eq!(sh.stats.cell_diffs, 1, "number 1 vs text '1' differ, trailing space trimmed");
    assert_eq!(sh.modified_rows[0].cells[0].left.kind, sheetpair_core::value::CellKind::Number);
    assert_eq!(sh.modified_rows[0].cells[0].right.kind, sheetpair_core::value::CellKind::Text);

    o.normalize.numeric_text_as_number = true;
    assert_eq!(run_one(&[("S", left.clone())], &[("S", right.clone())], &o).status, Status::Same);

    o.normalize.trim = false;
    assert_eq!(run_one(&[("S", left)], &[("S", right)], &o).status, Status::Different);
}

#[test]
fn dates_compare_and_display_as_iso() {
    let left = vec![vec![s("D")], vec![V::D(2024, 1, 31)]];
    let right = vec![vec![s("D")], vec![V::D(2024, 2, 1)]];
    let r = run_one(&[("S", left.clone())], &[("S", right)], &opts(CompareMode::Exact));
    let c = &r.sheets[0].modified_rows[0].cells[0];
    assert_eq!((c.left.text.as_str(), c.right.text.as_str()), ("2024-01-31", "2024-02-01"));

    let mut o = opts(CompareMode::Exact);
    o.normalize.date_text_as_date = true;
    let right_text = vec![vec![s("D")], vec![s("2024-01-31")]];
    assert_eq!(run_one(&[("S", left)], &[("S", right_text)], &o).status, Status::Same);
}

#[test]
fn absolute_row_numbers_when_data_starts_lower() {
    let f = fx();
    let mut changed = ROWS.to_vec();
    changed[0].2 = 11.0;
    write_xlsx_at(&f.a.join("t.xlsx"), &[("S", table(ROWS))], 2);
    write_xlsx_at(&f.b.join("t.xlsx"), &[("S", table(&changed))], 2);
    let mut o = opts(CompareMode::Exact);
    o.header_row = 3;
    let r = run(&f.a, &f.b, &o).remove(0);
    let m = &r.sheets[0].modified_rows[0];
    assert_eq!((m.left_row, m.cells[0].col_letter.as_str()), (4, "C"));
    assert_eq!(r.sheets[0].stats.header_diffs, 0);
}

#[test]
fn blank_rows_are_ignored_by_default() {
    let mut left = table(ROWS);
    left.insert(3, vec![]);
    let r = run_one(&[("S", left.clone())], &[("S", table(ROWS))], &opts(CompareMode::Exact));
    assert_eq!(r.status, Status::Same);
    let mut o = opts(CompareMode::Exact);
    o.ignore_empty_rows = false;
    assert_eq!(run_one(&[("S", left)], &[("S", table(ROWS))], &o).status, Status::Different);
}

// ───────────────────────────── sheets & files ─────────────────────────────

#[test]
fn sheets_pair_by_name_regardless_of_order() {
    let r = run_one(
        &[("One", table(ROWS)), ("Two", table(SHUFFLED)), ("OnlyA", table(ROWS))],
        &[("Two", table(SHUFFLED)), ("One", table(ROWS)), ("OnlyB", table(ROWS))],
        &opts(CompareMode::Exact),
    );
    let st: Vec<_> = r.sheets.iter().map(|s| (s.name.as_str(), s.status)).collect();
    assert_eq!(
        st,
        vec![("One", Status::Same), ("Two", Status::Same), ("OnlyA", Status::LeftOnly), ("OnlyB", Status::RightOnly)]
    );
    assert_eq!(r.status, Status::Different);

    let mut o = opts(CompareMode::Exact);
    o.sheet_match = SheetMatch::ByIndex;
    let r = run_one(&[("One", table(ROWS))], &[("Renamed", table(ROWS))], &o);
    assert_eq!(r.status, Status::Same);
    assert_eq!(r.sheets[0].right_name.as_deref(), Some("Renamed"));
}

#[test]
fn folder_pairing_rules() {
    let f = fx();
    let sheet = [("S", table(ROWS))];
    write_xlsx(&f.a.join("Report.xlsx"), &sheet);
    write_xlsx(&f.b.join("report.XLSX"), &sheet);
    write_xlsx(&f.a.join("only_a.xlsx"), &sheet);
    write_xlsx(&f.b.join("only_b.xlsx"), &sheet);
    write_xlsx(&f.a.join("~$Report.xlsx"), &sheet); // Excel lock file
    std::fs::write(f.a.join("notes.txt"), "x").unwrap();
    std::fs::create_dir_all(f.a.join("sub")).unwrap();
    std::fs::create_dir_all(f.b.join("sub")).unwrap();
    write_xlsx(&f.a.join("sub/deep.xlsx"), &sheet);
    write_xlsx(&f.b.join("sub/deep.xlsx"), &sheet);

    let p = pair_folders(&f.a, &f.b, &PairingOptions::default()).unwrap();
    let names: Vec<_> = p.pairs.iter().map(|x| (x.name.as_str(), x.left.is_some(), x.right.is_some())).collect();
    assert_eq!(names, vec![("only_a.xlsx", true, false), ("only_b.xlsx", false, true), ("Report.xlsx", true, true)]);

    let p = pair_folders(&f.a, &f.b, &PairingOptions { recursive: true, ..Default::default() }).unwrap();
    assert!(p.pairs.iter().any(|x| x.name == "sub/deep.xlsx" && x.left.is_some() && x.right.is_some()));

    let p = pair_folders(&f.a, &f.b, &PairingOptions { case_insensitive_names: false, ..Default::default() }).unwrap();
    assert_eq!(p.pairs.len(), 4);

    let res = run(&f.a, &f.b, &CompareOptions::default());
    let st: Vec<_> = res.iter().map(|r| r.status).collect();
    assert_eq!(st, vec![Status::LeftOnly, Status::RightOnly, Status::Same]);
    // Report.xlsx written twice with the same content: either fast path or full compare.
    assert!(pair_folders(&f.a.join("missing"), &f.b, &PairingOptions::default()).is_err());
}

#[test]
fn identical_bytes_fast_path_and_errors() {
    let f = fx();
    write_xlsx(&f.a.join("t.xlsx"), &[("S", table(ROWS))]);
    std::fs::copy(f.a.join("t.xlsx"), f.b.join("t.xlsx")).unwrap();
    std::fs::write(f.a.join("broken.xlsx"), b"not a zip").unwrap();
    std::fs::write(f.b.join("broken.xlsx"), b"also not a zip").unwrap();
    let res = run(&f.a, &f.b, &CompareOptions::default());
    let broken = res.iter().find(|r| r.name == "broken.xlsx").unwrap();
    assert_eq!(broken.status, Status::Error);
    assert!(broken.error.is_some());
    let t = res.iter().find(|r| r.name == "t.xlsx").unwrap();
    assert!(t.identical_bytes && t.status == Status::Same);
}

#[test]
fn truncation_keeps_exact_counts() {
    let left: Vec<(f64, &str, f64)> = (0..50).map(|i| (i as f64, "x", 1.0)).collect();
    let right: Vec<(f64, &str, f64)> = (0..50).map(|i| (i as f64, "x", 2.0)).collect();
    let mut o = opts(CompareMode::Exact);
    o.max_diffs_per_sheet = 10;
    let r = run_one(&[("S", table(&left))], &[("S", table(&right))], &o);
    let s = &r.sheets[0];
    assert!(s.truncated);
    assert_eq!((s.stats.modified_rows, s.modified_rows.len()), (50, 10));
}

#[test]
fn cancellation_stops_the_run() {
    let f = fx();
    for i in 0..5 {
        write_xlsx(&f.a.join(format!("{i}.xlsx")), &[("S", table(ROWS))]);
        write_xlsx(&f.b.join(format!("{i}.xlsx")), &[("S", table(ROWS))]);
    }
    let p = pair_folders(&f.a, &f.b, &PairingOptions::default()).unwrap();
    let (res, cancelled) = compare_all(&p.pairs, &CompareOptions::default(), 1, &AtomicBool::new(true), |_| {});
    assert!(cancelled && res.is_empty());
}

#[test]
fn report_is_written() {
    let f = fx();
    write_xlsx(&f.a.join("t.xlsx"), &[("S", table(ROWS))]);
    let mut changed = ROWS.to_vec();
    changed[0].1 = "Screw";
    write_xlsx(&f.b.join("t.xlsx"), &[("S", table(&changed))]);
    let res = run(&f.a, &f.b, &CompareOptions::default());
    // The report itself is a readable workbook with three sheets, in either language.
    for (lang, expected) in [(Lang::Ko, ["요약", "시트별", "상세"]), (Lang::En, ["Summary", "Sheets", "Details"])] {
        let out = f.a.join(format!("report-{lang:?}.xlsx"));
        let meta = sheetpair_core::report::ReportMeta {
            left_root: "A",
            right_root: "B",
            mode: CompareMode::Unordered,
            generated_at: "now",
            app_version: "test",
            lang,
        };
        sheetpair_core::report::write_report(&out, &meta, &res, &RunSummary::from_results(&res, 1)).unwrap();
        assert_eq!(read_sheet_names(&out).unwrap(), expected);
    }
}

#[test]
fn engine_messages_come_in_both_languages() {
    let f = fx();
    write_xlsx(&f.a.join("t.xlsx"), &[("S", table(ROWS))]);
    // Different bytes, so the sheets are actually read and compared.
    write_xlsx(&f.b.join("t.xlsx"), &[("S", table(SHUFFLED))]);
    let o = CompareOptions { key_columns: vec!["NoSuchColumn".into()], ..CompareOptions::default() };
    let res = run(&f.a, &f.b, &o);
    let w = &res[0].sheets[0].warnings[0];
    assert!(w.ko.contains("NoSuchColumn") && w.ko.contains("키 컬럼"), "{w:?}");
    assert!(w.en.contains("NoSuchColumn") && w.en.starts_with("Key column"), "{w:?}");
    // Serialised as { ko, en } for the UI.
    let v = serde_json::to_value(w).unwrap();
    assert!(v["ko"].is_string() && v["en"].is_string());

    let err = pair_folders(&f.a.join("missing"), &f.b, &PairingOptions::default()).unwrap_err().text();
    assert!(err.ko.contains("폴더") && err.en.starts_with("Cannot read folder"), "{err:?}");
}

#[test]
fn lang_from_locale_tags() {
    for t in ["ko", "ko-KR", "ko_KR.UTF-8", "KO"] {
        assert_eq!(Lang::from_tag(t), Lang::Ko, "{t}");
    }
    for t in ["en", "en_US.UTF-8", "C", "kok", ""] {
        assert_eq!(Lang::from_tag(t), Lang::En, "{t}");
    }
}

#[test]
fn options_json_is_backward_compatible() {
    // Unknown fields are ignored and missing ones take defaults.
    let o: CompareOptions = serde_json::from_str(r#"{"mode":"exact","normalize":{"trim":false},"futureField":1}"#).unwrap();
    assert_eq!(o.mode, CompareMode::Exact);
    assert!(!o.normalize.trim);
    assert_eq!(o.header_row, 1);
}
