// Option forms shared by the per-run "비교 옵션" tabs and the Settings page.
import { useT } from "../i18n";
import type { CompareOptions, NormalizeOptions, PairingOptions } from "../types";
import { Field, NumberInput, Select, TagInput, TextInput, Toggle } from "./ui";

export function CompareRulesForm({ value: v, onChange }: { value: CompareOptions; onChange: (v: CompareOptions) => void }) {
  const set = <K extends keyof CompareOptions>(k: K, x: CompareOptions[K]) => onChange({ ...v, [k]: x });
  const { t } = useT();
  const unordered = v.mode === "unordered";
  return (
    <div>
      <Field label={t("기본 비교 모드")} hint={t("완전 동일: 같은 위치의 행끼리 비교합니다. 순서 무관: ORDER BY 없이 추출한 데이터처럼 행 순서가 달라도 같은 행이 있으면 일치로 봅니다.")}>
        <Select
          value={v.mode}
          onChange={(m) => set("mode", m)}
          options={[
            { value: "unordered", label: t("순서 무관 (행 집합 비교)") },
            { value: "exact", label: t("완전 동일 (행 순서 포함)") },
          ]}
        />
      </Field>
      <Field label={t("헤더 행")} hint={t("이 행까지를 헤더로 보고 위치 기준으로 따로 비교합니다. 데이터 행 매칭에서는 제외됩니다. 0이면 헤더 없음.")}>
        <NumberInput value={v.headerRow} min={0} max={100} onChange={(n) => set("headerRow", n)} />
      </Field>
      <Field
        wide
        label={t("키 컬럼")}
        hint={t("헤더 이름, 열 문자(A, B…) 또는 #번호로 지정합니다. 순서 무관 모드에서 일치하지 않는 행을 키로 짝지어 어떤 셀이 바뀌었는지 보여줍니다. Enter로 추가.")}
      >
        <TagInput value={v.keyColumns} onChange={(x) => set("keyColumns", x)} placeholder={t("예: LOT_NO, A, #2")} />
      </Field>
      <Field wide label={t("비교 제외 컬럼")} hint={t("수정일시처럼 매번 달라지는 컬럼을 비교에서 뺍니다. 지정 방법은 키 컬럼과 같습니다.")}>
        <TagInput value={v.ignoreColumns} onChange={(x) => set("ignoreColumns", x)} placeholder={t("예: UPDATE_DT, F")} />
      </Field>
      <Field label={t("헤더 이름으로 컬럼 맞추기")} hint={t("두 파일의 컬럼 순서가 달라도 헤더 이름이 같은 컬럼끼리 비교합니다. 한쪽에만 있는 컬럼은 불일치로 표시합니다.")}>
        <Toggle checked={v.alignColumnsByHeader} onChange={(x) => set("alignColumnsByHeader", x)} />
      </Field>
      <Field label={t("중복 행 처리 (순서 무관)")} hint={t("개수 일치: A,A,B 와 A,B,B 는 다릅니다 (EXCEPT ALL). 존재만 확인: 같은 행이 있기만 하면 일치 (EXCEPT).")}>
        <Select
          value={v.duplicatePolicy}
          onChange={(x) => set("duplicatePolicy", x)}
          options={[
            { value: "countSensitive", label: t("개수까지 일치") },
            { value: "ignoreCount", label: t("존재만 확인") },
          ]}
        />
      </Field>
      <Field label={t("비슷한 행 짝짓기 (순서 무관)")} hint={t("키 컬럼이 없을 때, 남은 행 중 셀이 가장 많이 같은 행끼리 짝지어 변경된 셀을 보여줍니다. 끄면 A에만/B에만 있는 행으로만 표시합니다.")}>
        <div className="flex items-center gap-3">
          <NumberInput
            className="w-20"
            value={Math.round(v.similarityThreshold * 100)}
            min={10}
            max={100}
            step={5}
            onChange={(n) => set("similarityThreshold", n / 100)}
          />
          <span className="text-xs text-fg-2">{t("% 이상")}</span>
          <Toggle checked={v.pairSimilarRows} onChange={(x) => set("pairSimilarRows", x)} />
        </div>
      </Field>
      <Field label={t("빈 행 무시")} hint={t("모든 셀이 비어 있는 행은 비교에서 뺍니다.")}>
        <Toggle checked={v.ignoreEmptyRows} onChange={(x) => set("ignoreEmptyRows", x)} />
      </Field>
      <Field label={t("시트 짝짓기")} hint={t("시트 이름이 같은 것끼리, 또는 시트 순서대로 짝짓습니다.")}>
        <div className="flex items-center gap-3">
          <Select
            value={v.sheetMatch}
            onChange={(x) => set("sheetMatch", x)}
            options={[
              { value: "byName", label: t("이름으로") },
              { value: "byIndex", label: t("순서로") },
            ]}
          />
          <label className="flex items-center gap-2 text-xs text-fg-2">
            {t("대소문자 무시")}
            <Toggle checked={v.sheetNameCaseInsensitive} onChange={(x) => set("sheetNameCaseInsensitive", x)} disabled={v.sheetMatch !== "byName"} />
          </label>
        </div>
      </Field>
      {!unordered && <div className="pt-2 text-xs text-fg-3">{t("중복 행 처리와 비슷한 행 짝짓기는 순서 무관 모드에서만 쓰입니다.")}</div>}
    </div>
  );
}

