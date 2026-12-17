//! The comparison engine.
//!
//! Pipeline per sheet pair:
//! 1. build a *column plan* (positional, or aligned by header name), minus ignored columns;
//! 2. compare the header block positionally;
//! 3. compare data rows either by position (`Exact`) or as a multiset of
//!    canonical row keys (`Unordered`), then explain the leftovers by key
//!    columns or by similarity so the user sees which cells changed.

use std::collections::{HashMap, HashSet, VecDeque};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use rayon::prelude::*;

use crate::error::CompareError;
use crate::excel;
use crate::model::*;
use crate::options::{CompareMode, CompareOptions, DuplicatePolicy, ReadEngine, SheetMatch};
use crate::pairing::same_bytes;
use crate::reader::{col_index, col_letter, read_workbook, SheetData, WorkbookData};
use crate::value::Cell;

const SEP: char = '\u{1f}';
/// Upper bound of `left × right × columns` cell comparisons for similarity pairing.
const SIMILARITY_BUDGET: usize = 50_000_000;

// ───────────────────────────── file level ─────────────────────────────

/// Compare every pair in parallel. `on_result` is called as each file
/// finishes (from worker threads). Returns results in pair order and whether
/// the run was cancelled (cancelled files are omitted).
///
/// With [`ReadEngine::Excel`] files are read one after another through a
/// single Excel instance, whatever `parallelism` says.
pub fn compare_all<F>(
    pairs: &[FilePair],
    o: &CompareOptions,
    parallelism: usize,
    cancel: &AtomicBool,
    on_result: F,
) -> (Vec<FileResult>, bool)
where
    F: Fn(&FileResult) + Sync,
{
    if o.read_engine == ReadEngine::Excel {
        let out = excel::with_excel(|src| {
            let mut out = Vec::with_capacity(pairs.len());
            for p in pairs {
                if cancel.load(Ordering::Relaxed) {
                    break;
                }
                let r = compare_file_with(p, o, &mut |path| src.read(path, &o.normalize));
                on_result(&r);
                out.push(r);
            }
            out
        });
        return (out, cancel.load(Ordering::Relaxed));
    }
    let run = || {
        pairs
            .par_iter()
            .map(|p| {
                if cancel.load(Ordering::Relaxed) {
                    return None;
                }
                let r = compare_file(p, o);
                on_result(&r);
                Some(r)
            })
            .collect::<Vec<_>>()
    };
    let out = match rayon::ThreadPoolBuilder::new().num_threads(parallelism.max(1)).build() {
        Ok(pool) => pool.install(run),
        Err(_) => run(),
    };
    let cancelled = cancel.load(Ordering::Relaxed);
    (out.into_iter().flatten().collect(), cancelled)
}

/// Compare one pair, reading the files with the engine `o.read_engine` names.
pub fn compare_file(pair: &FilePair, o: &CompareOptions) -> FileResult {
    match o.read_engine {
        ReadEngine::Builtin => compare_file_with(pair, o, &mut |p| read_workbook(p, &o.normalize)),
        ReadEngine::Excel => excel::with_excel(|src| compare_file_with(pair, o, &mut |p| src.read(p, &o.normalize))),
    }
}

