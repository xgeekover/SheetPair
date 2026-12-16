# SheetPair

두 폴더에 있는 엑셀 파일을 **같은 파일명끼리 짝지어 시트별로 비교**하는 오프라인 데스크탑 도구입니다.
DB에서 `ORDER BY` 없이 뽑은 데이터처럼 **행 순서가 달라도 같은 데이터면 일치로 판정**하는 모드를 지원합니다.

![폴더 비교 데모: 순서 무관 모드와 완전 동일 모드](docs/demo-compare.gif)

<details>
<summary>설정 페이지와 정보(About) 화면 보기</summary>

![설정과 정보 화면 데모](docs/demo-settings.gif)

</details>

- 비교 모드 2가지
  - **순서 무관** (기본값): 행을 집합(멀티셋)으로 비교합니다. 순서가 달라도 같은 행이 있으면 일치입니다.
  - **완전 동일**: 같은 위치(행 번호)의 행끼리 비교합니다. 순서가 다르면 불일치입니다.
- Postman 스타일 화면: 왼쪽 아이콘 레일과 사이드바(파일 목록·기록), 탭, 요청 바(모드 선택 + A/B 폴더 + 비교 실행), 옵션 하위 탭, 결과 패널, 상태 바
- 파일별 상세: 시트 목록, 통계, 변경된 행(바뀐 셀 강조), A에만/B에만 있는 행, 헤더 차이
- 별도 **설정 페이지**(일반, 비교 규칙, 값 정규화, 파일 매칭, 성능, 데이터)와 설정 내보내기·가져오기
- **정보(About)** 화면에서 버전, 빌드 정보, 라이선스, 오픈소스 고지(318개 패키지) 확인
- 결과를 엑셀 보고서(요약 / 시트별 / 상세)로 저장
- 네트워크를 전혀 사용하지 않습니다 (CSP로 외부 연결 차단). 같은 엔진을 쓰는 CLI `sheetpair-cli` 포함

## 기술 스택과 선택 이유

| 구분 | 선택 | 이유 |
|---|---|---|
| 데스크탑 셸 | **Tauri 2** (2.13) | OS 내장 WebView 사용 → 설치 파일 수 MB (Electron은 100MB+). Windows는 WebView2 오프라인 설치 파일을 함께 넣을 수 있어 사내망 PC에 바로 설치됩니다. Tauri 3는 아직 알파라 제외 |
| 비교 엔진 | **Rust** (`crates/sheetpair-core`) | 엑셀 파싱과 비교를 UI 밖 네이티브 코드에서 처리. 10만 행 파일 포함 7개 파일 비교가 약 1초. 파일별 병렬 처리(rayon) |
| 엑셀 읽기 | calamine 0.40 | xlsx, xlsm, xls, xlsb, ods 모두 읽기. 순수 Rust라 외부 런타임 불필요 |
| 보고서 쓰기 | rust_xlsxwriter | 결과 보고서 xlsx 생성 |
| 화면 | React 19 + Vite 8 + Tailwind v4 + TypeScript 5.9 | 익숙한 최신 웹 스택. 상태는 zustand, 큰 목록은 @tanstack/react-virtual로 가상 스크롤 |
| 패키지 | pnpm 10 | 잠금 파일(`pnpm-lock.yaml`) 기준 재현 빌드 |

엑셀 파싱은 전부 Rust 쪽에서 합니다. 화면(WebView)은 결과 JSON만 받으므로 큰 파일도 UI가 멈추지 않습니다.

## 폴더 구조

```
crates/sheetpair-core/      비교 엔진 (라이브러리 + CLI sheetpair-cli)
  src/pairing.rs          폴더 스캔, 파일명 짝짓기
  src/reader.rs           calamine으로 시트 읽기 (엑셀 절대 행·열 좌표 유지)
  src/value.rs            셀 값 정규화 (공백, 숫자 자릿수, 날짜, 대소문자 등)
  src/compare.rs          시트 비교 (완전 동일 / 순서 무관, 키·유사 행 짝짓기)
  src/report.rs           결과 보고서 xlsx
  tests/engine.rs         엔진 통합 테스트 21개
  examples/gen_samples.rs 샘플 엑셀 생성기
src-tauri/                Tauri 앱 (명령, 설정·기록 저장, 이벤트)
src/                      React 화면
scripts/gen-licenses.mjs  오픈소스 고지 목록 생성 (빌드 시 자동 실행)
samples/A, samples/B      테스트용 샘플 엑셀
```

