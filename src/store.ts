import { create } from "zustand";
import { api, errorText, listenRun } from "./api";
import { currentLang, tr } from "./i18n";
import type {
  AppSettings,
  CompareOptions,
  FileResult,
  HistoryEntry,
  Localized,
  PairingOptions,
  PairingResult,
  RunSummary,
  Status,
} from "./types";

export type TabKind = "compare" | "file" | "settings" | "about";
export interface Tab {
  id: string;
  kind: TabKind;
  /** Korean source text for fixed tabs (translated at render); file name for file tabs. */
  title: string;
  fileKey?: string;
}

export type RailView = "files" | "history";
export type FileFilter = "all" | "diff" | "same" | "oneSide" | "error";

export interface RunState {
  phase: "idle" | "scanning" | "running" | "done" | "cancelled" | "error";
  runId: number;
  done: number;
  total: number;
  startedAt: number;
  summary: RunSummary | null;
  /** Engine errors arrive as `{ ko, en }` so they follow a language switch. */
  error: Localized | string | null;
  /** Options the results were produced with (re-compare uses them). */
  options: CompareOptions | null;
}

export interface Toast {
  id: number;
  kind: "info" | "ok" | "error";
  text: string;
}

interface AppState {
  ready: boolean;
  settings: AppSettings | null;
  leftDir: string;
  rightDir: string;
  /** Per-run overrides, initialised from settings. */
  runCompare: CompareOptions | null;
  runPairing: PairingOptions | null;
  pairing: PairingResult | null;
  results: Record<string, FileResult>;
  run: RunState;
  tabs: Tab[];
  activeTab: string;
  rail: RailView;
  filter: FileFilter;
  query: string;
  history: HistoryEntry[];
  toasts: Toast[];
  systemDark: boolean;
  /** Selected sheet name per file tab. */
  selectedSheet: Record<string, string>;

  init: () => Promise<void>;
  setDirs: (left?: string, right?: string) => void;
  swapDirs: () => void;
  setRunCompare: (c: CompareOptions) => void;
  setRunPairing: (p: PairingOptions) => void;
  resetRunOptions: () => void;
  saveSettings: (s: AppSettings) => Promise<boolean>;
  replaceSettings: (s: AppSettings) => void;
  /** Apply and persist UI-only preferences (theme, language) at once, keeping per-run overrides. */
  applyUi: (patch: Partial<AppSettings["ui"]>) => Promise<boolean>;
  start: () => Promise<void>;
  cancel: () => Promise<void>;
  recompare: (key: string) => Promise<void>;
  openTab: (tab: Tab) => void;
  openFile: (key: string, sheet?: string) => void;
  selectSheet: (key: string, sheet: string) => void;
  closeTab: (id: string) => void;
  setActive: (id: string) => void;
  setRail: (v: RailView) => void;
  setFilter: (f: FileFilter) => void;
  setQuery: (q: string) => void;
  refreshHistory: () => Promise<void>;
  toast: (kind: Toast["kind"], text: string) => void;
  dismiss: (id: number) => void;
}

const COMPARE_TAB: Tab = { id: "compare", kind: "compare", title: "폴더 비교" };
const idleRun: RunState = {
  phase: "idle",
  runId: 0,
  done: 0,
  total: 0,
  startedAt: 0,
  summary: null,
  error: null,
  options: null,
};

let toastSeq = 0;
let runSeq = 0;
let uiSeq = 0;
const clone = <T,>(v: T): T => structuredClone(v);

