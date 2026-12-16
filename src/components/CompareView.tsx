import { useEffect, useMemo, useRef, useState } from "react";
import { open, save } from "@tauri-apps/plugin-dialog";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import {
  AlertTriangle,
  ArrowLeftRight,
  ChevronDown,
  Download,
  FileSpreadsheet,
  FolderOpen,
  Play,
  RotateCcw,
  Save,
  Square,
} from "lucide-react";
import { api, errorText } from "../api";
import { isRunning, matchesFilter, pairStatus, useApp } from "../store";
import type { CompareMode, FileResult, PairingOptions } from "../types";
import { fmtMs, fmtNum, modKey } from "../lib/format";
import { CompareRulesForm, NormalizeForm, PairingForm } from "./OptionForms";
import { useT } from "../i18n";
import { Button, cx, EmptyState, Kbd, StatusBadge, SubTabs } from "./ui";

const MODE_META: Record<CompareMode, { label: string; short: string; tone: string; desc: string }> = {
  unordered: { label: "순서 무관", short: "UNORDERED", tone: "text-ok", desc: "행 순서가 달라도 같은 행이 있으면 일치" },
  exact: { label: "완전 동일", short: "EXACT", tone: "text-warn", desc: "같은 위치의 행끼리 셀 단위로 비교" },
};

export function CompareView() {
  const { t } = useT();
  const [topH, setTopH] = useState(300);
  const dragging = useRef(false);
  const wrapRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const move = (e: MouseEvent) => {
      if (!dragging.current || !wrapRef.current) return;
      const r = wrapRef.current.getBoundingClientRect();
      setTopH(Math.min(Math.max(e.clientY - r.top, 120), r.height - 160));
    };
    const up = () => {
      dragging.current = false;
      document.body.style.cursor = "";
    };
    window.addEventListener("mousemove", move);
    window.addEventListener("mouseup", up);
    return () => {
      window.removeEventListener("mousemove", move);
      window.removeEventListener("mouseup", up);
    };
  }, []);

  return (
    <div className="flex h-full flex-col">
      <RequestBar />
      <div ref={wrapRef} className="flex min-h-0 flex-1 flex-col">
        <div style={{ height: topH }} className="min-h-0 shrink-0">
          <RunOptions />
        </div>
        <div
          onMouseDown={() => {
            dragging.current = true;
            document.body.style.cursor = "row-resize";
          }}
          className="group flex h-2 shrink-0 cursor-row-resize items-center justify-center border-y border-line bg-panel"
          title={t("드래그해서 크기 조절")}
        >
          <div className="h-[3px] w-10 rounded-full bg-line-strong group-hover:bg-accent" />
        </div>
        <div className="min-h-0 flex-1">
          <ResultsPanel />
        </div>
      </div>
    </div>
  );
}

// ───────────────────────────── request bar ─────────────────────────────

function ModePicker() {
  const { t, lang } = useT();
  const runCompare = useApp((s) => s.runCompare);
  const setRunCompare = useApp((s) => s.setRunCompare);
  const [openMenu, setOpenMenu] = useState(false);
  const ref = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const close = (e: MouseEvent) => ref.current && !ref.current.contains(e.target as Node) && setOpenMenu(false);
    window.addEventListener("mousedown", close);
    return () => window.removeEventListener("mousedown", close);
  }, []);
  if (!runCompare) return null;
  const m = MODE_META[runCompare.mode];
  return (
    <div ref={ref} className="relative">
      <button
        onClick={() => setOpenMenu((x) => !x)}
        className={cx("flex h-9 items-center justify-between rounded-l-md border border-line-strong bg-panel px-3 text-[13px] font-bold hover:bg-hover", lang === "en" ? "w-[164px]" : "w-[132px]")}
        title={t(m.desc)}
      >
        <span className={m.tone}>{t(m.label)}</span>
        <ChevronDown size={14} className="text-fg-3" />
      </button>
      {openMenu && (
        <div className="absolute top-10 left-0 z-30 w-[300px] overflow-hidden rounded-md border border-line-strong bg-panel shadow-2xl">
          {(Object.keys(MODE_META) as CompareMode[]).map((k) => (
            <button
              key={k}
              onClick={() => {
                setRunCompare({ ...runCompare, mode: k });
                setOpenMenu(false);
              }}
              className={cx("block w-full px-3 py-2.5 text-left hover:bg-hover", runCompare.mode === k && "bg-active")}
            >
              <div className="flex items-center gap-2">
                <span className={cx("text-[13px] font-bold", MODE_META[k].tone)}>{t(MODE_META[k].label)}</span>
                <span className="font-mono text-[10px] text-fg-3">{MODE_META[k].short}</span>
              </div>
              <div className="mt-0.5 text-xs text-fg-2">{t(MODE_META[k].desc)}</div>
            </button>
          ))}
        </div>
      )}
    </div>
  );
}

