import { plural, type Dict } from "../index";

/** Folder compare screen (CompareView) and the side panel (Sidebar). */
export const compare: Dict = {
  // ── compare modes ──
  "순서 무관": "Ignore row order",
  "행 순서가 달라도 같은 행이 있으면 일치": "Same if every row exists on both sides, in any order",
  "완전 동일": "Exact match",
  "같은 위치의 행끼리 셀 단위로 비교": "Compares cell by cell, row against the row in the same position",

  // ── request bar ──
  "드래그해서 크기 조절": "Drag to resize",
  "기준(A) 폴더 선택": "Choose base (A) folder",
  "대상(B) 폴더 선택": "Choose target (B) folder",
  "기준 폴더 경로 (또는 여기로 폴더를 끌어다 놓기)": "Base folder path (or drop a folder here)",
  "대상 폴더 경로": "Target folder path",
  "폴더 찾아보기": "Browse for folder",
  "폴더 비교": "Folder Compare",
  "같은 이름의 엑셀 파일을 짝지어 시트별로 비교합니다": "Pairs Excel files by name and compares them sheet by sheet",
  "A ↔ B 바꾸기": "Swap A ↔ B",
  "취소": "Cancel",
  "비교 실행": "Compare",

  // ── per-run options ──
  "비교 규칙": "Compare rules",
  "값 정규화": "Value normalization",
  "파일 매칭": "File matching",
  "이번 실행만 기본 설정과 다름": "This run differs from your defaults",
  "기본값으로": "Reset to defaults",
  "현재 옵션을 기본 설정으로 저장했습니다": "Saved current options as defaults",
  "기본값으로 저장": "Save as defaults",
  "설정의 기본값 사용 중": "Using defaults from Settings",

  // ── results ──
  "엑셀비교결과_{stamp}.xlsx": "SheetPair_Report_{stamp}.xlsx",
  "비교 결과 보고서 저장": "Save comparison report",
  "보고서를 저장했습니다: {path}": "Report saved: {path}",
  "결과": "Results",
  "아직 실행하지 않았습니다": "Not run yet",
  "상태:": "Status:",
  "비교 중": "Comparing",
  "오류": "Error",
  "취소됨": "Cancelled",
  "차이 있음": "Differences found",
  "모두 일치": "All same",
  "파일:": "Files:",
  "일치": "Same",
  "불일치": "Different",
  "A만": "A only",
  "B만": "B only",
  "시간:": "Time:",
  "결과를 엑셀 보고서로 저장": "Save results as an Excel report",
  "보고서 내보내기": "Export report",
  "파일 목록": "Files",
  "경고": "Warnings",
  "필터 해제": "Clear filter",
  "두 폴더를 고르고 비교를 실행하세요": "Pick two folders and run Compare",
  "A(기준)와 B(대상) 폴더에서 이름이 같은 엑셀 파일을 찾아 시트별로 비교합니다. 폴더를 탐색기에서 입력칸으로 끌어다 놓아도 됩니다.":
    "Finds Excel files with the same name in folder A (base) and folder B (target) and compares them sheet by sheet. You can also drag folders from your file manager onto the path boxes.",
  "실행": "Run",
  "설정": "Settings",
  "비교를 시작하지 못했습니다": "Couldn't start the comparison",
  "경고가 없습니다": "No warnings",
  "파일을 찾는 중…": "Finding files…",
  "표시할 파일이 없습니다": "No files to show",
  "상태": "Status",
  "파일": "Files",
  "불일치 시트": "Diff sheets",
  "변경 행": "Changed",
  "A에만": "Only in A",
  "B에만": "Only in B",
  "다른 셀": "Diff cells",
  "소요 시간": "Time",
  "파일 내용이 바이트 단위로 같음": "Files are byte-for-byte identical",

  // ── sidebar: files ──
  "전체": "All",
  "한쪽만": "One side",
  "{n}개 짝": (p) => `${p.n} ${plural(p.n, "pair", "pairs")}`,
  "파일 이름 검색": "Search file names",
  "일치 파일 {n}개 숨김 (설정에서 변경)": (p) =>
    `${p.n} matching ${plural(p.n, "file", "files")} hidden (change in Settings)`,
  "아직 비교한 폴더가 없습니다": "No folders compared yet",
  "오른쪽에서 기준(A)·대상(B) 폴더를 고르고 비교를 실행하면 같은 이름의 파일 목록이 여기에 나타납니다.":
    "Pick a base (A) and target (B) folder on the right and run Compare. Files with matching names will appear here.",
  "조건에 맞는 파일이 없습니다": "No files match",
  "시트 펼치기": "Expand sheets",
  "{n}시트": (p) => `${p.n} ${plural(p.n, "sheet", "sheets")}`,
  "{n}행": (p) => `${p.n} ${plural(p.n, "row", "rows")}`,

  // ── sidebar: history ──
  "실행 기록": "History",
  "기록 모두 지우기": "Clear all history",
  "실행 기록이 없습니다": "No history yet",
  "비교를 실행하면 폴더와 결과 요약이 여기에 남습니다. 클릭하면 같은 폴더로 다시 채우고, 더블클릭하면 바로 비교합니다.":
    "Each run's folders and result summary are kept here. Click to refill the same folders, or double-click to compare right away.",
  "파일 {n}": (p) => `${p.n} ${plural(p.n, "file", "files")}`,
  "일치 {n}": "{n} same",
  "불일치 {n}": "{n} different",
  "한쪽만 {n}": "{n} one-sided",
  "오류 {n}": (p) => `${p.n} ${plural(p.n, "error", "errors")}`,
};