export const useApp = create<AppState>((set, get) => ({
  ready: false,
  settings: null,
  leftDir: "",
  rightDir: "",
  runCompare: null,
  runPairing: null,
  pairing: null,
  results: {},
  run: idleRun,
  tabs: [COMPARE_TAB],
  activeTab: "compare",
  rail: "files",
  filter: "all",
  query: "",
  history: [],
  toasts: [],
  selectedSheet: {},
  systemDark: window.matchMedia?.("(prefers-color-scheme: dark)").matches ?? true,

  init: async () => {
    window.matchMedia?.("(prefers-color-scheme: dark)").addEventListener("change", (e) => set({ systemDark: e.matches }));
    await listenRun({
      paired: (e) => {
        if (e.runId !== get().run.runId) return;
        set((s) => ({
          pairing: e.pairing,
          run: { ...s.run, phase: "running", total: e.pairing.pairs.length },
        }));
      },
      file: (e) => {
        if (e.runId !== get().run.runId) return;
        set((s) => ({
          results: { ...s.results, [e.result.key]: e.result },
          run: { ...s.run, done: s.run.done + 1 },
        }));
      },
      done: (e) => {
        if (e.runId !== get().run.runId) return;
        const phase = e.error ? "error" : e.cancelled ? "cancelled" : "done";
        set((s) => ({ run: { ...s.run, phase, summary: e.summary, error: e.error } }));
        if (e.error) get().toast("error", e.error[currentLang()] || e.error.ko);
        else if (e.cancelled) get().toast("info", tr("비교를 취소했습니다"));
        else {
          const sm = e.summary;
          get().toast(
            sm.same === sm.files ? "ok" : "info",
            tr("비교 완료: 파일 {files}개 중 일치 {same}, 불일치 {different}, 한쪽만 {oneSide}, 오류 {errors}", {
              files: sm.files,
              same: sm.same,
              different: sm.different,
              oneSide: sm.leftOnly + sm.rightOnly,
              errors: sm.errors,
            }),
          );
          if (get().settings?.ui.openFirstDiff) {
            const first = get().pairing?.pairs.find((p) => get().results[p.key]?.status === "different");
            if (first) get().openFile(first.key);
          }
        }
        void get().refreshHistory();
      },
    });
    try {
      const [settings, history] = await Promise.all([api.loadSettings(), api.loadHistory()]);
      set({
        settings,
        history,
        runCompare: clone(settings.compare),
        runPairing: clone(settings.pairing),
        leftDir: settings.ui.rememberFolders ? settings.ui.lastLeft : "",
        rightDir: settings.ui.rememberFolders ? settings.ui.lastRight : "",
        ready: true,
      });
    } catch (e) {
      get().toast("error", tr("설정을 불러오지 못했습니다: {error}", { error: errorText(e, currentLang()) }));
      set({ ready: true });
    }
  },

  setDirs: (left, right) =>
    set((s) => ({ leftDir: left ?? s.leftDir, rightDir: right ?? s.rightDir })),
  swapDirs: () => set((s) => ({ leftDir: s.rightDir, rightDir: s.leftDir })),
  setRunCompare: (c) => set({ runCompare: c }),
  setRunPairing: (p) => set({ runPairing: p }),
  resetRunOptions: () => {
    const st = get().settings;
    if (st) set({ runCompare: clone(st.compare), runPairing: clone(st.pairing) });
  },

  saveSettings: async (s) => {
    try {
      const saved = await api.saveSettings(s);
      get().replaceSettings(saved);
      return true;
    } catch (e) {
      get().toast("error", tr("설정 저장 실패: {error}", { error: errorText(e, currentLang()) }));
      return false;
    }
  },
  /** New settings become the defaults for the next run as well. */
  replaceSettings: (saved) => set({ settings: saved, runCompare: clone(saved.compare), runPairing: clone(saved.pairing) }),

  applyUi: async (patch) => {
    const prev = get().settings;
    if (!prev) return false;
    const next: AppSettings = { ...prev, ui: { ...prev.ui, ...patch } };
    const seq = ++uiSeq;
    set({ settings: next }); // re-renders immediately: no restart needed
    try {
      const saved = await api.saveSettings(next);
      // A newer change may have been made while this one was saving; keep the newest.
      if (seq === uiSeq) set({ settings: saved });
      return true;
    } catch (e) {
      if (seq === uiSeq) set({ settings: prev });
      get().toast("error", tr("설정 저장 실패: {error}", { error: errorText(e, currentLang()) }));
      return false;
    }
  },

  start: async () => {
    const { leftDir, rightDir, runCompare, runPairing, settings, run } = get();
    if (run.phase === "running" || run.phase === "scanning") return;
    if (!leftDir.trim() || !rightDir.trim()) {
      get().toast("error", tr("기준(A) 폴더와 대상(B) 폴더를 모두 선택하세요"));
      return;
    }
    if (!runCompare || !runPairing) return;
    // Close file tabs of the previous run: their results are being replaced.
    set((s) => ({
      tabs: s.tabs.filter((t) => t.kind !== "file"),
      activeTab: s.tabs.find((t) => t.id === s.activeTab)?.kind === "file" ? "compare" : s.activeTab,
      results: {},
      pairing: null,
      selectedSheet: {},
      run: { ...idleRun, phase: "scanning", runId: ++runSeq, startedAt: Date.now(), options: clone(runCompare) },
    }));
    try {
      // runId is set before invoking: the backend may emit events before invoke resolves.
      await api.startCompare(leftDir.trim(), rightDir.trim(), runCompare, runPairing, get().run.runId);
    } catch (e) {
      set((s) => ({ run: { ...s.run, phase: "error", error: asLocalized(e) } }));
      get().toast("error", errorText(e, currentLang()));
      return;
    }
    if (settings?.ui.rememberFolders && (settings.ui.lastLeft !== leftDir || settings.ui.lastRight !== rightDir)) {
      const next = { ...settings, ui: { ...settings.ui, lastLeft: leftDir, lastRight: rightDir } };
      // Remember folders without resetting the user's per-run overrides.
      api.saveSettings(next).then((saved) => set({ settings: saved })).catch(() => undefined);
    }
  },

  cancel: async () => {
    await api.cancelCompare();
  },

  recompare: async (key) => {
    const opts = get().runCompare ?? get().run.options;
    if (!opts) return;
    try {
      const r = await api.compareOne(key, opts);
      set((s) => ({ results: { ...s.results, [key]: r } }));
      get().toast("ok", tr("{name} 다시 비교: {status}", { name: r.name, status: statusText(r.status) }));
    } catch (e) {
      get().toast("error", errorText(e, currentLang()));
    }
  },

  openTab: (tab) =>
    set((s) => ({
      tabs: s.tabs.some((t) => t.id === tab.id) ? s.tabs : [...s.tabs, tab],
      activeTab: tab.id,
    })),
  openFile: (key, sheet) => {
    const p = get().pairing?.pairs.find((x) => x.key === key);
    if (sheet) get().selectSheet(key, sheet);
    get().openTab({ id: `file:${key}`, kind: "file", title: p?.name.split("/").pop() ?? key, fileKey: key });
  },
  selectSheet: (key, sheet) => set((s) => ({ selectedSheet: { ...s.selectedSheet, [key]: sheet } })),
  closeTab: (id) =>
    set((s) => {
      const idx = s.tabs.findIndex((t) => t.id === id);
      const tabs = s.tabs.filter((t) => t.id !== id);
      if (tabs.length === 0) tabs.push(COMPARE_TAB);
      const activeTab = s.activeTab === id ? (tabs[Math.max(0, idx - 1)] ?? tabs[0]).id : s.activeTab;
      return { tabs, activeTab };
    }),
  setActive: (id) => set({ activeTab: id }),
  setRail: (rail) => set({ rail }),
  setFilter: (filter) => set({ filter }),
  setQuery: (query) => set({ query }),
  refreshHistory: async () => {
    try {
      set({ history: await api.loadHistory() });
    } catch {
      /* non-fatal */
    }
  },
  toast: (kind, text) => {
    const id = ++toastSeq;
    set((s) => ({ toasts: [...s.toasts.slice(-3), { id, kind, text }] }));
    setTimeout(() => get().dismiss(id), kind === "error" ? 8000 : 4500);
  },
  dismiss: (id) => set((s) => ({ toasts: s.toasts.filter((t) => t.id !== id) })),
}));

const STATUS_TEXT: Record<Status, string> = {
  same: "일치",
  different: "불일치",
  leftOnly: "A에만 있음",
  rightOnly: "B에만 있음",
  error: "오류",
};

/** Status label in the current language. Components should call it during render (useT re-renders them). */
export function statusText(s: Status): string {
  return tr(STATUS_TEXT[s]);
}

function asLocalized(e: unknown): Localized | string {
  if (e && typeof e === "object" && "ko" in e && "en" in e) return e as Localized;
  return errorText(e);
}

export function matchesFilter(status: Status | undefined, f: FileFilter): boolean {
  if (f === "all") return true;
  if (!status) return false;
  if (f === "diff") return status === "different";
  if (f === "same") return status === "same";
  if (f === "oneSide") return status === "leftOnly" || status === "rightOnly";
  return status === "error";
}

/** Status of a pair before its result arrives. */
export function pairStatus(p: { left: unknown; right: unknown }, r?: FileResult): Status | undefined {
  if (r) return r.status;
  if (!p.left) return "rightOnly";
  if (!p.right) return "leftOnly";
  return undefined;
}

export const isRunning = (r: RunState) => r.phase === "running" || r.phase === "scanning";
