import { plural, type Dict } from "../index";

/** App shell, store messages and shared formatting. */
export const common: Dict = {
  "불러오는 중…": "Loading…",
  "닫기": "Close",
  "탭 닫기": "Close tab",
  "{m}분 {s}초": "{m}m {s}s",
  "비교를 취소했습니다": "Comparison cancelled",
  "비교 완료: 파일 {files}개 중 일치 {same}, 불일치 {different}, 한쪽만 {oneSide}, 오류 {errors}": (p) =>
    `Done: ${p.files} ${plural(p.files, "file", "files")}, ${p.same} same, ${p.different} different, ${p.oneSide} one-sided, ${p.errors} ${plural(p.errors, "error", "errors")}`,
  "설정을 불러오지 못했습니다: {error}": "Couldn't load settings: {error}",
  "기준(A) 폴더와 대상(B) 폴더를 모두 선택하세요": "Choose both the base (A) and target (B) folders",
  "{name} 다시 비교: {status}": "Re-compared {name}: {status}",
  "A에만 있음": "Only in A",
  "B에만 있음": "Only in B",
};