function FolderInput({ side, dropActive }: { side: "left" | "right"; dropActive: boolean }) {
  const { t } = useT();
  const value = useApp((s) => (side === "left" ? s.leftDir : s.rightDir));
  const setDirs = useApp((s) => s.setDirs);
  const set = (v: string) => (side === "left" ? setDirs(v, undefined) : setDirs(undefined, v));
  const browse = async () => {
    const picked = await open({ directory: true, multiple: false, defaultPath: value || undefined, title: side === "left" ? t("기준(A) 폴더 선택") : t("대상(B) 폴더 선택") });
    if (typeof picked === "string") set(picked);
  };
  return (
    <div
      data-drop={side}
      className={cx(
        "flex h-9 min-w-0 flex-1 items-center border-y border-r border-line-strong bg-sunken",
        side === "right" && "border-l",
        dropActive && "bg-info-bg ring-2 ring-accent ring-inset",
      )}
    >
      <span className={cx("ml-2 shrink-0 rounded px-1.5 py-0.5 font-mono text-[11px] font-bold", side === "left" ? "bg-warn-bg text-warn" : "bg-info-bg text-info")}>
        {side === "left" ? "A" : "B"}
      </span>
      <input
        value={value}
        onChange={(e) => set(e.target.value)}
        onKeyDown={(e) => e.key === "Enter" && void useApp.getState().start()}
        spellCheck={false}
        placeholder={side === "left" ? t("기준 폴더 경로 (또는 여기로 폴더를 끌어다 놓기)") : t("대상 폴더 경로")}
        className="h-full min-w-0 flex-1 bg-transparent px-2 font-mono text-xs text-fg placeholder:font-sans placeholder:text-fg-3 focus:outline-none"
      />
      <button onClick={browse} className="flex h-full items-center gap-1 px-2.5 text-xs text-fg-2 hover:bg-hover hover:text-fg" title={t("폴더 찾아보기")}>
        <FolderOpen size={14} />
      </button>
    </div>
  );
}

