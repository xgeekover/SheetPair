// Mirrors the Rust types in crates/sheetpair-core (serde camelCase).

export type CompareMode = "exact" | "unordered";
export type SheetMatch = "byName" | "byIndex";
export type DuplicatePolicy = "countSensitive" | "ignoreCount";
export type Status = "same" | "different" | "leftOnly" | "rightOnly" | "error";
export type CellKind = "blank" | "text" | "number" | "bool" | "date" | "duration" | "error";
export type PairedBy = "position" | "key" | "similarity";

export interface NormalizeOptions {
  trim: boolean;
  collapseWhitespace: boolean;
  caseInsensitive: boolean;
  emptyEqualsBlank: boolean;
  numberPrecision: number;
  numericTextAsNumber: boolean;
  dateTextAsDate: boolean;
  boolTextAsBool: boolean;
}

export interface CompareOptions {
  mode: CompareMode;
  headerRow: number;
  sheetMatch: SheetMatch;
  sheetNameCaseInsensitive: boolean;
  alignColumnsByHeader: boolean;
  keyColumns: string[];
  ignoreColumns: string[];
  duplicatePolicy: DuplicatePolicy;
  pairSimilarRows: boolean;
  similarityThreshold: number;
  ignoreEmptyRows: boolean;
  fastPathIdenticalBytes: boolean;
  maxDiffsPerSheet: number;
  normalize: NormalizeOptions;
  /** Who opens the files: SheetPair itself, or Microsoft Excel (Windows only, for DRM-protected files). */
  readEngine: ReadEngine;
}

export type ReadEngine = "builtin" | "excel";

export interface PairingOptions {
  extensions: string[];
  caseInsensitiveNames: boolean;
  recursive: boolean;
  ignoreTempFiles: boolean;
  ignoreExtension: boolean;
}

export type ThemeSetting = "system" | "dark" | "light";
export type LangSetting = "system" | "ko" | "en";
/** Text produced by the Rust engine in both languages; the UI picks one at render time. */
export interface Localized {
  ko: string;
  en: string;
}

export interface UiSettings {
  theme: ThemeSetting;
  language: LangSetting;
  rememberFolders: boolean;
  lastLeft: string;
  lastRight: string;
  historyLimit: number;
  showWhitespace: boolean;
  hideSameFiles: boolean;
  openFirstDiff: boolean;
}

export interface AppSettings {
  compare: CompareOptions;
  pairing: PairingOptions;
  ui: UiSettings;
  performance: { parallelism: number };
}

export interface FileEntry {
  path: string;
  size: number;
  modifiedMs: number | null;
}

export interface FilePair {
  key: string;
  name: string;
  left: FileEntry | null;
  right: FileEntry | null;
}

export interface PairingResult {
  leftRoot: string;
  rightRoot: string;
  pairs: FilePair[];
  warnings: Localized[];
}

export interface CellValue {
  text: string;
  kind: CellKind;
}

export interface CellDiff {
  col: number;
  colLetter: string;
  columnName: string | null;
  left: CellValue;
  right: CellValue;
}

export interface RowRef {
  row: number;
  values: CellValue[];
}

export interface RowDiff {
  leftRow: number;
  rightRow: number;
  pairedBy: PairedBy;
  cells: CellDiff[];
  leftValues: CellValue[];
  rightValues: CellValue[];
}

export interface SheetStats {
  leftRows: number;
  rightRows: number;
  leftCols: number;
  rightCols: number;
  matchedRows: number;
  modifiedRows: number;
  leftOnlyRows: number;
  rightOnlyRows: number;
  headerDiffs: number;
  cellDiffs: number;
}

export interface SheetResult {
  name: string;
  rightName: string | null;
  status: Status;
  mode: CompareMode;
  stats: SheetStats;
  columns: string[];
  headerDiffs: RowDiff[];
  modifiedRows: RowDiff[];
  leftOnlyRows: RowRef[];
  rightOnlyRows: RowRef[];
  columnIssues: { side: "left" | "right"; name: string }[];
  warnings: Localized[];
  truncated: boolean;
}

export interface FileResult {
  key: string;
  name: string;
  status: Status;
  leftPath: string | null;
  rightPath: string | null;
  identicalBytes: boolean;
  sheets: SheetResult[];
  error: Localized | null;
  elapsedMs: number;
}

export interface RunSummary {
  files: number;
  same: number;
  different: number;
  leftOnly: number;
  rightOnly: number;
  errors: number;
  elapsedMs: number;
}

export interface HistoryEntry {
  id: string;
  atMs: number;
  leftRoot: string;
  rightRoot: string;
  mode: CompareMode;
  summary: RunSummary;
}

export interface AppInfo {
  name: string;
  version: string;
  identifier: string;
  tauriVersion: string;
  webviewVersion: string | null;
  os: string;
  arch: string;
  target: string;
  rustc: string;
  commit: string;
  debugBuild: boolean;
  /** Whether "read files with Microsoft Excel" can work in this build (Windows). */
  excelReader: boolean;
  licenseText: string;
  configDir: string | null;
}

export interface ThirdPartyPackage {
  name: string;
  version: string;
  license: string;
  ecosystem: "npm" | "cargo";
  repository?: string;
  author?: string;
  /** Index into `texts`. */
  text?: number;
}

export interface ThirdPartyNotices {
  generatedAt: string;
  packages: ThirdPartyPackage[];
  texts: string[];
}
