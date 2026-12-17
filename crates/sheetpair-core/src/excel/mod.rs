//! Reading workbooks through an installed Microsoft Excel (Windows only).
//!
//! Some company DRM products encrypt Office files so that only approved
//! programs such as `EXCEL.EXE` can open them, and only while the user is
//! signed in to the DRM agent. SheetPair's own parser sees encrypted bytes.
//! With [`ReadEngine::Excel`](crate::ReadEngine::Excel) SheetPair asks an
//! invisible Excel instance to open each file read-only and takes the cell
//! values from it, the same way pywin32-based tools do. Nothing here decrypts
//! anything: if the DRM refuses to let Excel open a file, or refuses
//! automation, the file is reported as an error and that is the end of it.
//!
//! This module holds the parts that do not need Windows (value conversion,
//! the "this file may be encrypted" hint) so they are unit-tested on every
//! platform. The COM automation itself lives in `com.rs`.

use std::io::Read;
use std::path::Path;

use calamine::{CellErrorType, Data, ExcelDateTime, ExcelDateTimeType};

use crate::error::CompareError;
use crate::i18n::Text;
use crate::options::NormalizeOptions;
use crate::reader::WorkbookData;
use crate::value::{normalize, Cell};

#[cfg(windows)]
mod com;

/// Whether this build can read files with Excel at all.
pub const AVAILABLE: bool = cfg!(windows);

/// A cell value as Excel's object model hands it over (`Range.Value2`, with the
/// date flag taken from `Range.Value`), before it becomes a calamine [`Data`].
// Used by the Windows-only COM reader and by the tests.
#[cfg_attr(not(windows), allow(dead_code))]
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum ComValue {
    Empty,
    Number(f64),
    Text(String),
    Bool(bool),
    /// `CVErr` code such as 2007 (`#DIV/0!`).
    Error(i32),
    /// OLE Automation date: days since 1899-12-30, time as the fraction.
    Date(f64),
}

/// Excel shows OLE dates with its own serial numbers, which skip a day for the
/// fictional 1900-02-29. From 1900-03-01 on (serial 61) both agree.
// Used by the Windows-only COM reader and by the tests.
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn ole_date_to_excel_serial(d: f64) -> f64 {
    if (2.0..61.0).contains(&d) { d - 1.0 } else { d }
}

// Used by the Windows-only COM reader and by the tests.
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn com_value_to_data(v: ComValue) -> Data {
    match v {
        ComValue::Empty => Data::Empty,
        ComValue::Number(f) => Data::Float(f),
        ComValue::Text(s) => Data::String(s),
        ComValue::Bool(b) => Data::Bool(b),
        ComValue::Error(code) => Data::Error(cell_error(code)),
        // A value below one day is a time of day: show it as `12:30:00`, not as a date in 1899.
        ComValue::Date(d) if (0.0..1.0).contains(&d) => {
            Data::DateTime(ExcelDateTime::new(d, ExcelDateTimeType::TimeDelta, false))
        }
        ComValue::Date(d) => {
            Data::DateTime(ExcelDateTime::new(ole_date_to_excel_serial(d), ExcelDateTimeType::DateTime, false))
        }
    }
}

/// `xlErr*` codes as returned in a `VT_ERROR` cell (the low word of the SCODE).
// Used by the Windows-only COM reader and by the tests.
#[cfg_attr(not(windows), allow(dead_code))]
fn cell_error(code: i32) -> CellErrorType {
    match code {
        2000 => CellErrorType::Null,
        2007 => CellErrorType::Div0,
        2015 => CellErrorType::Value,
        2023 => CellErrorType::Ref,
        2029 => CellErrorType::Name,
        2036 => CellErrorType::Num,
        2043 => CellErrorType::GettingData,
        // 2042 is #N/A; newer errors (#SPILL!, #CALC!, ...) have no calamine
        // equivalent and are shown as #N/A rather than dropped.
        _ => CellErrorType::NA,
    }
}

