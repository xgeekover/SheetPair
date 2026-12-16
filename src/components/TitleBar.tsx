import { HelpCircle, Settings, WifiOff } from "lucide-react";
import { useApp } from "../store";
import { IconButton } from "./ui";
import { modKey } from "../lib/format";
import { useT } from "../i18n";

export function TitleBar() {
  const openTab = useApp((s) => s.openTab);
  const { t } = useT();
  return (
    <header className="flex h-11 shrink-0 items-center gap-3 border-b border-line bg-panel px-3">
      <img src="/logo.png" alt="" className="h-6 w-6 rounded-md" draggable={false} />
      <div className="text-[14px] font-semibold tracking-tight">SheetPair</div>
      <span className="rounded bg-active px-1.5 py-0.5 text-[11px] text-fg-2">{t("엑셀 폴더 비교")}</span>
      <div className="ml-auto flex items-center gap-1">
        <span className="mr-2 inline-flex items-center gap-1 rounded-full border border-line-strong px-2 py-0.5 text-[11px] text-fg-2" title={t("이 프로그램은 네트워크를 사용하지 않습니다")}>
          <WifiOff size={12} /> {t("오프라인")}
        </span>
        <IconButton title={t("설정 ({shortcut})", { shortcut: `${modKey}+,` })} onClick={() => openTab({ id: "settings", kind: "settings", title: "설정" })}>
          <Settings size={16} />
        </IconButton>
        <IconButton title={t("정보 (버전·라이선스)")} onClick={() => openTab({ id: "about", kind: "about", title: "정보" })}>
          <HelpCircle size={16} />
        </IconButton>
      </div>
    </header>
  );
}