## 빌드와 실행

### 공통 준비물

- Node.js 22 이상, pnpm 10 (`corepack enable` 후 `package.json`의 `packageManager` 버전이 자동 사용됨)
- Rust 1.88 이상 (`rustup` 로 설치, stable)

```bash
pnpm install --frozen-lockfile
pnpm test          # 엔진 테스트 (cargo test -p sheetpair-core)
pnpm tauri:dev     # 개발 모드 실행 (핫 리로드)
```

### Windows (10/11, x64)

준비물: Visual Studio 2022 Build Tools의 **"C++를 사용한 데스크톱 개발"** 워크로드, Rust MSVC 툴체인(`rustup default stable-x86_64-pc-windows-msvc`).

```powershell
corepack enable
pnpm install --frozen-lockfile
pnpm tauri:build          # NSIS 설치 파일(.exe) + MSI, WebView2 오프라인 설치본 포함
pnpm tauri:build:lite     # WebView2를 넣지 않은 작은 설치 파일 (WebView2가 이미 있는 PC용)
```

결과물: `target\release\bundle\nsis\SheetPair_1.0.0_x64-setup.exe`, `target\release\bundle\msi\SheetPair_1.0.0_x64_en-US.msi` (MSI 설치 화면은 영어, NSIS .exe 설치 화면은 한국어).

- 기본 빌드는 `webviewInstallMode: offlineInstaller` 라서 **인터넷이 없는 PC에서도 설치**됩니다 (설치 파일이 약 130MB 이상 커짐). Windows 11과 최신 Windows 10에는 WebView2가 이미 있으므로, 대상 PC가 그렇다면 `tauri:build:lite` 결과물(수 MB)로 충분합니다.
- NSIS 설치는 현재 사용자 기준(관리자 권한 불필요)이며 한국어/영어 설치 화면을 지원합니다.
- 빌드 PC는 처음 한 번 NSIS·WiX 도구와 WebView2 설치본을 내려받습니다. 빌드 PC도 인터넷이 막혀 있다면 아래 "사내망에서 빌드하기"를 보세요.
- 코드 서명 인증서가 없으면 처음 실행할 때 SmartScreen 경고가 뜰 수 있습니다. 사내 인증서가 있으면 `tauri.conf.json`의 `bundle.windows.certificateThumbprint`에 넣으면 됩니다.

### macOS (Apple Silicon, Mac mini M4)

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

### Linux (참고)

```bash
sudo apt install libwebkit2gtk-4.1-dev build-essential libssl-dev libayatana-appindicator3-dev librsvg2-dev
pnpm tauri build --bundles deb      # 또는 rpm, appimage
```

### 사내망(오프라인)에서 빌드하기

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

## 사용 방법

1. 위쪽 요청 바에서 **A(기준) 폴더**와 **B(대상) 폴더**를 고릅니다. 탐색기에서 폴더를 끌어다 입력칸에 놓아도 되고, 폴더 두 개를 한 번에 놓으면 A/B에 차례로 들어갑니다.
2. 왼쪽 모드 선택에서 **순서 무관** 또는 **완전 동일**을 고릅니다.
3. 필요하면 아래 하위 탭(비교 규칙 / 값 정규화 / 파일 매칭)에서 이번 비교에만 쓸 옵션을 바꿉니다. **기본값으로 저장**을 누르면 설정의 기본값이 됩니다.
4. **비교 실행** (`Ctrl/⌘ + Enter`). 진행 중에는 `Esc` 로 취소합니다.
5. 결과 표나 왼쪽 파일 목록에서 파일을 누르면 상세 탭이 열립니다. 변경된 행은 A행/B행을 위아래로 보여 주고 바뀐 셀을 강조합니다. **변경된 열만** 을 켜면 다른 열만 남깁니다.
6. **보고서 내보내기** 로 결과를 xlsx로 저장합니다.

