import type { Dict } from "../index";

/** Settings page, shared option forms (also used by the per-run options tabs) and About. */
export const settings: Dict = {
  // ── Settings: frame and sections ──
  "설정": "Settings",
  "설정을 불러오지 못했습니다.": "Couldn't load settings.",
  "일반": "General",
  "화면 테마, 언어와 작업 편의 기능": "Theme, language and convenience options",
  "비교 규칙": "Compare rules",
  "새 비교의 기본 모드, 헤더, 키·제외 컬럼, 중복 행 처리": "Default mode, header, key and ignored columns, and duplicate rows for new comparisons",
  "값 정규화": "Value normalization",
  "비교 전에 셀 값을 어떻게 맞출지 정합니다": "How cell values are normalized before comparing",
  "파일 매칭": "File matching",
  "두 폴더의 파일을 어떤 규칙으로 짝지을지 정합니다": "How files in the two folders are paired up",
  "성능": "Performance",
  "병렬 처리와 결과 표시 한도": "Parallelism and result display limits",
  "데이터": "Data",
  "설정 파일 내보내기·가져오기, 초기화, 기록 삭제": "Export, import or reset settings, and clear history",
  "저장하지 않은 변경 사항이 있습니다": "You have unsaved changes",
  "되돌리기": "Revert",
  "저장": "Save",
  "설정을 저장했습니다. 다음 비교부터 적용됩니다.": "Settings saved. They apply from the next comparison.",
  "설정 저장 실패: {error}": "Couldn't save settings: {error}",

  // ── General ──
  "테마": "Theme",
  "시스템을 고르면 운영체제의 다크/라이트 설정을 따릅니다. 변경 즉시 적용됩니다.":
    "Follow system uses your OS dark/light setting. Applies immediately.",
  "시스템 설정 따르기": "Follow system",
  "다크": "Dark",
  "라이트": "Light",
  "언어": "Language",
  "시스템을 고르면 운영체제의 언어 설정을 따릅니다. 변경 즉시 적용됩니다.":
    "Follow system uses your OS language. Applies immediately.",
  "마지막 폴더 기억": "Remember last folders",
  "앱을 다시 열 때 마지막으로 비교한 A, B 폴더를 채워 둡니다.": "Prefills the last compared A and B folders when the app reopens.",
  "일치한 파일 숨기기": "Hide matching files",
  "왼쪽 파일 목록에서 일치한 파일을 숨겨 다른 파일만 봅니다.": "Hides matching files in the file list so only differences show.",
  "비교 후 첫 불일치 파일 열기": "Open first difference after compare",
  "비교가 끝나면 처음으로 다른 파일의 상세 탭을 바로 엽니다.": "When a comparison finishes, opens the first differing file in a tab.",
  "앞뒤 공백 표시": "Show leading/trailing spaces",
  "상세 화면에서 셀 값 앞뒤의 공백을 · 로 보여줍니다.": "Shows leading and trailing spaces in cell values as · in the detail view.",
  "기록 보관 개수": "History size",
  "왼쪽 기록 목록에 남길 최근 비교 수입니다.": "Number of recent comparisons kept in the history list.",

  // ── File reading (Microsoft Excel) ──
  "파일 읽기": "File reading",
  "파일을 SheetPair가 직접 읽을지, 설치된 Microsoft Excel로 읽을지 정합니다":
    "Whether SheetPair reads files itself or through an installed Microsoft Excel",
  "Microsoft Excel로 파일 읽기": "Read files with Microsoft Excel",
  "회사 DRM으로 암호화되어 엑셀에서만 열리는 파일을 비교할 때 켭니다. 보이지 않는 엑셀이 파일을 읽기 전용으로 열고 셀 값만 가져옵니다.":
    "Turn this on to compare files that company DRM encrypts so only Excel can open them. An invisible Excel opens each file read-only and SheetPair takes the cell values.",
  "이 기능은 Excel이 설치된 Windows에서만 쓸 수 있습니다.": "This only works on Windows with Excel installed.",
  "켜기 전에 알아 둘 점": "Before you turn it on",
  "DRM 프로그램에 로그인한 상태여야 합니다. DRM이 엑셀 자동화를 막으면 그 파일은 오류로 표시됩니다.":
    "You need to be signed in to your DRM program. If the DRM blocks Excel automation, that file shows as an error.",
  "엑셀은 한 번에 한 파일씩 읽기 때문에 직접 읽을 때보다 느립니다.":
    "Excel reads one file at a time, so this is slower than SheetPair's own reader.",
  "보고서도 엑셀로 저장합니다. 회사 DRM 정책이 보고서에 적용되는지는 그 정책에 따라 다릅니다.":
    "Reports are saved through Excel too. Whether your company's DRM policy applies to them depends on that policy.",
  "SheetPair가 따로 띄운 엑셀만 쓰고 비교가 끝나면 닫습니다. 열어 둔 엑셀 창에는 영향이 없습니다.":
    "SheetPair starts its own Excel and closes it when the comparison ends. Excel windows you have open are not touched.",
  "회사 PC에서 쓰기 전에 사내 보안 규정에 맞는지 확인해 주세요.":
    "Before using it on a work PC, check that it fits your company's security rules.",

  // ── Performance ──
  "동시에 비교할 파일 수": "Files compared in parallel",
  "0이면 CPU 코어 수에 맞춰 자동으로 정합니다 (최대 8). 메모리가 부족하면 줄이세요.":
    "0 picks a value from your CPU core count (up to 8). Lower it if memory runs short.",
  "바이트가 같은 파일은 바로 일치 처리": "Treat byte-identical files as matching",
  "두 파일 내용이 완전히 같으면 시트를 읽지 않고 일치로 판정해 시간을 줄입니다.":
    "If two files are byte-for-byte identical, mark them as matching without reading sheets.",
  "시트 이름 대소문자 무시": "Ignore case in sheet names",
  "Sheet1 과 SHEET1 을 같은 시트로 짝짓습니다.": "Pairs Sheet1 and SHEET1 as the same sheet.",
  "시트당 상세 표시 한도": "Detail limit per sheet",
  "화면과 보고서에 보여줄 변경·추가 행의 최대 개수입니다. 건수 통계는 한도와 관계없이 전체를 셉니다.":
    "Max changed or added rows shown on screen and in reports. Counts always include every row.",

  // ── Data ──
  "설정 저장 위치": "Settings location",
  "설정(settings.json)과 기록(history.json)이 저장되는 폴더입니다.": "Folder where settings (settings.json) and history (history.json) are stored.",
  "설정 내보내기": "Export settings",
  "현재 저장된 설정을 JSON 파일로 저장합니다. 다른 PC에 같은 규칙을 옮길 때 씁니다.":
    "Saves your current settings to a JSON file, e.g. to use the same rules on another PC.",
  "내보내기": "Export",
  "설정을 내보냈습니다": "Settings exported",
  "설정 가져오기": "Import settings",
  "내보낸 JSON 파일을 읽어 바로 저장합니다. 지금 화면에서 저장하지 않은 변경은 사라집니다.":
    "Loads an exported JSON file and saves it right away. Unsaved changes on this page are discarded.",
  "가져오기": "Import",
  "설정을 가져왔습니다": "Settings imported",
  "기본값으로 초기화": "Reset to defaults",
  "모든 설정을 처음 상태로 되돌립니다. 기록은 지우지 않습니다.": "Restores all settings to their defaults. History is kept.",
  "모든 설정을 기본값으로 되돌릴까요?": "Reset all settings to their defaults?",
  "설정 초기화": "Reset settings",
  "초기화": "Reset",
  "설정을 기본값으로 되돌렸습니다": "Settings reset to defaults",
  "비교 기록 삭제": "Clear compare history",
  "왼쪽 기록 목록을 모두 지웁니다.": "Removes everything from the history list.",
  "비교 기록을 모두 지울까요?": "Clear all compare history?",
  "기록 삭제": "Clear history",
  "기록을 지웠습니다": "History cleared",

  // ── Compare rules form ──
  "기본 비교 모드": "Default compare mode",
  "완전 동일: 같은 위치의 행끼리 비교합니다. 순서 무관: ORDER BY 없이 추출한 데이터처럼 행 순서가 달라도 같은 행이 있으면 일치로 봅니다.":
    "Exact match compares rows at the same position. Ignore row order treats rows as matching if they exist on both sides, like data exported without ORDER BY.",
  "순서 무관 (행 집합 비교)": "Ignore row order (row sets)",
  "완전 동일 (행 순서 포함)": "Exact match (incl. row order)",
  "헤더 행": "Header row",
  "이 행까지를 헤더로 보고 위치 기준으로 따로 비교합니다. 데이터 행 매칭에서는 제외됩니다. 0이면 헤더 없음.":
    "Rows up to this one are the header, compared by position and left out of row matching. 0 means no header.",
  "키 컬럼": "Key columns",
  "헤더 이름, 열 문자(A, B…) 또는 #번호로 지정합니다. 순서 무관 모드에서 일치하지 않는 행을 키로 짝지어 어떤 셀이 바뀌었는지 보여줍니다. Enter로 추가.":
    "Use a header name, column letter (A, B…) or #number. In Ignore row order mode, unmatched rows are paired by key to show which cells changed. Press Enter to add.",
  "예: LOT_NO, A, #2": "e.g. LOT_NO, A, #2",
  "비교 제외 컬럼": "Ignored columns",
  "수정일시처럼 매번 달라지는 컬럼을 비교에서 뺍니다. 지정 방법은 키 컬럼과 같습니다.":
    "Leaves out columns that change every time, like modified timestamps. Specify them the same way as key columns.",
  "예: UPDATE_DT, F": "e.g. UPDATE_DT, F",
  "헤더 이름으로 컬럼 맞추기": "Align columns by header name",
  "두 파일의 컬럼 순서가 달라도 헤더 이름이 같은 컬럼끼리 비교합니다. 한쪽에만 있는 컬럼은 불일치로 표시합니다.":
    "Compares columns with the same header name even if their order differs. Columns on only one side show as differences.",
  "중복 행 처리 (순서 무관)": "Duplicate rows (ignore row order)",
  "개수 일치: A,A,B 와 A,B,B 는 다릅니다 (EXCEPT ALL). 존재만 확인: 같은 행이 있기만 하면 일치 (EXCEPT).":
    "Match counts: A,A,B and A,B,B differ (EXCEPT ALL). Presence only: a row matches if it exists at all (EXCEPT).",
  "개수까지 일치": "Match counts",
  "존재만 확인": "Presence only",
  "비슷한 행 짝짓기 (순서 무관)": "Pair similar rows (ignore row order)",
  "키 컬럼이 없을 때, 남은 행 중 셀이 가장 많이 같은 행끼리 짝지어 변경된 셀을 보여줍니다. 끄면 A에만/B에만 있는 행으로만 표시합니다.":
    "Without key columns, pairs leftover rows that share the most cells and shows the changed cells. When off, they show as A-only / B-only rows.",
  "% 이상": "% or more",
  "빈 행 무시": "Ignore empty rows",
  "모든 셀이 비어 있는 행은 비교에서 뺍니다.": "Leaves rows whose cells are all empty out of the comparison.",
  "시트 짝짓기": "Sheet pairing",
  "시트 이름이 같은 것끼리, 또는 시트 순서대로 짝짓습니다.": "Pairs sheets by matching name, or by their order.",
  "이름으로": "By name",
  "순서로": "By order",
  "대소문자 무시": "Ignore case",
  "중복 행 처리와 비슷한 행 짝짓기는 순서 무관 모드에서만 쓰입니다.":
    "Duplicate rows and Pair similar rows only apply in Ignore row order mode.",

  // ── Normalization form ──
  "앞뒤 공백 제거": "Trim leading/trailing spaces",
  "'ABC ' 와 'ABC' 를 같게 봅니다.": "Treats 'ABC ' and 'ABC' as equal.",
  "연속 공백·줄바꿈을 한 칸으로": "Collapse whitespace",
  "셀 안의 줄바꿈, 탭, 여러 칸 공백을 공백 한 칸으로 바꿔 비교합니다.":
    "Compares line breaks, tabs and repeated spaces within a cell as a single space.",
  "문자 값의 대소문자를 구분하지 않습니다.": "Text values are compared case-insensitively.",
  "빈 문자열 = 빈 셀": "Empty string = blank cell",
  "값이 '' 인 셀(DB의 빈 문자열)과 아무것도 없는 셀(NULL)을 같게 봅니다.":
    "Treats a cell containing '' (an empty DB string) and a truly empty cell (NULL) as equal.",
  "숫자 비교 자릿수": "Number precision",
  "소수점 이하 이 자릿수에서 반올림해 비교합니다. 0.1+0.2 같은 부동소수 오차를 없앱니다. 정수 1과 1.0은 항상 같습니다.":
    "Rounds to this many decimal places before comparing, removing float noise like 0.1+0.2. 1 and 1.0 are always equal.",
  "숫자 모양 문자를 숫자로": "Numeric text as numbers",
  "텍스트 '100' 과 숫자 100 을 같게 봅니다. 켜면 '007' 도 7 로 바뀌니 코드 값이 있으면 주의하세요.":
    "Treats text '100' and number 100 as equal. '007' also becomes 7, so take care with code values.",
  "날짜 모양 문자를 날짜로": "Date text as dates",
  "텍스트 '2026-12-16' 과 날짜 셀 2026-12-16 을 같게 봅니다. YYYY-MM-DD, YYYY/MM/DD 와 시각을 인식합니다.":
    "Treats text '2026-12-16' and a date cell 2026-12-16 as equal. Recognizes YYYY-MM-DD, YYYY/MM/DD and times.",
  "TRUE/FALSE 문자를 논리값으로": "TRUE/FALSE text as booleans",
  "텍스트 'true' 와 논리값 TRUE 를 같게 봅니다.": "Treats text 'true' and boolean TRUE as equal.",

  // ── File matching form ──
  "비교할 확장자": "File extensions",
  "쉼표로 구분합니다. xlsx, xlsm, xls, xlsb, ods 를 읽을 수 있습니다.": "Comma-separated. Supports xlsx, xlsm, xls, xlsb and ods.",
  "파일명 대소문자 무시": "Ignore case in file names",
  "Report.xlsx 와 report.XLSX 를 같은 파일로 짝짓습니다 (Windows 방식).": "Pairs Report.xlsx and report.XLSX as the same file (like Windows).",
  "확장자 무시하고 짝짓기": "Pair regardless of extension",
  "이름이 같으면 a.xls 와 a.xlsx 도 짝지어 비교합니다.": "Pairs a.xls with a.xlsx when the names match.",
  "하위 폴더 포함": "Include subfolders",
  "하위 폴더까지 찾고, 폴더 경로까지 같은 파일끼리 짝짓습니다.": "Searches subfolders too, pairing files with the same relative path.",
  "임시·숨김 파일 제외": "Skip temp and hidden files",
  "엑셀이 열려 있을 때 생기는 ~$파일명 과 . 으로 시작하는 파일을 건너뜁니다.":
    "Skips ~$ lock files Excel creates while a file is open, and files starting with a dot.",

  // ── About ──
  "불러오는 중…": "Loading…",
  "버전": "Version",
  "빌드": "Build",
  "디버그": "Debug",
  "릴리스": "Release",
  "플랫폼": "Platform",
  "대상": "Target",
  "식별자": "Identifier",
  "버전 정보를 복사했습니다": "Version info copied",
  "클립보드에 복사하지 못했습니다": "Couldn't copy to clipboard",
  "두 폴더의 엑셀 파일을 같은 이름끼리 짝지어 시트별로 비교하는 데스크탑 도구":
    "A desktop tool that pairs same-named Excel files in two folders and compares them sheet by sheet",
  "오프라인 전용 · 네트워크를 사용하지 않습니다": "Offline only · never uses the network",
  "파일은 이 PC 안에서만 읽습니다": "Files are read only on this PC",
  "버전 정보 복사": "Copy version info",
  "라이선스": "License",
  "오픈소스 고지": "Open source notices",
  "오픈소스 고지 목록이 이 빌드에 포함되지 않았습니다. 빌드 전에 {cmd} 를 실행하세요.":
    "Open source notices aren't included in this build. Run {cmd} before building.",
  "패키지 또는 라이선스 검색": "Search packages or licenses",
  "목록 생성: {date}": "Generated: {date}",
  "저작자: {author}": "Author: {author}",
  "저장소: {repo}": "Repository: {repo}",
  "{license} 라이선스 (패키지에 전문이 포함되어 있지 않습니다)": "{license} license (full text not included in the package)",
  "검색 결과가 없습니다": "No results",
};
