import { useEffect } from "react";
import { CheckCircle2, Info, X, XCircle } from "lucide-react";
import { useApp } from "./store";
import { TitleBar } from "./components/TitleBar";
import { IconRail } from "./components/IconRail";
import { Sidebar } from "./components/Sidebar";
import { TabBar } from "./components/TabBar";
import { StatusBar } from "./components/StatusBar";
import { CompareView } from "./components/CompareView";
import { FileView } from "./components/FileView";
import { SettingsView } from "./components/SettingsView";
import { AboutView } from "./components/AboutView";
import { cx } from "./components/ui";
import { useT } from "./i18n";

export default function App() {
  const ready = useApp((s) => s.ready);
  const theme = useApp((s) => s.settings?.ui.theme ?? "system");
  const systemDark = useApp((s) => s.systemDark);
  const tabs = useApp((s) => s.tabs);
  const activeTab = useApp((s) => s.activeTab);
  const { t, lang } = useT();

  useEffect(() => {
    void useApp.getState().init();
  }, []);

  useEffect(() => {
    document.documentElement.lang = lang;
  }, [lang]);

  useEffect(() => {
    const eff = theme === "system" ? (systemDark ? "dark" : "light") : theme;
    document.documentElement.dataset.theme = eff;
  }, [theme, systemDark]);

  // Global shortcuts (Postman-like): Ctrl/⌘+Enter run, Ctrl/⌘+, settings, Ctrl/⌘+W close tab.
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const mod = e.ctrlKey || e.metaKey;
      const s = useApp.getState();
      if (mod && e.key === "Enter") {
        e.preventDefault();
        s.setActive("compare");
        if (!s.tabs.some((t) => t.id === "compare")) s.openTab({ id: "compare", kind: "compare", title: "폴더 비교" });
        void s.start();
      } else if (mod && e.key === ",") {
        e.preventDefault();
        s.openTab({ id: "settings", kind: "settings", title: "설정" });
      } else if (mod && (e.key === "w" || e.key === "W")) {
        e.preventDefault();
        s.closeTab(s.activeTab);
      } else if (e.key === "Escape" && (s.run.phase === "running" || s.run.phase === "scanning")) {
        void s.cancel();
      }
    };
    window.addEventListener("keydown", onKey);
    // Block the WebView's default context menu / reload in release builds.
    const onCtx = (e: MouseEvent) => {
      if (!(e.target as HTMLElement).closest("input, textarea, .selectable")) e.preventDefault();
    };
    window.addEventListener("contextmenu", onCtx);
    return () => {
      window.removeEventListener("keydown", onKey);
      window.removeEventListener("contextmenu", onCtx);
    };
  }, []);

  const active = tabs.find((t) => t.id === activeTab) ?? tabs[0];

  return (
    <div className="flex h-full flex-col bg-bg text-fg">
      <TitleBar />
      <div className="flex min-h-0 flex-1">
        <IconRail />
        <Sidebar />
        <main className="flex min-w-0 flex-1 flex-col border-l border-line">
          <TabBar />
          <div className="min-h-0 flex-1">
            {!ready ? (
              <div className="flex h-full items-center justify-center text-fg-3">{t("불러오는 중…")}</div>
            ) : active.kind === "compare" ? (
              <CompareView />
            ) : active.kind === "file" && active.fileKey ? (
              <FileView key={active.fileKey} fileKey={active.fileKey} />
            ) : active.kind === "settings" ? (
              <SettingsView />
            ) : (
              <AboutView />
            )}
          </div>
        </main>
      </div>
      <StatusBar />
      <Toasts />
    </div>
  );
}

function Toasts() {
  const toasts = useApp((s) => s.toasts);
  const dismiss = useApp((s) => s.dismiss);
  const { t: tt } = useT();
  return (
    <div className="pointer-events-none fixed right-4 bottom-10 z-50 flex w-[380px] flex-col gap-2">
      {toasts.map((t) => (
        <div
          key={t.id}
          className={cx(
            "pointer-events-auto flex items-start gap-2 rounded-lg border bg-panel px-3 py-2.5 text-[13px] shadow-xl",
            t.kind === "error" ? "border-bad/40" : t.kind === "ok" ? "border-ok/40" : "border-line-strong",
          )}
        >
          {t.kind === "error" ? (
            <XCircle size={16} className="mt-0.5 shrink-0 text-bad" />
          ) : t.kind === "ok" ? (
            <CheckCircle2 size={16} className="mt-0.5 shrink-0 text-ok" />
          ) : (
            <Info size={16} className="mt-0.5 shrink-0 text-info" />
          )}
          <div className="selectable min-w-0 flex-1 leading-snug break-words">{t.text}</div>
          <button className="text-fg-3 hover:text-fg" onClick={() => dismiss(t.id)} aria-label={tt("닫기")}>
            <X size={14} />
          </button>
        </div>
      ))}
    </div>
  );
}