단축키: `Ctrl/⌘ + Enter` 비교 실행, `Esc` 취소, `Ctrl/⌘ + ,` 설정, `Ctrl/⌘ + W` 탭 닫기, 탭 가운데 클릭으로 닫기.

## 판정 규칙과 기본값

### 파일 매칭

| 항목 | 기본값 | 설명 |
|---|---|---|
| 비교할 확장자 | xlsx, xlsm, xls, xlsb, ods | 그 외 파일은 무시 |
| 파일명 대소문자 무시 | 켬 | `Report.xlsx` ↔ `report.XLSX` |
| 확장자 무시하고 짝짓기 | 끔 | 켜면 `a.xls` ↔ `a.xlsx` |
| 하위 폴더 포함 | 끔 | 켜면 하위 폴더 경로까지 같은 파일끼리 짝지음 |
| 임시·숨김 파일 제외 | 켬 | `~$파일.xlsx`, `.`으로 시작하는 파일 |
| 한쪽에만 있는 파일 | - | "A에만 있음 / B에만 있음"으로 표시 (불일치로 집계) |
| 짝이 겹칠 때 | - | 대소문자만 다른 파일이 한 폴더에 둘 있으면 경고 탭에 표시 |

### 시트

| 항목 | 기본값 | 설명 |
|---|---|---|
| 시트 짝짓기 | 이름이 같은 시트끼리 | "순서대로"로 바꿀 수 있음 |
| 시트 이름 대소문자 무시 | 끔 | 설정 > 성능 |
| 한쪽에만 있는 시트 | - | 시트 상태 "A에만/B에만", 파일은 불일치 |

### 행·열 비교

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

### 값 정규화 (비교 전에 셀 값을 맞추는 규칙)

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

### 성능

| 항목 | 기본값 | 설명 |
|---|---|---|
| 동시에 비교할 파일 수 | 0 (자동, CPU 코어 수, 최대 8) | |
| 바이트가 같은 파일은 바로 일치 | 켬 | 파일 내용이 완전히 같으면 시트를 읽지 않음 |
| 시트당 상세 표시 한도 | 2,000 | 화면·보고서 목록만 자름. 건수 통계는 항상 전체 |

### 일반

테마 시스템 따르기, 마지막 폴더 기억 켬, 기록 30개 보관, 앞뒤 공백 표시 켬, 일치한 파일 숨기기 끔, 비교 후 첫 불일치 파일 열기 끔.

설정은 `settings.json`, 기록은 `history.json` 으로 저장됩니다 (위치는 설정 > 데이터에 표시. Windows `%APPDATA%\dev.sheetpair.desktop`, macOS `~/Library/Application Support/dev.sheetpair.desktop`). 설정 파일이 깨지면 `settings.broken.json` 으로 백업하고 기본값으로 시작합니다.

## CLI (sheetpair-cli)

같은 엔진을 명령줄에서 쓸 수 있습니다. 배치나 CI에서 활용할 수 있습니다.

```bash
cargo build --release -p sheetpair-core --bin sheetpair-cli
sheetpair-cli <A폴더> <B폴더> [--mode exact|unordered] [--header N] [--key 컬럼,...]
      [--ignore 컬럼,...] [--recursive] [--report out.xlsx] [--json] [--options opts.json]
```

종료 코드: 0 모두 일치, 1 차이 있음, 2 오류. `--options` 에는 설정 내보내기로 만든 JSON의 `compare` 부분 형식을 씁니다.

## 샘플과 테스트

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

## 오픈소스 고지

`pnpm gen:licenses` 가 npm 운영 의존성과 앱에 링크되는 Rust 크레이트의 라이선스 전문을 모아 `licenses/third-party.json` 을 만듭니다. `tauri build` 전에 자동으로 실행되며, 정보 화면의 "오픈소스 고지" 탭에서 볼 수 있습니다.

SheetPair는 [MIT 라이선스](LICENSE)로 배포됩니다. 함께 포함된 오픈소스 구성 요소는 각자의 라이선스를 따르며, 정보 화면의 "오픈소스 고지" 탭에서 전문을 볼 수 있습니다.
