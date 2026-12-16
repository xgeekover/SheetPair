//! Workbook loading. Cells are normalised once, while reading, so that the
//! compare step only touches canonical strings.

use std::path::Path;

use calamine::{open_workbook_auto, Data, HeaderRow, Range, Reader};

use crate::error::CompareError;
use crate::options::NormalizeOptions;
use crate::value::{normalize, Cell};

/// A sheet as a dense grid in absolute Excel coordinates: `rows[0]` is Excel
/// row 1 and `rows[r][0]` is column A. Trailing blank cells of each row and
/// trailing blank rows are removed, so "used range" noise (a cell that was
/// formatted and then cleared) never shows up as a difference.
#[derive(Debug, Clone)]
pub struct SheetData {
    pub name: String,
    pub rows: Vec<Vec<Cell>>,
}

impl SheetData {
    pub fn width(&self) -> usize {
        self.rows.iter().map(Vec::len).max().unwrap_or(0)
    }
}

#[derive(Debug, Clone)]
pub struct WorkbookData {
    pub sheets: Vec<SheetData>,
}

pub fn read_sheet_names(path: &Path) -> Result<Vec<String>, CompareError> {
    let wb = open_workbook_auto(path).map_err(|e| CompareError::open(path, e))?;
    Ok(wb.sheet_names())
}

pub fn read_workbook(path: &Path, norm: &NormalizeOptions) -> Result<WorkbookData, CompareError> {
    let mut wb = open_workbook_auto(path).map_err(|e| CompareError::open(path, e))?;
    // Keep absolute coordinates: without this calamine starts the range at the
    // first non-empty row and every reported row number would be shifted.
    wb.with_header_row(HeaderRow::Row(0));
    let names = wb.sheet_names();
    let mut sheets = Vec::with_capacity(names.len());
    for name in names {
        let range = wb
            .worksheet_range(&name)
            .map_err(|e| CompareError::sheet(path, &name, e))?;
        sheets.push(SheetData { rows: range_to_rows(&range, norm), name });
    }
    Ok(WorkbookData { sheets })
}

pub fn range_to_rows(range: &Range<Data>, norm: &NormalizeOptions) -> Vec<Vec<Cell>> {
    let Some((r0, c0)) = range.start() else {
        return Vec::new();
    };
    let (r0, c0) = (r0 as usize, c0 as usize);
    let mut rows: Vec<Vec<Cell>> = Vec::with_capacity(r0 + range.height());
    rows.resize_with(r0, Vec::new);
    for src in range.rows() {
        let mut row: Vec<Cell> = Vec::with_capacity(c0 + src.len());
        row.resize_with(c0, Cell::blank);
        row.extend(src.iter().map(|d| normalize(d, norm)));
        while row.last().is_some_and(Cell::is_blank) {
            row.pop();
        }
        rows.push(row);
    }
    while rows.last().is_some_and(Vec::is_empty) {
        rows.pop();
    }
    rows
}

/// `0 -> A`, `25 -> Z`, `26 -> AA`.
pub fn col_letter(mut idx: usize) -> String {
    let mut out = Vec::new();
    loop {
        out.push(b'A' + (idx % 26) as u8);
        if idx < 26 {
            break;
        }
        idx = idx / 26 - 1;
    }
    out.reverse();
    String::from_utf8(out).expect("ascii")
}

/// `A -> 0`, `AA -> 26`. Returns `None` for anything that is not 1–3 letters.
pub fn col_index(letters: &str) -> Option<usize> {
    if letters.is_empty() || letters.len() > 3 || !letters.bytes().all(|b| b.is_ascii_alphabetic()) {
        return None;
    }
    let mut n = 0usize;
    for b in letters.bytes() {
        n = n * 26 + (b.to_ascii_uppercase() - b'A' + 1) as usize;
    }
    Some(n - 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_roundtrip() {
        for i in [0usize, 1, 25, 26, 27, 51, 52, 701, 702, 16383] {
            assert_eq!(col_index(&col_letter(i)), Some(i), "{i}");
        }
        assert_eq!(col_letter(16383), "XFD");
        assert_eq!(col_index("ab1"), None);
    }
}