export function NormalizeForm({ value: v, onChange }: { value: NormalizeOptions; onChange: (v: NormalizeOptions) => void }) {
  const set = <K extends keyof NormalizeOptions>(k: K, x: NormalizeOptions[K]) => onChange({ ...v, [k]: x });
  const { t } = useT();
  return (
    <div>
      <Field label={t("앞뒤 공백 제거")} hint={t("'ABC ' 와 'ABC' 를 같게 봅니다.")}>
        <Toggle checked={v.trim} onChange={(x) => set("trim", x)} />
      </Field>
      <Field label={t("연속 공백·줄바꿈을 한 칸으로")} hint={t("셀 안의 줄바꿈, 탭, 여러 칸 공백을 공백 한 칸으로 바꿔 비교합니다.")}>
        <Toggle checked={v.collapseWhitespace} onChange={(x) => set("collapseWhitespace", x)} />
      </Field>
      <Field label={t("대소문자 무시")} hint={t("문자 값의 대소문자를 구분하지 않습니다.")}>
        <Toggle checked={v.caseInsensitive} onChange={(x) => set("caseInsensitive", x)} />
      </Field>
      <Field label={t("빈 문자열 = 빈 셀")} hint={t("값이 '' 인 셀(DB의 빈 문자열)과 아무것도 없는 셀(NULL)을 같게 봅니다.")}>
        <Toggle checked={v.emptyEqualsBlank} onChange={(x) => set("emptyEqualsBlank", x)} />
      </Field>
      <Field label={t("숫자 비교 자릿수")} hint={t("소수점 이하 이 자릿수에서 반올림해 비교합니다. 0.1+0.2 같은 부동소수 오차를 없앱니다. 정수 1과 1.0은 항상 같습니다.")}>
        <NumberInput value={v.numberPrecision} min={0} max={15} onChange={(n) => set("numberPrecision", n)} />
      </Field>
      <Field label={t("숫자 모양 문자를 숫자로")} hint={t("텍스트 '100' 과 숫자 100 을 같게 봅니다. 켜면 '007' 도 7 로 바뀌니 코드 값이 있으면 주의하세요.")}>
        <Toggle checked={v.numericTextAsNumber} onChange={(x) => set("numericTextAsNumber", x)} />
      </Field>
      <Field label={t("날짜 모양 문자를 날짜로")} hint={t("텍스트 '2026-12-16' 과 날짜 셀 2026-12-16 을 같게 봅니다. YYYY-MM-DD, YYYY/MM/DD 와 시각을 인식합니다.")}>
        <Toggle checked={v.dateTextAsDate} onChange={(x) => set("dateTextAsDate", x)} />
      </Field>
      <Field label={t("TRUE/FALSE 문자를 논리값으로")} hint={t("텍스트 'true' 와 논리값 TRUE 를 같게 봅니다.")}>
        <Toggle checked={v.boolTextAsBool} onChange={(x) => set("boolTextAsBool", x)} />
      </Field>
    </div>
  );
}

export function PairingForm({ value: v, onChange }: { value: PairingOptions; onChange: (v: PairingOptions) => void }) {
  const set = <K extends keyof PairingOptions>(k: K, x: PairingOptions[K]) => onChange({ ...v, [k]: x });
  const { t } = useT();
  return (
    <div>
      <Field wide label={t("비교할 확장자")} hint={t("쉼표로 구분합니다. xlsx, xlsm, xls, xlsb, ods 를 읽을 수 있습니다.")}>
        <TextInput
          className="w-full"
          value={v.extensions.join(", ")}
          onChange={(text) =>
            set(
              "extensions",
              text.split(",").map((s) => s.trim().replace(/^\./, "").toLowerCase()),
            )
          }
        />
      </Field>
      <Field label={t("파일명 대소문자 무시")} hint={t("Report.xlsx 와 report.XLSX 를 같은 파일로 짝짓습니다 (Windows 방식).")}>
        <Toggle checked={v.caseInsensitiveNames} onChange={(x) => set("caseInsensitiveNames", x)} />
      </Field>
      <Field label={t("확장자 무시하고 짝짓기")} hint={t("이름이 같으면 a.xls 와 a.xlsx 도 짝지어 비교합니다.")}>
        <Toggle checked={v.ignoreExtension} onChange={(x) => set("ignoreExtension", x)} />
      </Field>
      <Field label={t("하위 폴더 포함")} hint={t("하위 폴더까지 찾고, 폴더 경로까지 같은 파일끼리 짝짓습니다.")}>
        <Toggle checked={v.recursive} onChange={(x) => set("recursive", x)} />
      </Field>
      <Field label={t("임시·숨김 파일 제외")} hint={t("엑셀이 열려 있을 때 생기는 ~$파일명 과 . 으로 시작하는 파일을 건너뜁니다.")}>
        <Toggle checked={v.ignoreTempFiles} onChange={(x) => set("ignoreTempFiles", x)} />
      </Field>
    </div>
  );
}
