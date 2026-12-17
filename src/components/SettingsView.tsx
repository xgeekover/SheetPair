// Settings page: section nav on the left, a draft that is saved explicitly.
// Theme and language are the exception: they apply and persist the moment they change.
import { useEffect, useMemo, useState, type ReactNode } from "react";
import { ask, open, save } from "@tauri-apps/plugin-dialog";
import { Database, FileLock2, Gauge, ListChecks, Settings2, SlidersHorizontal, FolderSearch } from "lucide-react";
import { api, errorText } from "../api";
import { useApp } from "../store";
import { useT, type TFn } from "../i18n";
import type { AppSettings, LangSetting, ThemeSetting } from "../types";
import { CompareRulesForm, NormalizeForm, PairingForm } from "./OptionForms";
import { Button, Field, NumberInput, Select, Toggle, cx } from "./ui";

type Section = "general" | "rules" | "normalize" | "pairing" | "reading" | "performance" | "data";

const sections = (t: TFn): { id: Section; label: string; icon: ReactNode; desc: string }[] => [
  { id: "general", label: t("일반"), icon: <Settings2 size={15} />, desc: t("화면 테마, 언어와 작업 편의 기능") },
  { id: "rules", label: t("비교 규칙"), icon: <ListChecks size={15} />, desc: t("새 비교의 기본 모드, 헤더, 키·제외 컬럼, 중복 행 처리") },
  { id: "normalize", label: t("값 정규화"), icon: <SlidersHorizontal size={15} />, desc: t("비교 전에 셀 값을 어떻게 맞출지 정합니다") },
  { id: "pairing", label: t("파일 매칭"), icon: <FolderSearch size={15} />, desc: t("두 폴더의 파일을 어떤 규칙으로 짝지을지 정합니다") },
  { id: "reading", label: t("파일 읽기"), icon: <FileLock2 size={15} />, desc: t("파일을 SheetPair가 직접 읽을지, 설치된 Microsoft Excel로 읽을지 정합니다") },
  { id: "performance", label: t("성능"), icon: <Gauge size={15} />, desc: t("병렬 처리와 결과 표시 한도") },
  { id: "data", label: t("데이터"), icon: <Database size={15} />, desc: t("설정 파일 내보내기·가져오기, 초기화, 기록 삭제") },
];

