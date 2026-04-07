use serde::Serialize;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, State, Wry};

const DEFAULT_SINGBOX_PATH: &str = "sing-box";
const DEFAULT_SINGBOX_CONFIG: &str = "config.json";
const MENU_START: &str = "start";
const MENU_STOP: &str = "stop";
const MENU_SHOW: &str = "show";
const MENU_EXIT: &str = "exit";
const EVENT_STATUS: &str = "singbox-status";

struct ManagedProcess(Mutex<Option<Child>>);

#[derive(Serialize, Clone)]
struct StatusPayload {
    running: bool,
    status: String,
    executable: String,
    config_path: String,
    pid: Option<u32>,
}

#[tauri::command]
fn get_status(state: State<'_, ManagedProcess>) -> StatusPayload {
    status_payload(&state)
}

#[tauri::command]
fn start_singbox(app: AppHandle<Wry>, state: State<'_, ManagedProcess>) -> Result<StatusPayload, String> {
    let executable = singbox_path();
    let mut guard = state.0.lock().map_err(|e| e.to_string())?;

    if let Some(child) = guard.as_mut() {
        match child.try_wait() {
            Ok(Some(_)) => {
                *guard = None;
            }
            Ok(None) => {
                drop(guard);
                return Ok(emit_and_build_status(&app, &state));
            }
            Err(err) => {
                *guard = None;
                return Err(format!("检查 sing-box 进程状态失败: {err}"));
            }
        }
    }

    let mut command = Command::new(&executable);
    command.arg("run");

    let config_path = singbox_config_path();
    if Path::new(&config_path).exists() {
        command.arg("-c").arg(&config_path);
    }

    let child = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|err| format!("启动 sing-box 失败，请确认 `{}` 在 PATH 中或稍后改成可配置路径。原始错误: {}", executable, err))?;

    *guard = Some(child);
    drop(guard);

    Ok(emit_and_build_status(&app, &state))
}

#[tauri::command]
fn stop_singbox(app: AppHandle<Wry>, state: State<'_, ManagedProcess>) -> Result<StatusPayload, String> {
    let mut guard = state.0.lock().map_err(|e| e.to_string())?;

    if let Some(mut child) = guard.take() {
        child
            .kill()
            .map_err(|err| format!("停止 sing-box 失败: {err}"))?;
        let _ = child.wait();
    }

    drop(guard);
    Ok(emit_and_build_status(&app, &state))
}

fn singbox_path() -> String {
    std::env::var("SINGBOX_PATH").unwrap_or_else(|_| DEFAULT_SINGBOX_PATH.to_string())
}

fn singbox_config_path() -> String {
    std::env::var("SINGBOX_CONFIG").unwrap_or_else(|_| DEFAULT_SINGBOX_CONFIG.to_string())
}

fn status_payload(state: &State<'_, ManagedProcess>) -> StatusPayload {
    let executable = singbox_path();
    let config_path = singbox_config_path();
    let mut running = false;
    let mut pid = None;

    if let Ok(mut guard) = state.0.lock() {
        if let Some(child) = guard.as_mut() {
            match child.try_wait() {
                Ok(None) => {
                    running = true;
                    pid = child.id().into();
                }
                Ok(Some(_)) | Err(_) => {
                    *guard = None;
                }
            }
        }
    }

    StatusPayload {
        running,
        status: if running { "运行中" } else { "已停止" }.to_string(),
        executable,
        config_path,
        pid,
    }
}

fn emit_and_build_status(app: &AppHandle<Wry>, state: &State<'_, ManagedProcess>) -> StatusPayload {
    let payload = status_payload(state);
    let _ = app.emit(EVENT_STATUS, payload.clone());
    payload
}

fn emit_status_from_handle(app: &AppHandle<Wry>) {
    if let Some(state) = app.try_state::<ManagedProcess>() {
        let payload = status_payload(&state);
        let _ = app.emit(EVENT_STATUS, payload);
    }
}

fn tray_menu(app: &AppHandle<Wry>) -> tauri::Result<Menu<Wry>> {
    let start = MenuItem::with_id(app, MENU_START, "启动 sing-box", true, None::<&str>)?;
    let stop = MenuItem::with_id(app, MENU_STOP, "停止 sing-box", true, None::<&str>)?;
    let show = MenuItem::with_id(app, MENU_SHOW, "显示面板", true, None::<&str>)?;
    let exit = MenuItem::with_id(app, MENU_EXIT, "退出", true, None::<&str>)?;

    Menu::with_items(app, &[&start, &stop, &show, &exit])
}

fn handle_tray_event(tray: &TrayIcon<Wry>, event: TrayIconEvent) {
    if let TrayIconEvent::Click {
        button: MouseButton::Left,
        button_state: MouseButtonState::Up,
        ..
    } = event
    {
        let app = tray.app_handle();
        if let Some(window) = app.get_webview_window("main") {
            let _ = window.show();
            let _ = window.unminimize();
            let _ = window.set_focus();
        }
        emit_status_from_handle(&app);
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(ManagedProcess(Mutex::new(None)))
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let menu = tray_menu(app.handle())?;

            TrayIconBuilder::new()
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id().as_ref() {
                    MENU_START => {
                        let state = app.state::<ManagedProcess>();
                        let _ = start_singbox(app.clone(), state);
                    }
                    MENU_STOP => {
                        let state = app.state::<ManagedProcess>();
                        let _ = stop_singbox(app.clone(), state);
                    }
                    MENU_SHOW => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.unminimize();
                            let _ = window.set_focus();
                        }
                        emit_status_from_handle(app);
                    }
                    MENU_EXIT => {
                        if let Some(state) = app.try_state::<ManagedProcess>() {
                            if let Ok(mut guard) = state.0.lock() {
                                if let Some(mut child) = guard.take() {
                                    let _ = child.kill();
                                    let _ = child.wait();
                                }
                            }
                        }
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(handle_tray_event)
                .build(app)?;

            if let Some(window) = app.get_webview_window("main") {
                let _ = window.hide();
            }

            emit_status_from_handle(app.handle());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![get_status, start_singbox, stop_singbox])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
