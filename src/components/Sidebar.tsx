import { useMemo, useState } from "react";
import { ChevronRight, FileSpreadsheet, FolderOpen, History, Search, Trash2 } from "lucide-react";
import { api, errorText } from "../api";
import { matchesFilter, pairStatus, useApp, type FileFilter } from "../store";
import type { FileResult, HistoryEntry } from "../types";
import { baseName, fmtDateTime, fmtMs } from "../lib/format";
import { cx, EmptyState, IconButton, StatusDot } from "./ui";
import { useT } from "../i18n";

export function Sidebar() {
  const rail = useApp((s) => s.rail);
  return (
    <aside className="flex w-[300px] shrink-0 flex-col border-l border-line bg-panel">
      {rail === "files" ? <FilesPanel /> : <HistoryPanel />}
    </aside>
  );
}

function sheetDiffCount(r?: FileResult) {
  return r ? r.sheets.filter((s) => s.status !== "same").length : 0;
}

function FilesPanel() {
  const { t } = useT();
  const pairing = useApp((s) => s.pairing);
  const results = useApp((s) => s.results);
  const filter = useApp((s) => s.filter);
  const setFilter = useApp((s) => s.setFilter);
  const query = useApp((s) => s.query);
  const setQuery = useApp((s) => s.setQuery);
  const hideSame = useApp((s) => s.settings?.ui.hideSameFiles ?? false);
  const activeTab = useApp((s) => s.activeTab);
  const openFile = useApp((s) => s.openFile);
  const selectedSheet = useApp((s) => s.selectedSheet);
  const [expanded, setExpanded] = useState<Record<string, boolean>>({});

  const pairs = pairing?.pairs ?? [];
  const counts = useMemo(() => {
    const c: Record<FileFilter, number> = { all: pairs.length, diff: 0, same: 0, oneSide: 0, error: 0 };
    for (const p of pairs) {
      const st = pairStatus(p, results[p.key]);
      (["diff", "same", "oneSide", "error"] as FileFilter[]).forEach((f) => matchesFilter(st, f) && c[f]++);
    }
    return c;
  }, [pairs, results]);

  const q = query.trim().toLowerCase();
  const visible = pairs.filter((p) => {
    const st = pairStatus(p, results[p.key]);
    if (filter === "all" && hideSame && st === "same") return false;
    return matchesFilter(st, filter) && (!q || p.name.toLowerCase().includes(q));
  });

  const chips: { f: FileFilter; label: string; tone: string }[] = [
    { f: "all", label: t("전체"), tone: "" },
    { f: "diff", label: t("불일치"), tone: "text-bad" },
    { f: "same", label: t("일치"), tone: "text-ok" },
    { f: "oneSide", label: t("한쪽만"), tone: "text-warn" },
    { f: "error", label: t("오류"), tone: "text-bad" },
  ];

  return (
    <>
      <div className="flex h-10 items-center justify-between border-b border-line px-3">
        <div className="text-[13px] font-semibold">{t("파일")}</div>
        <div className="text-[11px] text-fg-3">{pairs.length ? t("{n}개 짝", { n: pairs.length }) : ""}</div>
      </div>
      <div className="space-y-2 border-b border-line p-2.5">
        <div className="relative">
          <Search size={13} className="absolute top-1/2 left-2 -translate-y-1/2 text-fg-3" />
          <input
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder={t("파일 이름 검색")}
            spellCheck={false}
            className="h-7 w-full rounded-md border border-line-strong bg-sunken pr-2 pl-7 text-xs text-fg placeholder:text-fg-3 focus:border-accent focus:outline-none"
          />
        </div>
        <div className="flex flex-wrap gap-1">
          {chips.map((c) => (
            <button
              key={c.f}
              onClick={() => setFilter(c.f)}
              className={cx(
                "rounded-full border px-2 py-0.5 text-[11px]",
                filter === c.f ? "border-accent bg-info-bg text-fg" : "border-line-strong text-fg-2 hover:bg-hover",
              )}
            >
              {c.label} <span className={cx("tabular", counts[c.f] > 0 && c.tone)}>{counts[c.f]}</span>
            </button>
          ))}
        </div>
        {filter === "all" && hideSame && counts.same > 0 && <div className="text-[11px] text-fg-3">{t("일치 파일 {n}개 숨김 (설정에서 변경)", { n: counts.same })}</div>}
      </div>
      <div className="min-h-0 flex-1 overflow-y-auto py-1">
        {pairs.length === 0 ? (
          <EmptyState icon={<FolderOpen size={28} />} title={t("아직 비교한 폴더가 없습니다")}>
            {t("오른쪽에서 기준(A)·대상(B) 폴더를 고르고 비교를 실행하면 같은 이름의 파일 목록이 여기에 나타납니다.")}
          </EmptyState>
        ) : visible.length === 0 ? (
          <div className="p-4 text-center text-xs text-fg-3">{t("조건에 맞는 파일이 없습니다")}</div>
        ) : (
          visible.map((p) => {
            const r = results[p.key];
            const st = pairStatus(p, r);
            const isOpen = expanded[p.key];
            const isActive = activeTab === `file:${p.key}`;
            const nDiff = sheetDiffCount(r);
            return (
              <div key={p.key}>
                <div
                  onClick={() => openFile(p.key)}
                  className={cx(
                    "group flex h-8 cursor-pointer items-center gap-1.5 pr-2 pl-1 text-[13px]",
                    isActive ? "bg-active" : "hover:bg-hover",
                  )}
                  title={p.name}
                >
                  <button
                    className={cx("rounded p-0.5 text-fg-3 hover:text-fg", !(r && r.sheets.length) && "invisible")}
                    onClick={(e) => {
                      e.stopPropagation();
                      setExpanded((x) => ({ ...x, [p.key]: !x[p.key] }));
                    }}
                    aria-label={t("시트 펼치기")}
                  >
                    <ChevronRight size={13} className={cx("transition-transform", isOpen && "rotate-90")} />
                  </button>
                  <StatusDot status={st} />
                  <FileSpreadsheet size={14} className="shrink-0 text-fg-3" />
                  <span className="min-w-0 flex-1 truncate">{p.name}</span>
                  <span className="shrink-0 text-[11px] text-fg-3">
                    {st === "leftOnly" ? t("A만") : st === "rightOnly" ? t("B만") : st === "error" ? t("오류") : !r ? "…" : nDiff ? t("{n}시트", { n: nDiff }) : ""}
                  </span>
                </div>
                {isOpen &&
                  r?.sheets.map((s) => (
                    <div
                      key={s.name + (s.rightName ?? "")}
                      onClick={() => openFile(p.key, s.name)}
                      className={cx(
                        "flex h-7 cursor-pointer items-center gap-2 pr-2 pl-9 text-xs text-fg-2 hover:bg-hover",
                        isActive && selectedSheet[p.key] === s.name && "text-fg",
                      )}
                    >
                      <StatusDot status={s.status} className="h-1.5 w-1.5" />
                      <span className="truncate">{s.name}</span>
                      {s.status === "different" && (
                        <span className="ml-auto tabular text-[11px] text-bad">
                          {t("{n}행", { n: (s.stats.modifiedRows + s.stats.leftOnlyRows + s.stats.rightOnlyRows).toLocaleString() })}
                        </span>
                      )}
                    </div>
                  ))}
              </div>
            );
          })
        )}
      </div>
    </>
  );
}