export function SettingsView() {
  const settings = useApp((s) => s.settings);
  const saveSettings = useApp((s) => s.saveSettings);
  const replaceSettings = useApp((s) => s.replaceSettings);
  const toast = useApp((s) => s.toast);
  const refreshHistory = useApp((s) => s.refreshHistory);
  const applyUi = useApp((s) => s.applyUi);
  const [section, setSection] = useState<Section>("general");
  const [draft, setDraft] = useState<AppSettings | null>(settings ? structuredClone(settings) : null);
  const [configDir, setConfigDir] = useState<string | null>(null);
  const [excelReader, setExcelReader] = useState(false);
  const { t, lang } = useT();

  // Pick up settings changed elsewhere (import, reset) when nothing is pending here.
  // lastLeft/lastRight are written by each run, not by this page, so they never count as edits.
  const withFolders = (d: AppSettings, from: AppSettings): AppSettings => ({
    ...d,
    ui: { ...d.ui, lastLeft: from.ui.lastLeft, lastRight: from.ui.lastRight },
  });
  const dirty = useMemo(
    () => !!draft && !!settings && JSON.stringify(withFolders(draft, settings)) !== JSON.stringify(settings),
    [draft, settings],
  );
  useEffect(() => {
    if (settings && !dirty) setDraft(structuredClone(settings));
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [settings]);
  useEffect(() => {
    api
      .appInfo()
      .then((i) => {
        setConfigDir(i.configDir);
        setExcelReader(i.excelReader);
      })
      .catch(() => undefined);
  }, []);

  if (!draft || !settings) return <div className="p-6 text-fg-3">{t("설정을 불러오지 못했습니다.")}</div>;

  const doSave = async () => {
    if (await saveSettings(withFolders(draft, settings))) toast("ok", t("설정을 저장했습니다. 다음 비교부터 적용됩니다."));
  };
  // Theme and language skip the draft: persist just that field on top of the saved
  // settings, and mirror it into the draft so it never shows as an unsaved change.
  // applyUi (not saveSettings) keeps the user's per-run option overrides.
  const applyNow = async (patch: { theme?: ThemeSetting; language?: LangSetting }) => {
    setDraft((d) => (d ? { ...d, ui: { ...d.ui, ...patch } } : d));
    if (!(await applyUi(patch))) {
      const cur = useApp.getState().settings;
      if (cur) setDraft((d) => (d ? { ...d, ui: { ...d.ui, theme: cur.ui.theme, language: cur.ui.language } } : d));
    }
  };
  const set = (next: AppSettings) => setDraft(next);
  const SECTIONS = sections(t);
  const cur = SECTIONS.find((s) => s.id === section)!;

  return (
    <div className="flex h-full">
      <nav className="w-52 shrink-0 border-r border-line bg-panel p-2">
        <div className="px-2 pt-1 pb-2 text-[11px] font-semibold tracking-wide text-fg-3">{t("설정")}</div>
        {SECTIONS.map((s) => (
          <button
            key={s.id}
            onClick={() => setSection(s.id)}
            className={cx(
              "flex w-full items-center gap-2 rounded-md px-2.5 py-1.5 text-left text-[13px]",
              section === s.id ? "bg-active text-fg" : "text-fg-2 hover:bg-hover hover:text-fg",
            )}
          >
            {s.icon}
            {s.label}
          </button>
        ))}
      </nav>

      <div className="flex min-w-0 flex-1 flex-col">
        <div className="flex items-center gap-3 border-b border-line px-6 py-3">
          <div className="min-w-0">
            <h2 className="text-[15px] font-semibold">{cur.label}</h2>
            <p className="text-xs text-fg-2">{cur.desc}</p>
          </div>
          <div className="ml-auto flex items-center gap-2">
            {dirty && <span className="text-xs text-warn">{t("저장하지 않은 변경 사항이 있습니다")}</span>}
            <Button size="sm" variant="ghost" disabled={!dirty} onClick={() => setDraft(structuredClone(settings))}>
              {t("되돌리기")}
            </Button>
            <Button size="sm" variant="primary" disabled={!dirty} onClick={doSave}>
              {t("저장")}
            </Button>
          </div>
        </div>

        <div className="min-h-0 flex-1 overflow-y-auto px-6 py-2">
          <div className="max-w-3xl">
            {section === "general" && (
              <>
                <Field label={t("테마")} hint={t("시스템을 고르면 운영체제의 다크/라이트 설정을 따릅니다. 변경 즉시 적용됩니다.")}>
                  <Select
                    value={draft.ui.theme}
                    onChange={(theme) => void applyNow({ theme })}
                    options={[
                      { value: "system", label: t("시스템 설정 따르기") },
                      { value: "dark", label: t("다크") },
                      { value: "light", label: t("라이트") },
                    ]}
                  />
                </Field>
                <Field label={t("언어")} hint={t("시스템을 고르면 운영체제의 언어 설정을 따릅니다. 변경 즉시 적용됩니다.")}>
                  <Select
                    value={draft.ui.language ?? "system"}
                    onChange={(language) => void applyNow({ language })}
                    options={[
                      { value: "system", label: t("시스템 설정 따르기") },
                      // Each language is named in itself, so it stays readable whatever is active.
                      { value: "ko", label: "한국어" },
                      { value: "en", label: "English" },
                    ]}
                  />
                </Field>
                <Field label={t("마지막 폴더 기억")} hint={t("앱을 다시 열 때 마지막으로 비교한 A, B 폴더를 채워 둡니다.")}>
                  <Toggle checked={draft.ui.rememberFolders} onChange={(x) => set({ ...draft, ui: { ...draft.ui, rememberFolders: x } })} />
                </Field>
                <Field label={t("일치한 파일 숨기기")} hint={t("왼쪽 파일 목록에서 일치한 파일을 숨겨 다른 파일만 봅니다.")}>
                  <Toggle checked={draft.ui.hideSameFiles} onChange={(x) => set({ ...draft, ui: { ...draft.ui, hideSameFiles: x } })} />
                </Field>
                <Field label={t("비교 후 첫 불일치 파일 열기")} hint={t("비교가 끝나면 처음으로 다른 파일의 상세 탭을 바로 엽니다.")}>
                  <Toggle checked={draft.ui.openFirstDiff} onChange={(x) => set({ ...draft, ui: { ...draft.ui, openFirstDiff: x } })} />
                </Field>
                <Field label={t("앞뒤 공백 표시")} hint={t("상세 화면에서 셀 값 앞뒤의 공백을 · 로 보여줍니다.")}>
                  <Toggle checked={draft.ui.showWhitespace} onChange={(x) => set({ ...draft, ui: { ...draft.ui, showWhitespace: x } })} />
                </Field>
                <Field label={t("기록 보관 개수")} hint={t("왼쪽 기록 목록에 남길 최근 비교 수입니다.")}>
                  <NumberInput
                    value={draft.ui.historyLimit}
                    min={0}
                    max={500}
                    onChange={(n) => set({ ...draft, ui: { ...draft.ui, historyLimit: n } })}
                  />
                </Field>
              </>
            )}

            {section === "rules" && <CompareRulesForm value={draft.compare} onChange={(compare) => set({ ...draft, compare })} />}

            {section === "normalize" && (
              <NormalizeForm
                value={draft.compare.normalize}
                onChange={(normalize) => set({ ...draft, compare: { ...draft.compare, normalize } })}
              />
            )}

            {section === "pairing" && <PairingForm value={draft.pairing} onChange={(pairing) => set({ ...draft, pairing })} />}

            {section === "reading" && (
              <>
                <Field
                  label={t("Microsoft Excel로 파일 읽기")}
                  hint={
                    excelReader
                      ? t("회사 DRM으로 암호화되어 엑셀에서만 열리는 파일을 비교할 때 켭니다. 보이지 않는 엑셀이 파일을 읽기 전용으로 열고 셀 값만 가져옵니다.")
                      : t("이 기능은 Excel이 설치된 Windows에서만 쓸 수 있습니다.")
                  }
                >
                  <Toggle
                    checked={draft.compare.readEngine === "excel"}
                    disabled={!excelReader && draft.compare.readEngine !== "excel"}
                    onChange={(x) => set({ ...draft, compare: { ...draft.compare, readEngine: x ? "excel" : "builtin" } })}
                  />
                </Field>
                <div className="mt-3 rounded-md border border-line bg-panel px-4 py-3 text-xs leading-relaxed text-fg-2">
                  <div className="mb-1 font-medium text-fg">{t("켜기 전에 알아 둘 점")}</div>
                  <ul className="list-disc space-y-1 pl-4">
                    <li>{t("DRM 프로그램에 로그인한 상태여야 합니다. DRM이 엑셀 자동화를 막으면 그 파일은 오류로 표시됩니다.")}</li>
                    <li>{t("엑셀은 한 번에 한 파일씩 읽기 때문에 직접 읽을 때보다 느립니다.")}</li>
                    <li>{t("보고서도 엑셀로 저장합니다. 회사 DRM 정책이 보고서에 적용되는지는 그 정책에 따라 다릅니다.")}</li>
                    <li>{t("SheetPair가 따로 띄운 엑셀만 쓰고 비교가 끝나면 닫습니다. 열어 둔 엑셀 창에는 영향이 없습니다.")}</li>
                    <li>{t("회사 PC에서 쓰기 전에 사내 보안 규정에 맞는지 확인해 주세요.")}</li>
                  </ul>
                </div>
              </>
            )}

            {section === "performance" && (
              <>
                <Field label={t("동시에 비교할 파일 수")} hint={t("0이면 CPU 코어 수에 맞춰 자동으로 정합니다 (최대 8). 메모리가 부족하면 줄이세요.")}>
                  <NumberInput
                    value={draft.performance.parallelism}
                    min={0}
                    max={64}
                    onChange={(n) => set({ ...draft, performance: { parallelism: n } })}
                  />
                </Field>
                <Field label={t("바이트가 같은 파일은 바로 일치 처리")} hint={t("두 파일 내용이 완전히 같으면 시트를 읽지 않고 일치로 판정해 시간을 줄입니다.")}>
                  <Toggle
                    checked={draft.compare.fastPathIdenticalBytes}
                    onChange={(x) => set({ ...draft, compare: { ...draft.compare, fastPathIdenticalBytes: x } })}
                  />
                </Field>
                <Field label={t("시트 이름 대소문자 무시")} hint={t("Sheet1 과 SHEET1 을 같은 시트로 짝짓습니다.")}>
                  <Toggle
                    checked={draft.compare.sheetNameCaseInsensitive}
                    onChange={(x) => set({ ...draft, compare: { ...draft.compare, sheetNameCaseInsensitive: x } })}
                  />
                </Field>
                <Field
                  label={t("시트당 상세 표시 한도")}
                  hint={t("화면과 보고서에 보여줄 변경·추가 행의 최대 개수입니다. 건수 통계는 한도와 관계없이 전체를 셉니다.")}
                >
                  <NumberInput
                    value={draft.compare.maxDiffsPerSheet}
                    min={10}
                    max={100000}
                    step={100}
                    onChange={(n) => set({ ...draft, compare: { ...draft.compare, maxDiffsPerSheet: n } })}
                  />
                </Field>
              </>
            )}

            {section === "data" && (
              <>
                <Field label={t("설정 저장 위치")} hint={t("설정(settings.json)과 기록(history.json)이 저장되는 폴더입니다.")}>
                  <span className="selectable font-mono text-xs text-fg-2">{configDir ?? "-"}</span>
                </Field>
                <Field label={t("설정 내보내기")} hint={t("현재 저장된 설정을 JSON 파일로 저장합니다. 다른 PC에 같은 규칙을 옮길 때 씁니다.")}>
                  <Button
                    size="sm"
                    onClick={async () => {
                      const path = await save({ defaultPath: "sheetpair-settings.json", filters: [{ name: "JSON", extensions: ["json"] }] });
                      if (!path) return;
                      try {
                        await api.exportSettings(path);
                        toast("ok", t("설정을 내보냈습니다"));
                      } catch (e) {
                        toast("error", errorText(e, lang));
                      }
                    }}
                  >
                    {t("내보내기")}
                  </Button>
                </Field>
                <Field label={t("설정 가져오기")} hint={t("내보낸 JSON 파일을 읽어 바로 저장합니다. 지금 화면에서 저장하지 않은 변경은 사라집니다.")}>
                  <Button
                    size="sm"
                    onClick={async () => {
                      const path = await open({ multiple: false, directory: false, filters: [{ name: "JSON", extensions: ["json"] }] });
                      if (!path || Array.isArray(path)) return;
                      try {
                        const saved = await api.importSettings(path);
                        replaceSettings(saved);
                        setDraft(structuredClone(saved));
                        toast("ok", t("설정을 가져왔습니다"));
                      } catch (e) {
                        toast("error", errorText(e, lang));
                      }
                    }}
                  >
                    {t("가져오기")}
                  </Button>
                </Field>
                <Field label={t("기본값으로 초기화")} hint={t("모든 설정을 처음 상태로 되돌립니다. 기록은 지우지 않습니다.")}>
                  <Button
                    size="sm"
                    variant="danger"
                    onClick={async () => {
                      if (!(await ask(t("모든 설정을 기본값으로 되돌릴까요?"), { title: t("설정 초기화"), kind: "warning" }))) return;
                      try {
                        const saved = await api.resetSettings();
                        replaceSettings(saved);
                        setDraft(structuredClone(saved));
                        toast("ok", t("설정을 기본값으로 되돌렸습니다"));
                      } catch (e) {
                        toast("error", errorText(e, lang));
                      }
                    }}
                  >
                    {t("초기화")}
                  </Button>
                </Field>
                <Field label={t("비교 기록 삭제")} hint={t("왼쪽 기록 목록을 모두 지웁니다.")}>
                  <Button
                    size="sm"
                    variant="danger"
                    onClick={async () => {
                      if (!(await ask(t("비교 기록을 모두 지울까요?"), { title: t("기록 삭제"), kind: "warning" }))) return;
                      try {
                        await api.clearHistory();
                        await refreshHistory();
                        toast("ok", t("기록을 지웠습니다"));
                      } catch (e) {
                        toast("error", errorText(e, lang));
                      }
                    }}
                  >
                    {t("기록 삭제")}
                  </Button>
                </Field>
              </>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
