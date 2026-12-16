import { FolderTree, History, Info, Settings } from "lucide-react";
import type { ReactNode } from "react";
import { useApp } from "../store";
import { cx } from "./ui";
import { useT } from "../i18n";

function RailItem({ active, icon, label, onClick }: { active: boolean; icon: ReactNode; label: string; onClick: () => void }) {
  return (
    <button
      onClick={onClick}
      className={cx(
        "flex w-full flex-col items-center gap-1 rounded-md py-2 text-[11px]",
        active ? "bg-active text-fg" : "text-fg-2 hover:bg-hover hover:text-fg",
      )}
    >
      {icon}
      {label}
    </button>
  );
}

/** Left icon rail, like Postman's Collections / Environments / History column. */
export function IconRail() {
  const rail = useApp((s) => s.rail);
  const setRail = useApp((s) => s.setRail);
  const activeTab = useApp((s) => s.activeTab);
  const openTab = useApp((s) => s.openTab);
  const { t } = useT();
  return (
    <nav className="flex w-[72px] shrink-0 flex-col gap-1 bg-panel p-1.5">
      <RailItem active={rail === "files"} icon={<FolderTree size={18} />} label={t("파일")} onClick={() => setRail("files")} />
      <RailItem active={rail === "history"} icon={<History size={18} />} label={t("기록")} onClick={() => setRail("history")} />
      <div className="mt-auto flex flex-col gap-1">
        <RailItem
          active={activeTab === "settings"}
          icon={<Settings size={18} />}
          label={t("설정")}
          onClick={() => openTab({ id: "settings", kind: "settings", title: "설정" })}
        />
        <RailItem active={activeTab === "about"} icon={<Info size={18} />} label={t("정보")} onClick={() => openTab({ id: "about", kind: "about", title: "정보" })} />
      </div>
    </nav>
  );
}
