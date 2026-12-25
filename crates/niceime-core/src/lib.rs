//! NiceIME core library.
//!
//! Everything NiceIME needs to turn a [`Settings`] document into a working
//! Rime full-pinyin input method:
//!
//! * [`rime`] – generates `niceime_pinyin.schema.yaml`, the dictionary and the
//!   Lua prediction scripts, then compiles them with `rime_deployer`;
//! * [`fuzzy`] – builds Rime `speller/algebra` rules for fuzzy pinyin;
//! * [`skin`] – writes Fcitx 5 themes plus IBus style hints;
//! * [`engine`] – detects Fcitx 5 / IBus / Fcitx 4 and manages their config;
//! * [`deploy`] – the one-click deployment and engine-switching pipelines;
//! * [`deps`] / [`distro`] – distro + dependency detection for Debian and
//!   RedHat family systems.
//!
//! The crate has no Tauri dependency and can be tested in isolation using a
//! temporary `HOME`, a sysroot prefix and fake binaries on `PATH`.

pub mod deps;
pub mod deploy;
pub mod distro;
pub mod engine;
pub mod error;
pub mod fsutil;
pub mod fuzzy;
pub mod panel_png;
pub mod paths;
pub mod process;
pub mod progress;
pub mod rime;
pub mod settings;
pub mod skin;
pub mod state;
pub mod tray_icon;
pub mod uninstall;

use serde::{Deserialize, Serialize};

use crate::deps::{check_dependencies, DependencyInfo, DependencyReport};
use crate::distro::{detect_desktop, detect_distro, detect_session_type, DistroInfo};
use crate::engine::{detect_active_engine, detect_engines, EngineInfo};
use crate::error::Result;
use crate::paths::is_usable_shared_rime_dir;
use crate::paths::Paths;
use crate::process::Runner;
use crate::progress::ProgressEvent;
use crate::rime::rime_files_present;
use crate::settings::{legacy_settings_hash, settings_hash, Settings, SettingsStore};
use crate::skin::{presets, ThemePreset, THEME_IDS};
use crate::state::StateRecord;

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Static information about the host, used by the dashboard and diagnostics.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct EnvironmentInfo {
    pub app_version: String,
    pub distro: DistroInfo,
    pub desktop: String,
    pub session_type: String,
    pub home: String,
    pub config_dir: String,
    pub shared_rime_dir: String,
    pub shared_rime_ready: bool,
    pub rime_deployer: Option<String>,
    pub lua_available: bool,
    pub opencc_available: bool,
    pub im_config_available: bool,
    pub pkexec_available: bool,
    pub is_root: bool,
    /// True when the distro belongs to the Debian or RedHat family.
    pub supported: bool,
}

/// Deployment state summary; drives the "待应用" badges in the UI.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct StatusInfo {
    /// At least one deployment/switch has succeeded before.
    pub deployed: bool,
    /// Current settings differ from what was last deployed.
    pub needs_apply: bool,
    pub deployed_hash: Option<String>,
    pub current_hash: String,
    pub last_deploy_at: Option<u64>,
    pub last_switch_at: Option<u64>,
    pub deployed_engine: Option<String>,
    pub built_engines: Vec<String>,
    /// Compiled artifacts exist for the deployed (or active) engine.
    pub rime_ready: bool,
    pub active_engine: Option<String>,
}

impl StatusInfo {
    pub fn from_state(
        state: &StateRecord,
        settings: &Settings,
        active_engine: Option<String>,
        rime_ready: bool,
    ) -> Self {
        let current_hash = settings_hash(settings);
        let legacy_hash = legacy_settings_hash(settings);
        let deployed = state.deployed_hash.is_some();
        let up_to_date = state.deployed_hash.as_deref() == Some(current_hash.as_str())
            || state.deployed_hash.as_deref() == Some(legacy_hash.as_str());
        Self {
            deployed,
            needs_apply: !up_to_date,
            deployed_hash: state.deployed_hash.clone(),
            current_hash,
            last_deploy_at: state.last_deploy_at,
            last_switch_at: state.last_switch_at,
            deployed_engine: state.last_deploy_engine.clone(),
            built_engines: state.built_engines.clone(),
            rime_ready,
            active_engine,
        }
    }
}

/// Everything the UI needs on first load.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    pub settings: Settings,
    pub themes: Vec<ThemePreset>,
    pub status: StatusInfo,
    pub engines: Vec<EngineInfo>,
    pub active_engine: Option<String>,
    pub environment: EnvironmentInfo,
    pub dependencies: DependencyReport,
    /// Packages NiceIME installed during deploy (tracked for optional uninstall).
    pub installed_packages: Vec<String>,
}

