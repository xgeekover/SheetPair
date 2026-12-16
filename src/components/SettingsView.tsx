// Settings page: section nav on the left, a draft that is saved explicitly.
import { useEffect, useMemo, useState, type ReactNode } from "react";
import { ask, open, save } from "@tauri-apps/plugin-dialog";
import { Database, Gauge, ListChecks, Settings2, SlidersHorizontal, FolderSearch } from "lucide-react";
import { api, errorText } from "../api";
import { useApp } from "../store";
import type { AppSettings } from "../types";
import { CompareRulesForm, NormalizeForm, PairingForm } from "./OptionForms";
import { Button, Field, NumberInput, Select, Toggle, cx } from "./ui";

type Section = "general" | "rules" | "normalize" | "pairing" | "performance" | "data";

const SECTIONS: { id: Section; label: string; icon: ReactNode; desc: string }[] = [
  { id: "general", label: "일반", icon: <Settings2 size={15} />, desc: "화면 테마와 작업 편의 기능" },
  { id: "rules", label: "비교 규칙", icon: <ListChecks size={15} />, desc: "새 비교의 기본 모드, 헤더, 키·제외 컬럼, 중복 행 처리" },
  { id: "normalize", label: "값 정규화", icon: <SlidersHorizontal size={15} />, desc: "비교 전에 셀 값을 어떻게 맞출지 정합니다" },
  { id: "pairing", label: "파일 매칭", icon: <FolderSearch size={15} />, desc: "두 폴더의 파일을 어떤 규칙으로 짝지을지 정합니다" },
  { id: "performance", label: "성능", icon: <Gauge size={15} />, desc: "병렬 처리와 결과 표시 한도" },
  { id: "data", label: "데이터", icon: <Database size={15} />, desc: "설정 파일 내보내기·가져오기, 초기화, 기록 삭제" },
];

