// Detail view of one file pair: sheet list on the left, per-sheet diff grid on the right.
import { useMemo, useRef, useState, type ReactNode } from "react";
import { useVirtualizer } from "@tanstack/react-virtual";
import { AlertTriangle, ExternalLink, FileSpreadsheet, FolderOpen, RefreshCw, Rows3 } from "lucide-react";
import { api, errorText } from "../api";
import { useT } from "../i18n";
import { isRunning, useApp } from "../store";
import type { CellKind, CellValue, FileResult, PairedBy, RowDiff, RowRef, SheetResult } from "../types";
import { fmtMs, fmtNum } from "../lib/format";
import { Button, EmptyState, IconButton, StatusBadge, StatusDot, SubTabs, Toggle, cx } from "./ui";

type DetailTab = "modified" | "leftOnly" | "rightOnly" | "header";

/** Korean source keys; translated with `t()` at render time. */
const KIND_LABEL: Record<CellKind, string> = {
  blank: "빈칸",
  text: "문자",
  number: "숫자",
  bool: "논리",
  date: "날짜",
  duration: "시간",
  error: "오류",
};

const PAIRED_LABEL: Record<PairedBy, string> = {
  position: "같은 위치",
  key: "키 일치",
  similarity: "유사 행",
};

export function FileView({ fileKey }: { fileKey: string }) {
  const result = useApp((s) => s.results[fileKey]);
  const pair = useApp((s) => s.pairing?.pairs.find((p) => p.key === fileKey));
  const selected = useApp((s) => s.selectedSheet[fileKey]);
  const selectSheet = useApp((s) => s.selectSheet);
  const running = useApp((s) => isRunning(s.run));
  const { t, loc } = useT();

  if (!result) {
    return (
      <EmptyState icon={<FileSpreadsheet size={36} />} title={pair?.name ?? fileKey}>
        {running ? t("비교 결과를 기다리는 중입니다…") : t("이 파일의 비교 결과가 없습니다. 폴더 비교를 다시 실행하세요.")}
      </EmptyState>
    );
  }

  const sheet =
    result.sheets.find((s) => s.name === selected) ??
    result.sheets.find((s) => s.status !== "same") ??
    result.sheets[0];

  return (
    <div className="flex h-full flex-col">
      <FileHeader r={result} />
      {result.error ? (
        <div className="m-4 flex items-start gap-2 rounded-md border border-bad/40 bg-bad-bg p-3 text-[13px] text-bad">
          <AlertTriangle size={16} className="mt-0.5 shrink-0" />
          <div className="selectable">{loc(result.error)}</div>
        </div>
      ) : result.status === "leftOnly" || result.status === "rightOnly" ? (
        <EmptyState icon={<FileSpreadsheet size={36} />} title={result.status === "leftOnly" ? t("A 폴더에만 있는 파일입니다") : t("B 폴더에만 있는 파일입니다")}>
          {t("반대쪽 폴더에 같은 이름의 파일이 없어 비교하지 않았습니다. 파일명이 조금 다르다면 설정의 파일 매칭 규칙을 확인하세요.")}
        </EmptyState>
      ) : result.identicalBytes ? (
        <EmptyState icon={<FileSpreadsheet size={36} />} title={t("두 파일이 바이트 단위로 같습니다")}>
          {t("파일 내용이 완전히 같아 시트를 읽지 않고 일치로 판정했습니다.")}
        </EmptyState>
      ) : (
        <div className="flex min-h-0 flex-1">
          <SheetList sheets={result.sheets} current={sheet?.name} onSelect={(n) => selectSheet(fileKey, n)} />
          <div className="flex min-w-0 flex-1 flex-col">
            {sheet ? (
              <SheetDetail key={sheet.name} sheet={sheet} />
            ) : (
              <EmptyState icon={<Rows3 size={32} />} title={t("시트가 없습니다")} />
            )}
          </div>
        </div>
      )}
    </div>
  );
}