/// Load settings, creating the file on first launch. On first launch the
/// desired engine is initialized from the engine actually active on the system.
pub fn initialize_settings(paths: &Paths, runner: &dyn Runner) -> Result<Settings> {
    let existed = paths.settings_file.is_file();
    let mut settings = SettingsStore::load_or_init(&paths.settings_file, THEME_IDS)?;
    if !existed {
        if let Some(active) = detect_active_engine(paths, runner) {
            settings.engine = active;
        }
        settings.normalize(THEME_IDS);
        SettingsStore::save(&paths.settings_file, &settings)?;
    }
    Ok(settings)
}

/// Normalize and persist settings (called on every debounced edit).
pub fn save_settings(paths: &Paths, settings: Settings) -> Result<Settings> {
    let normalized = settings.normalized(THEME_IDS);
    SettingsStore::save(&paths.settings_file, &normalized)?;
    Ok(normalized)
}

/// Build the [`StatusInfo`] from state + settings, probing compiled artifacts.
pub fn compute_status(
    paths: &Paths,
    runner: &dyn Runner,
    settings: &Settings,
    state: &StateRecord,
) -> StatusInfo {
    let active = detect_active_engine(paths, runner);
    let engine_for_ready = state
        .last_deploy_engine
        .clone()
        .or_else(|| active.clone())
        .unwrap_or_else(|| settings.engine.clone());
    let rime_ready = paths
        .rime_dir_for_engine(&engine_for_ready)
        .map(|dir| rime_files_present(&dir))
        .unwrap_or(false);
    StatusInfo::from_state(state, settings, active, rime_ready)
}

/// Load `state.json`, migrating the pre-1.0.1 hash (which included skin) when
/// it matches the current settings so upgrades do not show a false pending badge.
fn load_state_migrated(paths: &Paths, settings: &Settings) -> StateRecord {
    let mut state = StateRecord::load(&paths.state_file);
    if let Some(deployed) = state.deployed_hash.clone() {
        let current = settings_hash(settings);
        if deployed != current && deployed == legacy_settings_hash(settings) {
            state.deployed_hash = Some(current);
            let _ = state.save(&paths.state_file);
        }
    }
    state
}

/// Lightweight status refresh (used after saving settings and by the UI on focus).
pub fn get_status(paths: &Paths, runner: &dyn Runner, settings: &Settings) -> StatusInfo {
    let state = load_state_migrated(paths, settings);
    compute_status(paths, runner, settings, &state)
}

fn environment_info(paths: &Paths, runner: &dyn Runner, deps: &DependencyReport) -> EnvironmentInfo {
    let distro = detect_distro(&paths.os_release, runner);
    let supported = distro.is_debian() || distro.is_rhel();
    let lua = deps.get("lua").map(|d| d.installed).unwrap_or(false);
    let opencc = deps.get("opencc").map(|d| d.installed).unwrap_or(false);
    let deployer = runner
        .find_program("rime_deployer")
        .map(|p| p.display().to_string());
    let shared_rime_dir = paths
        .shared_rime_dir
        .clone()
        .unwrap_or_default()
        .display()
        .to_string();
    EnvironmentInfo {
        app_version: APP_VERSION.to_string(),
        supported,
        distro,
        desktop: detect_desktop(),
        session_type: detect_session_type(),
        home: paths.home.display().to_string(),
        config_dir: paths.config_dir.display().to_string(),
        shared_rime_dir,
        shared_rime_ready: paths
            .shared_rime_dir
            .as_deref()
            .map(is_usable_shared_rime_dir)
            .unwrap_or(false),
        rime_deployer: deployer,
        lua_available: lua,
        opencc_available: opencc,
        im_config_available: runner.find_program("im-config").is_some(),
        pkexec_available: runner.find_program("pkexec").is_some(),
        is_root: crate::process::is_root(),
    }
}

/// Collect the complete overview payload for the UI.
pub fn load_overview(paths: &Paths, runner: &dyn Runner, settings: &Settings) -> Overview {
    let deps = check_dependencies(paths, runner);
    let (engines, active) = detect_engines(paths, runner);
    let state = load_state_migrated(paths, settings);
    let status = compute_status(paths, runner, settings, &state);
    let environment = environment_info(paths, runner, &deps);
    Overview {
        settings: settings.clone(),
        themes: presets(),
        status,
        engines,
        active_engine: active,
        environment,
        dependencies: deps,
        installed_packages: state.installed_packages.clone(),
    }
}

/// Human readable dependency list for diagnostics / tests.
pub fn dependency_items(paths: &Paths, runner: &dyn Runner) -> Vec<DependencyInfo> {
    check_dependencies(paths, runner).items
}

