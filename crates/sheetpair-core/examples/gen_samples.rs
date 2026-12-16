//! Generates the sample folders used for manual testing and the README demo.
//!
//!   cargo run -p sheetpair-core --example gen_samples -- samples [--big]
//!
//! samples/A and samples/B contain MES-flavoured workbooks covering every case:
//! identical, shuffled rows, a changed cell, missing/extra rows, header change,
//! sheet only on one side, file only on one side, and (with --big) 100k rows.

use std::path::Path;

use rust_xlsxwriter::{ExcelDateTime, Format, Workbook, Worksheet, XlsxError};

type Row = Vec<Val>;
#[derive(Clone)]
enum Val {
    S(String),
    N(f64),
    D(u16, u8, u8, u16, u8),
}

fn s(x: impl Into<String>) -> Val {
    Val::S(x.into())
}

fn write_rows(ws: &mut Worksheet, rows: &[Row]) -> Result<(), XlsxError> {
    let df = Format::new().set_num_format("yyyy-mm-dd hh:mm");
    let hf = Format::new().set_bold();
    for (r, row) in rows.iter().enumerate() {
        for (c, v) in row.iter().enumerate() {
            let (r, c) = (r as u32, c as u16);
            match v {
                Val::S(x) if r == 0 => ws.write_string_with_format(r, c, x, &hf).map(|_| ())?,
                Val::S(x) => ws.write_string(r, c, x).map(|_| ())?,
                Val::N(x) => ws.write_number(r, c, *x).map(|_| ())?,
                Val::D(y, m, d, h, mi) => {
                    let dt = ExcelDateTime::from_ymd(*y, *m, *d)?.and_hms(*h, *mi, 0)?;
                    ws.write_datetime_with_format(r, c, &dt, &df).map(|_| ())?
                }
            }
        }
    }
    ws.autofit();
    Ok(())
}

fn save(path: &Path, sheets: &[(&str, Vec<Row>)]) -> Result<(), XlsxError> {
    let mut wb = Workbook::new();
    for (name, rows) in sheets {
        let ws = wb.add_worksheet();
        ws.set_name(*name)?;
        write_rows(ws, rows)?;
    }
    wb.save(path)
}

/// Deterministic shuffle (no rand dependency).
fn shuffle<T>(v: &mut [T], mut seed: u64) {
    for i in (1..v.len()).rev() {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        v.swap(i, (seed % (i as u64 + 1)) as usize);
    }
}

fn production(n: usize) -> Vec<Row> {
    let mut rows = vec![vec![s("LOT_NO"), s("LINE"), s("ITEM_CD"), s("QTY"), s("GOOD_QTY"), s("START_DT")]];
    for i in 0..n {
        rows.push(vec![
            s(format!("LOT{:07}", i + 1)),
            s(format!("L{:02}", i % 7 + 1)),
            s(format!("ITM-{:04}", i % 113)),
            Val::N((100 + i % 50) as f64),
            Val::N((95 + i % 50) as f64 - (i % 3) as f64),
            Val::D(2026, 12, (i % 28 + 1) as u8, (i % 24) as u16, (i % 60) as u8),
        ]);
    }
    rows
}

fn equipment() -> Vec<Row> {
    let mut rows = vec![vec![s("EQP_ID"), s("EQP_NM"), s("LINE"), s("STATUS"), s("CAPA")]];
    for (i, (nm, st)) in [("반응기 A", "RUN"), ("반응기 B", "IDLE"), ("원심분리기", "RUN"), ("여과기", "PM"), ("충전기", "RUN")]
        .iter()
        .enumerate()
    {
        rows.push(vec![s(format!("EQ{:03}", i + 1)), s(*nm), s(format!("L{:02}", i + 1)), s(*st), Val::N(1000.0 + i as f64 * 250.0)]);
    }
    rows
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let root = Path::new(args.first().map(String::as_str).unwrap_or("samples"));
    let big = args.iter().any(|a| a == "--big");
    let (a, b) = (root.join("A"), root.join("B"));
    std::fs::create_dir_all(&a)?;
    std::fs::create_dir_all(&b)?;

    // 1) 생산실적: same rows, different order (DB extract without ORDER BY).
    let prod = production(300);
    let mut prod_shuffled = prod.clone();
    shuffle(&mut prod_shuffled[1..], 42);
    save(&a.join("생산실적.xlsx"), &[("실적", prod.clone())])?;
    save(&b.join("생산실적.xlsx"), &[("실적", prod_shuffled.clone())])?;

    // 2) 설비마스터: one changed cell, one extra row, rows shuffled.
    let eq = equipment();
    let mut eq_b = eq.clone();
    eq_b[4][3] = s("RUN"); // 여과기: STATUS PM -> RUN
    eq_b.push(vec![s("EQ006"), s("포장기"), s("L06"), s("RUN"), Val::N(500.0)]);
    shuffle(&mut eq_b[1..], 7);
    save(&a.join("설비마스터.xlsx"), &[("설비", eq.clone()), ("코드", vec![vec![s("CODE"), s("NAME")], vec![s("RUN"), s("가동")], vec![s("IDLE"), s("대기")]])])?;
    save(&b.join("설비마스터.xlsx"), &[("설비", eq_b), ("코드", vec![vec![s("CODE"), s("NAME")], vec![s("IDLE"), s("대기")], vec![s("RUN"), s("가동")]])])?;

    // 3) 품질검사: byte-identical copy.
    let qc = vec![
        vec![s("SAMPLE_ID"), s("TEST"), s("RESULT"), s("SPEC")],
        vec![s("S-001"), s("pH"), Val::N(7.02), s("6.8~7.2")],
        vec![s("S-002"), s("Endotoxin"), Val::N(0.12), s("<0.25")],
    ];
    save(&a.join("품질검사.xlsx"), &[("검사", qc)])?;
    std::fs::copy(a.join("품질검사.xlsx"), b.join("품질검사.xlsx"))?;

    // 4) 작업지시: header renamed, plus a sheet only in A.
    let wo = |qty_name: &str| {
        vec![
            vec![s("WO_NO"), s("ITEM_CD"), s(qty_name)],
            vec![s("WO-1001"), s("ITM-0001"), Val::N(100.0)],
            vec![s("WO-1002"), s("ITM-0002"), Val::N(200.0)],
        ]
    };
    save(&a.join("작업지시.xlsx"), &[("지시", wo("PLAN_QTY")), ("이력", vec![vec![s("WO_NO"), s("EVENT")], vec![s("WO-1001"), s("RELEASE")]])])?;
    save(&b.join("작업지시.xlsx"), &[("지시", wo("ORDER_QTY"))])?;

    // 5) Files on one side only.
    save(&a.join("A에만_있음.xlsx"), &[("Sheet1", equipment())])?;
    save(&b.join("B에만_있음.xlsx"), &[("Sheet1", equipment())])?;

    // 6) Large file: 100k rows shuffled with one changed cell.
    if big {
        let n = 100_000;
        let p = production(n);
        let mut q = p.clone();
        shuffle(&mut q[1..], 99);
        q[500][3] = Val::N(9999.0);
        save(&a.join("대용량_10만행.xlsx"), &[("실적", p)])?;
        save(&b.join("대용량_10만행.xlsx"), &[("실적", q)])?;
    }
    println!("샘플 생성 완료: {}", root.display());
    Ok(())
}