export function SettingsView() {
  const settings = useApp((s) => s.settings);
  const saveSettings = useApp((s) => s.saveSettings);
  const replaceSettings = useApp((s) => s.replaceSettings);
  const toast = useApp((s) => s.toast);
  const refreshHistory = useApp((s) => s.refreshHistory);
  const [section, setSection] = useState<Section>("general");
  const [draft, setDraft] = useState<AppSettings | null>(settings ? structuredClone(settings) : null);
  const [configDir, setConfigDir] = useState<string | null>(null);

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
    api.appInfo().then((i) => setConfigDir(i.configDir)).catch(() => undefined);
  }, []);

  if (!draft || !settings) return <div className="p-6 text-fg-3">설정을 불러오지 못했습니다.</div>;

  const doSave = async () => {
    if (await saveSettings(withFolders(draft, settings))) toast("ok", "설정을 저장했습니다. 다음 비교부터 적용됩니다.");
  };
  const set = (next: AppSettings) => setDraft(next);
  const cur = SECTIONS.find((s) => s.id === section)!;

  return (
    <div className="flex h-full">
      <nav className="w-52 shrink-0 border-r border-line bg-panel p-2">
        <div className="px-2 pt-1 pb-2 text-[11px] font-semibold tracking-wide text-fg-3">설정</div>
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
            {dirty && <span className="text-xs text-warn">저장하지 않은 변경 사항이 있습니다</span>}
            <Button size="sm" variant="ghost" disabled={!dirty} onClick={() => setDraft(structuredClone(settings))}>
              되돌리기
            </Button>
            <Button size="sm" variant="primary" disabled={!dirty} onClick={doSave}>
              저장
            </Button>
          </div>
        </div>

        <div className="min-h-0 flex-1 overflow-y-auto px-6 py-2">
          <div className="max-w-3xl">
            {section === "general" && (
              <>
                <Field label="테마" hint="시스템을 고르면 운영체제의 다크/라이트 설정을 따릅니다.">
                  <Select
                    value={draft.ui.theme}
                    onChange={(theme) => set({ ...draft, ui: { ...draft.ui, theme } })}
                    options={[
                      { value: "system", label: "시스템 설정 따르기" },
                      { value: "dark", label: "다크" },
                      { value: "light", label: "라이트" },
                    ]}
                  />
                </Field>
                <Field label="마지막 폴더 기억" hint="앱을 다시 열 때 마지막으로 비교한 A, B 폴더를 채워 둡니다.">
                  <Toggle checked={draft.ui.rememberFolders} onChange={(x) => set({ ...draft, ui: { ...draft.ui, rememberFolders: x } })} />
                </Field>
                <Field label="일치한 파일 숨기기" hint="왼쪽 파일 목록에서 일치한 파일을 숨겨 다른 파일만 봅니다.">
                  <Toggle checked={draft.ui.hideSameFiles} onChange={(x) => set({ ...draft, ui: { ...draft.ui, hideSameFiles: x } })} />
                </Field>
                <Field label="비교 후 첫 불일치 파일 열기" hint="비교가 끝나면 처음으로 다른 파일의 상세 탭을 바로 엽니다.">
                  <Toggle checked={draft.ui.openFirstDiff} onChange={(x) => set({ ...draft, ui: { ...draft.ui, openFirstDiff: x } })} />
                </Field>
                <Field label="앞뒤 공백 표시" hint="상세 화면에서 셀 값 앞뒤의 공백을 · 로 보여줍니다.">
                  <Toggle checked={draft.ui.showWhitespace} onChange={(x) => set({ ...draft, ui: { ...draft.ui, showWhitespace: x } })} />
                </Field>
                <Field label="기록 보관 개수" hint="왼쪽 기록 목록에 남길 최근 비교 수입니다.">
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

            {section === "performance" && (
              <>
                <Field label="동시에 비교할 파일 수" hint="0이면 CPU 코어 수에 맞춰 자동으로 정합니다 (최대 8). 메모리가 부족하면 줄이세요.">
                  <NumberInput
                    value={draft.performance.parallelism}
                    min={0}
                    max={64}
                    onChange={(n) => set({ ...draft, performance: { parallelism: n } })}
                  />
                </Field>
                <Field label="바이트가 같은 파일은 바로 일치 처리" hint="두 파일 내용이 완전히 같으면 시트를 읽지 않고 일치로 판정해 시간을 줄입니다.">
                  <Toggle
                    checked={draft.compare.fastPathIdenticalBytes}
                    onChange={(x) => set({ ...draft, compare: { ...draft.compare, fastPathIdenticalBytes: x } })}
                  />
                </Field>
                <Field label="시트 이름 대소문자 무시" hint="Sheet1 과 SHEET1 을 같은 시트로 짝짓습니다.">
                  <Toggle
                    checked={draft.compare.sheetNameCaseInsensitive}
                    onChange={(x) => set({ ...draft, compare: { ...draft.compare, sheetNameCaseInsensitive: x } })}
                  />
                </Field>
                <Field
                  label="시트당 상세 표시 한도"
                  hint="화면과 보고서에 보여줄 변경·추가 행의 최대 개수입니다. 건수 통계는 한도와 관계없이 전체를 셉니다."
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
                <Field label="설정 저장 위치" hint="설정(settings.json)과 기록(history.json)이 저장되는 폴더입니다.">
                  <span className="selectable font-mono text-xs text-fg-2">{configDir ?? "-"}</span>
                </Field>
                <Field label="설정 내보내기" hint="현재 저장된 설정을 JSON 파일로 저장합니다. 다른 PC에 같은 규칙을 옮길 때 씁니다.">
                  <Button
                    size="sm"
                    onClick={async () => {
                      const path = await save({ defaultPath: "sheetpair-settings.json", filters: [{ name: "JSON", extensions: ["json"] }] });
                      if (!path) return;
                      try {
                        await api.exportSettings(path);
                        toast("ok", "설정을 내보냈습니다");
                      } catch (e) {
                        toast("error", errorText(e));
                      }
                    }}
                  >
                    내보내기
                  </Button>
                </Field>
                <Field label="설정 가져오기" hint="내보낸 JSON 파일을 읽어 바로 저장합니다. 지금 화면에서 저장하지 않은 변경은 사라집니다.">
                  <Button
                    size="sm"
                    onClick={async () => {
                      const path = await open({ multiple: false, directory: false, filters: [{ name: "JSON", extensions: ["json"] }] });
                      if (!path || Array.isArray(path)) return;
                      try {
                        const saved = await api.importSettings(path);
                        replaceSettings(saved);
                        setDraft(structuredClone(saved));
                        toast("ok", "설정을 가져왔습니다");
                      } catch (e) {
                        toast("error", errorText(e));
                      }
                    }}
                  >
                    가져오기
                  </Button>
                </Field>
                <Field label="기본값으로 초기화" hint="모든 설정을 처음 상태로 되돌립니다. 기록은 지우지 않습니다.">
                  <Button
                    size="sm"
                    variant="danger"
                    onClick={async () => {
                      if (!(await ask("모든 설정을 기본값으로 되돌릴까요?", { title: "설정 초기화", kind: "warning" }))) return;
                      try {
                        const saved = await api.resetSettings();
                        replaceSettings(saved);
                        setDraft(structuredClone(saved));
                        toast("ok", "설정을 기본값으로 되돌렸습니다");
                      } catch (e) {
                        toast("error", errorText(e));
                      }
                    }}
                  >
                    초기화
                  </Button>
                </Field>
                <Field label="비교 기록 삭제" hint="왼쪽 기록 목록을 모두 지웁니다.">
                  <Button
                    size="sm"
                    variant="danger"
                    onClick={async () => {
                      if (!(await ask("비교 기록을 모두 지울까요?", { title: "기록 삭제", kind: "warning" }))) return;
                      try {
                        await api.clearHistory();
                        await refreshHistory();
                        toast("ok", "기록을 지웠습니다");
                      } catch (e) {
                        toast("error", errorText(e));
                      }
                    }}
                  >
                    기록 삭제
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