function FileHeader({ r }: { r: FileResult }) {
  const recompare = useApp((s) => s.recompare);
  const toast = useApp((s) => s.toast);
  const running = useApp((s) => isRunning(s.run));
  const [busy, setBusy] = useState(false);
  const { t, lang } = useT();
  const act = async (fn: () => Promise<void>) => {
    try {
      await fn();
    } catch (e) {
      toast("error", errorText(e, lang));
    }
  };
  const PathRow = ({ side, path }: { side: "A" | "B"; path: string | null }) => (
    <div className="flex min-w-0 items-center gap-2">
      <span
        className={cx(
          "w-5 shrink-0 rounded text-center text-[11px] font-bold",
          side === "A" ? "bg-warn-bg text-warn" : "bg-info-bg text-info",
        )}
      >
        {side}
      </span>
      {path ? (
        <>
          <span className="selectable min-w-0 truncate font-mono text-xs text-fg-2" title={path}>
            {path}
          </span>
          <IconButton title={t("엑셀로 열기")} onClick={() => act(() => api.openFile(path))}>
            <ExternalLink size={13} />
          </IconButton>
          <IconButton title={t("폴더에서 보기")} onClick={() => act(() => api.revealFile(path))}>
            <FolderOpen size={13} />
          </IconButton>
        </>
      ) : (
        <span className="text-xs text-fg-3">{t("파일 없음")}</span>
      )}
    </div>
  );
  return (
    <div className="border-b border-line px-4 py-3">
      <div className="flex items-center gap-3">
        <FileSpreadsheet size={18} className="shrink-0 text-ok" />
        <h2 className="selectable min-w-0 truncate text-[15px] font-semibold">{r.name}</h2>
        <StatusBadge status={r.status} />
        {r.sheets[0] && (
          <span className={cx("rounded px-1.5 py-0.5 text-[11px] font-semibold", r.sheets[0].mode === "unordered" ? "bg-ok-bg text-ok" : "bg-warn-bg text-warn")}>
            {r.sheets[0].mode === "unordered" ? t("순서 무관") : t("완전 동일")}
          </span>
        )}
        <span className="text-xs text-fg-3">{fmtMs(r.elapsedMs)}</span>
        <div className="ml-auto">
          <Button
            size="sm"
            icon={<RefreshCw size={13} className={busy ? "animate-spin" : ""} />}
            disabled={busy || running || !r.leftPath || !r.rightPath}
            title={t("현재 비교 옵션으로 이 파일만 다시 비교합니다")}
            onClick={async () => {
              setBusy(true);
              await recompare(r.key);
              setBusy(false);
            }}
          >
            {t("다시 비교")}
          </Button>
        </div>
      </div>
      <div className="mt-2 grid gap-1">
        <PathRow side="A" path={r.leftPath} />
        <PathRow side="B" path={r.rightPath} />
      </div>
    </div>
  );
}

function SheetList({ sheets, current, onSelect }: { sheets: SheetResult[]; current?: string; onSelect: (n: string) => void }) {
  const { t } = useT();
  return (
    <div className="flex w-56 shrink-0 flex-col border-r border-line bg-panel">
      <div className="px-3 pt-3 pb-1.5 text-[11px] font-semibold tracking-wide text-fg-3">{t("시트 {n}개", { n: fmtNum(sheets.length) })}</div>
      <div className="min-h-0 flex-1 overflow-y-auto px-1.5 pb-2">
        {sheets.map((s) => {
          const st = s.stats;
          const changes = st.modifiedRows + st.leftOnlyRows + st.rightOnlyRows + st.headerDiffs;
          return (
            <button
              key={s.name}
              onClick={() => onSelect(s.name)}
              className={cx(
                "flex w-full items-center gap-2 rounded-md px-2 py-1.5 text-left text-[13px]",
                current === s.name ? "bg-active text-fg" : "text-fg-2 hover:bg-hover hover:text-fg",
              )}
            >
              <StatusDot status={s.status} />
              <span className="min-w-0 flex-1 truncate" title={s.rightName ? `${s.name} ↔ ${s.rightName}` : s.name}>
                {s.name}
                {s.rightName && <span className="text-fg-3"> ↔ {s.rightName}</span>}
              </span>
              {s.status === "different" && changes > 0 && (
                <span className="tabular rounded bg-bad-bg px-1 text-[11px] text-bad">{fmtNum(changes)}</span>
              )}
            </button>
          );
        })}
      </div>
    </div>
  );
}

