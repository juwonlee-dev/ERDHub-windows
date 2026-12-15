// 릴리스 빌드에서 콘솔 창을 띄우지 않는다
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Mutex;

use tauri::webview::{DownloadEvent, NewWindowResponse};
use tauri::{AppHandle, Manager, Url, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_opener::OpenerExt;

/// 앱이 띄우는 서비스의 호스트. 이 호스트의 새 창은 앱 창으로, 나머지는 기본 브라우저로 연다
const HOST: &str = "erd-hub.kro.kr";

/// 맥 WKWebView 기본 UA에는 Safari 표기가 없어 Google 로그인이 막히므로 Safari와 같은 UA를 쓴다
#[cfg(target_os = "macos")]
const MAC_USER_AGENT: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Safari/605.1.15";

/// 실시간 협업(WebSocket) 연결이 창을 가렸을 때 느려지지 않도록 백그라운드 감속을 끈다.
/// wry 기본 인자(--disable-features=...)를 덮어쓰므로 같이 넣는다
#[cfg(target_os = "windows")]
const WEBVIEW2_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection \
--disable-background-timer-throttling --disable-renderer-backgrounding --disable-backgrounding-occluded-windows";

static NEXT_WINDOW: AtomicU32 = AtomicU32::new(1);

fn main() {
    tauri::Builder::default()
        // 두 번째 실행은 새 프로세스 대신 기존 창을 앞으로 가져온다
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.unminimize();
                let _ = w.set_focus();
            }
        }))
        // 플러그인이 모든 페이지에 넣는 링크 가로채기 스크립트는 IPC가 필요해 원격 페이지에서 실패한다.
        // 새 창 링크는 on_new_window가 처리하므로 끈다
        .plugin(
            tauri_plugin_opener::Builder::new()
                .open_js_links_on_click(false)
                .build(),
        )
        .setup(|app| {
            // 첫 화면은 앱에 든 연결 확인 페이지(dist/index.html). 서버에 닿으면 서비스로 넘어간다
            open_window(app.handle(), "main", WebviewUrl::App("index.html".into()))?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("ERDHub를 시작하지 못했습니다");
}

fn open_window(app: &AppHandle, label: &str, url: WebviewUrl) -> tauri::Result<()> {
    let for_new_window = app.clone();
    let saved: Mutex<HashMap<Url, PathBuf>> = Mutex::default();

    let builder = WebviewWindowBuilder::new(app, label, url)
        .title("ERDHub")
        .inner_size(1440.0, 900.0)
        .min_inner_size(1024.0, 640.0)
        .center()
        // target="_blank"·window.open: 같은 서비스는 앱 창, 다른 사이트는 기본 브라우저
        .on_new_window(move |url, _features| {
            if url.host_str() == Some(HOST) {
                let app = for_new_window.clone();
                // 웹뷰 콜백 안에서 바로 창을 만들면 멈출 수 있어 다른 스레드에서 연다
                std::thread::spawn(move || {
                    let label = format!("window-{}", NEXT_WINDOW.fetch_add(1, Ordering::Relaxed));
                    let _ = open_window(&app, &label, WebviewUrl::External(url));
                });
            } else {
                let _ = for_new_window.opener().open_url(url.as_str(), None::<&str>);
            }
            NewWindowResponse::Deny
        })
        // 내보내기(SQL·PNG·PDF 등)는 다운로드 폴더에 같은 이름을 피해 저장하고, 끝나면 폴더에서 보여 준다
        .on_download(move |webview, event| {
            match event {
                DownloadEvent::Requested { url, destination } => {
                    if let Ok(dir) = webview.path().download_dir() {
                        let name = destination
                            .file_name()
                            .map(PathBuf::from)
                            .unwrap_or_else(|| PathBuf::from("download"));
                        *destination = unique_path(&dir, &name);
                        saved.lock().unwrap().insert(url, destination.clone());
                    }
                }
                DownloadEvent::Finished { url, path, success } => {
                    // 맥은 path가 항상 비어 있어 요청 때 정한 경로를 쓴다
                    let chosen = saved.lock().unwrap().remove(&url);
                    if success {
                        if let Some(p) = path.or(chosen) {
                            let _ = webview.opener().reveal_item_in_dir(p);
                        }
                    }
                }
                _ => {}
            }
            true
        });

    #[cfg(target_os = "windows")]
    let builder = builder.additional_browser_args(WEBVIEW2_ARGS);

    #[cfg(target_os = "macos")]
    let builder = builder
        .user_agent(MAC_USER_AGENT)
        .background_throttling(tauri::utils::config::BackgroundThrottlingPolicy::Disabled);

    builder.build()?;
    Ok(())
}

/// dir 안에서 name과 겹치지 않는 경로. 있으면 "이름 (1).확장자" 식으로 번호를 붙인다
fn unique_path(dir: &Path, name: &Path) -> PathBuf {
    let stem = name.file_stem().and_then(|s| s.to_str()).unwrap_or("download");
    let ext = name.extension().and_then(|s| s.to_str());
    let mut path = dir.join(name);
    let mut n = 1;
    while path.exists() {
        path = dir.join(match ext {
            Some(ext) => format!("{stem} ({n}).{ext}"),
            None => format!("{stem} ({n})"),
        });
        n += 1;
    }
    path
}
