//! Writes a run's results into an .xlsx report (summary, per-sheet and detail sheets),
//! in Korean or English.

use std::path::Path;

use rust_xlsxwriter::{Color, Format, FormatBorder, Workbook, Worksheet, XlsxError};

use crate::error::CompareError;
use crate::i18n::Lang;
use crate::model::{FileResult, RunSummary, Status};
use crate::options::CompareMode;

/// Picks the Korean or English variant of a fixed label.
fn pick(lang: Lang, ko: &'static str, en: &'static str) -> &'static str {
    match lang {
        Lang::Ko => ko,
        Lang::En => en,
    }
}

pub fn status_label(s: Status, lang: Lang) -> &'static str {
    match s {
        Status::Same => pick(lang, "일치", "Same"),
        Status::Different => pick(lang, "불일치", "Different"),
        Status::LeftOnly => pick(lang, "기준(A)에만 있음", "Only in base (A)"),
        Status::RightOnly => pick(lang, "대상(B)에만 있음", "Only in target (B)"),
        Status::Error => pick(lang, "오류", "Error"),
    }
}

pub fn mode_label(m: CompareMode, lang: Lang) -> &'static str {
    match m {
        CompareMode::Exact => pick(lang, "완전 동일", "Exact match"),
        CompareMode::Unordered => pick(lang, "순서 무관", "Ignore row order"),
    }
}

pub struct ReportMeta<'a> {
    pub left_root: &'a str,
    pub right_root: &'a str,
    pub mode: CompareMode,
    pub generated_at: &'a str,
    pub app_version: &'a str,
    pub lang: Lang,
}

pub fn write_report(path: &Path, meta: &ReportMeta<'_>, results: &[FileResult], summary: &RunSummary) -> Result<(), CompareError> {
    build(path, meta, results, summary).map_err(|e| CompareError::Report(e.to_string()))
}

