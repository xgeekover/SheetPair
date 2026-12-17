//! Excel automation over COM `IDispatch` (late binding, like pywin32's
//! `win32com.client.Dispatch("Excel.Application")`).
//!
//! Safety rules this file keeps:
//! - every call happens on the thread that entered the apartment ([`Apartment`]);
//! - every `VARIANT` we own is in a [`Var`], which clears it on drop;
//! - every workbook we open is closed without saving ([`Book`]'s drop), and the
//!   Excel instance we started is quit ([`App`]'s drop), also on errors and panics.
//!
//! We always start our own Excel instance (`CoCreateInstance`) and never attach
//! to one the user has open, so their windows and unsaved work are untouched.

use std::mem::ManuallyDrop;
use std::path::Path;
use std::time::Duration;

use windows::core::{BSTR, GUID, HRESULT, PCWSTR};
use windows::Win32::Foundation::{
    DISP_E_EXCEPTION, DISP_E_PARAMNOTFOUND, RPC_E_CALL_REJECTED, RPC_E_DISCONNECTED, RPC_E_SERVERCALL_RETRYLATER,
    RPC_E_SERVER_DIED, VARIANT_FALSE, VARIANT_TRUE,
};
use windows::Win32::System::Com::{
    CLSIDFromProgID, CoCreateInstance, CoInitializeEx, CoUninitialize, IDispatch, CLSCTX_LOCAL_SERVER,
    COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, DISPATCH_FLAGS, DISPATCH_METHOD, DISPATCH_PROPERTYGET,
    DISPATCH_PROPERTYPUT, DISPPARAMS, EXCEPINFO, SAFEARRAY,
};
use windows::Win32::System::Ole::{
    SafeArrayAccessData, SafeArrayGetDim, SafeArrayGetLBound, SafeArrayGetUBound, SafeArrayUnaccessData,
    DISPID_PROPERTYPUT,
};
use windows::Win32::System::Variant::{
    VariantChangeType, VariantClear, VARENUM, VARIANT, VARIANT_0_0, VAR_CHANGE_FLAGS, VT_ARRAY, VT_BOOL, VT_BSTR,
    VT_BYREF, VT_CY, VT_DATE, VT_DISPATCH, VT_EMPTY, VT_ERROR, VT_I2, VT_I4, VT_I8, VT_NULL, VT_R4, VT_R8,
    VT_TYPEMASK, VT_VARIANT,
};

use super::{ComValue, GridBuilder};
use crate::error::CompareError;
use crate::i18n::Text;
use crate::options::NormalizeOptions;
use crate::reader::{col_letter, SheetData, WorkbookData};

/// `LOCALE_USER_DEFAULT`, what pywin32 passes too.
const LCID: u32 = 0x0400;
/// Rows fetched per `Range.Value` call. Bounds the size of one SAFEARRAY.
const CHUNK_ROWS: usize = 5000;
/// `RPC_S_SERVER_UNAVAILABLE` as an HRESULT: Excel was closed or crashed.
const SERVER_UNAVAILABLE: HRESULT = HRESULT(0x800706BA_u32 as i32);
const XL_OPEN_XML_WORKBOOK: i32 = 51;
const MSO_AUTOMATION_SECURITY_FORCE_DISABLE: i32 = 3;
/// Passed as the password so that a password-protected file fails at once
/// instead of Excel waiting for someone to type into an invisible dialog.
/// Files without a password ignore it.
const NO_PASSWORD: &str = "\u{1}sheetpair-no-password\u{1}";

// ───────────────────────────── errors ─────────────────────────────

#[derive(Debug, Clone)]
pub(super) struct ComError {
    hr: HRESULT,
    /// Excel's own message, when it gave one (often localized already).
    message: Option<String>,
}

impl ComError {
    fn from_hr(hr: HRESULT) -> Self {
        Self { hr, message: None }
    }

    /// Excel is gone: drop this instance and start a new one for the next file.
    fn server_lost(&self) -> bool {
        [RPC_E_DISCONNECTED, RPC_E_SERVER_DIED, SERVER_UNAVAILABLE].contains(&self.hr)
    }

    fn text(&self) -> Text {
        let code = format!("0x{:08X}", self.hr.0 as u32);
        match &self.message {
            Some(m) => Text::new(format!("{m} [{code}]"), format!("{m} [{code}]")),
            None => {
                let sys = windows::core::Error::from_hresult(self.hr).message();
                Text::new(format!("{sys} [{code}]"), format!("{sys} [{code}]"))
            }
        }
    }
}

impl From<windows::core::Error> for ComError {
    fn from(e: windows::core::Error) -> Self {
        Self::from_hr(e.code())
    }
}