/// Builds sheet rows in absolute coordinates, like [`crate::reader::range_to_rows`]:
/// `first_row`/`first_col` are 1-based (Excel's `UsedRange.Row`/`.Column`) and
/// trailing blank cells and rows are dropped so both readers agree.
// Used by the Windows-only COM reader and by the tests.
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) struct GridBuilder<'a> {
    rows: Vec<Vec<Cell>>,
    first_col: usize,
    norm: &'a NormalizeOptions,
}

// Used by the Windows-only COM reader and by the tests.
#[cfg_attr(not(windows), allow(dead_code))]
impl<'a> GridBuilder<'a> {
    pub(crate) fn new(first_row: usize, first_col: usize, norm: &'a NormalizeOptions) -> Self {
        let mut rows = Vec::new();
        rows.resize_with(first_row.saturating_sub(1), Vec::new);
        Self { rows, first_col: first_col.saturating_sub(1), norm }
    }

    pub(crate) fn push_row(&mut self, values: impl IntoIterator<Item = ComValue>) {
        let mut row: Vec<Cell> = Vec::new();
        row.resize_with(self.first_col, Cell::blank);
        row.extend(values.into_iter().map(|v| normalize(&com_value_to_data(v), self.norm)));
        while row.last().is_some_and(Cell::is_blank) {
            row.pop();
        }
        self.rows.push(row);
    }

    pub(crate) fn finish(mut self) -> Vec<Vec<Cell>> {
        while self.rows.last().is_some_and(Vec::is_empty) {
            self.rows.pop();
        }
        self.rows
    }
}

/// Reads workbooks through one Excel instance that is started on first use
/// and quit when this value is dropped. Lives on a single COM thread: see
/// [`with_excel`].
pub(crate) struct ExcelSource {
    #[cfg(windows)]
    inner: com::Session,
}

impl ExcelSource {
    pub(crate) fn read(&mut self, path: &Path, norm: &NormalizeOptions) -> Result<WorkbookData, CompareError> {
        #[cfg(windows)]
        {
            self.inner.read(path, norm)
        }
        #[cfg(not(windows))]
        {
            let _ = norm;
            Err(CompareError::Excel { path: path.display().to_string(), detail: windows_only() })
        }
    }
}

/// Runs `f` on a dedicated thread that owns a COM apartment and an
/// [`ExcelSource`]. Excel automation is single-threaded, so every file of a
/// run goes through this one thread, one after another. Excel is quit when
/// `f` returns, also when it panics.
pub(crate) fn with_excel<R: Send>(f: impl FnOnce(&mut ExcelSource) -> R + Send) -> R {
    std::thread::scope(|s| {
        s.spawn(move || {
            #[cfg(windows)]
            let _apartment = com::Apartment::enter();
            let mut src = ExcelSource {
                #[cfg(windows)]
                inner: com::Session::default(),
            };
            f(&mut src)
        })
        .join()
        .unwrap_or_else(|p| std::panic::resume_unwind(p))
    })
}

/// Writes the report to a temporary file with `write`, then has Excel open it
/// and save it as `target`. A file saved by Excel goes through the same DRM
/// agent as any other Excel save, so a protected company's policy can apply to
/// it; whether it does is up to that policy. The temporary copy is deleted
/// whatever happens.
pub fn save_via_excel(
    target: &Path,
    write: impl FnOnce(&Path) -> Result<(), CompareError>,
) -> Result<(), CompareError> {
    #[cfg(windows)]
    {
        let dir = TempDir::new().map_err(|e| CompareError::Report(e.to_string()))?;
        let tmp = dir.0.join("report.xlsx");
        write(&tmp)?;
        let target = std::path::absolute(target).map_err(|e| CompareError::Report(e.to_string()))?;
        std::thread::scope(|s| {
            s.spawn(|| {
                let _apartment = com::Apartment::enter();
                com::save_copy(&tmp, &target)
            })
            .join()
            .unwrap_or_else(|p| std::panic::resume_unwind(p))
        })
        .map_err(|e| CompareError::Report(e.en))
    }
    #[cfg(not(windows))]
    {
        let _ = (target, write);
        Err(CompareError::Report(windows_only().en))
    }
}