function SheetDetail({ sheet }: { sheet: SheetResult }) {
  const st = sheet.stats;
  const initial: DetailTab =
    st.modifiedRows > 0 ? "modified" : st.leftOnlyRows > 0 ? "leftOnly" : st.rightOnlyRows > 0 ? "rightOnly" : st.headerDiffs > 0 ? "header" : "modified";
  const [tab, setTab] = useState<DetailTab>(initial);
  const [changedColsOnly, setChangedColsOnly] = useState(false);
  const { t, loc } = useT();

  if (sheet.status === "leftOnly" || sheet.status === "rightOnly") {
    return (
      <EmptyState icon={<Rows3 size={32} />} title={
          sheet.status === "leftOnly"
            ? t("'{name}' 시트는 A 파일에만 있습니다", { name: sheet.name })
            : t("'{name}' 시트는 B 파일에만 있습니다", { name: sheet.name })
        }
      >
        {t('반대쪽 파일에 짝이 되는 시트가 없습니다. 시트 이름이 다르다면 설정에서 시트 짝짓기를 "순서대로"로 바꿔 보세요.')}
      </EmptyState>
    );
  }

  const rowsTab = tab === "modified" || tab === "header";
  const diffs = tab === "header" ? sheet.headerDiffs : sheet.modifiedRows;
  const refs = tab === "leftOnly" ? sheet.leftOnlyRows : sheet.rightOnlyRows;

  return (
    <>
      <div className="flex flex-wrap gap-2 px-4 pt-3">
        <Stat label={t("행 수 (A / B)")} value={`${fmtNum(st.leftRows)} / ${fmtNum(st.rightRows)}`} />
        <Stat label={t("일치한 행")} value={fmtNum(st.matchedRows)} tone="ok" />
        <Stat label={t("변경된 행")} value={fmtNum(st.modifiedRows)} tone={st.modifiedRows ? "bad" : undefined} />
        <Stat label={t("A에만 있는 행")} value={fmtNum(st.leftOnlyRows)} tone={st.leftOnlyRows ? "warn" : undefined} />
        <Stat label={t("B에만 있는 행")} value={fmtNum(st.rightOnlyRows)} tone={st.rightOnlyRows ? "info" : undefined} />
        <Stat label={t("다른 셀")} value={fmtNum(st.cellDiffs)} tone={st.cellDiffs ? "bad" : undefined} />
      </div>

      {(sheet.warnings.length > 0 || sheet.columnIssues.length > 0 || sheet.truncated) && (
        <div className="mx-4 mt-3 space-y-1 rounded-md border border-warn/30 bg-warn-bg px-3 py-2 text-xs text-warn">
          {sheet.columnIssues.length > 0 && (
            <div className="flex gap-1.5">
              <AlertTriangle size={13} className="mt-px shrink-0" />
              <span className="selectable">
                {t("한쪽에만 있는 컬럼: {list}", {
                  list: sheet.columnIssues
                    .map((c) => (c.side === "left" ? t("{name} (A에만)", { name: c.name }) : t("{name} (B에만)", { name: c.name })))
                    .join(", "),
                })}
              </span>
            </div>
          )}
          {sheet.warnings.map((w, i) => (
            <div key={`${i}:${w.ko}`} className="flex gap-1.5">
              <AlertTriangle size={13} className="mt-px shrink-0" />
              <span className="selectable">{loc(w)}</span>
            </div>
          ))}
          {sheet.truncated && (
            <div className="flex gap-1.5">
              <AlertTriangle size={13} className="mt-px shrink-0" />
              <span>
                {t("상세 목록은 시트당 설정한 개수까지만 보여줍니다. 위의 건수는 전체 기준입니다. 설정 > 성능에서 표시 개수를 늘릴 수 있습니다.")}
              </span>
            </div>
          )}
        </div>
      )}

      <div className="mt-2">
        <SubTabs
          value={tab}
          onChange={setTab}
          items={[
            { value: "modified", label: t("변경된 행"), count: st.modifiedRows, tone: "bad" },
            { value: "leftOnly", label: t("A에만 있는 행"), count: st.leftOnlyRows, tone: "warn" },
            { value: "rightOnly", label: t("B에만 있는 행"), count: st.rightOnlyRows, tone: "info" },
            { value: "header", label: t("헤더"), count: st.headerDiffs, tone: "bad" },
          ]}
          right={
            rowsTab && (
              <label className="flex items-center gap-2 text-xs text-fg-2">
                {t("변경된 열만")}
                <Toggle checked={changedColsOnly} onChange={setChangedColsOnly} />
              </label>
            )
          }
        />
      </div>

      <div className="min-h-0 flex-1">
        {rowsTab ? (
          diffs.length === 0 ? (
            <EmptyState icon={<Rows3 size={30} />} title={tab === "header" ? t("헤더가 같습니다") : t("변경된 행이 없습니다")} />
          ) : (
            <DiffGrid columns={sheet.columns} diffs={diffs} changedColsOnly={changedColsOnly} />
          )
        ) : refs.length === 0 ? (
          <EmptyState icon={<Rows3 size={30} />} title={tab === "leftOnly" ? t("A에만 있는 행이 없습니다") : t("B에만 있는 행이 없습니다")} />
        ) : (
          <RefGrid columns={sheet.columns} refs={refs} side={tab === "leftOnly" ? "A" : "B"} />
        )}
      </div>
    </>
  );
}

