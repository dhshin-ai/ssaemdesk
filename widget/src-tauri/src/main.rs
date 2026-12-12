// 쌤데스크 윈도우 위젯
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{AppHandle, Manager, WebviewWindow};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};
use tauri_plugin_opener::OpenerExt;

fn err(e: impl ToString) -> String {
    e.to_string()
}

/// 창 고정 방식: "normal"(일반) · "top"(항상 위) · "bottom"(바탕화면에 고정)
#[tauri::command]
fn set_pin(window: WebviewWindow, mode: String) -> Result<(), String> {
    window.set_always_on_bottom(false).map_err(err)?;
    window.set_always_on_top(mode == "top").map_err(err)?;
    if mode == "bottom" {
        window.set_always_on_bottom(true).map_err(err)?;
    }
    Ok(())
}

#[tauri::command]
fn start_drag(window: WebviewWindow) -> Result<(), String> {
    window.start_dragging().map_err(err)
}

#[tauri::command]
fn win_minimize(window: WebviewWindow) -> Result<(), String> {
    window.minimize().map_err(err)
}

#[tauri::command]
fn win_close(window: WebviewWindow) -> Result<(), String> {
    window.close().map_err(err)
}

#[tauri::command]
fn autostart_get(app: AppHandle) -> bool {
    app.autolaunch().is_enabled().unwrap_or(false)
}

#[tauri::command]
fn autostart_set(app: AppHandle, on: bool) -> Result<(), String> {
    let m = app.autolaunch();
    if on { m.enable() } else { m.disable() }.map_err(err)
}

/// 인스타 링크 같은 바깥 주소는 기본 브라우저로 연다
#[tauri::command]
fn open_url(app: AppHandle, url: String) -> Result<(), String> {
    if !url.starts_with("https://") {
        return Err("https 주소만 열 수 있어요".into());
    }
    app.opener().open_url(url, None::<&str>).map_err(err)
}

fn main() {
    tauri::Builder::default()
        // 두 번 실행하면 새 창 대신 이미 떠 있는 창을 앞으로
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.unminimize();
                let _ = w.show();
                let _ = w.set_focus();
            }
        }))
        // 창 위치·크기 기억
        .plugin(tauri_plugin_window_state::Builder::default().build())
        // 윈도우 시작 시 자동 실행
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, None))
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            set_pin,
            start_drag,
            win_minimize,
            win_close,
            autostart_get,
            autostart_set,
            open_url
        ])
        .run(tauri::generate_context!())
        .expect("쌤데스크를 시작하지 못했어요");
}