type ComResult<T> = Result<T, ComError>;

// ───────────────────────────── apartment ─────────────────────────────

/// COM initialised for the current thread (single-threaded apartment, which
/// Office automation expects). Uninitialised on drop if we initialised it.
pub(super) struct Apartment {
    owned: bool,
}

impl Apartment {
    pub(super) fn enter() -> Self {
        let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) };
        // S_OK and S_FALSE both need a matching CoUninitialize; RPC_E_CHANGED_MODE does not.
        Self { owned: hr.is_ok() }
    }
}

impl Drop for Apartment {
    fn drop(&mut self) {
        if self.owned {
            unsafe { CoUninitialize() };
        }
    }
}

// ───────────────────────────── VARIANT ─────────────────────────────

/// An owned VARIANT, cleared on drop. `repr(transparent)` so a `[Var]` can be
/// passed as the `rgvarg` array of `DISPPARAMS`.
#[repr(transparent)]
struct Var(VARIANT);

impl Drop for Var {
    fn drop(&mut self) {
        unsafe {
            let _ = VariantClear(&mut self.0);
        }
    }
}

impl Var {
    fn empty() -> Self {
        Var(VARIANT::default())
    }

    fn with(vt: VARENUM, set: impl FnOnce(&mut VARIANT_0_0)) -> Self {
        let mut v = VARIANT::default();
        unsafe {
            let inner: &mut VARIANT_0_0 = &mut v.Anonymous.Anonymous;
            inner.vt = vt;
            set(inner);
        }
        Var(v)
    }

    fn bool(b: bool) -> Self {
        Self::with(VT_BOOL, |x| x.Anonymous.boolVal = if b { VARIANT_TRUE } else { VARIANT_FALSE })
    }

    fn i32(n: i32) -> Self {
        Self::with(VT_I4, |x| x.Anonymous.lVal = n)
    }

    fn str(s: &str) -> Self {
        Self::with(VT_BSTR, |x| x.Anonymous.bstrVal = ManuallyDrop::new(BSTR::from(s)))
    }

    /// An optional argument that is left out.
    fn missing() -> Self {
        Self::with(VT_ERROR, |x| x.Anonymous.scode = DISP_E_PARAMNOTFOUND.0)
    }

    fn vt(&self) -> u16 {
        vt_of(&self.0)
    }

    fn to_i32(&self) -> ComResult<i32> {
        let mut out = Var::empty();
        unsafe { VariantChangeType(&mut out.0, &self.0, VAR_CHANGE_FLAGS(0), VT_I4)? };
        Ok(unsafe { out.0.Anonymous.Anonymous.Anonymous.lVal })
    }

    fn string(&self) -> ComResult<String> {
        let mut out = Var::empty();
        unsafe { VariantChangeType(&mut out.0, &self.0, VAR_CHANGE_FLAGS(0), VT_BSTR)? };
        Ok(unsafe { out.0.Anonymous.Anonymous.Anonymous.bstrVal.to_string() })
    }

    fn into_dispatch(self) -> ComResult<Disp> {
        if self.vt() != VT_DISPATCH.0 {
            return Err(ComError::from_hr(windows::Win32::Foundation::DISP_E_TYPEMISMATCH));
        }
        let d = unsafe { (*self.0.Anonymous.Anonymous.Anonymous.pdispVal).clone() };
        d.map(Disp).ok_or_else(|| ComError::from_hr(windows::Win32::Foundation::E_POINTER))
    }
}

fn vt_of(v: &VARIANT) -> u16 {
    unsafe { v.Anonymous.Anonymous.vt.0 }
}

/// Reads one cell value. Called on elements of the SAFEARRAY that
/// `Range.Value` / `Range.Value2` return, which Excel fills with plain values.
fn com_value(v: &VARIANT) -> ComValue {
    let vt = VARENUM(vt_of(v));
    unsafe {
        let x = &v.Anonymous.Anonymous.Anonymous;
        match vt {
            VT_EMPTY | VT_NULL => ComValue::Empty,
            VT_R8 => ComValue::Number(x.dblVal),
            VT_R4 => ComValue::Number(x.fltVal as f64),
            VT_I4 => ComValue::Number(x.lVal as f64),
            VT_I2 => ComValue::Number(x.iVal as f64),
            VT_I8 => ComValue::Number(x.llVal as f64),
            VT_CY => ComValue::Number(x.cyVal.int64 as f64 / 10_000.0),
            VT_DATE => ComValue::Date(x.date),
            VT_BOOL => ComValue::Bool(x.boolVal.0 != 0),
            VT_BSTR => ComValue::Text(x.bstrVal.to_string()),
            VT_ERROR => ComValue::Error(x.scode & 0xFFFF),
            _ => {
                // Anything unexpected: let OLE turn it into text rather than lose it.
                let mut out = Var::empty();
                match VariantChangeType(&mut out.0, v, VAR_CHANGE_FLAGS(0), VT_BSTR) {
                    Ok(()) => ComValue::Text(out.0.Anonymous.Anonymous.Anonymous.bstrVal.to_string()),
                    Err(_) => ComValue::Empty,
                }
            }
        }
    }
}