fn compare_file_with(
    pair: &FilePair,
    o: &CompareOptions,
    read: &mut dyn FnMut(&Path) -> Result<WorkbookData, CompareError>,
) -> FileResult {
    let t0 = Instant::now();
    let mut res = FileResult {
        key: pair.key.clone(),
        name: pair.name.clone(),
        status: Status::Same,
        left_path: pair.left.as_ref().map(|e| e.path.clone()),
        right_path: pair.right.as_ref().map(|e| e.path.clone()),
        identical_bytes: false,
        sheets: Vec::new(),
        error: None,
        elapsed_ms: 0,
    };
    match (&pair.left, &pair.right) {
        (Some(l), Some(r)) => {
            let (lp, rp) = (Path::new(&l.path), Path::new(&r.path));
            if o.fast_path_identical_bytes && same_bytes(lp, rp) {
                res.identical_bytes = true;
            } else {
                let lw = read(lp);
                let rw = read(rp);
                match (lw, rw) {
                    (Ok(lw), Ok(rw)) => {
                        res.sheets = compare_workbooks(&lw, &rw, o);
                        if res.sheets.iter().any(|s| s.status != Status::Same) {
                            res.status = Status::Different;
                        }
                    }
                    (Err(e), _) | (_, Err(e)) => {
                        res.status = Status::Error;
                        // Our own reader failing on a DRM-encrypted or password-protected
                        // file gets a hint on what to do about it.
                        res.error = Some(match o.read_engine {
                            ReadEngine::Builtin => excel::error_with_hint(&e),
                            ReadEngine::Excel => e.text(),
                        });
                    }
                }
            }
        }
        (Some(_), None) => res.status = Status::LeftOnly,
        (None, Some(_)) => res.status = Status::RightOnly,
        (None, None) => unreachable!("a pair always has at least one side"),
    }
    res.elapsed_ms = t0.elapsed().as_millis() as u64;
    res
}

pub fn compare_workbooks(l: &WorkbookData, r: &WorkbookData, o: &CompareOptions) -> Vec<SheetResult> {
    let mut out = Vec::new();
    let mut used_right = vec![false; r.sheets.len()];
    let norm = |s: &str| if o.sheet_name_case_insensitive { s.to_lowercase() } else { s.to_string() };
    for (i, ls) in l.sheets.iter().enumerate() {
        let found = match o.sheet_match {
            SheetMatch::ByName => r.sheets.iter().position(|rs| norm(&rs.name) == norm(&ls.name)),
            SheetMatch::ByIndex => (i < r.sheets.len()).then_some(i),
        };
        match found {
            Some(j) if !used_right[j] => {
                used_right[j] = true;
                out.push(compare_sheets(ls, &r.sheets[j], o));
            }
            _ => out.push(one_sided_sheet(ls, Status::LeftOnly, o)),
        }
    }
    for (j, rs) in r.sheets.iter().enumerate() {
        if !used_right[j] {
            out.push(one_sided_sheet(rs, Status::RightOnly, o));
        }
    }
    out
}

fn one_sided_sheet(s: &SheetData, status: Status, o: &CompareOptions) -> SheetResult {
    let (rows, cols) = (s.rows.len(), s.width());
    let mut stats = SheetStats::default();
    if status == Status::LeftOnly {
        (stats.left_rows, stats.left_cols) = (rows, cols);
    } else {
        (stats.right_rows, stats.right_cols) = (rows, cols);
    }
    SheetResult {
        name: s.name.clone(),
        right_name: (status == Status::RightOnly).then(|| s.name.clone()),
        status,
        mode: o.mode,
        stats,
        columns: Vec::new(),
        header_diffs: Vec::new(),
        modified_rows: Vec::new(),
        left_only_rows: Vec::new(),
        right_only_rows: Vec::new(),
        column_issues: Vec::new(),
        warnings: Vec::new(),
        truncated: false,
    }
}

// ───────────────────────────── column plan ─────────────────────────────

#[derive(Debug, Clone)]
struct ColPlan {
    l: Option<usize>,
    r: Option<usize>,
    name: String,
}

fn header_names(rows: &[Vec<Cell>], header_row: usize) -> Vec<String> {
    if header_row == 0 {
        return Vec::new();
    }
    rows.get(header_row - 1)
        .map(|r| r.iter().map(|c| c.display.trim().to_string()).collect())
        .unwrap_or_default()
}

/// Resolve a column spec against one side: header name (case-insensitive),
/// `#n` (1-based position) or column letters.
fn resolve_spec(spec: &str, headers: &[String]) -> Option<usize> {
    let s = spec.trim();
    if s.is_empty() {
        return None;
    }
    if let Some(i) = headers.iter().position(|h| h.eq_ignore_ascii_case(s)) {
        return Some(i);
    }
    if let Some(n) = s.strip_prefix('#').and_then(|n| n.parse::<usize>().ok()) {
        return n.checked_sub(1);
    }
    col_index(s)
}