/// Run a deploy/switch job and ignore progress events (used by CLI helpers).
pub fn noop_progress() -> impl Fn(ProgressEvent) {
    |_event| {}
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::process::RealRunner;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn status_flags_follow_deployed_hash_and_artifacts() {
        let settings = Settings::default().normalized(THEME_IDS);
        let mut state = StateRecord::default();
        let status = StatusInfo::from_state(&state, &settings, None, false);
        assert!(!status.deployed);
        assert!(status.needs_apply);

        state.deployed_hash = Some(settings_hash(&settings));
        state.last_deploy_engine = Some("fcitx5".into());
        state.mark_built("fcitx5");
        let status = StatusInfo::from_state(&state, &settings, Some("fcitx5".into()), true);
        assert!(status.deployed);
        assert!(!status.needs_apply);
        assert!(status.rime_ready);

        let mut changed = settings.clone();
        changed.predict_max = 9;
        let status = StatusInfo::from_state(&state, &changed, Some("fcitx5".into()), true);
        assert!(status.needs_apply);
    }

    #[test]
    fn legacy_deployed_hash_is_treated_as_up_to_date_and_migrated() {
        let dir = tempdir().unwrap();
        let paths = Paths::for_home(dir.path());
        let settings = Settings::default().normalized(THEME_IDS);
        let mut state = StateRecord::default();
        state.deployed_hash = Some(legacy_settings_hash(&settings));
        state.save(&paths.state_file).unwrap();
        let status = StatusInfo::from_state(&state, &settings, None, false);
        assert!(status.deployed);
        assert!(!status.needs_apply);

        let migrated = load_state_migrated(&paths, &settings);
        assert_eq!(migrated.deployed_hash.as_deref(), Some(settings_hash(&settings).as_str()));
        let on_disk = StateRecord::load(&paths.state_file);
        assert_eq!(on_disk.deployed_hash.as_deref(), Some(settings_hash(&settings).as_str()));

        // Still detects real Rime setting changes.
        let mut changed = settings.clone();
        changed.page_size = 9;
        assert!(StatusInfo::from_state(&migrated, &changed, None, false).needs_apply);
    }

    #[test]
    fn first_launch_initializes_settings_with_active_engine() {
        let dir = tempdir().unwrap();
        let paths = Paths::for_home(dir.path());
        fs::write(&paths.xinputrc, "run_im ibus\n").unwrap();
        let runner = RealRunner::new().with_env("PATH", dir.path().display().to_string());
        let settings = initialize_settings(&paths, &runner).unwrap();
        assert_eq!(settings.engine, "ibus");
        assert!(paths.settings_file.is_file());

        // Second launch keeps the saved engine even if xinputrc changes.
        fs::write(&paths.xinputrc, "run_im fcitx5\n").unwrap();
        let again = initialize_settings(&paths, &runner).unwrap();
        assert_eq!(again.engine, "ibus");
    }

    #[test]
    fn compute_status_checks_compile_artifacts() {
        let dir = tempdir().unwrap();
        let paths = Paths::for_home(dir.path());
        let settings = Settings::default().normalized(THEME_IDS);
        let runner = RealRunner::new().with_env("PATH", dir.path().display().to_string());
        let mut state = StateRecord::default();
        state.deployed_hash = Some(settings_hash(&settings));
        state.last_deploy_engine = Some("fcitx5".into());
        let status = compute_status(&paths, &runner, &settings, &state);
        assert!(!status.rime_ready);
        assert!(!status.needs_apply);

        let build = paths.fcitx5_rime_dir.join("build");
        fs::create_dir_all(&build).unwrap();
        fs::write(paths.fcitx5_rime_dir.join("niceime_pinyin.schema.yaml"), "x").unwrap();
        fs::write(build.join("niceime_pinyin.schema.yaml"), "x").unwrap();
        fs::write(build.join("niceime.table.bin"), "x").unwrap();
        let status = compute_status(&paths, &runner, &settings, &state);
        assert!(status.rime_ready);
    }

    #[test]
    fn save_settings_normalizes_input() {
        let dir = tempdir().unwrap();
        let paths = Paths::for_home(dir.path());
        let mut settings = Settings::default();
        settings.page_size = 100;
        settings.fuzzy.zh_z = true;
        settings.skin.preset = "does-not-exist".into();
        let saved = save_settings(&paths, settings).unwrap();
        assert_eq!(saved.page_size, 9);
        assert_eq!(saved.fuzzy_preset, "custom");
        assert_eq!(saved.skin.preset, "chenwu");
        let raw: Settings = serde_json::from_str(&fs::read_to_string(&paths.settings_file).unwrap()).unwrap();
        assert_eq!(raw, saved);
    }
}