/// The values of a `Range.Value`/`Value2` result as rows of cells. A
/// one-cell range comes back as a single value instead of an array.
fn grid_of(v: &Var) -> ComResult<Vec<Vec<ComValue>>> {
    let vt = v.vt();
    if vt & VT_ARRAY.0 == 0 {
        return Ok(vec![vec![com_value(&v.0)]]);
    }
    if vt & VT_BYREF.0 != 0 || vt & VT_TYPEMASK.0 != VT_VARIANT.0 {
        return Err(ComError::from_hr(windows::Win32::Foundation::DISP_E_TYPEMISMATCH));
    }
    let psa: *mut SAFEARRAY = unsafe { v.0.Anonymous.Anonymous.Anonymous.parray };
    unsafe {
        if psa.is_null() || SafeArrayGetDim(psa) != 2 {
            return Err(ComError::from_hr(windows::Win32::Foundation::DISP_E_TYPEMISMATCH));
        }
        // Dimension 1 is rows, 2 is columns (Excel returns arr(row, col), 1-based).
        let (r_lo, r_hi) = (SafeArrayGetLBound(psa, 1)?, SafeArrayGetUBound(psa, 1)?);
        let (c_lo, c_hi) = (SafeArrayGetLBound(psa, 2)?, SafeArrayGetUBound(psa, 2)?);
        let rows = (r_hi - r_lo + 1).max(0) as usize;
        let cols = (c_hi - c_lo + 1).max(0) as usize;
        let mut data: *mut core::ffi::c_void = std::ptr::null_mut();
        SafeArrayAccessData(psa, &mut data)?;
        let base = data as *const VARIANT;
        // SAFEARRAYs are column-major: the first (row) index changes fastest.
        let out = (0..rows)
            .map(|r| (0..cols).map(|c| com_value(&*base.add(r + c * rows))).collect())
            .collect();
        SafeArrayUnaccessData(psa)?;
        Ok(out)
    }
}

// ───────────────────────────── IDispatch ─────────────────────────────

struct Disp(IDispatch);

impl Disp {
    fn dispid(&self, name: &str) -> ComResult<i32> {
        let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
        let names = [PCWSTR(wide.as_ptr())];
        let mut id = 0i32;
        unsafe { self.0.GetIDsOfNames(&GUID::zeroed(), names.as_ptr(), 1, LCID, &mut id)? };
        Ok(id)
    }

    /// `args` in the order Excel's documentation lists them.
    fn invoke(&self, name: &str, flags: DISPATCH_FLAGS, args: Vec<Var>) -> ComResult<Var> {
        let id = self.dispid(name)?;
        // DISPPARAMS wants the arguments last to first.
        let mut args: Vec<Var> = args.into_iter().rev().collect();
        let mut put_id = DISPID_PROPERTYPUT;
        let params = DISPPARAMS {
            rgvarg: args.as_mut_ptr() as *mut VARIANT,
            rgdispidNamedArgs: if flags == DISPATCH_PROPERTYPUT { &mut put_id } else { std::ptr::null_mut() },
            cArgs: args.len() as u32,
            cNamedArgs: u32::from(flags == DISPATCH_PROPERTYPUT),
        };
        // An Excel that is busy (for example still starting) rejects calls for a
        // moment; retry those for up to about 30 seconds.
        let mut tries = 0;
        loop {
            let mut result = Var::empty();
            let mut info = EXCEPINFO::default();
            let r = unsafe {
                self.0.Invoke(id, &GUID::zeroed(), LCID, flags, &params, Some(&mut result.0), Some(&mut info), None)
            };
            match r {
                Ok(()) => return Ok(result),
                Err(e) if e.code() == DISP_E_EXCEPTION => return Err(take_excepinfo(&mut info)),
                Err(e) if [RPC_E_CALL_REJECTED, RPC_E_SERVERCALL_RETRYLATER].contains(&e.code()) && tries < 150 => {
                    tries += 1;
                    std::thread::sleep(Duration::from_millis(200));
                }
                Err(e) => return Err(e.into()),
            }
        }
    }