/// A private folder under the system temp dir, removed on drop.
#[cfg(windows)]
struct TempDir(std::path::PathBuf);

#[cfg(windows)]
impl TempDir {
    fn new() -> std::io::Result<Self> {
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
        let p = std::env::temp_dir().join(format!("sheetpair-{}-{nanos}", std::process::id()));
        std::fs::create_dir(&p)?;
        Ok(Self(p))
    }
}

#[cfg(windows)]
impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[cfg(not(windows))]
fn windows_only() -> Text {
    Text::new(
        "Microsoft Excel로 읽기는 Excel이 설치된 Windows에서만 쓸 수 있습니다",
        "Reading with Microsoft Excel only works on Windows with Excel installed",
    )
}

// ───────────────────────────── "may be encrypted" hint ─────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Signature {
    /// `PK\x03\x04`: xlsx, xlsm, xlsb, ods.
    Zip,
    /// Compound file: xls, or an xlsx encrypted with an Office password.
    Ole,
    /// Starts like text (HTML/XML/CSV saved with an Excel extension).
    Text,
    Unknown,
}

fn signature(path: &Path) -> Option<Signature> {
    let mut head = [0u8; 8];
    let mut f = std::fs::File::open(path).ok()?;
    let n = f.read(&mut head).ok()?;
    let h = &head[..n];
    Some(if h.starts_with(b"PK\x03\x04") {
        Signature::Zip
    } else if h.starts_with(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]) {
        Signature::Ole
    } else if h.is_empty() || h.starts_with(b"\xEF\xBB\xBF") || h[0] == b'<' || h[0].is_ascii_whitespace() {
        Signature::Text
    } else {
        Signature::Unknown
    })
}

fn is_zip_format(path: &Path) -> bool {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    matches!(ext.as_str(), "xlsx" | "xlsm" | "xlsb" | "ods")
}

/// When SheetPair's own reader could not open a file, says why that may be
/// and what to try. `None` when the bytes look like an ordinary workbook.
pub fn open_failure_hint(path: &Path) -> Option<Text> {
    match signature(path)? {
        // Office password encryption wraps an xlsx in a compound file.
        Signature::Ole if is_zip_format(path) => Some(Text::new(
            "암호가 걸린 파일일 수 있습니다. 암호를 풀고 저장한 사본으로 비교해 주세요.",
            "The file may be password-protected. Compare a copy saved without the password.",
        )),
        // Neither a zip nor a compound file: typical of DRM-encrypted documents.
        Signature::Unknown if AVAILABLE => Some(Text::new(
            "회사 DRM으로 암호화된 파일일 수 있습니다. 설정 > 파일 읽기에서 'Microsoft Excel로 파일 읽기'를 켜고 다시 비교해 보세요.",
            "The file may be encrypted by company DRM. Turn on 'Read files with Microsoft Excel' in Settings > File reading and compare again.",
        )),
        Signature::Unknown => Some(Text::new(
            "회사 DRM으로 암호화된 파일일 수 있습니다. 이런 파일은 Excel이 설치된 Windows에서 'Microsoft Excel로 파일 읽기'를 켜야 비교할 수 있습니다.",
            "The file may be encrypted by company DRM. Such files can only be compared on Windows with Excel installed, with 'Read files with Microsoft Excel' turned on.",
        )),
        _ => None,
    }
}

