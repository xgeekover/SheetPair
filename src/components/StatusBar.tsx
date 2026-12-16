import { useEffect, useState } from "react";
import { useApp, isRunning } from "../store";
import { fmtMs } from "../lib/format";

export function StatusBar() {
  const run = useApp((s) => s.run);
  const settings = useApp((s) => s.settings);
  const [, tick] = useState(0);
  useEffect(() => {
    if (!isRunning(run)) return;
    const t = setInterval(() => tick((n) => n + 1), 250);
    return () => clearInterval(t);
  }, [run]);
  const text = (() => {
    switch (run.phase) {
      case "idle":
        return "준비";
      case "scanning":
        return "폴더를 읽는 중…";
      case "running":
        return `비교 중 ${run.done}/${run.total} · ${fmtMs(Date.now() - run.startedAt)}`;
      case "done":
        return `완료 · ${fmtMs(run.summary?.elapsedMs ?? 0)}`;
      case "cancelled":
        return "취소됨";
      case "error":
        return `오류: ${run.error ?? ""}`;
    }
  })();
  const mode = settings?.compare.mode === "exact" ? "완전 동일" : "순서 무관";
  return (
    <footer className="flex h-7 shrink-0 items-center gap-4 border-t border-line bg-panel px-3 text-[11px] text-fg-2">
      <span className="flex items-center gap-1.5">
        <span className={`h-1.5 w-1.5 rounded-full ${isRunning(run) ? "bg-warn" : run.phase === "error" ? "bg-bad" : "bg-ok"}`} />
        {text}
      </span>
      <span className="ml-auto">기본 모드: {mode}</span>
      <span>네트워크 사용 안 함</span>
    </footer>
  );
}