function RequestBar() {
  const { t } = useT();
  const run = useApp((s) => s.run);
  const start = useApp((s) => s.start);
  const cancel = useApp((s) => s.cancel);
  const swap = useApp((s) => s.swapDirs);
  const [dropSide, setDropSide] = useState<"left" | "right" | null>(null);

  // Folders dragged from Explorer/Finder land on the A or B box under the cursor.
  useEffect(() => {
    let un: (() => void) | undefined;
    const sideAt = (x: number, y: number) => {
      const dpr = window.devicePixelRatio || 1;
      const el = document.elementFromPoint(x / dpr, y / dpr)?.closest("[data-drop]") as HTMLElement | null;
      return (el?.dataset.drop as "left" | "right" | undefined) ?? null;
    };
    getCurrentWebview()
      .onDragDropEvent((ev) => {
        const p = ev.payload;
        if (p.type === "over") setDropSide(sideAt(p.position.x, p.position.y));
        else if (p.type === "leave") setDropSide(null);
        else if (p.type === "drop") {
          setDropSide(null);
          const side = sideAt(p.position.x, p.position.y);
          const s = useApp.getState();
          if (p.paths.length >= 2) s.setDirs(p.paths[0], p.paths[1]);
          else if (p.paths.length === 1) {
            if (side === "right") s.setDirs(undefined, p.paths[0]);
            else s.setDirs(p.paths[0], undefined);
          }
        }
      })
      .then((u) => (un = u))
      .catch(() => undefined);
    return () => un?.();
  }, []);

  const busy = isRunning(run);
  return (
    <div className="border-b border-line px-4 pt-3 pb-3">
      <div className="mb-2 flex items-center gap-2 text-xs text-fg-2">
        <span className="font-semibold text-fg">{t("폴더 비교")}</span>
        <span className="text-fg-3">/</span>
        <span>{t("같은 이름의 엑셀 파일을 짝지어 시트별로 비교합니다")}</span>
      </div>
      <div className="flex items-center gap-2">
        <div className="flex min-w-0 flex-1 items-center">
          <ModePicker />
          <FolderInput side="left" dropActive={dropSide === "left"} />
          <button onClick={swap} className="flex h-9 w-9 shrink-0 items-center justify-center border-y border-line-strong bg-panel text-fg-2 hover:bg-hover hover:text-fg" title={t("A ↔ B 바꾸기")}>
            <ArrowLeftRight size={14} />
          </button>
          <FolderInput side="right" dropActive={dropSide === "right"} />
        </div>
        {busy ? (
          <Button variant="danger" size="lg" className="h-9 w-[112px]" onClick={() => void cancel()} icon={<Square size={13} />}>
            {t("취소")}
          </Button>
        ) : (
          <Button variant="primary" size="lg" className="h-9 w-[112px]" onClick={() => void start()} icon={<Play size={14} />} title={`${modKey}+Enter`}>
            {t("비교 실행")}
          </Button>
        )}
      </div>
    </div>
  );
}

// ───────────────────────────── per-run options ─────────────────────────────

function diffCount(a: unknown, b: unknown): number {
  if (typeof a !== "object" || a === null || typeof b !== "object" || b === null) return JSON.stringify(a) === JSON.stringify(b) ? 0 : 1;
  if (Array.isArray(a) || Array.isArray(b)) return JSON.stringify(a) === JSON.stringify(b) ? 0 : 1;
  const keys = new Set([...Object.keys(a), ...Object.keys(b)]);
  let n = 0;
  keys.forEach((k) => (n += diffCount((a as Record<string, unknown>)[k], (b as Record<string, unknown>)[k])));
  return n;
}

