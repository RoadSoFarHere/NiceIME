use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use niceime_core::deploy::{
    apply_appearance, deploy, restart_engine, switch_engine, AppearanceReport, DeployOptions,
    DeployReport, SwitchReport,
};
use niceime_core::engine::RestartReport;
use niceime_core::error::NiceImeError;
use niceime_core::paths::Paths;
use niceime_core::process::{RealRunner, RunSpec, Runner};
use niceime_core::progress::ProgressEvent;
use niceime_core::settings::{Settings, SettingsStore};
use niceime_core::skin::THEME_IDS;
use niceime_core::state::StateRecord;
use niceime_core::tray_icon;
use niceime_core::uninstall::{self, UninstallReport};
use niceime_core::{get_status, initialize_settings, load_overview, save_settings, Overview, StatusInfo};
use tauri::{AppHandle, Emitter, Manager, State};

const PROGRESS_EVENT: &str = "niceime-progress";

struct AppState {
    paths: Paths,
    runner: Arc<RealRunner>,
    settings: Mutex<Settings>,
    busy: Arc<AtomicBool>,
}

/// RAII guard for the single-job lock.
struct JobGuard {
    busy: Arc<AtomicBool>,
}

impl JobGuard {
    fn acquire(busy: &Arc<AtomicBool>) -> Result<Self, String> {
        busy.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .map(|_| Self { busy: busy.clone() })
            .map_err(|_| "已有任务正在进行中，请等待当前任务完成。".to_string())
    }
}

impl Drop for JobGuard {
    fn drop(&mut self) {
        self.busy.store(false, Ordering::SeqCst);
    }
}

fn emit_progress(app: &AppHandle, event: ProgressEvent) {
    let _ = app.emit(PROGRESS_EVENT, &event);
}

fn error_string(err: NiceImeError) -> String {
    err.to_string()
}

#[tauri::command]
async fn get_overview(state: State<'_, AppState>) -> Result<Overview, String> {
    let paths = state.paths.clone();
    let runner = state.runner.clone();
    let settings = state.settings.lock().map_err(|e| e.to_string())?.clone();
    tauri::async_runtime::spawn_blocking(move || load_overview(&paths, runner.as_ref(), &settings))
        .await
        .map_err(|e| format!("读取概览失败：{e}"))
}

#[tauri::command]
async fn save_settings_cmd(
    settings: Settings,
    state: State<'_, AppState>,
) -> Result<Settings, String> {
    let paths = state.paths.clone();
    let saved = tauri::async_runtime::spawn_blocking(move || save_settings(&paths, settings))
        .await
        .map_err(|e| format!("保存设置失败：{e}"))?
        .map_err(error_string)?;
    *state.settings.lock().map_err(|e| e.to_string())? = saved.clone();
    Ok(saved)
}

#[tauri::command]
async fn apply_settings(
    settings: Settings,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<DeployReport, String> {
    let guard = JobGuard::acquire(&state.busy)?;
    let paths = state.paths.clone();
    let runner = state.runner.clone();
    let saved = save_settings(&paths, settings).map_err(error_string)?;
    *state.settings.lock().map_err(|e| e.to_string())? = saved.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        let _guard = guard;
        let progress = move |event: ProgressEvent| emit_progress(&app, event);
        deploy(
            &paths,
            runner.as_ref(),
            &saved,
            &DeployOptions {
                install_dependencies: false,
            },
            "apply",
            &progress,
        )
    })
    .await
    .map_err(|e| format!("应用配置失败：{e}"))?;
    result.map_err(error_string)
}

/// Lightweight live appearance update: writes the theme (including rounded
/// corners + shadow PNG), classicui.conf and IBus hints, then asks the running
/// engine to reload. Never recompiles Rime, so it is safe to call on every
/// debounced skin / font-size edit.
#[tauri::command]
async fn apply_appearance_cmd(
    settings: Settings,
    state: State<'_, AppState>,
) -> Result<AppearanceReport, String> {
    let guard = JobGuard::acquire(&state.busy)?;
    let paths = state.paths.clone();
    let runner = state.runner.clone();
    let saved = save_settings(&paths, settings).map_err(error_string)?;
    *state.settings.lock().map_err(|e| e.to_string())? = saved.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        let _guard = guard;
        apply_appearance(&paths, runner.as_ref(), &saved)
    })
    .await
    .map_err(|e| format!("应用皮肤失败：{e}"))?;
    result.map_err(error_string)
}

#[tauri::command]
async fn deploy_cmd(
    options: Option<DeployOptions>,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<DeployReport, String> {
    let guard = JobGuard::acquire(&state.busy)?;
    let paths = state.paths.clone();
    let runner = state.runner.clone();
    let settings = state.settings.lock().map_err(|e| e.to_string())?.clone();
    let options = options.unwrap_or_default();
    let result = tauri::async_runtime::spawn_blocking(move || {
        let _guard = guard;
        let progress = move |event: ProgressEvent| emit_progress(&app, event);
        deploy(&paths, runner.as_ref(), &settings, &options, "deploy", &progress)
    })
    .await
    .map_err(|e| format!("部署失败：{e}"))?;
    result.map_err(error_string)
}

#[tauri::command]
async fn switch_engine_cmd(
    engine: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<SwitchReport, String> {
    let guard = JobGuard::acquire(&state.busy)?;
    let paths = state.paths.clone();
    let runner = state.runner.clone();
    let mut settings = state.settings.lock().map_err(|e| e.to_string())?.clone();
    let target = engine.clone();
    let current = settings.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        let _guard = guard;
        let progress = move |event: ProgressEvent| emit_progress(&app, event);
        switch_engine(&paths, runner.as_ref(), &current, &target, "switch", &progress)
    })
    .await
    .map_err(|e| format!("切换引擎失败：{e}"))?;
    let report = result.map_err(error_string)?;
    // Persist the new engine selection (does not change the deployed hash).
    settings.engine = engine;
    settings.normalize(THEME_IDS);
    SettingsStore::save(&state.paths.settings_file, &settings).map_err(error_string)?;
    *state.settings.lock().map_err(|e| e.to_string())? = settings;
    Ok(report)
}