    fn get(&self, name: &str) -> ComResult<Var> {
        self.invoke(name, DISPATCH_PROPERTYGET, Vec::new())
    }

    /// A property with arguments, such as `Worksheets.Item(1)` or `Range("A1:B2")`.
    fn get_with(&self, name: &str, args: Vec<Var>) -> ComResult<Var> {
        self.invoke(name, DISPATCH_METHOD | DISPATCH_PROPERTYGET, args)
    }

    fn obj(&self, name: &str) -> ComResult<Disp> {
        self.get(name)?.into_dispatch()
    }

    fn put(&self, name: &str, value: Var) -> ComResult<()> {
        self.invoke(name, DISPATCH_PROPERTYPUT, vec![value]).map(drop)
    }

    fn call(&self, name: &str, args: Vec<Var>) -> ComResult<Var> {
        self.invoke(name, DISPATCH_METHOD, args)
    }
}

/// Moves the text out of an EXCEPINFO and frees its strings.
fn take_excepinfo(info: &mut EXCEPINFO) -> ComError {
    unsafe {
        if let Some(fill) = info.pfnDeferredFillIn {
            let _ = fill(info);
        }
        let desc = ManuallyDrop::take(&mut info.bstrDescription).to_string();
        drop(ManuallyDrop::take(&mut info.bstrSource));
        drop(ManuallyDrop::take(&mut info.bstrHelpFile));
        let hr = if info.scode != 0 { HRESULT(info.scode) } else { DISP_E_EXCEPTION };
        ComError { hr, message: (!desc.trim().is_empty()).then(|| desc.trim().to_string()) }
    }
}

// ───────────────────────────── Excel ─────────────────────────────

/// An Excel instance we started. Quit on drop.
struct App {
    app: Disp,
    books: Disp,
}

impl App {
    fn start() -> ComResult<App> {
        let progid: Vec<u16> = "Excel.Application".encode_utf16().chain(std::iter::once(0)).collect();
        let clsid = unsafe { CLSIDFromProgID(PCWSTR(progid.as_ptr()))? };
        let app = Disp(unsafe { CoCreateInstance::<_, IDispatch>(&clsid, None, CLSCTX_LOCAL_SERVER)? });
        // From here on `quit` must run even if setup fails.
        let quit_on_error = |e: ComError| {
            let _ = app.call("Quit", Vec::new());
            e
        };
        app.put("Visible", Var::bool(false)).map_err(quit_on_error)?;
        app.put("DisplayAlerts", Var::bool(false)).map_err(quit_on_error)?;
        // Best effort: older or restricted Excel builds may refuse some of these.
        let _ = app.put("ScreenUpdating", Var::bool(false));
        let _ = app.put("EnableEvents", Var::bool(false));
        let _ = app.put("AskToUpdateLinks", Var::bool(false));
        let _ = app.put("AutomationSecurity", Var::i32(MSO_AUTOMATION_SECURITY_FORCE_DISABLE));
        let books = app.obj("Workbooks").map_err(quit_on_error)?;
        Ok(App { app, books })
    }

    /// Opens a workbook read-only, without updating links, running macros or
    /// adding it to the recent files list.
    fn open(&self, path: &Path) -> ComResult<Book> {
        let wb = self.books.call(
            "Open",
            vec![
                Var::str(&path.display().to_string()), // Filename
                Var::i32(0),                           // UpdateLinks: don't
                Var::bool(true),                       // ReadOnly
                Var::missing(),                        // Format
                Var::str(NO_PASSWORD),                 // Password
                Var::missing(),                        // WriteResPassword: not needed read-only
                Var::bool(true),                       // IgnoreReadOnlyRecommended
                Var::missing(),                        // Origin
                Var::missing(),                        // Delimiter
                Var::bool(false),                      // Editable
                Var::bool(false),                      // Notify: fail instead of waiting for a locked file
                Var::missing(),                        // Converter
                Var::bool(false),                      // AddToMru
            ],
        )?;
        Ok(Book(wb.into_dispatch()?))
    }
}

impl Drop for App {
    fn drop(&mut self) {
        let _ = self.app.call("Quit", Vec::new());
    }
}

/// An open workbook. Closed without saving on drop.
struct Book(Disp);

impl Drop for Book {
    fn drop(&mut self) {
        let _ = self.0.call("Close", vec![Var::bool(false)]);
    }
}

