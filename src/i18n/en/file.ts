import type { Dict } from "../index";
import { plural } from "../index";

/** File detail view (FileView) plus the app chrome: title bar, icon rail, status bar, shared ui.tsx widgets. */
export const file: Dict = {
  // ---- FileView: empty / special states
  "비교 결과를 기다리는 중입니다…": "Waiting for the comparison result…",
  "이 파일의 비교 결과가 없습니다. 폴더 비교를 다시 실행하세요.": "No result for this file yet. Run the folder compare again.",
  "A 폴더에만 있는 파일입니다": "This file exists only in folder A",
  "B 폴더에만 있는 파일입니다": "This file exists only in folder B",
  "반대쪽 폴더에 같은 이름의 파일이 없어 비교하지 않았습니다. 파일명이 조금 다르다면 설정의 파일 매칭 규칙을 확인하세요.":
    "The other folder has no file with the same name, so it wasn't compared. If the names differ slightly, check the file matching rules in Settings.",
  "두 파일이 바이트 단위로 같습니다": "The two files are byte-for-byte identical",
  "파일 내용이 완전히 같아 시트를 읽지 않고 일치로 판정했습니다.":
    "The file contents are identical, so they were marked Same without reading the sheets.",
  "시트가 없습니다": "No sheets",

  // ---- FileView: header
  "엑셀로 열기": "Open in Excel",
  "폴더에서 보기": "Show in folder",
  "파일 없음": "No file",
  "순서 무관": "Ignore row order",
  "완전 동일": "Exact match",
  "현재 비교 옵션으로 이 파일만 다시 비교합니다": "Re-compare only this file with the current compare options",
  "다시 비교": "Re-compare",

  // ---- FileView: sheet list and sheet detail
  "시트 {n}개": (p) => `${p.n} ${plural(p.n, "sheet", "sheets")}`,
  "'{name}' 시트는 A 파일에만 있습니다": "Sheet '{name}' exists only in file A",
  "'{name}' 시트는 B 파일에만 있습니다": "Sheet '{name}' exists only in file B",
  '반대쪽 파일에 짝이 되는 시트가 없습니다. 시트 이름이 다르다면 설정에서 시트 짝짓기를 "순서대로"로 바꿔 보세요.':
    'The other file has no matching sheet. If the sheet names differ, set Sheet matching to "By order" in Settings.',
  "행 수 (A / B)": "Rows (A / B)",
  "일치한 행": "Same rows",
  "변경된 행": "Changed rows",
  "A에만 있는 행": "Only in A",
  "B에만 있는 행": "Only in B",
  "다른 셀": "Diff cells",
  "한쪽에만 있는 컬럼: {list}": "Columns on one side only: {list}",
  "{name} (A에만)": "{name} (A only)",
  "{name} (B에만)": "{name} (B only)",
  "상세 목록은 시트당 설정한 개수까지만 보여줍니다. 위의 건수는 전체 기준입니다. 설정 > 성능에서 표시 개수를 늘릴 수 있습니다.":
    "The detail list shows only up to the per-sheet limit; the counts above cover everything. Raise the limit in Settings > Performance.",
  "헤더": "Header",
  "변경된 열만": "Changed columns only",
  "헤더가 같습니다": "Headers are the same",
  "변경된 행이 없습니다": "No changed rows",
  "A에만 있는 행이 없습니다": "No rows only in A",
  "B에만 있는 행이 없습니다": "No rows only in B",

  // ---- FileView: grids
  "행 (A / B)": "Row (A / B)",
  "{side} 파일 행": "Row ({side})",
  "두 행을 짝지은 방법": "How the two rows were paired",
  "같은 위치": "Position",
  "키 일치": "Key match",
  "유사 행": "Similar",
  "빈칸": "Blank",
  "문자": "Text",
  "숫자": "Number",
  "논리": "Boolean",
  "날짜": "Date",
  "시간": "Duration",
  "오류": "Error",

  // ---- StatusBar
  "준비": "Ready",
  "폴더를 읽는 중…": "Reading folders…",
  "비교 중 {done}/{total} · {elapsed}": "Comparing {done}/{total} · {elapsed}",
  "완료 · {elapsed}": "Done · {elapsed}",
  "취소됨": "Cancelled",
  "오류: {error}": "Error: {error}",
  "기본 모드: {mode}": "Default mode: {mode}",
  "네트워크 사용 안 함": "No network access",

  // ---- IconRail / TitleBar
  "파일": "Files",
  "기록": "History",
  "설정": "Settings",
  "정보": "About",
  "엑셀 폴더 비교": "Excel folder compare",
  "이 프로그램은 네트워크를 사용하지 않습니다": "This app never uses the network",
  "오프라인": "Offline",
  "설정 ({shortcut})": "Settings ({shortcut})",
  "정보 (버전·라이선스)": "About (version · licenses)",

  // ---- ui.tsx
  "대기": "Pending",
  "{name} 삭제": "Remove {name}",
};