function RunOptions() {
  const { t } = useT();
  const [tab, setTab] = useState<"rules" | "normalize" | "pairing">("rules");
  const settings = useApp((s) => s.settings);
  const runCompare = useApp((s) => s.runCompare);
  const runPairing = useApp((s) => s.runPairing);
  const setRunCompare = useApp((s) => s.setRunCompare);
  const setRunPairing = useApp((s) => s.setRunPairing);
  const reset = useApp((s) => s.resetRunOptions);
  const saveSettings = useApp((s) => s.saveSettings);
  const toast = useApp((s) => s.toast);
  if (!settings || !runCompare || !runPairing) return null;

  const nRules = diffCount({ ...runCompare, normalize: null }, { ...settings.compare, normalize: null });
  const nNorm = diffCount(runCompare.normalize, settings.compare.normalize);
  const nPair = diffCount(runPairing, settings.pairing);
  const dirty = nRules + nNorm + nPair > 0;

  return (
    <div className="flex h-full flex-col">
      <SubTabs
        value={tab}
        onChange={setTab}
        items={[
          { value: "rules", label: t("비교 규칙"), count: nRules || undefined, tone: "warn" },
          { value: "normalize", label: t("값 정규화"), count: nNorm || undefined, tone: "warn" },
          { value: "pairing", label: t("파일 매칭"), count: nPair || undefined, tone: "warn" },
        ]}
        right={
          dirty ? (
            <>
              <span className="mr-1 text-[11px] text-warn">{t("이번 실행만 기본 설정과 다름")}</span>
              <Button size="sm" variant="ghost" icon={<RotateCcw size={12} />} onClick={reset}>
                {t("기본값으로")}
              </Button>
              <Button
                size="sm"
                icon={<Save size={12} />}
                onClick={async () => {
                  const ok = await saveSettings({ ...settings, compare: runCompare, pairing: runPairing });
                  if (ok) toast("ok", t("현재 옵션을 기본 설정으로 저장했습니다"));
                }}
              >
                {t("기본값으로 저장")}
              </Button>
            </>
          ) : (
            <span className="text-[11px] text-fg-3">{t("설정의 기본값 사용 중")}</span>
          )
        }
      />
      <div className="min-h-0 flex-1 overflow-y-auto px-5 py-1">
        <div className="max-w-[880px]">
          {tab === "rules" && <CompareRulesForm value={runCompare} onChange={setRunCompare} />}
          {tab === "normalize" && (
            <NormalizeForm value={runCompare.normalize} onChange={(n) => setRunCompare({ ...runCompare, normalize: n })} />
          )}
          {tab === "pairing" && <PairingForm value={runPairing} onChange={(p: PairingOptions) => setRunPairing(p)} />}
        </div>
      </div>
    </div>
  );
}

// ───────────────────────────── results ─────────────────────────────

function agg(r?: FileResult) {
  const z = { sheets: 0, diffSheets: 0, modified: 0, leftOnly: 0, rightOnly: 0, cells: 0 };
  if (!r) return z;
  for (const s of r.sheets) {
    z.sheets++;
    if (s.status !== "same") z.diffSheets++;
    z.modified += s.stats.modifiedRows;
    z.leftOnly += s.stats.leftOnlyRows;
    z.rightOnly += s.stats.rightOnlyRows;
    z.cells += s.stats.cellDiffs;
  }
  return z;
}