/// The error text, followed by [`open_failure_hint`] when there is one.
pub fn error_with_hint(e: &CompareError) -> Text {
    let base = e.text();
    let CompareError::Open { path, .. } = e else { return base };
    match open_failure_hint(Path::new(path)) {
        Some(h) => Text::new(format!("{} {}", base.ko, h.ko), format!("{} {}", base.en, h.en)),
        None => base,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::value::CellKind;

    fn cell(v: ComValue) -> Cell {
        normalize(&com_value_to_data(v), &NormalizeOptions::default())
    }

    #[test]
    fn numbers_text_bool_match_the_builtin_reader() {
        assert_eq!(cell(ComValue::Number(1.0)), normalize(&Data::Float(1.0), &NormalizeOptions::default()));
        assert_eq!(&*cell(ComValue::Number(1.0)).display, "1");
        assert_eq!(&*cell(ComValue::Number(0.1 + 0.2)).canon, "n:0.3");
        assert_eq!(&*cell(ComValue::Text("  a ".into())).canon, "s:a");
        assert_eq!(&*cell(ComValue::Bool(true)).canon, "b:true");
        assert!(cell(ComValue::Empty).is_blank());
        assert!(cell(ComValue::Text(String::new())).is_blank());
    }

    #[test]
    fn ole_dates_become_excel_dates() {
        // 2024-01-31 is OLE date 45322, the same number as its Excel serial.
        let c = cell(ComValue::Date(45322.0));
        assert_eq!((c.kind, &*c.display), (CellKind::Date, "2024-01-31"));
        let c = cell(ComValue::Date(45322.5));
        assert_eq!(&*c.display, "2024-01-31 12:00:00");
        // Before 1900-03-01 OLE dates are one ahead of Excel serials.
        assert_eq!(&*cell(ComValue::Date(2.0)).display, "1900-01-01");
        assert_eq!(&*cell(ComValue::Date(60.0)).display, "1900-02-28");
        assert_eq!(&*cell(ComValue::Date(61.0)).display, "1900-03-01");
        // A time of day alone.
        let c = cell(ComValue::Date(0.5));
        assert_eq!((c.kind, &*c.display), (CellKind::Duration, "12:00:00"));
    }

    #[test]
    fn excel_error_codes() {
        assert_eq!(&*cell(ComValue::Error(2007)).display, "#DIV/0!");
        assert_eq!(&*cell(ComValue::Error(2042)).display, "#N/A");
        assert_eq!(&*cell(ComValue::Error(2023)).display, "#REF!");
        assert_eq!(cell(ComValue::Error(2015)).kind, CellKind::Error);
    }

    #[test]
    fn grid_uses_absolute_coordinates_and_trims() {
        let norm = NormalizeOptions::default();
        // UsedRange starting at C2.
        let mut g = GridBuilder::new(2, 3, &norm);
        g.push_row([ComValue::Text("x".into()), ComValue::Empty]);
        g.push_row([ComValue::Empty, ComValue::Number(2.0)]);
        g.push_row([ComValue::Empty, ComValue::Empty]);
        let rows = g.finish();
        assert_eq!(rows.len(), 3);
        assert!(rows[0].is_empty());
        assert_eq!(rows[1].len(), 3);
        assert_eq!(&*rows[1][2].display, "x");
        assert_eq!(rows[2].len(), 4);
        assert_eq!(&*rows[2][3].display, "2");
    }

    #[test]
    fn hints_by_file_signature() {
        let dir = tempfile::tempdir().unwrap();
        let w = |name: &str, bytes: &[u8]| {
            let p = dir.path().join(name);
            std::fs::write(&p, bytes).unwrap();
            p
        };
        assert!(open_failure_hint(&w("ok.xlsx", b"PK\x03\x04rest")).is_none());
        assert!(open_failure_hint(&w("old.xls", &[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1])).is_none());
        let pw = open_failure_hint(&w("pw.xlsx", &[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1])).unwrap();
        assert!(pw.en.contains("password"));
        let drm = open_failure_hint(&w("drm.xlsx", b"\x01\x02DRMHEADER")).unwrap();
        assert!(drm.en.contains("DRM"));
        assert!(open_failure_hint(&w("page.xls", b"<html>")).is_none());
        assert!(open_failure_hint(&dir.path().join("missing.xlsx")).is_none());
    }

    #[cfg(not(windows))]
    #[test]
    fn excel_reading_reports_windows_only_elsewhere() {
        let e = with_excel(|src| src.read(Path::new("a.xlsx"), &NormalizeOptions::default())).unwrap_err();
        assert!(e.text().en.contains("only works on Windows"));
    }
}