struct Plan {
    cols: Vec<ColPlan>,
    key_idx: Vec<usize>,
    issues: Vec<ColumnIssue>,
    warnings: Vec<crate::i18n::Text>,
}

fn build_plan(l: &SheetData, r: &SheetData, o: &CompareOptions) -> Plan {
    let h = o.header_row as usize;
    let (lh, rh) = (header_names(&l.rows, h), header_names(&r.rows, h));
    let (lw, rw) = (l.width(), r.width());
    let mut issues = Vec::new();
    let mut warnings = Vec::new();
    let name_of = |i: usize, hs: &[String]| {
        hs.get(i).filter(|s| !s.is_empty()).cloned().unwrap_or_else(|| col_letter(i))
    };

    let mut cols: Vec<ColPlan> = Vec::new();
    let can_align = o.align_columns_by_header && h > 0 && !lh.is_empty();
    if can_align {
        let mut used = vec![false; rw];
        for i in 0..lw {
            let n = lh.get(i).cloned().unwrap_or_default();
            let m = (!n.is_empty())
                .then(|| (0..rw).find(|&j| !used[j] && rh.get(j).is_some_and(|x| x.eq_ignore_ascii_case(&n))))
                .flatten();
            match m {
                Some(j) => {
                    used[j] = true;
                    cols.push(ColPlan { l: Some(i), r: Some(j), name: name_of(i, &lh) });
                }
                None if n.is_empty() && i < rw && !used[i] && rh.get(i).is_none_or(|x| x.is_empty()) => {
                    // Unnamed column: fall back to the same position.
                    used[i] = true;
                    cols.push(ColPlan { l: Some(i), r: Some(i), name: name_of(i, &lh) });
                }
                None => {
                    issues.push(ColumnIssue { side: Side::Left, name: name_of(i, &lh) });
                    cols.push(ColPlan { l: Some(i), r: None, name: name_of(i, &lh) });
                }
            }
        }
        for j in (0..rw).filter(|&j| !used[j]) {
            issues.push(ColumnIssue { side: Side::Right, name: name_of(j, &rh) });
            cols.push(ColPlan { l: None, r: Some(j), name: name_of(j, &rh) });
        }
    } else {
        for i in 0..lw.max(rw) {
            let name = if i < lw { name_of(i, &lh) } else { name_of(i, &rh) };
            cols.push(ColPlan { l: Some(i), r: Some(i), name });
        }
    }

    // Ignored columns are removed from the plan entirely.
    let mut ignore_l = HashSet::new();
    let mut ignore_r = HashSet::new();
    for spec in &o.ignore_columns {
        let (a, b) = (resolve_spec(spec, &lh), resolve_spec(spec, &rh));
        if a.is_none() && b.is_none() {
            warnings.push(crate::tx!("제외 컬럼 '{spec}' 을(를) 찾지 못했습니다", "Ignored column '{spec}' was not found"));
        }
        ignore_l.extend(a);
        ignore_r.extend(b);
    }
    cols.retain(|c| !(c.l.is_some_and(|i| ignore_l.contains(&i)) || c.r.is_some_and(|j| ignore_r.contains(&j))));
    issues.retain(|is| cols.iter().any(|c| c.name == is.name));

    let mut key_idx = Vec::new();
    for spec in &o.key_columns {
        let li = resolve_spec(spec, &lh);
        match li.and_then(|li| cols.iter().position(|c| c.l == Some(li))) {
            Some(p) => key_idx.push(p),
            None => warnings.push(crate::tx!("키 컬럼 '{spec}' 을(를) 찾지 못했습니다", "Key column '{spec}' was not found")),
        }
    }
    Plan { cols, key_idx, issues, warnings }
}

// ───────────────────────────── sheet level ─────────────────────────────

struct Ctx<'a> {
    plan: &'a Plan,
    max: usize,
    items: usize,
    truncated: bool,
}

impl Ctx<'_> {
    /// Whether one more detail item may be recorded.
    fn take(&mut self) -> bool {
        if self.items < self.max {
            self.items += 1;
            true
        } else {
            self.truncated = true;
            false
        }
    }
}