function ResultsPanel() {
  const { t, loc, lang } = useT();
  const run = useApp((s) => s.run);
  const pairing = useApp((s) => s.pairing);
  const results = useApp((s) => s.results);
  const openFile = useApp((s) => s.openFile);
  const filter = useApp((s) => s.filter);
  const setFilter = useApp((s) => s.setFilter);
  const toast = useApp((s) => s.toast);
  const [tab, setTab] = useState<"files" | "warnings">("files");

  const pairs = useMemo(() => (pairing?.pairs ?? []).filter((p) => matchesFilter(pairStatus(p, results[p.key]), filter)), [pairing, results, filter]);
  const warnings = useMemo(() => {
    const w = (pairing?.warnings ?? []).map((x) => loc(x));
    for (const r of Object.values(results)) for (const s of r.sheets) for (const x of s.warnings) w.push(`${r.name} / ${s.name}: ${loc(x)}`);
    return w;
  }, [pairing, results, lang]);

  const live = useMemo(() => {
    const c = { same: 0, different: 0, leftOnly: 0, rightOnly: 0, error: 0 };
    for (const p of pairing?.pairs ?? []) {
      const st = pairStatus(p, results[p.key]);
      if (st) c[st]++;
    }
    return c;
  }, [pairing, results]);

  const exportReport = async () => {
    const d = new Date();
    const pad = (n: number) => String(n).padStart(2, "0");
    const name = t("엑셀비교결과_{stamp}.xlsx", { stamp: `${d.getFullYear()}${pad(d.getMonth() + 1)}${pad(d.getDate())}_${pad(d.getHours())}${pad(d.getMinutes())}` });
    const path = await save({ defaultPath: name, filters: [{ name: "Excel", extensions: ["xlsx"] }], title: t("비교 결과 보고서 저장") });
    if (!path) return;
    try {
      await api.exportReport(path, d.toLocaleString(lang === "ko" ? "ko-KR" : "en-US", { hour12: false }), lang);
      toast("ok", t("보고서를 저장했습니다: {path}", { path }));
    } catch (e) {
      toast("error", errorText(e, lang));
    }
  };

  const busy = isRunning(run);
  const total = pairing?.pairs.length ?? 0;
  const pct = total ? Math.round((run.done / total) * 100) : 0;

  return (
    <div className="flex h-full flex-col">
      <div className="flex h-11 shrink-0 items-center gap-3 px-4">
        <div className="text-[13px] font-semibold">{t("결과")}</div>
        {run.phase === "idle" ? (
          <span className="text-xs text-fg-3">{t("아직 실행하지 않았습니다")}</span>
        ) : (
          <div className="flex items-center gap-3 text-xs">
            <span className="text-fg-2">
              {t("상태:")}{" "}
              <b className={cx(busy ? "text-warn" : run.phase === "error" ? "text-bad" : live.different + live.error + live.leftOnly + live.rightOnly ? "text-bad" : "text-ok")}>
                {busy
                  ? t("비교 중")
                  : run.phase === "error"
                    ? t("오류")
                    : run.phase === "cancelled"
                      ? t("취소됨")
                      : live.different + live.error + live.leftOnly + live.rightOnly
                        ? t("차이 있음")
                        : t("모두 일치")}
              </b>
            </span>
            <span className="text-fg-2">
              {t("파일:")} <b className="tabular text-fg">{total}</b>
            </span>
            <span className="text-fg-2">
              {t("일치")} <b className="tabular text-ok">{live.same}</b> · {t("불일치")} <b className="tabular text-bad">{live.different}</b> · {t("A만")}{" "}
              <b className="tabular text-warn">{live.leftOnly}</b> · {t("B만")} <b className="tabular text-info">{live.rightOnly}</b> · {t("오류")}{" "}
              <b className="tabular text-bad">{live.error}</b>
            </span>
            {run.summary && (
              <span className="text-fg-2">
                {t("시간:")} <b className="tabular text-ok">{fmtMs(run.summary.elapsedMs)}</b>
              </span>
            )}
          </div>
        )}
        <div className="ml-auto">
          <Button size="sm" icon={<Download size={13} />} disabled={busy || run.phase !== "done"} onClick={exportReport} title={t("결과를 엑셀 보고서로 저장")}>
            {t("보고서 내보내기")}
          </Button>
        </div>
      </div>
      <div className="h-[2px] shrink-0 overflow-hidden bg-line">
        {run.phase === "scanning" && <div className="progress-indeterminate h-full w-1/4 bg-accent" />}
        {run.phase === "running" && <div className="h-full bg-accent transition-all" style={{ width: `${pct}%` }} />}
      </div>
      <SubTabs
        value={tab}
        onChange={setTab}
        items={[
          { value: "files", label: t("파일 목록"), count: total },
          { value: "warnings", label: t("경고"), count: warnings.length, tone: "warn" },
        ]}
        right={
          tab === "files" && filter !== "all" ? (
            <Button size="sm" variant="ghost" onClick={() => setFilter("all")}>
              {t("필터 해제")}
            </Button>
          ) : null
        }
      />
      <div className="min-h-0 flex-1 overflow-auto">
        {run.phase === "idle" ? (
          <EmptyState icon={<FileSpreadsheet size={34} />} title={t("두 폴더를 고르고 비교를 실행하세요")}>
            {t("A(기준)와 B(대상) 폴더에서 이름이 같은 엑셀 파일을 찾아 시트별로 비교합니다. 폴더를 탐색기에서 입력칸으로 끌어다 놓아도 됩니다.")}
            <div className="mt-3">
              <Kbd>{modKey}</Kbd> + <Kbd>Enter</Kbd> {t("실행")} · <Kbd>Esc</Kbd> {t("취소")} · <Kbd>{modKey}</Kbd> + <Kbd>,</Kbd> {t("설정")}
            </div>
          </EmptyState>
        ) : run.phase === "error" && !pairing ? (
          <EmptyState icon={<AlertTriangle size={30} className="text-bad" />} title={t("비교를 시작하지 못했습니다")}>
            <span className="selectable">{loc(run.error)}</span>
          </EmptyState>
        ) : tab === "warnings" ? (
          warnings.length ? (
            <ul className="selectable space-y-1 p-4 text-xs text-fg-2">
              {warnings.map((w, i) => (
                <li key={i} className="flex gap-2">
                  <AlertTriangle size={13} className="mt-0.5 shrink-0 text-warn" />
                  {w}
                </li>
              ))}
            </ul>
          ) : (
            <div className="p-4 text-xs text-fg-3">{t("경고가 없습니다")}</div>
          )
        ) : pairs.length === 0 ? (
          <div className="p-6 text-center text-xs text-fg-3">{busy ? t("파일을 찾는 중…") : t("표시할 파일이 없습니다")}</div>
        ) : (
          <table className="w-full table-fixed border-collapse text-[13px]">
            <thead className="sticky top-0 z-10 bg-bg text-left text-xs text-fg-2">
              <tr className="border-b border-line">
                <th className="w-[104px] px-4 py-2 font-medium">{t("상태")}</th>
                <th className="px-2 py-2 font-medium">{t("파일")}</th>
                <th className="w-[92px] px-2 py-2 text-right font-medium">{t("불일치 시트")}</th>
                <th className="w-[76px] px-2 py-2 text-right font-medium">{t("변경 행")}</th>
                <th className="w-[76px] px-2 py-2 text-right font-medium">{t("A에만")}</th>
                <th className="w-[76px] px-2 py-2 text-right font-medium">{t("B에만")}</th>
                <th className="w-[76px] px-2 py-2 text-right font-medium">{t("다른 셀")}</th>
                <th className="w-[84px] px-4 py-2 text-right font-medium">{t("소요 시간")}</th>
              </tr>
            </thead>
            <tbody>
              {pairs.map((p) => {
                const r = results[p.key];
                const st = pairStatus(p, r);
                const a = agg(r);
                const num = (n: number, tone: string) => <span className={cx("tabular", n ? tone : "text-fg-3")}>{r ? fmtNum(n) : "-"}</span>;
                return (
                  <tr key={p.key} onClick={() => openFile(p.key)} className="cursor-pointer border-b border-line hover:bg-hover">
                    <td className="px-4 py-1.5">
                      <StatusBadge status={st} />
                    </td>
                    <td className="px-2 py-1.5">
                      <div className="truncate" title={p.name}>
                        {p.name}
                      </div>
                      {r?.error && <div className="selectable truncate text-xs text-bad" title={loc(r.error)}>{loc(r.error)}</div>}
                      {r?.identicalBytes && <div className="truncate text-[11px] text-fg-3">{t("파일 내용이 바이트 단위로 같음")}</div>}
                    </td>
                    <td className="px-2 py-1.5 text-right">{r ? <span className="tabular">{a.diffSheets ? <span className="text-bad">{a.diffSheets}</span> : <span className="text-fg-3">0</span>} / {a.sheets}</span> : "-"}</td>
                    <td className="px-2 py-1.5 text-right">{num(a.modified, "text-bad")}</td>
                    <td className="px-2 py-1.5 text-right">{num(a.leftOnly, "text-warn")}</td>
                    <td className="px-2 py-1.5 text-right">{num(a.rightOnly, "text-info")}</td>
                    <td className="px-2 py-1.5 text-right">{num(a.cells, "text-bad")}</td>
                    <td className="px-4 py-1.5 text-right text-xs text-fg-2 tabular">{r ? fmtMs(r.elapsedMs) : busy && p.left && p.right ? "…" : ""}</td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        )}
      </div>
    </div>
  );
}

