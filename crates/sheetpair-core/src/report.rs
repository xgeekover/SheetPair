//! Writes a run's results into an .xlsx report (요약 + 상세 시트).

use std::path::Path;

use rust_xlsxwriter::{Color, Format, FormatBorder, Workbook, Worksheet, XlsxError};

use crate::error::CompareError;
use crate::model::{FileResult, RunSummary, Status};
use crate::options::CompareMode;

pub fn status_label(s: Status) -> &'static str {
    match s {
        Status::Same => "일치",
        Status::Different => "불일치",
        Status::LeftOnly => "기준(A)에만 있음",
        Status::RightOnly => "대상(B)에만 있음",
        Status::Error => "오류",
    }
}

pub fn mode_label(m: CompareMode) -> &'static str {
    match m {
        CompareMode::Exact => "완전 동일",
        CompareMode::Unordered => "순서 무관",
    }
}

pub struct ReportMeta<'a> {
    pub left_root: &'a str,
    pub right_root: &'a str,
    pub mode: CompareMode,
    pub generated_at: &'a str,
    pub app_version: &'a str,
}

pub fn write_report(path: &Path, meta: &ReportMeta<'_>, results: &[FileResult], summary: &RunSummary) -> Result<(), CompareError> {
    build(path, meta, results, summary).map_err(|e| CompareError::Report(e.to_string()))
}

fn build(path: &Path, meta: &ReportMeta<'_>, results: &[FileResult], summary: &RunSummary) -> Result<(), XlsxError> {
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

    // ── 요약
    let ws = wb.add_worksheet().set_name("요약")?;
    let info = [
        ("생성 시각", meta.generated_at.to_string()),
        ("프로그램 버전", meta.app_version.to_string()),
        ("기준 폴더 (A)", meta.left_root.to_string()),
        ("대상 폴더 (B)", meta.right_root.to_string()),
        ("비교 모드", mode_label(meta.mode).to_string()),
        (
            "결과",
            format!(
                "파일 {} · 일치 {} · 불일치 {} · A만 {} · B만 {} · 오류 {} · {}ms",
                summary.files, summary.same, summary.different, summary.left_only, summary.right_only, summary.errors, summary.elapsed_ms
            ),
        ),
    ];
    for (i, (k, v)) in info.iter().enumerate() {
        ws.write_with_format(i as u32, 0, *k, &bold)?;
        ws.write(i as u32, 1, v.as_str())?;
    }
    let top = info.len() as u32 + 1;
    let cols = ["파일", "결과", "시트(전체)", "불일치 시트", "변경 행", "A에만 있는 행", "B에만 있는 행", "다른 셀", "비고"];
    header(ws, top, &cols, &head)?;
    for (n, r) in results.iter().enumerate() {
        let row = top + 1 + n as u32;
        let diff_sheets = r.sheets.iter().filter(|s| s.status != Status::Same).count();
        let (m, lo, ro, cd) = r.sheets.iter().fold((0, 0, 0, 0), |a, s| {
            (a.0 + s.stats.modified_rows, a.1 + s.stats.left_only_rows, a.2 + s.stats.right_only_rows, a.3 + s.stats.cell_diffs)
        });
        ws.write(row, 0, r.name.as_str())?;
        ws.write_with_format(row, 1, status_label(r.status), fmt_for(r.status))?;
        ws.write(row, 2, r.sheets.len() as u32)?;
        ws.write(row, 3, diff_sheets as u32)?;
        ws.write(row, 4, m as u32)?;
        ws.write(row, 5, lo as u32)?;
        ws.write(row, 6, ro as u32)?;
        ws.write(row, 7, cd as u32)?;
        let note = r.error.clone().unwrap_or_else(|| if r.identical_bytes { "파일 바이트 동일".into() } else { String::new() });
        ws.write(row, 8, note.as_str())?;
    }
    ws.set_column_width(0, 40)?;
    ws.set_column_width(1, 16)?;
    ws.set_column_width(8, 40)?;
    ws.autofilter(top, 0, top + results.len() as u32, cols.len() as u16 - 1)?;
    ws.set_freeze_panes(top + 1, 0)?;

    // ── 시트별
    let ws = wb.add_worksheet().set_name("시트별")?;
    let cols = ["파일", "시트(A)", "시트(B)", "결과", "A 행", "B 행", "A 열", "B 열", "일치 행", "변경 행", "A에만", "B에만", "헤더 차이", "다른 셀", "생략됨", "경고"];
    header(ws, 0, &cols, &head)?;
    let mut row = 1u32;
    for r in results {
        for s in &r.sheets {
            let st = &s.stats;
            ws.write(row, 0, r.name.as_str())?;
            ws.write(row, 1, if s.status == Status::RightOnly { "" } else { s.name.as_str() })?;
            ws.write(row, 2, s.right_name.as_deref().unwrap_or(if s.status == Status::LeftOnly { "" } else { s.name.as_str() }))?;
            ws.write_with_format(row, 3, status_label(s.status), fmt_for(s.status))?;
            for (c, v) in [st.left_rows, st.right_rows, st.left_cols, st.right_cols, st.matched_rows, st.modified_rows, st.left_only_rows, st.right_only_rows, st.header_diffs, st.cell_diffs]
                .into_iter()
                .enumerate()
            {
                ws.write(row, 4 + c as u16, v as u32)?;
            }
            ws.write(row, 14, if s.truncated { "예" } else { "" })?;
            let mut w = s.warnings.clone();
            w.extend(s.column_issues.iter().map(|c| format!("{} 쪽에만 있는 컬럼: {}", if c.side == crate::model::Side::Left { "A" } else { "B" }, c.name)));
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

    // ── 상세
    let ws = wb.add_worksheet().set_name("상세")?;
    let cols = ["파일", "시트", "구분", "A 행", "B 행", "열", "컬럼명", "A 값", "B 값"];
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
            for (kind, list) in [("헤더 차이", &s.header_diffs), ("값 변경", &s.modified_rows)] {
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
                if !put("A에만 있는 행", Some(rr.row), None, "", "", &joined, "")? {
                    break 'outer;
                }
            }
            for rr in &s.right_only_rows {
                let joined = rr.values.iter().map(|v| v.text.as_str()).collect::<Vec<_>>().join(" | ");
                if !put("B에만 있는 행", None, Some(rr.row), "", "", "", &joined)? {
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

fn header(ws: &mut Worksheet, row: u32, cols: &[&str], f: &Format) -> Result<(), XlsxError> {
    for (i, c) in cols.iter().enumerate() {
        ws.write_with_format(row, i as u16, *c, f)?;
    }
    Ok(())
}
