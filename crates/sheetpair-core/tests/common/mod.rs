#![allow(dead_code)]
//! Test helpers: build real .xlsx files with rust_xlsxwriter.

use std::path::Path;

use rust_xlsxwriter::{ExcelDateTime, Format, Workbook};

#[derive(Clone, Debug)]
pub enum V {
    S(&'static str),
    Str(String),
    N(f64),
    B(bool),
    /// (y, m, d)
    D(u16, u8, u8),
    Blank,
}

pub fn s(x: &'static str) -> V {
    V::S(x)
}
pub fn n(x: f64) -> V {
    V::N(x)
}

pub type SheetSpec<'a> = (&'a str, Vec<Vec<V>>);

pub fn write_xlsx(path: &Path, sheets: &[SheetSpec<'_>]) {
    write_xlsx_at(path, sheets, 0);
}

/// Like `write_xlsx` but data starts `row_offset` rows down.
pub fn write_xlsx_at(path: &Path, sheets: &[SheetSpec<'_>], row_offset: u32) {
    let mut wb = Workbook::new();
    let date_fmt = Format::new().set_num_format("yyyy-mm-dd");
    for (name, rows) in sheets {
        let ws = wb.add_worksheet();
        ws.set_name(*name).unwrap();
        for (r, row) in rows.iter().enumerate() {
            for (c, v) in row.iter().enumerate() {
                let (r, c) = (r as u32 + row_offset, c as u16);
                match v {
                    V::S(x) => {
                        ws.write_string(r, c, *x).unwrap();
                    }
                    V::Str(x) => {
                        ws.write_string(r, c, x.as_str()).unwrap();
                    }
                    V::N(x) => {
                        ws.write_number(r, c, *x).unwrap();
                    }
                    V::B(x) => {
                        ws.write_boolean(r, c, *x).unwrap();
                    }
                    V::D(y, m, d) => {
                        let dt = ExcelDateTime::from_ymd(*y, *m, *d).unwrap();
                        ws.write_datetime_with_format(r, c, &dt, &date_fmt).unwrap();
                    }
                    V::Blank => {}
                }
            }
        }
    }
    wb.save(path).unwrap();
}

/// Header + rows of (id, name, qty).
pub fn table(rows: &[(f64, &'static str, f64)]) -> Vec<Vec<V>> {
    let mut v = vec![vec![s("ID"), s("NAME"), s("QTY")]];
    v.extend(rows.iter().map(|(i, nm, q)| vec![n(*i), s(nm), n(*q)]));
    v
}
