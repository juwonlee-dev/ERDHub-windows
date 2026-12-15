# ERDHub for Windows

실시간 협업 ERD 편집기 [ERDHub](https://erd-hub.kro.kr)의 Windows 데스크톱 앱입니다.
앱은 웹 서비스(https://erd-hub.kro.kr)를 그대로 띄우는 셸이라, 웹에 기능이 추가·수정되면 앱을 다시 설치하지 않아도 바로 반영됩니다.

## 설치

1. [Releases](https://github.com/juwonlee-dev/ERDHub-windows/releases/latest)에서 설치 파일을 받습니다.
   - `ERDHub_x.y.z_x64-setup.exe`: 설치 마법사(권장, 관리자 권한 없이 현재 사용자에게 설치)
   - `ERDHub_x.y.z_x64_ko-KR.msi`: MSI 설치 파일(모든 사용자에게 설치, 관리자 권한 필요)
2. 설치 파일을 실행합니다. 이 앱은 코드 서명 인증서가 없어 **"Windows의 PC 보호"(SmartScreen) 경고**가 뜹니다.
   **추가 정보** → **실행**을 누르면 설치가 이어집니다.
3. Microsoft Edge WebView2 런타임이 없으면 설치 중에 자동으로 내려받습니다(Windows 10/11 대부분은 이미 있습니다).

지우려면 **설정 → 앱 → 설치된 앱**에서 ERDHub를 제거합니다.

## 구조

- **원격 웹 셸**: 앱에 들어 있는 것은 연결 확인 페이지(`dist/`)뿐입니다. 서버에 닿으면 https://erd-hub.kro.kr 로 넘어가고, 닿지 않으면 안내와 "다시 시도" 단추를 보여 주며 네트워크가 돌아오면 자동으로 다시 시도합니다.
- **Rust(Tauri 2) 쪽이 맡는 일** (`src-tauri/src/main.rs`)
  - 창 만들기, 두 번 실행하면 기존 창을 앞으로 가져오기(단일 실행)
  - `target="_blank"`·`window.open`: ERDHub 주소는 앱 창으로, 다른 사이트는 기본 브라우저로 엽니다.
  - 내보내기 다운로드: 다운로드 폴더에 이름이 겹치지 않게 저장하고 끝나면 폴더를 엽니다.
  - Google 로그인: 앱 안 웹뷰(WebView2)에서 웹과 같은 방식으로 진행합니다.
- **보안**: 원격 페이지에는 앱 API(IPC) 권한을 주지 않습니다. 웹 페이지는 일반 브라우저와 같은 권한만 가집니다.
- **실시간 협업 최적화**: 협업(Yjs) WebSocket은 웹뷰에서 서버로 바로 연결되며 Rust가 중간에 끼지 않아 브라우저와 지연이 같습니다.
  데스크톱 앱에서만 생기는 문제는 창을 최소화하거나 가렸을 때 웹뷰가 타이머를 늦추는 백그라운드 감속인데,
  협업 연결은 30초 동안 메시지가 없으면 끊기므로 감속되면 재연결이 반복될 수 있습니다.
  그래서 WebView2의 백그라운드 감속(`--disable-background-timer-throttling` 등)을 끕니다.

## 개발

필요한 것: [Rust](https://rustup.rs), Node.js 20 이상, Visual Studio Build Tools(“C++를 사용한 데스크톱 개발”, Windows SDK 포함).

```sh
npm install
npm run tauri dev     # 개발 실행
npm run tauri build   # 설치 파일 만들기 → src-tauri/target/release/bundle/{nsis,msi}
```

아이콘은 `src-tauri/icons/source.svg`에서 만듭니다: `npx tauri icon src-tauri/icons/source.svg`

## 배포

- `main`에 푸시하면 GitHub Actions(windows-latest)가 설치 파일까지 빌드해 확인합니다.
- `v*` 태그(예: `v0.1.0`)를 푸시하면 설치 파일을 GitHub Release에 올립니다. 버전은 `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml`, `package.json`에서 함께 올립니다.

## 라이선스

[PolyForm Noncommercial 1.0.0](LICENSE) — 비상업적 용도로만 사용할 수 있습니다.