function Stat({ label, value, tone }: { label: string; value: string; tone?: "ok" | "bad" | "warn" | "info" }) {
  return (
    <div className="min-w-[100px] rounded-md border border-line bg-panel px-3 py-2">
      <div className="text-[11px] text-fg-3">{label}</div>
      <div
        className={cx(
          "tabular mt-0.5 text-[15px] font-semibold",
          tone === "ok" && "text-ok",
          tone === "bad" && "text-bad",
          tone === "warn" && "text-warn",
          tone === "info" && "text-info",
        )}
      >
        {value}
      </div>
    </div>
  );
}

// ---------------------------------------------------------------- grids

const ROW_H = 26;
const LABEL_W = 108;
const COL_W = 150;

/** Opaque sticky cell (rows scroll underneath it) tinted per side. */
function labelStyle(side: "A" | "B") {
  const tint = side === "A" ? "var(--del-bg)" : "var(--add-bg)";
  return { width: LABEL_W, backgroundImage: `linear-gradient(${tint}, ${tint})` };
}

function useShowWs() {
  return useApp((s) => s.settings?.ui.showWhitespace ?? true);
}

/** Renders a cell value; makes leading/trailing spaces visible when asked. */
function CellText({ v, showWs }: { v: CellValue; showWs: boolean }) {
  if (v.kind === "blank") return <span className="text-fg-3 italic">∅</span>;
  const t = v.text;
  if (!showWs || t.trim() === t) return <>{t.replace(/\n/g, "↵")}</>;
  const lead = t.length - t.trimStart().length;
  const trail = t.length - t.trimEnd().length;
  const core = t.trim();
  return (
    <>
      {lead > 0 && <span className="ws-mark">{"·".repeat(lead)}</span>}
      {core.replace(/\n/g, "↵")}
      {trail > 0 && core.length > 0 && <span className="ws-mark">{"·".repeat(trail)}</span>}
    </>
  );
}

function GridHeader({ cols, columns, label }: { cols: number[]; columns: string[]; label: string }) {
  return (
    <div className="sticky top-0 z-10 flex border-b border-line-strong bg-panel text-[11px] font-semibold text-fg-2">
      <div className="sticky left-0 z-10 shrink-0 border-r border-line bg-panel px-2 py-1.5" style={{ width: LABEL_W }}>
        {label}
      </div>
      {cols.map((c) => (
        <div key={c} className="shrink-0 truncate border-r border-line px-2 py-1.5" style={{ width: COL_W }} title={columns[c]}>
          {columns[c] || `#${c + 1}`}
        </div>
      ))}
    </div>
  );
}