fn blank() -> &'static Cell {
    static B: std::sync::OnceLock<Cell> = std::sync::OnceLock::new();
    B.get_or_init(Cell::blank)
}

#[inline]
fn cell(row: &[Cell], idx: Option<usize>) -> &Cell {
    match idx.and_then(|i| row.get(i)) {
        Some(c) => c,
        None => blank(),
    }
}

fn value(c: &Cell) -> CellValue {
    CellValue { text: c.display.to_string(), kind: c.kind }
}

fn row_key(row: &[Cell], plan: &Plan, left: bool) -> String {
    let mut k = String::new();
    for (n, c) in plan.cols.iter().enumerate() {
        if n > 0 {
            k.push(SEP);
        }
        k.push_str(&cell(row, if left { c.l } else { c.r }).canon);
    }
    k
}

fn key_of(row: &[Cell], plan: &Plan, left: bool) -> String {
    let mut k = String::new();
    for &p in &plan.key_idx {
        let c = &plan.cols[p];
        k.push_str(&cell(row, if left { c.l } else { c.r }).canon);
        k.push(SEP);
    }
    k
}

fn is_blank_row(row: &[Cell], plan: &Plan, left: bool) -> bool {
    plan.cols.iter().all(|c| cell(row, if left { c.l } else { c.r }).is_blank())
}

fn cell_diffs(lrow: &[Cell], rrow: &[Cell], plan: &Plan) -> Vec<CellDiff> {
    plan.cols
        .iter()
        .enumerate()
        .filter_map(|(p, c)| {
            let (a, b) = (cell(lrow, c.l), cell(rrow, c.r));
            (a.canon != b.canon).then(|| CellDiff {
                col: p,
                col_letter: match (c.l, c.r) {
                    (Some(x), Some(y)) if x == y => col_letter(x),
                    (Some(x), Some(y)) => format!("{}/{}", col_letter(x), col_letter(y)),
                    (Some(x), None) | (None, Some(x)) => col_letter(x),
                    (None, None) => String::new(),
                },
                column_name: Some(c.name.clone()),
                left: value(a),
                right: value(b),
            })
        })
        .collect()
}

fn row_diff(a: &[Cell], b: &[Cell], ln: usize, rn: usize, by: PairedBy, cells: Vec<CellDiff>, plan: &Plan) -> RowDiff {
    RowDiff {
        left_row: ln,
        right_row: rn,
        paired_by: by,
        cells,
        left_values: plan.cols.iter().map(|c| value(cell(a, c.l))).collect(),
        right_values: plan.cols.iter().map(|c| value(cell(b, c.r))).collect(),
    }
}

fn row_ref(row: &[Cell], excel_row: usize, plan: &Plan, left: bool) -> RowRef {
    RowRef {
        row: excel_row,
        values: plan.cols.iter().map(|c| value(cell(row, if left { c.l } else { c.r }))).collect(),
    }
}

/// Fraction of non-blank planned columns that are equal (0..=1).
fn similarity(a: &[Cell], b: &[Cell], plan: &Plan) -> f32 {
    let (mut eq, mut n) = (0u32, 0u32);
    for c in &plan.cols {
        let (x, y) = (cell(a, c.l), cell(b, c.r));
        if x.is_blank() && y.is_blank() {
            continue;
        }
        n += 1;
        if x.canon == y.canon {
            eq += 1;
        }
    }
    if n == 0 { 1.0 } else { eq as f32 / n as f32 }
}

