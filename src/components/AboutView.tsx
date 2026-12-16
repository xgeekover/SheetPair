// About: version, build info, this app's license and third-party notices (all bundled, offline).
import { useEffect, useMemo, useState } from "react";
import { ChevronDown, ChevronRight, Copy, ShieldCheck, WifiOff } from "lucide-react";
import { api, errorText } from "../api";
import { useT } from "../i18n";
import { useApp } from "../store";
import type { AppInfo, ThirdPartyNotices, ThirdPartyPackage } from "../types";
import { Button, SubTabs, TextInput, cx } from "./ui";

type Tab = "license" | "thirdParty";

export function AboutView() {
  const toast = useApp((s) => s.toast);
  const [info, setInfo] = useState<AppInfo | null>(null);
  const [notices, setNotices] = useState<ThirdPartyNotices | null>(null);
  // Keep the raw error so its text follows a language change.
  const [err, setErr] = useState<{ e: unknown } | null>(null);
  const [tab, setTab] = useState<Tab>("license");
  const { t, lang } = useT();

  useEffect(() => {
    api.appInfo().then(setInfo).catch((e) => setErr({ e }));
    api.thirdPartyLicenses().then(setNotices).catch(() => setNotices({ generatedAt: "", packages: [], texts: [] }));
  }, []);

  if (err) return <div className="p-6 text-bad">{errorText(err.e, lang)}</div>;
  if (!info) return <div className="p-6 text-fg-3">{t("불러오는 중…")}</div>;

  const rows: [string, string][] = [
    [t("버전"), info.version],
    [t("빌드"), `${info.debugBuild ? t("디버그") : t("릴리스")}${info.commit ? ` · ${info.commit}` : ""}`],
    [t("플랫폼"), `${info.os} ${info.arch}`],
    [t("대상"), info.target || "-"],
    ["Tauri", info.tauriVersion],
    ["WebView", info.webviewVersion ?? "-"],
    ["Rust", info.rustc || "-"],
    [t("식별자"), info.identifier],
  ];
  const copyInfo = async () => {
    const text = [`${info.name} ${info.version}`, ...rows.map(([k, v]) => `${k}: ${v}`)].join("\n");
    try {
      await navigator.clipboard.writeText(text);
      toast("ok", t("버전 정보를 복사했습니다"));
    } catch {
      toast("error", t("클립보드에 복사하지 못했습니다"));
    }
  };

  return (
    <div className="flex h-full flex-col overflow-hidden">
      <div className="flex items-start gap-5 border-b border-line px-6 py-5">
        <img src="/logo.png" alt="" className="h-16 w-16 rounded-xl" draggable={false} />
        <div className="min-w-0 flex-1">
          <div className="flex items-center gap-2">
            <h2 className="text-lg font-semibold">{info.name}</h2>
            <span className="tabular rounded bg-active px-1.5 py-0.5 text-xs font-semibold text-fg">v{info.version}</span>
          </div>
          <p className="mt-1 text-[13px] text-fg-2">{t("두 폴더의 엑셀 파일을 같은 이름끼리 짝지어 시트별로 비교하는 데스크탑 도구")}</p>
          <div className="mt-2 flex flex-wrap gap-2 text-xs">
            <span className="inline-flex items-center gap-1 rounded bg-ok-bg px-2 py-0.5 text-ok">
              <WifiOff size={12} /> {t("오프라인 전용 · 네트워크를 사용하지 않습니다")}
            </span>
            <span className="inline-flex items-center gap-1 rounded bg-info-bg px-2 py-0.5 text-info">
              <ShieldCheck size={12} /> {t("파일은 이 PC 안에서만 읽습니다")}
            </span>
          </div>
        </div>
        <Button size="sm" icon={<Copy size={13} />} onClick={copyInfo}>
          {t("버전 정보 복사")}
        </Button>
      </div>

      <div className="grid grid-cols-2 gap-x-8 gap-y-1 border-b border-line px-6 py-3 text-[13px] md:grid-cols-4">
        {rows.map(([k, v]) => (
          <div key={k} className="min-w-0">
            <div className="text-[11px] text-fg-3">{k}</div>
            <div className="selectable truncate font-mono text-xs text-fg" title={v}>
              {v}
            </div>
          </div>
        ))}
      </div>

      <SubTabs
        value={tab}
        onChange={setTab}
        items={[
          { value: "license", label: t("라이선스") },
          { value: "thirdParty", label: t("오픈소스 고지"), count: notices?.packages.length },
        ]}
      />
      <div className="min-h-0 flex-1 overflow-hidden">
        {tab === "license" ? (
          <pre className="selectable h-full overflow-auto px-6 py-4 font-mono text-xs leading-relaxed whitespace-pre-wrap text-fg-2">
            {info.licenseText}
          </pre>
        ) : (
          <ThirdParty notices={notices} />
        )}
      </div>
    </div>
  );
}