impl Book {
    fn read(&self, norm: &NormalizeOptions) -> ComResult<WorkbookData> {
        let sheets = self.0.obj("Worksheets")?;
        let count = sheets.get("Count")?.to_i32()?;
        let mut out = Vec::with_capacity(count.max(0) as usize);
        for i in 1..=count {
            let ws = sheets.get_with("Item", vec![Var::i32(i)])?.into_dispatch()?;
            let name = ws.get("Name")?.string()?;
            out.push(SheetData { rows: read_sheet(&ws, norm)?, name });
        }
        Ok(WorkbookData { sheets: out })
    }
}

fn read_sheet(ws: &Disp, norm: &NormalizeOptions) -> ComResult<Vec<Vec<crate::value::Cell>>> {
    let used = ws.obj("UsedRange")?;
    let first_row = used.get("Row")?.to_i32()?.max(1) as usize;
    let first_col = used.get("Column")?.to_i32()?.max(1) as usize;
    let n_rows = used.obj("Rows")?.get("Count")?.to_i32()?.max(0) as usize;
    let n_cols = used.obj("Columns")?.get("Count")?.to_i32()?.max(0) as usize;
    let mut grid = GridBuilder::new(first_row, first_col, norm);
    let (left, right) = (col_letter(first_col - 1), col_letter(first_col + n_cols.max(1) - 2));
    let mut start = 0;
    while start < n_rows {
        let len = CHUNK_ROWS.min(n_rows - start);
        let (top, bottom) = (first_row + start, first_row + start + len - 1);
        let range = ws.get_with("Range", vec![Var::str(&format!("{left}{top}:{right}{bottom}"))])?.into_dispatch()?;
        // Value2 keeps full precision (Value turns currency-formatted numbers
        // into 4-decimal Currency); Value tells us which cells are dates and
        // gives those as OLE dates.
        let values = grid_of(&range.get("Value2")?)?;
        let typed = grid_of(&range.get("Value")?)?;
        for (row, typed_row) in values.into_iter().zip(typed) {
            grid.push_row(row.into_iter().zip(typed_row).map(|(v, t)| match (v, t) {
                (ComValue::Number(_), date @ ComValue::Date(_)) => date,
                (v, _) => v,
            }));
        }
        start += len;
    }
    Ok(grid.finish())
}

/// One Excel instance shared by the files of a run, started on first use.
#[derive(Default)]
pub(super) struct Session {
    app: Option<App>,
    /// Excel couldn't be started: every later file gets the same error at once
    /// instead of trying (and possibly waiting) again.
    start_failed: Option<Text>,
}

impl Session {
    pub(super) fn read(&mut self, path: &Path, norm: &NormalizeOptions) -> Result<WorkbookData, CompareError> {
        let fail = |detail: Text| CompareError::Excel { path: path.display().to_string(), detail };
        if let Some(t) = &self.start_failed {
            return Err(fail(t.clone()));
        }
        if self.app.is_none() {
            match App::start() {
                Ok(app) => self.app = Some(app),
                Err(e) => {
                    let t = start_error(&e);
                    self.start_failed = Some(t.clone());
                    return Err(fail(t));
                }
            }
        }
        let app = self.app.as_ref().expect("started above");
        let result = app.open(&excel_path(path)).and_then(|book| book.read(norm));
        if let Err(e) = &result
            && e.server_lost()
        {
            // Excel was closed under us. Forget it; the next file starts a new one.
            self.app = None;
        }
        result.map_err(|e| fail(e.text()))
    }
}

/// An absolute path in the form Excel accepts: Excel can't open `\\?\` paths.
fn excel_path(path: &Path) -> std::path::PathBuf {
    let abs = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    let s = abs.display().to_string();
    if let Some(rest) = s.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{rest}").into()
    } else if let Some(rest) = s.strip_prefix(r"\\?\") {
        rest.into()
    } else {
        abs
    }
}

fn start_error(e: &ComError) -> Text {
    let d = e.text();
    Text::new(
        format!("Microsoft Excel을 시작할 수 없습니다. Excel이 설치되어 있는지 확인해 주세요. ({})", d.ko),
        format!("Couldn't start Microsoft Excel. Check that Excel is installed. ({})", d.en),
    )
}

/// Opens `src` in a new Excel instance and saves it as `target` (xlsx).
pub(super) fn save_copy(src: &Path, target: &Path) -> Result<(), Text> {
    let app = App::start().map_err(|e| start_error(&e))?;
    let book = app.open(&excel_path(src)).map_err(|e| e.text())?;
    book.0
        .call("SaveAs", vec![Var::str(&excel_path(target).display().to_string()), Var::i32(XL_OPEN_XML_WORKBOOK)])
        .map_err(|e| e.text())?;
    drop(book);
    drop(app);
    Ok(())
}