fn build(path: &Path, meta: &ReportMeta<'_>, results: &[FileResult], summary: &RunSummary) -> Result<(), XlsxError> {
    let lang = meta.lang;
    let l = |ko: &'static str, en: &'static str| pick(lang, ko, en);
    let mut wb = Workbook::new();
    let head = Format::new()
        .set_bold()
        .set_font_color(Color::White)
        .set_background_color(Color::RGB(0x2B2B2B))
        .set_border(FormatBorder::Thin);
    let bold = Format::new().set_bold();
    let ok = Format::new().set_font_color(Color::RGB(0x0F7B3F));
    let bad = Format::new().set_font_color(Color::RGB(0xC62828)).set_bold();
    let warn = Format::new().set_font_color(Color::RGB(0xB26A00));
    let fmt_for = |s: Status| match s {
        Status::Same => &ok,
        Status::Different | Status::Error => &bad,
        _ => &warn,
    };

    // ── Summary
    let ws = wb.add_worksheet().set_name(l("요약", "Summary"))?;
    let info = [
        (l("생성 시각", "Generated at"), meta.generated_at.to_string()),
        (l("프로그램 버전", "App version"), meta.app_version.to_string()),
        (l("기준 폴더 (A)", "Base folder (A)"), meta.left_root.to_string()),
        (l("대상 폴더 (B)", "Target folder (B)"), meta.right_root.to_string()),
        (l("비교 모드", "Compare mode"), mode_label(meta.mode, lang).to_string()),
        (l("결과", "Result"), summary_line(summary, lang)),
    ];
    for (i, (k, v)) in info.iter().enumerate() {
        ws.write_with_format(i as u32, 0, *k, &bold)?;
        ws.write(i as u32, 1, v.as_str())?;
    }
    let top = info.len() as u32 + 1;
    let cols = [
        l("파일", "File"),
        l("결과", "Result"),
        l("시트(전체)", "Sheets"),
        l("불일치 시트", "Different sheets"),
        l("변경 행", "Changed rows"),
        l("A에만 있는 행", "Rows only in A"),
        l("B에만 있는 행", "Rows only in B"),
        l("다른 셀", "Different cells"),
        l("비고", "Note"),
    ];
    header(ws, top, &cols, &head)?;
    for (n, r) in results.iter().enumerate() {
        let row = top + 1 + n as u32;
        let diff_sheets = r.sheets.iter().filter(|s| s.status != Status::Same).count();
        let (m, lo, ro, cd) = r.sheets.iter().fold((0, 0, 0, 0), |a, s| {
            (a.0 + s.stats.modified_rows, a.1 + s.stats.left_only_rows, a.2 + s.stats.right_only_rows, a.3 + s.stats.cell_diffs)
        });
        ws.write(row, 0, r.name.as_str())?;
        ws.write_with_format(row, 1, status_label(r.status, lang), fmt_for(r.status))?;
        ws.write(row, 2, r.sheets.len() as u32)?;
        ws.write(row, 3, diff_sheets as u32)?;
        ws.write(row, 4, m as u32)?;
        ws.write(row, 5, lo as u32)?;
        ws.write(row, 6, ro as u32)?;
        ws.write(row, 7, cd as u32)?;
        let note = match &r.error {
            Some(e) => e.get(lang),
            None if r.identical_bytes => l("파일 바이트 동일", "Byte-identical files"),
            None => "",
        };
        ws.write(row, 8, note)?;
    }
    ws.set_column_width(0, 40)?;
    ws.set_column_width(1, 16)?;
    ws.set_column_width(8, 40)?;
    ws.autofilter(top, 0, top + results.len() as u32, cols.len() as u16 - 1)?;
    ws.set_freeze_panes(top + 1, 0)?;

    // ── Per sheet
    let ws = wb.add_worksheet().set_name(l("시트별", "Sheets"))?;
    let cols = [
        l("파일", "File"),
        l("시트(A)", "Sheet (A)"),
        l("시트(B)", "Sheet (B)"),
        l("결과", "Result"),
        l("A 행", "Rows A"),
        l("B 행", "Rows B"),
        l("A 열", "Cols A"),
        l("B 열", "Cols B"),
        l("일치 행", "Matched rows"),
        l("변경 행", "Changed rows"),
        l("A에만", "Only in A"),
        l("B에만", "Only in B"),
        l("헤더 차이", "Header diffs"),
        l("다른 셀", "Different cells"),
        l("생략됨", "Truncated"),
        l("경고", "Warnings"),
    ];
    header(ws, 0, &cols, &head)?;
    let mut row = 1u32;
    for r in results {
        for s in &r.sheets {
            let st = &s.stats;
            ws.write(row, 0, r.name.as_str())?;
            ws.write(row, 1, if s.status == Status::RightOnly { "" } else { s.name.as_str() })?;
            ws.write(row, 2, s.right_name.as_deref().unwrap_or(if s.status == Status::LeftOnly { "" } else { s.name.as_str() }))?;
            ws.write_with_format(row, 3, status_label(s.status, lang), fmt_for(s.status))?;
            for (c, v) in [st.left_rows, st.right_rows, st.left_cols, st.right_cols, st.matched_rows, st.modified_rows, st.left_only_rows, st.right_only_rows, st.header_diffs, st.cell_diffs]
                .into_iter()
                .enumerate()
            {
                ws.write(row, 4 + c as u16, v as u32)?;
            }
            ws.write(row, 14, if s.truncated { l("예", "Yes") } else { "" })?;
            let mut w: Vec<String> = s.warnings.iter().map(|x| x.get(lang).to_string()).collect();
            w.extend(s.column_issues.iter().map(|c| {
                let side = if c.side == crate::model::Side::Left { "A" } else { "B" };
                match lang {
                    Lang::Ko => format!("{side} 쪽에만 있는 컬럼: {}", c.name),
                    Lang::En => format!("Column only in {side}: {}", c.name),
                }
            }));
            ws.write(row, 15, w.join(" / ").as_str())?;
            row += 1;
        }
    }
    ws.set_column_width(0, 36)?;
    ws.set_column_width(15, 50)?;
    if row > 1 {
        ws.autofilter(0, 0, row - 1, cols.len() as u16 - 1)?;
    }
    ws.set_freeze_panes(1, 0)?;

    // ── Detail
    let ws = wb.add_worksheet().set_name(l("상세", "Details"))?;
    let cols = [
        l("파일", "File"),
        l("시트", "Sheet"),
        l("구분", "Kind"),
        l("A 행", "Row A"),
        l("B 행", "Row B"),
        l("열", "Column"),
        l("컬럼명", "Column name"),
        l("A 값", "Value A"),
        l("B 값", "Value B"),
    ];
    header(ws, 0, &cols, &head)?;
    let mut row = 1u32;
    const MAX_ROWS: u32 = 1_000_000;
    'outer: for r in results {
        for s in &r.sheets {
            let mut put = |kind: &str, lr: Option<usize>, rr: Option<usize>, col: &str, name: &str, a: &str, b: &str| -> Result<bool, XlsxError> {
                if row >= MAX_ROWS {
                    return Ok(false);
                }
                ws.write(row, 0, r.name.as_str())?;
                ws.write(row, 1, s.name.as_str())?;
                ws.write(row, 2, kind)?;
                if let Some(v) = lr {
                    ws.write(row, 3, v as u32)?;
                }
                if let Some(v) = rr {
                    ws.write(row, 4, v as u32)?;
                }
                ws.write(row, 5, col)?;
                ws.write(row, 6, name)?;
                ws.write(row, 7, a)?;
                ws.write(row, 8, b)?;
                row += 1;
                Ok(true)
            };
            for (kind, list) in [(l("헤더 차이", "Header diff"), &s.header_diffs), (l("값 변경", "Changed value"), &s.modified_rows)] {
                for d in list {
                    for c in &d.cells {
                        if !put(kind, Some(d.left_row), Some(d.right_row), &c.col_letter, c.column_name.as_deref().unwrap_or(""), &c.left.text, &c.right.text)? {
                            break 'outer;
                        }
                    }
                }
            }
            for rr in &s.left_only_rows {
                let joined = rr.values.iter().map(|v| v.text.as_str()).collect::<Vec<_>>().join(" | ");
                if !put(l("A에만 있는 행", "Row only in A"), Some(rr.row), None, "", "", &joined, "")? {
                    break 'outer;
                }
            }
            for rr in &s.right_only_rows {
                let joined = rr.values.iter().map(|v| v.text.as_str()).collect::<Vec<_>>().join(" | ");
                if !put(l("B에만 있는 행", "Row only in B"), None, Some(rr.row), "", "", "", &joined)? {
                    break 'outer;
                }
            }
        }
    }
    ws.set_column_width(0, 30)?;
    ws.set_column_width(7, 40)?;
    ws.set_column_width(8, 40)?;
    if row > 1 {
        ws.autofilter(0, 0, row - 1, cols.len() as u16 - 1)?;
    }
    ws.set_freeze_panes(1, 0)?;

    wb.save(path)
}

/// One-line run summary, shared by the report and the CLI.
pub fn summary_line(s: &RunSummary, lang: Lang) -> String {
    let (f, sa, d, lo, ro, e, ms) = (s.files, s.same, s.different, s.left_only, s.right_only, s.errors, s.elapsed_ms);
    match lang {
        Lang::Ko => format!("파일 {f} · 일치 {sa} · 불일치 {d} · A만 {lo} · B만 {ro} · 오류 {e} · {ms}ms"),
        Lang::En => {
            let (fs, es) = (if f == 1 { "file" } else { "files" }, if e == 1 { "error" } else { "errors" });
            format!("{f} {fs} · {sa} same · {d} different · {lo} only in A · {ro} only in B · {e} {es} · {ms}ms")
        }
    }
}

fn header(ws: &mut Worksheet, row: u32, cols: &[&str], f: &Format) -> Result<(), XlsxError> {
    for (i, c) in cols.iter().enumerate() {
        ws.write_with_format(row, i as u16, *c, f)?;
    }
    Ok(())
}