function DiffGrid({ columns, diffs, changedColsOnly }: { columns: string[]; diffs: RowDiff[]; changedColsOnly: boolean }) {
  const showWs = useShowWs();
  const { t } = useT();
  const scrollRef = useRef<HTMLDivElement>(null);
  const cols = useMemo(() => {
    if (!changedColsOnly) return columns.map((_, i) => i);
    const set = new Set<number>();
    for (const d of diffs) for (const c of d.cells) set.add(c.col);
    return [...set].sort((a, b) => a - b);
  }, [columns, diffs, changedColsOnly]);
  const v = useVirtualizer({
    count: diffs.length,
    getScrollElement: () => scrollRef.current,
    estimateSize: () => ROW_H * 2 + 1,
    overscan: 10,
  });
  const width = LABEL_W + cols.length * COL_W;

  return (
    <div ref={scrollRef} className="selectable h-full overflow-auto font-mono text-xs">
      <div style={{ width, minWidth: "100%" }}>
        <GridHeader cols={cols} columns={columns} label={t("행 (A / B)")} />
        <div style={{ height: v.getTotalSize(), position: "relative" }}>
          {v.getVirtualItems().map((it) => {
            const d = diffs[it.index];
            const changed = new Map(d.cells.map((c) => [c.col, c]));
            return (
              <div
                key={it.key}
                className="absolute left-0 border-b border-line"
                style={{ top: it.start, height: ROW_H * 2 + 1, width }}
              >
                {(["A", "B"] as const).map((side) => {
                  const values = side === "A" ? d.leftValues : d.rightValues;
                  const other = side === "A" ? d.rightValues : d.leftValues;
                  const rowNo = side === "A" ? d.leftRow : d.rightRow;
                  return (
                    <div key={side} className="flex" style={{ height: ROW_H }}>
                      <div
                        className={cx(
                          "sticky left-0 z-[1] flex shrink-0 items-center gap-1.5 border-r border-line px-2",
                          "bg-panel",
                        )}
                        style={labelStyle(side)}
                      >
                        <span className={cx("font-sans text-[11px] font-bold", side === "A" ? "text-warn" : "text-info")}>{side}</span>
                        <span className="tabular text-fg">{rowNo}</span>
                        {side === "A" && (
                          <span className="ml-auto font-sans text-[10px] text-fg-3" title={t("두 행을 짝지은 방법")}>
                            {t(PAIRED_LABEL[d.pairedBy])}
                          </span>
                        )}
                      </div>
                      {cols.map((c) => {
                        const val = values[c] ?? { text: "", kind: "blank" as CellKind };
                        const hit = changed.has(c);
                        const kindDiff = hit && other[c] && other[c].kind !== val.kind;
                        return (
                          <div
                            key={c}
                            title={val.text}
                            className={cx(
                              "flex shrink-0 items-center gap-1 overflow-hidden border-r border-line px-2 whitespace-nowrap",
                              hit ? "bg-cell-hit text-fg" : "text-fg-2",
                            )}
                            style={{ width: COL_W }}
                          >
                            <span className="min-w-0 truncate">
                              <CellText v={val} showWs={showWs} />
                            </span>
                            {kindDiff && (
                              <span className="ml-auto shrink-0 rounded bg-active px-1 font-sans text-[10px] text-fg-2">
                                {t(KIND_LABEL[val.kind])}
                              </span>
                            )}
                          </div>
                        );
                      })}
                    </div>
                  );
                })}
              </div>
            );
          })}
        </div>
      </div>
    </div>
  );
}

function RefGrid({ columns, refs, side }: { columns: string[]; refs: RowRef[]; side: "A" | "B" }) {
  const showWs = useShowWs();
  const { t } = useT();
  const scrollRef = useRef<HTMLDivElement>(null);
  const cols = useMemo(() => columns.map((_, i) => i), [columns]);
  const v = useVirtualizer({
    count: refs.length,
    getScrollElement: () => scrollRef.current,
    estimateSize: () => ROW_H,
    overscan: 20,
  });
  const width = LABEL_W + cols.length * COL_W;
  return (
    <div ref={scrollRef} className="selectable h-full overflow-auto font-mono text-xs">
      <div style={{ width, minWidth: "100%" }}>
        <GridHeader cols={cols} columns={columns} label={t("{side} 파일 행", { side })} />
        <div style={{ height: v.getTotalSize(), position: "relative" }}>
          {v.getVirtualItems().map((it) => {
            const r = refs[it.index];
            return (
              <div key={it.key} className="absolute left-0 flex border-b border-line" style={{ top: it.start, height: ROW_H, width }}>
                <Cell0 side={side}>{r.row}</Cell0>
                {cols.map((c) => {
                  const val = r.values[c] ?? { text: "", kind: "blank" as CellKind };
                  return (
                    <div
                      key={c}
                      title={val.text}
                      className="flex shrink-0 items-center overflow-hidden border-r border-line px-2 whitespace-nowrap text-fg"
                      style={{ width: COL_W }}
                    >
                      <span className="min-w-0 truncate">
                        <CellText v={val} showWs={showWs} />
                      </span>
                    </div>
                  );
                })}
              </div>
            );
          })}
        </div>
      </div>
    </div>
  );
}

function Cell0({ side, children }: { side: "A" | "B"; children: ReactNode }) {
  return (
    <div
      className="sticky left-0 z-[1] flex shrink-0 items-center gap-1.5 border-r border-line bg-panel px-2"
      style={labelStyle(side)}
    >
      <span className={cx("font-sans text-[11px] font-bold", side === "A" ? "text-warn" : "text-info")}>{side}</span>
      <span className="tabular text-fg">{children}</span>
    </div>
  );
}