function HistoryPanel() {
  const { t, lang } = useT();
  const history = useApp((s) => s.history);
  const refresh = useApp((s) => s.refreshHistory);
  const toast = useApp((s) => s.toast);
  const apply = (h: HistoryEntry, run: boolean) => {
    const s = useApp.getState();
    s.setDirs(h.leftRoot, h.rightRoot);
    if (s.runCompare) s.setRunCompare({ ...s.runCompare, mode: h.mode });
    s.setActive("compare");
    if (!s.tabs.some((t) => t.id === "compare")) s.openTab({ id: "compare", kind: "compare", title: "폴더 비교" });
    if (run) void s.start();
  };
  return (
    <>
      <div className="flex h-10 items-center justify-between border-b border-line px-3">
        <div className="text-[13px] font-semibold">{t("실행 기록")}</div>
        <IconButton
          title={t("기록 모두 지우기")}
          disabled={!history.length}
          onClick={async () => {
            try {
              await api.clearHistory();
              await refresh();
            } catch (e) {
              toast("error", errorText(e, lang));
            }
          }}
        >
          <Trash2 size={14} />
        </IconButton>
      </div>
      <div className="min-h-0 flex-1 overflow-y-auto">
        {history.length === 0 ? (
          <EmptyState icon={<History size={28} />} title={t("실행 기록이 없습니다")}>
            {t("비교를 실행하면 폴더와 결과 요약이 여기에 남습니다. 클릭하면 같은 폴더로 다시 채우고, 더블클릭하면 바로 비교합니다.")}
          </EmptyState>
        ) : (
          history.map((h) => {
            const sm = h.summary;
            const total = Math.max(1, sm.files);
            return (
              <button
                key={h.id}
                onClick={() => apply(h, false)}
                onDoubleClick={() => apply(h, true)}
                className="block w-full border-b border-line px-3 py-2.5 text-left hover:bg-hover"
                title={`A: ${h.leftRoot}\nB: ${h.rightRoot}`}
              >
                <div className="flex items-center gap-2 text-[11px] text-fg-3">
                  <span>{fmtDateTime(h.atMs)}</span>
                  <span className={cx("ml-auto rounded px-1 font-semibold", h.mode === "exact" ? "bg-warn-bg text-warn" : "bg-ok-bg text-ok")}>
                    {h.mode === "exact" ? t("완전 동일") : t("순서 무관")}
                  </span>
                </div>
                <div className="mt-1 truncate text-[13px]">
                  {baseName(h.leftRoot)} <span className="text-fg-3">↔</span> {baseName(h.rightRoot)}
                </div>
                <div className="mt-1.5 flex h-1.5 overflow-hidden rounded-full bg-active">
                  <span className="bg-ok" style={{ width: `${(sm.same / total) * 100}%` }} />
                  <span className="bg-bad" style={{ width: `${((sm.different + sm.errors) / total) * 100}%` }} />
                  <span className="bg-warn" style={{ width: `${((sm.leftOnly + sm.rightOnly) / total) * 100}%` }} />
                </div>
                <div className="mt-1 text-[11px] text-fg-2">
                  {t("파일 {n}", { n: sm.files })} · {t("일치 {n}", { n: sm.same })} · {t("불일치 {n}", { n: sm.different })} · {t("한쪽만 {n}", { n: sm.leftOnly + sm.rightOnly })}
                  {sm.errors ? ` · ${t("오류 {n}", { n: sm.errors })}` : ""} · {fmtMs(sm.elapsedMs)}
                </div>
              </button>
            );
          })
        )}
      </div>
    </>
  );
}