function ThirdParty({ notices }: { notices: ThirdPartyNotices | null }) {
  const [q, setQ] = useState("");
  const [open, setOpen] = useState<string | null>(null);
  const { t } = useT();
  const pkgs = useMemo(() => {
    const all = notices?.packages ?? [];
    const needle = q.trim().toLowerCase();
    return needle ? all.filter((p) => `${p.name} ${p.license} ${p.ecosystem}`.toLowerCase().includes(needle)) : all;
  }, [notices, q]);
  const byLicense = useMemo(() => {
    const m = new Map<string, number>();
    for (const p of notices?.packages ?? []) m.set(p.license, (m.get(p.license) ?? 0) + 1);
    return [...m.entries()].sort((a, b) => b[1] - a[1]);
  }, [notices]);

  if (!notices) return <div className="p-6 text-fg-3">{t("불러오는 중…")}</div>;
  if (notices.packages.length === 0) {
    // {cmd} is left unfilled so the command can be rendered as <code> between the two halves.
    const [before, after = ""] = t("오픈소스 고지 목록이 이 빌드에 포함되지 않았습니다. 빌드 전에 {cmd} 를 실행하세요.").split("{cmd}");
    return (
      <div className="p-6 text-[13px] text-fg-2">
        {before}
        <code className="font-mono">pnpm gen:licenses</code>
        {after}
      </div>
    );
  }

  const id = (p: ThirdPartyPackage) => `${p.ecosystem}:${p.name}@${p.version}`;
  return (
    <div className="flex h-full flex-col">
      <div className="flex flex-wrap items-center gap-2 px-6 py-3">
        <TextInput value={q} onChange={setQ} placeholder={t("패키지 또는 라이선스 검색")} className="w-64" />
        <div className="flex flex-wrap gap-1 text-[11px] text-fg-2">
          {byLicense.slice(0, 8).map(([l, n]) => (
            <button key={l} onClick={() => setQ(l)} className="rounded bg-active px-1.5 py-0.5 hover:text-fg">
              {l} <span className="tabular text-fg-3">{n}</span>
            </button>
          ))}
        </div>
        <span className="ml-auto text-[11px] text-fg-3">{t("목록 생성: {date}", { date: notices.generatedAt.slice(0, 10) })}</span>
      </div>
      <div className="min-h-0 flex-1 overflow-y-auto px-6 pb-4">
        <div className="rounded-md border border-line">
          {pkgs.map((p) => {
            const k = id(p);
            const expanded = open === k;
            const text = p.text !== undefined ? notices.texts[p.text] : undefined;
            return (
              <div key={k} className="border-b border-line last:border-b-0">
                <button
                  onClick={() => setOpen(expanded ? null : k)}
                  className="flex w-full items-center gap-2 px-3 py-1.5 text-left text-[13px] hover:bg-hover"
                >
                  {expanded ? <ChevronDown size={13} className="text-fg-3" /> : <ChevronRight size={13} className="text-fg-3" />}
                  <span className={cx("w-12 shrink-0 text-[11px] font-semibold", p.ecosystem === "cargo" ? "text-brand" : "text-info")}>
                    {p.ecosystem === "cargo" ? "Rust" : "npm"}
                  </span>
                  <span className="min-w-0 flex-1 truncate">{p.name}</span>
                  <span className="tabular w-24 shrink-0 truncate font-mono text-xs text-fg-3">{p.version}</span>
                  <span className="w-44 shrink-0 truncate text-right text-xs text-fg-2" title={p.license}>
                    {p.license}
                  </span>
                </button>
                {expanded && (
                  <div className="border-t border-line bg-sunken px-4 py-3">
                    {(p.author || p.repository) && (
                      <div className="selectable mb-2 space-y-0.5 text-xs text-fg-2">
                        {p.author && <div>{t("저작자: {author}", { author: p.author })}</div>}
                        {p.repository && <div className="font-mono">{t("저장소: {repo}", { repo: p.repository })}</div>}
                      </div>
                    )}
                    <pre className="selectable max-h-80 overflow-auto font-mono text-[11px] leading-relaxed whitespace-pre-wrap text-fg-2">
                      {text ?? t("{license} 라이선스 (패키지에 전문이 포함되어 있지 않습니다)", { license: p.license })}
                    </pre>
                  </div>
                )}
              </div>
            );
          })}
          {pkgs.length === 0 && <div className="px-3 py-4 text-center text-xs text-fg-3">{t("검색 결과가 없습니다")}</div>}
        </div>
      </div>
    </div>
  );
}
