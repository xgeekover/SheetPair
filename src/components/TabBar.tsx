import { FileSpreadsheet, FolderSync, Info, Settings, X } from "lucide-react";
import { useApp, type Tab } from "../store";
import { cx, StatusDot } from "./ui";
import { useT } from "../i18n";

function TabIcon({ tab }: { tab: Tab }) {
  const status = useApp((s) => (tab.fileKey ? s.results[tab.fileKey]?.status : undefined));
  switch (tab.kind) {
    case "compare":
      return <FolderSync size={14} className="text-brand" />;
    case "settings":
      return <Settings size={14} className="text-fg-2" />;
    case "about":
      return <Info size={14} className="text-fg-2" />;
    case "file":
      return (
        <span className="relative">
          <FileSpreadsheet size={14} className="text-ok" />
          <StatusDot status={status} className="absolute -right-1 -bottom-0.5 h-1.5 w-1.5" />
        </span>
      );
  }
}

/** Postman-style request tabs. Middle-click closes. */
export function TabBar() {
  const tabs = useApp((s) => s.tabs);
  const active = useApp((s) => s.activeTab);
  const setActive = useApp((s) => s.setActive);
  const close = useApp((s) => s.closeTab);
  const { t: tt } = useT();
  // Fixed tabs store their Korean source title; file tabs show the file name as is.
  const label = (tab: Tab) => (tab.kind === "file" ? tab.title : tt(tab.title));
  return (
    <div className="flex h-10 shrink-0 items-end overflow-x-auto border-b border-line bg-panel">
      {tabs.map((t) => (
        <div
          key={t.id}
          role="tab"
          aria-selected={t.id === active}
          onClick={() => setActive(t.id)}
          onAuxClick={(e) => e.button === 1 && close(t.id)}
          title={label(t)}
          className={cx(
            "group relative flex h-10 max-w-[240px] min-w-[120px] cursor-pointer items-center gap-2 border-r border-line px-3 text-[13px]",
            t.id === active ? "bg-bg text-fg" : "text-fg-2 hover:bg-hover",
          )}
        >
          {t.id === active && <span className="absolute top-0 right-0 left-0 h-[2px] bg-brand" />}
          <TabIcon tab={t} />
          <span className="truncate">{label(t)}</span>
          <button
            onClick={(e) => {
              e.stopPropagation();
              close(t.id);
            }}
            className={cx("ml-auto rounded p-0.5 text-fg-3 hover:bg-active hover:text-fg", t.id !== active && "opacity-0 group-hover:opacity-100")}
            aria-label={tt("탭 닫기")}
          >
            <X size={13} />
          </button>
        </div>
      ))}
    </div>
  );
}
