// Thin typed wrapper over Tauri commands and events.
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  AppInfo,
  AppSettings,
  CompareOptions,
  FileResult,
  HistoryEntry,
  Localized,
  PairingOptions,
  PairingResult,
  RunSummary,
  ThirdPartyNotices,
} from "./types";

export const api = {
  loadSettings: () => invoke<AppSettings>("load_settings"),
  saveSettings: (settings: AppSettings) => invoke<AppSettings>("save_settings", { settings }),
  resetSettings: () => invoke<AppSettings>("reset_settings"),
  exportSettings: (path: string) => invoke<void>("export_settings", { path }),
  importSettings: (path: string) => invoke<AppSettings>("import_settings", { path }),
  loadHistory: () => invoke<HistoryEntry[]>("load_history"),
  clearHistory: () => invoke<void>("clear_history"),
  scanFolders: (left: string, right: string, pairing: PairingOptions) =>
    invoke<PairingResult>("scan_folders", { left, right, pairing }),
  startCompare: (left: string, right: string, options: CompareOptions, pairing: PairingOptions, runId: number) =>
    invoke<number>("start_compare", { left, right, options, pairing, runId }),
  cancelCompare: () => invoke<void>("cancel_compare"),
  compareOne: (key: string, options: CompareOptions) => invoke<FileResult>("compare_one", { key, options }),
  exportReport: (path: string, generatedAt: string, lang: "ko" | "en") =>
    invoke<void>("export_report", { path, generatedAt, lang }),
  openFile: (path: string) => invoke<void>("open_file", { path }),
  revealFile: (path: string) => invoke<void>("reveal_file", { path }),
  appInfo: () => invoke<AppInfo>("app_info"),
  thirdPartyLicenses: async () => JSON.parse(await invoke<string>("third_party_licenses")) as ThirdPartyNotices,
};

export interface PairedEvent {
  runId: number;
  pairing: PairingResult;
}
export interface FileEvent {
  runId: number;
  result: FileResult;
}
export interface DoneEvent {
  runId: number;
  summary: RunSummary;
  cancelled: boolean;
  error: Localized | null;
}

export async function listenRun(handlers: {
  paired: (e: PairedEvent) => void;
  file: (e: FileEvent) => void;
  done: (e: DoneEvent) => void;
}): Promise<UnlistenFn> {
  const un = await Promise.all([
    listen<PairedEvent>("compare://paired", (e) => handlers.paired(e.payload)),
    listen<FileEvent>("compare://file", (e) => handlers.file(e.payload)),
    listen<DoneEvent>("compare://done", (e) => handlers.done(e.payload)),
  ]);
  return () => un.forEach((u) => u());
}

/** Error text for display. Backend errors arrive as `{ ko, en }`. */
export function errorText(e: unknown, lang: "ko" | "en" = "ko"): string {
  if (typeof e === "string") return e;
  if (e && typeof e === "object" && "ko" in e && "en" in e) {
    const l = e as Localized;
    return l[lang] || l.ko;
  }
  if (e instanceof Error) return e.message;
  try {
    return JSON.stringify(e);
  } catch {
    return String(e);
  }
}