pub fn compare_sheets(l: &SheetData, r: &SheetData, o: &CompareOptions) -> SheetResult {
    let plan = build_plan(l, r, o);
    let h = o.header_row as usize;
    let mut ctx = Ctx { plan: &plan, max: o.max_diffs_per_sheet.max(1), items: 0, truncated: false };
    let mut stats = SheetStats {
        left_rows: l.rows.len(),
        right_rows: r.rows.len(),
        left_cols: l.width(),
        right_cols: r.width(),
        ..Default::default()
    };
    let empty: Vec<Cell> = Vec::new();

    // 1) header block, always positional.
    let mut header_diffs = Vec::new();
    for i in 0..h.min(l.rows.len().max(r.rows.len())) {
        let (a, b) = (l.rows.get(i).unwrap_or(&empty), r.rows.get(i).unwrap_or(&empty));
        let d = cell_diffs(a, b, &plan);
        if !d.is_empty() {
            stats.header_diffs += d.len();
            stats.cell_diffs += d.len();
            if ctx.take() {
                header_diffs.push(row_diff(a, b, i + 1, i + 1, PairedBy::Position, d, &plan));
            }
        }
    }

    // 2) data rows as (excel row number, row)
    let (ld, rd) = (data_rows(l, h, &plan, o, true), data_rows(r, h, &plan, o, false));

    let mut modified = Vec::new();
    let mut left_only = Vec::new();
    let mut right_only = Vec::new();

    match o.mode {
        CompareMode::Exact => {
            for i in 0..ld.len().max(rd.len()) {
                match (ld.get(i), rd.get(i)) {
                    (Some(&(ln, a)), Some(&(rn, b))) => {
                        let d = cell_diffs(a, b, &plan);
                        if d.is_empty() {
                            stats.matched_rows += 1;
                        } else {
                            stats.modified_rows += 1;
                            stats.cell_diffs += d.len();
                            if ctx.take() {
                                modified.push(row_diff(a, b, ln, rn, PairedBy::Position, d, &plan));
                            }
                        }
                    }
                    (Some(&(ln, a)), None) => {
                        stats.left_only_rows += 1;
                        if ctx.take() {
                            left_only.push(row_ref(a, ln, &plan, true));
                        }
                    }
                    (None, Some(&(rn, b))) => {
                        stats.right_only_rows += 1;
                        if ctx.take() {
                            right_only.push(row_ref(b, rn, &plan, false));
                        }
                    }
                    (None, None) => unreachable!(),
                }
            }
        }
        CompareMode::Unordered => {
            let (ul, ur) = multiset_match(&ld, &rd, &plan, o.duplicate_policy, &mut stats);
            explain_leftovers(&ld, &rd, ul, ur, o, &mut ctx, &mut stats, &mut modified, &mut left_only, &mut right_only);
        }
    }

    let different = stats.header_diffs > 0
        || stats.modified_rows > 0
        || stats.left_only_rows > 0
        || stats.right_only_rows > 0
        || !plan.issues.is_empty();
    SheetResult {
        name: l.name.clone(),
        right_name: (l.name != r.name).then(|| r.name.clone()),
        status: if different { Status::Different } else { Status::Same },
        mode: o.mode,
        stats,
        columns: plan.cols.iter().map(|c| c.name.clone()).collect(),
        header_diffs,
        modified_rows: modified,
        left_only_rows: left_only,
        right_only_rows: right_only,
        column_issues: plan.issues.clone(),
        warnings: plan.warnings.clone(),
        truncated: ctx.truncated,
    }
}

fn data_rows<'s>(s: &'s SheetData, h: usize, plan: &Plan, o: &CompareOptions, left: bool) -> Vec<(usize, &'s [Cell])> {
    s.rows
        .iter()
        .enumerate()
        .skip(h)
        .filter(|(_, row)| !(o.ignore_empty_rows && is_blank_row(row, plan, left)))
        .map(|(i, row)| (i + 1, row.as_slice()))
        .collect()
}

/// Multiset (or set) matching on full-row canonical keys.
/// Returns indices into `ld`/`rd` of rows left without a partner, in row order.
fn multiset_match(
    ld: &[(usize, &[Cell])],
    rd: &[(usize, &[Cell])],
    plan: &Plan,
    policy: DuplicatePolicy,
    stats: &mut SheetStats,
) -> (Vec<usize>, Vec<usize>) {
    let mut groups: HashMap<String, (Vec<usize>, Vec<usize>)> = HashMap::with_capacity(ld.len());
    for (i, (_, row)) in ld.iter().enumerate() {
        groups.entry(row_key(row, plan, true)).or_default().0.push(i);
    }
    for (j, (_, row)) in rd.iter().enumerate() {
        groups.entry(row_key(row, plan, false)).or_default().1.push(j);
    }
    let (mut ul, mut ur) = (Vec::new(), Vec::new());
    for (_, (ls, rs)) in groups {
        match policy {
            DuplicatePolicy::CountSensitive => {
                let m = ls.len().min(rs.len());
                stats.matched_rows += m;
                ul.extend_from_slice(&ls[m..]);
                ur.extend_from_slice(&rs[m..]);
            }
            DuplicatePolicy::IgnoreCount => {
                if !ls.is_empty() && !rs.is_empty() {
                    stats.matched_rows += ls.len().max(rs.len());
                } else {
                    ul.extend_from_slice(&ls);
                    ur.extend_from_slice(&rs);
                }
            }
        }
    }
    ul.sort_unstable();
    ur.sort_unstable();
    (ul, ur)
}