#[tauri::command]
async fn restart_engine_cmd(
    engine: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<RestartReport, String> {
    let guard = JobGuard::acquire(&state.busy)?;
    let paths = state.paths.clone();
    let runner = state.runner.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        let _guard = guard;
        let progress = move |event: ProgressEvent| emit_progress(&app, event);
        restart_engine(&paths, runner.as_ref(), &engine, "switch", &progress)
    })
    .await
    .map_err(|e| format!("重启引擎失败：{e}"))?;
    result.map_err(error_string)
}

#[tauri::command]
async fn get_status_cmd(state: State<'_, AppState>) -> Result<StatusInfo, String> {
    let paths = state.paths.clone();
    let runner = state.runner.clone();
    let settings = state.settings.lock().map_err(|e| e.to_string())?.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let _ = StateRecord::load(&paths.state_file);
        get_status(&paths, runner.as_ref(), &settings)
    })
    .await
    .map_err(|e| format!("读取状态失败：{e}"))
}

#[tauri::command]
async fn get_tray_icon_mode_cmd(state: State<'_, AppState>) -> Result<String, String> {
    let paths = state.paths.clone();
    tauri::async_runtime::spawn_blocking(move || tray_icon::tray_icon_mode(&paths))
        .await
        .map_err(|e| format!("读取托盘图标状态失败：{e}"))
}

#[tauri::command]
async fn set_tray_icon_cmd(
    mode: String,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let guard = JobGuard::acquire(&state.busy)?;
    let paths = state.paths.clone();
    let runner = state.runner.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        let _guard = guard;
        tray_icon::set_tray_icon(&paths, runner.as_ref(), &mode)
    })
    .await
    .map_err(|e| format!("设置托盘图标失败：{e}"))?;
    result.map_err(error_string)
}

#[tauri::command]
async fn uninstall_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    remove_packages: bool,
) -> Result<UninstallReport, String> {
    let _guard = JobGuard::acquire(&state.busy)?;
    let paths = state.paths.clone();
    let runner = state.runner.clone();
    let mut dirs: Vec<std::path::PathBuf> = Vec::new();
    for dir in [
        app.path().app_data_dir(),
        app.path().app_cache_dir(),
    ] {
        if let Ok(dir) = dir {
            dirs.push(dir);
        }
    }
    tauri::async_runtime::spawn_blocking(move || {
        uninstall::uninstall(&paths, dirs, runner.as_ref(), remove_packages)
    })
    .await
    .map_err(|e| format!("卸载失败：{e}"))?
    .map_err(error_string)
}

#[tauri::command]
async fn logout_session_cmd(state: State<'_, AppState>) -> Result<(), String> {
    let runner = state.runner.clone();
    if runner.find_program("gnome-session-quit").is_none() {
        return Err("当前桌面环境不支持自动注销，请手动注销并重新登录。".to_string());
    }
    runner
        .spawn_detached(&RunSpec::new("gnome-session-quit").args(["--logout", "--no-prompt"]))
        .map_err(|e| format!("注销失败：{e}"))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let paths = Paths::from_env();
    let mut runner = RealRunner::new();
    // When NICEIME_HOME is set (portable / test mode), keep every child
    // process inside that home so im-config and friends never touch the real
    // user configuration.
    if std::env::var_os("NICEIME_HOME").is_some() {
        runner = runner
            .with_env("HOME", paths.home.display().to_string())
            .with_env("XDG_CONFIG_HOME", paths.config_root.display().to_string())
            .with_env("XDG_DATA_HOME", paths.data_root.display().to_string());
    }
    let runner = Arc::new(runner);
    let settings = initialize_settings(&paths, runner.as_ref()).unwrap_or_else(|_| {
        Settings::default().normalized(THEME_IDS)
    });

    tauri::Builder::default()
        .on_window_event(|window, event| {
            // Explicit exit on close: relying on the GTK main loop teardown
            // sometimes leaves WebKit helper processes behind.
            if let tauri::WindowEvent::CloseRequested { .. } = event {
                window.app_handle().exit(0);
            }
        })
        .manage(AppState {
            paths,
            runner,
            settings: Mutex::new(settings),
            busy: Arc::new(AtomicBool::new(false)),
        })
        .invoke_handler(tauri::generate_handler![
            get_overview,
            save_settings_cmd,
            apply_settings,
            apply_appearance_cmd,
            deploy_cmd,
            switch_engine_cmd,
            restart_engine_cmd,
            get_status_cmd,
            get_tray_icon_mode_cmd,
            set_tray_icon_cmd,
            uninstall_cmd,
            logout_session_cmd
        ])
        .run(tauri::generate_context!())
        .expect("启动 NiceIME 失败");
}
