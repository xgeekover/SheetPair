# SheetPair

**[English](#english)** · **[한국어](#한국어)**

## English

A desktop tool that pairs **Excel files with the same name in two folders and compares them sheet by sheet**. It works fully offline.
It has a mode that treats rows as **matching even when their order differs**, for data such as database exports taken without `ORDER BY`.

![Folder compare demo: ignore-row-order mode and exact-match mode](docs/demo-compare.gif)

<details>
<summary>Settings and About screens</summary>

![Settings and About demo](docs/demo-settings.gif)

</details>

- Two compare modes
  - **Ignore row order** (default): rows are compared as a multiset. Rows that exist on both sides match, whatever their order.
  - **Exact match**: rows are compared by position (row number). A different order is a difference.
- Postman-style layout: icon rail and sidebar (files, history), tabs, a request bar (mode + folder A/B + Compare), option sub-tabs, a results panel and a status bar
- Per-file detail: sheet list, stats, changed rows (changed cells highlighted), rows only in A or B, header differences
- A separate **Settings page** (General, Compare rules, Value normalization, File matching, File reading, Performance, Data) with settings export and import
- **Files protected by company DRM** (Windows): optionally read every file through an installed Microsoft Excel, see [below](#file-reading-windows-drm-protected-files)
- **UI language Korean / English** and **theme Dark / Light / Follow system**, in Settings > General. Both apply immediately, without a restart; warnings and errors of results already on screen switch language too
- **About** screen with version, build info, the license and open source notices (318 packages)
- Export results to an Excel report (Summary / Sheets / Details), written in the current UI language
- Never uses the network (outside connections are blocked by the CSP). Ships with `sheetpair-cli`, a CLI on the same engine

### Download

Get the file for your OS from the [Releases](https://github.com/xgeekover/sheetpair/releases) page.

| OS | File |
|---|---|
| Windows 10/11 (x64) | `SheetPair_<version>_x64-setup.exe` (recommended, includes the WebView2 offline installer) or `.msi` |
| macOS (Apple Silicon and Intel) | `SheetPair_<version>_universal.dmg` |
| Linux (x64) | `.deb`, `.rpm`, `.AppImage` |

When a release is published from `main`, GitHub Actions (`.github/workflows/release.yml`) builds the installers on all three OSes and attaches them. The builds are not code-signed, so Windows SmartScreen and macOS Gatekeeper show a warning the first time; see the build notes below for how to open the app.

### Tech stack and why

| Part | Choice | Why |
|---|---|---|
| Desktop shell | **Tauri 2** (2.13) | Uses the OS WebView, so installers are a few MB (Electron is 100 MB+). On Windows the WebView2 offline installer can be bundled, so it installs on PCs without internet. Tauri 3 is still alpha |
| Compare engine | **Rust** (`crates/sheetpair-core`) | Excel parsing and comparison run in native code outside the UI. Seven files including a 100,000-row one compare in about a second. Files run in parallel (rayon) |
| Excel reading | calamine 0.40 | Reads xlsx, xlsm, xls, xlsb and ods. Pure Rust, no external runtime |
| Report writing | rust_xlsxwriter | Writes the xlsx report |
| UI | React 19 + Vite 8 + Tailwind v4 + TypeScript 5.9 | A familiar, current web stack. State in zustand, long lists virtualized with @tanstack/react-virtual |
| Packages | pnpm 10 | Reproducible builds from `pnpm-lock.yaml` |

All Excel parsing happens in Rust. The WebView only receives result JSON, so the UI stays responsive with large files.

Translation is built in, with no i18n library. UI strings use the Korean source text as the key (`t("비교 실행")`), and English lives in `src/i18n/en/*.ts`. Engine warnings and errors carry both languages (`{ ko, en }`), so switching language also updates results already on screen. `pnpm typecheck` runs `scripts/check-i18n.mjs`, which fails when a string has no English translation.

### Project layout

```
crates/sheetpair-core/      Compare engine (library + sheetpair-cli)
  src/pairing.rs          Folder scan, file name pairing
  src/reader.rs           Sheet reading with calamine (keeps Excel's absolute row/column numbers)
  src/value.rs            Cell value normalization (spaces, number precision, dates, case, ...)
  src/compare.rs          Sheet comparison (exact / ignore row order, key and similar-row pairing)
  src/report.rs           xlsx report (Korean / English)
  src/i18n.rs             Two-language text for engine messages
  tests/engine.rs         23 engine integration tests
  examples/gen_samples.rs Sample workbook generator
src-tauri/                Tauri app (commands, settings and history storage, events)
src/                      React UI
  i18n/                   UI language switching; English strings in en/
scripts/gen-licenses.mjs  Builds the open source notice list (runs before every build)
scripts/check-i18n.mjs    Missing-translation check
.github/workflows/        Release installer builds
samples/A, samples/B      Sample workbooks for testing
```

### Building from source

#### Prerequisites

- Node.js 22 or later, pnpm 10 (after `corepack enable`, the version in `package.json` `packageManager` is used)
- Rust 1.88 or later (stable, via `rustup`)

```bash
pnpm install --frozen-lockfile
pnpm test          # engine tests (cargo test -p sheetpair-core)
pnpm tauri:dev     # run in development mode (hot reload)
```

#### Windows (10/11, x64)

Needs the **"Desktop development with C++"** workload of Visual Studio 2022 Build Tools and the Rust MSVC toolchain (`rustup default stable-x86_64-pc-windows-msvc`).

```powershell
corepack enable
pnpm install --frozen-lockfile
pnpm tauri:build          # NSIS installer (.exe) + MSI, with the WebView2 offline installer
pnpm tauri:build:lite     # smaller installer without WebView2 (for PCs that already have it)
```

Output: `target\release\bundle\nsis\SheetPair_1.0.0_x64-setup.exe` and `target\release\bundle\msi\SheetPair_1.0.0_x64_en-US.msi` (the MSI installer is in English; the NSIS installer is in Korean).

- The default build uses `webviewInstallMode: offlineInstaller`, so it **installs on PCs without internet** (the `.exe` and `.msi` are each about 300 MB because they carry the WebView2 runtime). Windows 11 and recent Windows 10 already have WebView2, so the `tauri:build:lite` output (a few MB) is enough there.
- The NSIS installer installs per user (no admin rights needed).
- The first build downloads the NSIS and WiX tools and the WebView2 installer once. If the build PC has no internet either, see "Building on an offline network" below.
- Without a code-signing certificate, SmartScreen may warn on first run. With a company certificate, set `bundle.windows.certificateThumbprint` in `tauri.conf.json`.

#### macOS (Apple Silicon)

Needs the Xcode Command Line Tools (`xcode-select --install`).

```bash
corepack enable
pnpm install --frozen-lockfile
pnpm tauri build --target aarch64-apple-darwin          # Apple Silicon only
# One file for Intel Macs too:
rustup target add x86_64-apple-darwin
pnpm tauri build --target universal-apple-darwin
```

Output: `target/aarch64-apple-darwin/release/bundle/dmg/SheetPair_1.0.0_aarch64.dmg` and the `.app`.
An app that isn't signed and notarized with a developer certificate shows an "unidentified developer" warning the first time. Right-click the app in Finder and choose **Open**, or run `xattr -dr com.apple.quarantine /Applications/SheetPair.app`.

#### Linux

```bash
sudo apt install libwebkit2gtk-4.1-dev build-essential libssl-dev libayatana-appindicator3-dev librsvg2-dev
pnpm tauri build --bundles deb      # or rpm, appimage
```

#### Building on an offline network

Download the dependencies on a PC with internet and copy them over.

```bash
# PC with internet
pnpm fetch                                  # cache packages in the pnpm store
cargo vendor > .cargo-vendor-config.toml    # save crates into vendor/
# copy vendor/, put .cargo-vendor-config.toml into .cargo/config.toml, and copy the pnpm store folder

# offline PC
pnpm install --offline --frozen-lockfile
pnpm tauri build -- --offline
```

On Windows, tauri-cli downloads and caches the WebView2 offline installer and the NSIS/WiX tools on the first build. Build once on a Windows PC with internet, then copy the `%LOCALAPPDATA%\tauri` folder.

### How to use

1. In the request bar at the top, choose the **A (base) folder** and the **B (target) folder**. You can also drag folders from your file manager onto the boxes; dropping two folders at once fills A and B in turn.
2. Pick **Ignore row order** or **Exact match** in the mode picker on the left.
3. If needed, change options for this run only in the sub-tabs below (Compare rules / Value normalization / File matching). **Save as defaults** makes them the defaults in Settings.
4. Click **Compare** (`Ctrl/⌘ + Enter`). Press `Esc` to cancel a running comparison.
5. Click a file in the results table or the file list on the left to open its detail tab. Changed rows show the A row above the B row with the changed cells highlighted. **Changed columns only** hides the other columns.
6. **Export report** saves the results as xlsx.

Shortcuts: `Ctrl/⌘ + Enter` compare, `Esc` cancel, `Ctrl/⌘ + ,` settings, `Ctrl/⌘ + W` close tab, middle-click a tab to close it.

### Rules and defaults

#### File matching

| Option | Default | Notes |
|---|---|---|
| Extensions | xlsx, xlsm, xls, xlsb, ods | Other files are ignored |
| Ignore case in file names | On | `Report.xlsx` ↔ `report.XLSX` |
| Pair regardless of extension | Off | When on, `a.xls` ↔ `a.xlsx` |
| Include subfolders | Off | When on, files pair by their relative path |
| Skip temp and hidden files | On | `~$file.xlsx` and files starting with `.` |
| File in one folder only | - | Shown as "Only in A / Only in B" (counted as a difference) |
| Name collisions | - | Two files differing only in case in one folder show in the Warnings tab |

#### Sheets

| Option | Default | Notes |
|---|---|---|
| Sheet pairing | Same name | Can be changed to "by order" |
| Ignore case in sheet names | Off | Settings > Performance |
| Sheet on one side only | - | Sheet status "Only in A / Only in B"; the file is Different |

#### Rows and columns

| Option | Default | Notes |
|---|---|---|
| Compare mode | Ignore row order | Can be changed to Exact match |
| Header row | 1 | Rows 1 to N are compared by position and left out of row matching. 0 means no header |
| Align columns by header name | Off | When on, columns with the same header are compared even if their order differs |
| Key columns | None | Header name, column letter (A) or `#2`. In ignore-row-order mode, leftover rows are paired by key to show which cells changed |
| Ignored columns | None | Leave out columns such as modified timestamps |
| Duplicate rows | Match counts | `A,A,B` ≠ `A,B,B` (SQL `EXCEPT ALL`). "Presence only" works like `EXCEPT` |
| Pair similar rows | On, 50% or more | Without keys, rows that share the most cells are paired and shown as changed rows |
| Ignore blank rows | On | Rows whose cells are all empty are skipped |
| Row count difference in exact mode | - | Extra rows are rows only in A / only in B |
| Row numbers | - | The real Excel row numbers (correct even with blank rows above) |

#### Value normalization (applied to cell values before comparing)

| Option | Default | Notes |
|---|---|---|
| Trim leading/trailing spaces | On | `'ABC '` = `'ABC'` |
| Collapse whitespace and line breaks | Off | |
| Ignore case | Off | |
| Empty string = empty cell | On | `''` and NULL (empty cell) are equal |
| Number precision | 9 decimal places | Removes floating-point noise. `1` = `1.0` always |
| Number-like text as numbers | Off | When on, text `'100'` = number 100. Off by default because codes like `'007'` would become 7 |
| Date-like text as dates | Off | When on, text `'2026-12-16'` = a date cell |
| TRUE/FALSE text as booleans | Off | |
| Values of different types | - | Number 100 and text `'100'` differ by default; the detail view shows the type |
| Dates | - | Date only when the time is 0 (`2026-12-16`), otherwise to the second |

#### File reading (Windows): DRM-protected files

Some companies encrypt Office files with DRM so that only Excel can open them, while you are signed in to the DRM agent. SheetPair's own reader sees only encrypted bytes, and a file that looks like that gets a hint in its error message.

Settings > File reading > **Read files with Microsoft Excel** (off by default, Windows with Excel installed) handles these files the way pywin32 scripts do:

- SheetPair starts its own invisible Excel (it never touches Excel windows you have open), opens each file **read-only** with link updates and macros turned off, and takes the cell values (`Range.Value2`, with `Range.Value` telling which cells are dates). Excel is closed when the comparison ends, also after an error.
- It doesn't decrypt or bypass anything: Excel opens the file through your DRM agent as usual. If the DRM refuses the file or blocks automation, that file shows as an error.
- Files are read one at a time, so it is slower than the built-in reader.
- Reports are saved through Excel too (written to a temporary file that is deleted right after, then saved by Excel as the file you chose), so your company's DRM can apply its policy to the report. Whether it does depends on that policy.
- Password-protected files can't be opened in this mode either.
- Check that this fits your company's security rules before using it on a work PC.

On the CLI the same mode is `--excel`.

#### Performance

| Option | Default | Notes |
|---|---|---|
| Files compared at once | 0 (auto: CPU cores, up to 8) | |
| Byte-identical files match at once | On | Sheets aren't read when the files are identical |
| Detail limit per sheet | 2,000 | Only shortens the lists in the UI and report; counts are always complete |

#### General

Theme: follow system. Language: follow system (Korean when the OS language is Korean, otherwise English). Remember last folders: on. History: 30 runs. Show leading/trailing spaces: on. Hide matching files: off. Open first difference after compare: off.

Settings are stored in `settings.json` and history in `history.json` (the folder is shown in Settings > Data: `%APPDATA%\dev.sheetpair.desktop` on Windows, `~/Library/Application Support/dev.sheetpair.desktop` on macOS). A broken settings file is backed up as `settings.broken.json` and the app starts with defaults.

### CLI (sheetpair-cli)

The same engine runs from the command line, for batch jobs or CI.

```bash
cargo build --release -p sheetpair-core --bin sheetpair-cli
sheetpair-cli <A-folder> <B-folder> [--mode exact|unordered] [--header N] [--key col,...]
      [--ignore col,...] [--recursive] [--report out.xlsx] [--json] [--options opts.json] [--lang ko|en]
      [--excel]
```

`--lang` sets the language of messages and the report; without it the system locale (`LANG`) is used. Exit codes: 0 all same, 1 differences, 2 error. `--options` takes the `compare` part of a JSON file made with settings export.

### Samples and tests

```bash
pnpm samples                                                     # regenerate samples/A and samples/B
cargo run --release -p sheetpair-core --example gen_samples -- /tmp/big --big   # add a 100,000-row file
pnpm test
```

Samples (expected results in ignore-row-order mode):

| File | Content | Result |
|---|---|---|
| 생산실적.xlsx | B only shuffles the row order | Ignore row order: Same / Exact match: Different |
| 설비마스터.xlsx | EQ004 STATUS PM→RUN, EQ006 added in B, shuffled | 1 changed row, 1 row only in B |
| 품질검사.xlsx | Byte-identical copy | Same (fast path) |
| 작업지시.xlsx | Header PLAN_QTY→ORDER_QTY, sheet "이력" only in A | 1 header cell differs, sheet only in A |
| A에만_있음.xlsx / B에만_있음.xlsx | In one folder only | Only in A / Only in B |

### Open source notices

`pnpm gen:licenses` collects the license texts of the npm production dependencies and of the Rust crates linked into the app into `licenses/third-party.json`. It runs automatically before `tauri build`, and the About screen shows it in the "Open source notices" tab.

### License

SheetPair is released under the [MIT License](LICENSE). Bundled open source components keep their own licenses; their full texts are in the About screen's "Open source notices" tab.

---

## 한국어

두 폴더에 있는 엑셀 파일을 **같은 파일명끼리 짝지어 시트별로 비교**하는 오프라인 데스크탑 도구입니다.
DB에서 `ORDER BY` 없이 뽑은 데이터처럼 **행 순서가 달라도 같은 데이터면 일치로 판정**하는 모드를 지원합니다.

![폴더 비교 데모: 순서 무관 모드와 완전 동일 모드](docs/demo-compare.ko.gif)

<details>
<summary>설정 페이지와 정보(About) 화면 보기</summary>

![설정과 정보 화면 데모](docs/demo-settings.ko.gif)

</details>

- 비교 모드 2가지
  - **순서 무관** (기본값): 행을 집합(멀티셋)으로 비교합니다. 순서가 달라도 같은 행이 있으면 일치입니다.
  - **완전 동일**: 같은 위치(행 번호)의 행끼리 비교합니다. 순서가 다르면 불일치입니다.
- Postman 스타일 화면: 왼쪽 아이콘 레일과 사이드바(파일 목록·기록), 탭, 요청 바(모드 선택 + A/B 폴더 + 비교 실행), 옵션 하위 탭, 결과 패널, 상태 바
- 파일별 상세: 시트 목록, 통계, 변경된 행(바뀐 셀 강조), A에만/B에만 있는 행, 헤더 차이
- 별도 **설정 페이지**(일반, 비교 규칙, 값 정규화, 파일 매칭, 파일 읽기, 성능, 데이터)와 설정 내보내기·가져오기
- **회사 DRM이 걸린 파일** (Windows): 설치된 Microsoft Excel로 파일을 읽는 모드를 켤 수 있습니다. [아래 설명](#파일-읽기-windows-drm-파일)
- **정보(About)** 화면에서 버전, 빌드 정보, 라이선스, 오픈소스 고지(318개 패키지) 확인
- **화면 언어 한국어 / English**, **테마 다크 / 라이트 / 시스템 설정 따르기**: 설정 > 일반에서 바꾸면 재시작 없이 바로 적용됩니다. 이미 표시된 결과의 경고·오류 문구도 함께 바뀝니다
- 결과를 엑셀 보고서(요약 / 시트별 / 상세)로 저장. 보고서는 현재 화면 언어로 만들어집니다
- 네트워크를 전혀 사용하지 않습니다 (CSP로 외부 연결 차단). 같은 엔진을 쓰는 CLI `sheetpair-cli` 포함

### 내려받기

[Releases](https://github.com/xgeekover/sheetpair/releases) 페이지에서 운영체제에 맞는 파일을 받으세요.

| OS | 파일 |
|---|---|
| Windows 10/11 (x64) | `SheetPair_<버전>_x64-setup.exe` (권장, WebView2 오프라인 설치본 포함) 또는 `.msi` |
| macOS (Apple Silicon·Intel) | `SheetPair_<버전>_universal.dmg` |
| Linux (x64) | `.deb`, `.rpm`, `.AppImage` |

설치 파일은 `main` 브랜치 기준 Release를 만들면 GitHub Actions(`.github/workflows/release.yml`)가 세 OS에서 빌드해 붙입니다. 코드 서명이 없으므로 Windows SmartScreen, macOS Gatekeeper 경고는 아래 빌드 안내의 방법으로 넘기면 됩니다.

### 기술 스택과 선택 이유

| 구분 | 선택 | 이유 |
|---|---|---|
| 데스크탑 셸 | **Tauri 2** (2.13) | OS 내장 WebView 사용 → 설치 파일 수 MB (Electron은 100MB+). Windows는 WebView2 오프라인 설치 파일을 함께 넣을 수 있어 사내망 PC에 바로 설치됩니다. Tauri 3는 아직 알파라 제외 |
| 비교 엔진 | **Rust** (`crates/sheetpair-core`) | 엑셀 파싱과 비교를 UI 밖 네이티브 코드에서 처리. 10만 행 파일 포함 7개 파일 비교가 약 1초. 파일별 병렬 처리(rayon) |
| 엑셀 읽기 | calamine 0.40 | xlsx, xlsm, xls, xlsb, ods 모두 읽기. 순수 Rust라 외부 런타임 불필요 |
| 보고서 쓰기 | rust_xlsxwriter | 결과 보고서 xlsx 생성 |
| 화면 | React 19 + Vite 8 + Tailwind v4 + TypeScript 5.9 | 익숙한 최신 웹 스택. 상태는 zustand, 큰 목록은 @tanstack/react-virtual로 가상 스크롤 |
| 패키지 | pnpm 10 | 잠금 파일(`pnpm-lock.yaml`) 기준 재현 빌드 |

엑셀 파싱은 전부 Rust 쪽에서 합니다. 화면(WebView)은 결과 JSON만 받으므로 큰 파일도 UI가 멈추지 않습니다.

다국어 처리는 외부 라이브러리 없이 직접 구현했습니다. 화면 문구는 한국어 원문을 키로 쓰고(`t("비교 실행")`) 영어는 `src/i18n/en/*.ts` 에 둡니다. 엔진이 만드는 경고·오류는 `{ ko, en }` 두 언어를 함께 담아 보내므로 언어를 바꾸면 이미 나온 결과도 바로 바뀝니다. `pnpm typecheck` 가 `scripts/check-i18n.mjs` 로 영어 번역이 빠진 문구를 찾아 실패시킵니다.

### 폴더 구조

```
crates/sheetpair-core/      비교 엔진 (라이브러리 + CLI sheetpair-cli)
  src/pairing.rs          폴더 스캔, 파일명 짝짓기
  src/reader.rs           calamine으로 시트 읽기 (엑셀 절대 행·열 좌표 유지)
  src/value.rs            셀 값 정규화 (공백, 숫자 자릿수, 날짜, 대소문자 등)
  src/compare.rs          시트 비교 (완전 동일 / 순서 무관, 키·유사 행 짝짓기)
  src/report.rs           결과 보고서 xlsx (한국어/영어)
  src/i18n.rs             엔진 메시지용 두 언어 텍스트
  tests/engine.rs         엔진 통합 테스트 23개
  examples/gen_samples.rs 샘플 엑셀 생성기
src-tauri/                Tauri 앱 (명령, 설정·기록 저장, 이벤트)
src/                      React 화면
  i18n/                   화면 언어 전환, en/ 에 영어 문구
scripts/gen-licenses.mjs  오픈소스 고지 목록 생성 (빌드 시 자동 실행)
scripts/check-i18n.mjs    번역 누락 검사
.github/workflows/        Release 설치 파일 빌드
samples/A, samples/B      테스트용 샘플 엑셀
```

### 직접 빌드하기

#### 공통 준비물

- Node.js 22 이상, pnpm 10 (`corepack enable` 후 `package.json`의 `packageManager` 버전이 자동 사용됨)
- Rust 1.88 이상 (`rustup` 로 설치, stable)

```bash
pnpm install --frozen-lockfile
pnpm test          # 엔진 테스트 (cargo test -p sheetpair-core)
pnpm tauri:dev     # 개발 모드 실행 (핫 리로드)
```

#### Windows (10/11, x64)

준비물: Visual Studio 2022 Build Tools의 **"C++를 사용한 데스크톱 개발"** 워크로드, Rust MSVC 툴체인(`rustup default stable-x86_64-pc-windows-msvc`).

```powershell
corepack enable
pnpm install --frozen-lockfile
pnpm tauri:build          # NSIS 설치 파일(.exe) + MSI, WebView2 오프라인 설치본 포함
pnpm tauri:build:lite     # WebView2를 넣지 않은 작은 설치 파일 (WebView2가 이미 있는 PC용)
```

결과물: `target\release\bundle\nsis\SheetPair_1.0.0_x64-setup.exe`, `target\release\bundle\msi\SheetPair_1.0.0_x64_en-US.msi` (MSI 설치 화면은 영어, NSIS .exe 설치 화면은 한국어).

- 기본 빌드는 `webviewInstallMode: offlineInstaller` 라서 **인터넷이 없는 PC에서도 설치**됩니다 (WebView2 런타임이 들어가서 `.exe`와 `.msi`가 각각 약 300MB). Windows 11과 최신 Windows 10에는 WebView2가 이미 있으므로, 대상 PC가 그렇다면 `tauri:build:lite` 결과물(수 MB)로 충분합니다.
- NSIS 설치는 현재 사용자 기준(관리자 권한 불필요)이며 한국어/영어 설치 화면을 지원합니다.
- 빌드 PC는 처음 한 번 NSIS·WiX 도구와 WebView2 설치본을 내려받습니다. 빌드 PC도 인터넷이 막혀 있다면 아래 "사내망에서 빌드하기"를 보세요.
- 코드 서명 인증서가 없으면 처음 실행할 때 SmartScreen 경고가 뜰 수 있습니다. 사내 인증서가 있으면 `tauri.conf.json`의 `bundle.windows.certificateThumbprint`에 넣으면 됩니다.

#### macOS (Apple Silicon, Mac mini M4)

준비물: Xcode Command Line Tools (`xcode-select --install`).

```bash
corepack enable
pnpm install --frozen-lockfile
pnpm tauri build --target aarch64-apple-darwin          # Apple Silicon 전용
# Intel 맥까지 한 파일로: 
rustup target add x86_64-apple-darwin
pnpm tauri build --target universal-apple-darwin
```

결과물: `target/aarch64-apple-darwin/release/bundle/dmg/SheetPair_1.0.0_aarch64.dmg` 와 `.app`.
개발자 인증서로 서명·공증하지 않은 앱은 처음 열 때 "확인되지 않은 개발자" 경고가 나옵니다. Finder에서 앱을 우클릭해 **열기**를 누르거나 `xattr -dr com.apple.quarantine /Applications/SheetPair.app` 를 실행하세요.

#### Linux (참고)

```bash
sudo apt install libwebkit2gtk-4.1-dev build-essential libssl-dev libayatana-appindicator3-dev librsvg2-dev
pnpm tauri build --bundles deb      # 또는 rpm, appimage
```

#### 사내망(오프라인)에서 빌드하기

인터넷이 되는 PC에서 의존성을 미리 받아 옮깁니다.

```bash
# 인터넷 되는 PC
pnpm fetch                                  # pnpm 저장소에 패키지 캐시
cargo vendor > .cargo-vendor-config.toml    # vendor/ 폴더에 크레이트 저장
# vendor/, .cargo-vendor-config.toml 내용을 .cargo/config.toml 로, pnpm 저장소 폴더를 함께 복사

# 사내망 PC
pnpm install --offline --frozen-lockfile
pnpm tauri build -- --offline
```

Windows의 WebView2 오프라인 설치본과 NSIS/WiX 도구는 tauri-cli가 처음 빌드할 때 내려받아 캐시합니다. 인터넷 되는 Windows PC에서 한 번 빌드한 뒤 `%LOCALAPPDATA%\tauri` 폴더를 옮기면 됩니다.

### 사용 방법

1. 위쪽 요청 바에서 **A(기준) 폴더**와 **B(대상) 폴더**를 고릅니다. 탐색기에서 폴더를 끌어다 입력칸에 놓아도 되고, 폴더 두 개를 한 번에 놓으면 A/B에 차례로 들어갑니다.
2. 왼쪽 모드 선택에서 **순서 무관** 또는 **완전 동일**을 고릅니다.
3. 필요하면 아래 하위 탭(비교 규칙 / 값 정규화 / 파일 매칭)에서 이번 비교에만 쓸 옵션을 바꿉니다. **기본값으로 저장**을 누르면 설정의 기본값이 됩니다.
4. **비교 실행** (`Ctrl/⌘ + Enter`). 진행 중에는 `Esc` 로 취소합니다.
5. 결과 표나 왼쪽 파일 목록에서 파일을 누르면 상세 탭이 열립니다. 변경된 행은 A행/B행을 위아래로 보여 주고 바뀐 셀을 강조합니다. **변경된 열만** 을 켜면 다른 열만 남깁니다.
6. **보고서 내보내기** 로 결과를 xlsx로 저장합니다.

단축키: `Ctrl/⌘ + Enter` 비교 실행, `Esc` 취소, `Ctrl/⌘ + ,` 설정, `Ctrl/⌘ + W` 탭 닫기, 탭 가운데 클릭으로 닫기.

### 판정 규칙과 기본값

#### 파일 매칭

| 항목 | 기본값 | 설명 |
|---|---|---|
| 비교할 확장자 | xlsx, xlsm, xls, xlsb, ods | 그 외 파일은 무시 |
| 파일명 대소문자 무시 | 켬 | `Report.xlsx` ↔ `report.XLSX` |
| 확장자 무시하고 짝짓기 | 끔 | 켜면 `a.xls` ↔ `a.xlsx` |
| 하위 폴더 포함 | 끔 | 켜면 하위 폴더 경로까지 같은 파일끼리 짝지음 |
| 임시·숨김 파일 제외 | 켬 | `~$파일.xlsx`, `.`으로 시작하는 파일 |
| 한쪽에만 있는 파일 | - | "A에만 있음 / B에만 있음"으로 표시 (불일치로 집계) |
| 짝이 겹칠 때 | - | 대소문자만 다른 파일이 한 폴더에 둘 있으면 경고 탭에 표시 |

#### 시트

| 항목 | 기본값 | 설명 |
|---|---|---|
| 시트 짝짓기 | 이름이 같은 시트끼리 | "순서대로"로 바꿀 수 있음 |
| 시트 이름 대소문자 무시 | 끔 | 설정 > 성능 |
| 한쪽에만 있는 시트 | - | 시트 상태 "A에만/B에만", 파일은 불일치 |

#### 행·열 비교

| 항목 | 기본값 | 설명 |
|---|---|---|
| 비교 모드 | 순서 무관 | 완전 동일로 바꿀 수 있음 |
| 헤더 행 | 1 | 1행~N행은 위치 기준으로 따로 비교하고 행 매칭에서 제외. 0이면 헤더 없음 |
| 헤더 이름으로 컬럼 맞추기 | 끔 | 켜면 컬럼 순서가 달라도 같은 헤더끼리 비교 |
| 키 컬럼 | 없음 | 헤더 이름, 열 문자(A), `#2` 로 지정. 순서 무관 모드에서 남은 행을 키로 짝지어 바뀐 셀을 보여 줌 |
| 비교 제외 컬럼 | 없음 | 수정일시 같은 컬럼 제외 |
| 중복 행 처리 | 개수까지 일치 | `A,A,B` ≠ `A,B,B` (SQL `EXCEPT ALL`). "존재만 확인"은 `EXCEPT` |
| 비슷한 행 짝짓기 | 켬, 50% 이상 | 키가 없을 때 셀이 가장 많이 같은 행끼리 짝지어 "변경된 행"으로 표시 |
| 빈 행 무시 | 켬 | 모든 셀이 빈 행은 제외 |
| 완전 동일 모드의 행 수 차이 | - | 남는 행은 A에만/B에만 있는 행 |
| 행 번호 | - | 엑셀 화면의 실제 행 번호 (위쪽 빈 행이 있어도 맞음) |

#### 값 정규화 (비교 전에 셀 값을 맞추는 규칙)

| 항목 | 기본값 | 설명 |
|---|---|---|
| 앞뒤 공백 제거 | 켬 | `'ABC '` = `'ABC'` |
| 연속 공백·줄바꿈을 한 칸으로 | 끔 | |
| 대소문자 무시 | 끔 | |
| 빈 문자열 = 빈 셀 | 켬 | `''` 와 NULL(빈 셀)을 같게 봄 |
| 숫자 비교 자릿수 | 소수 9자리 | 부동소수 오차 제거. `1` = `1.0` 은 항상 같음 |
| 숫자 모양 문자를 숫자로 | 끔 | 켜면 텍스트 `'100'` = 숫자 100. `'007'` 같은 코드가 7이 되므로 기본은 끔 |
| 날짜 모양 문자를 날짜로 | 끔 | 켜면 텍스트 `'2026-12-16'` = 날짜 셀 |
| TRUE/FALSE 문자를 논리값으로 | 끔 | |
| 타입이 다른 값 | - | 숫자 100 과 문자 `'100'` 은 기본적으로 다름. 상세 화면에 타입 표시 |
| 날짜 | - | 시각이 0이면 날짜만 비교 (`2026-12-16`), 아니면 초까지 |

#### 파일 읽기 (Windows): DRM 파일

회사에 따라 DRM으로 오피스 파일을 암호화해서, DRM에 로그인한 상태의 엑셀에서만 열리게 합니다. SheetPair가 직접 읽으면 암호화된 내용만 보이고, 그런 파일로 보이면 오류 메시지에 안내가 붙습니다.

설정 > 파일 읽기 > **Microsoft Excel로 파일 읽기** (기본값 꺼짐, Excel이 설치된 Windows)를 켜면 pywin32 스크립트와 같은 방식으로 읽습니다.

- SheetPair가 보이지 않는 엑셀을 따로 띄우고(열어 둔 엑셀 창은 건드리지 않음), 파일을 **읽기 전용**으로 열어 링크 갱신과 매크로를 끈 채 셀 값만 가져옵니다 (`Range.Value2`, 날짜 여부는 `Range.Value`). 비교가 끝나면 오류가 나도 엑셀을 닫습니다.
- 복호화하거나 우회하지 않습니다. 엑셀이 평소처럼 DRM 에이전트를 거쳐 파일을 엽니다. DRM이 파일이나 자동화를 막으면 그 파일은 오류로 표시됩니다.
- 한 번에 한 파일씩 읽어서 직접 읽을 때보다 느립니다.
- 보고서도 엑셀로 저장합니다 (임시 파일에 쓴 뒤 바로 지우고, 엑셀이 고른 위치에 다시 저장). 그래서 회사 DRM이 보고서에도 정책을 적용할 수 있습니다. 적용 여부는 그 정책에 따라 다릅니다.
- 암호가 걸린 파일은 이 모드에서도 열 수 없습니다.
- 회사 PC에서 쓰기 전에 사내 보안 규정에 맞는지 확인해 주세요.

CLI에서는 `--excel` 옵션이 같은 모드입니다.

#### 성능

| 항목 | 기본값 | 설명 |
|---|---|---|
| 동시에 비교할 파일 수 | 0 (자동, CPU 코어 수, 최대 8) | |
| 바이트가 같은 파일은 바로 일치 | 켬 | 파일 내용이 완전히 같으면 시트를 읽지 않음 |
| 시트당 상세 표시 한도 | 2,000 | 화면·보고서 목록만 자름. 건수 통계는 항상 전체 |

#### 일반

테마 시스템 설정 따르기, 언어 시스템 설정 따르기(운영체제 언어가 한국어면 한국어, 아니면 영어), 마지막 폴더 기억 켬, 기록 30개 보관, 앞뒤 공백 표시 켬, 일치한 파일 숨기기 끔, 비교 후 첫 불일치 파일 열기 끔.

설정은 `settings.json`, 기록은 `history.json` 으로 저장됩니다 (위치는 설정 > 데이터에 표시. Windows `%APPDATA%\dev.sheetpair.desktop`, macOS `~/Library/Application Support/dev.sheetpair.desktop`). 설정 파일이 깨지면 `settings.broken.json` 으로 백업하고 기본값으로 시작합니다.

### CLI (sheetpair-cli)

같은 엔진을 명령줄에서 쓸 수 있습니다. 배치나 CI에서 활용할 수 있습니다.

```bash
cargo build --release -p sheetpair-core --bin sheetpair-cli
sheetpair-cli <A폴더> <B폴더> [--mode exact|unordered] [--header N] [--key 컬럼,...]
      [--ignore 컬럼,...] [--recursive] [--report out.xlsx] [--json] [--options opts.json] [--lang ko|en]
      [--excel]
```

출력 문구와 보고서 언어는 `--lang` 으로 정하고, 없으면 시스템 로캘(`LANG`)을 따릅니다. 종료 코드: 0 모두 일치, 1 차이 있음, 2 오류. `--options` 에는 설정 내보내기로 만든 JSON의 `compare` 부분 형식을 씁니다.

### 샘플과 테스트

```bash
pnpm samples                                                     # samples/A, samples/B 다시 생성
cargo run --release -p sheetpair-core --example gen_samples -- /tmp/big --big   # 10만 행 파일 추가
pnpm test
```

샘플 구성 (순서 무관 모드 기준 예상 결과):

| 파일 | 내용 | 결과 |
|---|---|---|
| 생산실적.xlsx | B는 행 순서만 섞음 | 순서 무관: 일치 / 완전 동일: 불일치 |
| 설비마스터.xlsx | EQ004 STATUS PM→RUN, B에 EQ006 추가, 순서 섞음 | 변경 1행, B에만 1행 |
| 품질검사.xlsx | 바이트까지 같은 복사본 | 일치 (빠른 경로) |
| 작업지시.xlsx | 헤더 PLAN_QTY→ORDER_QTY, "이력" 시트는 A에만 | 헤더 1셀 차이, 시트 A에만 |
| A에만_있음.xlsx / B에만_있음.xlsx | 한쪽 폴더에만 있음 | A에만 / B에만 |

### 오픈소스 고지

`pnpm gen:licenses` 가 npm 운영 의존성과 앱에 링크되는 Rust 크레이트의 라이선스 전문을 모아 `licenses/third-party.json` 을 만듭니다. `tauri build` 전에 자동으로 실행되며, 정보 화면의 "오픈소스 고지" 탭에서 볼 수 있습니다.

SheetPair는 [MIT 라이선스](LICENSE)로 배포됩니다. 함께 포함된 오픈소스 구성 요소는 각자의 라이선스를 따르며, 정보 화면의 "오픈소스 고지" 탭에서 전문을 볼 수 있습니다.