#[allow(clippy::too_many_arguments)]
fn explain_leftovers(
    ld: &[(usize, &[Cell])],
    rd: &[(usize, &[Cell])],
    ul: Vec<usize>,
    ur: Vec<usize>,
    o: &CompareOptions,
    ctx: &mut Ctx<'_>,
    stats: &mut SheetStats,
    modified: &mut Vec<RowDiff>,
    left_only: &mut Vec<RowRef>,
    right_only: &mut Vec<RowRef>,
) {
    let plan = ctx.plan;
    let mut right_used = vec![false; ur.len()];
    let mut left_used = vec![false; ul.len()];
    let mut pairs: Vec<(usize, usize, PairedBy)> = Vec::new(); // (ul idx, ur idx)

    if !plan.key_idx.is_empty() {
        let mut by_key: HashMap<String, VecDeque<usize>> = HashMap::new();
        for (k, &j) in ur.iter().enumerate() {
            by_key.entry(key_of(rd[j].1, plan, false)).or_default().push_back(k);
        }
        for (k, &i) in ul.iter().enumerate() {
            if let Some(q) = by_key.get_mut(&key_of(ld[i].1, plan, true))
                && let Some(rk) = q.pop_front() {
                    right_used[rk] = true;
                    left_used[k] = true;
                    pairs.push((k, rk, PairedBy::Key));
                }
        }
    } else if o.pair_similar_rows
        && !ul.is_empty()
        && !ur.is_empty()
        && ul.len().saturating_mul(ur.len()).saturating_mul(plan.cols.len().max(1)) <= SIMILARITY_BUDGET
    {
        // Greedy best match. Good enough for "a few rows changed" which is the
        // case users care about; skipped on huge leftovers to stay fast.
        for (k, &i) in ul.iter().enumerate() {
            let mut best: Option<(usize, f32)> = None;
            for (rk, &j) in ur.iter().enumerate() {
                if right_used[rk] {
                    continue;
                }
                let s = similarity(ld[i].1, rd[j].1, plan);
                if s >= o.similarity_threshold && best.is_none_or(|(_, b)| s > b) {
                    best = Some((rk, s));
                }
            }
            if let Some((rk, _)) = best {
                right_used[rk] = true;
                left_used[k] = true;
                pairs.push((k, rk, PairedBy::Similarity));
            }
        }
    }

    for (k, rk, by) in pairs {
        let ((ln, a), (rn, b)) = (ld[ul[k]], rd[ur[rk]]);
        let d = cell_diffs(a, b, plan);
        stats.modified_rows += 1;
        stats.cell_diffs += d.len();
        if ctx.take() {
            modified.push(row_diff(a, b, ln, rn, by, d, plan));
        }
    }
    modified.sort_by_key(|m| m.left_row);
    for (k, &i) in ul.iter().enumerate().filter(|(k, _)| !left_used[*k]) {
        let _ = k;
        stats.left_only_rows += 1;
        if ctx.take() {
            left_only.push(row_ref(ld[i].1, ld[i].0, plan, true));
        }
    }
    for (rk, &j) in ur.iter().enumerate().filter(|(rk, _)| !right_used[*rk]) {
        let _ = rk;
        stats.right_only_rows += 1;
        if ctx.take() {
            right_only.push(row_ref(rd[j].1, rd[j].0, plan, false));
        }
    }
}
