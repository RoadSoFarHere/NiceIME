use std::cell::Cell;
use std::path::PathBuf;
use std::time::Instant;

use serde::{Deserialize, Serialize};

use crate::deps::{check_dependencies, has_lua_plugin, DependencyReport};
use crate::distro::{detect_distro, DistroInfo};
use crate::engine::{
    active_from_xinputrc, detect_engines, engine_installed, engine_name,
    engine_running, ensure_fcitx5_profile, ensure_gnome_rime_source, purge_engine_autostart,
    restart_engine_precise, revive_engine_hooks, stop_engine, write_autostart,
    write_environment_d, write_xinputrc, EngineInfo,
};
use crate::error::{NiceImeError, Result};
use crate::paths::{is_usable_shared_rime_dir, Paths};
use crate::progress::{
    stage_percent, switch_stage_percent, ProgressEvent, DEPLOY_STAGES, SWITCH_STAGES,
};
use crate::process::{is_root, RunSpec, Runner, StreamKind};
use crate::rime::{build_rime, write_rime_files};
use crate::settings::{now_unix, settings_hash, Settings, KNOWN_ENGINES};
use crate::skin::{apply_skin, find_theme};
use crate::state::StateRecord;

pub const OPTIONAL_PACKAGES_DEBIAN: &[&str] = &[
    "fcitx5-frontend-gtk3",
    "fcitx5-frontend-gtk4",
    "fcitx5-frontend-qt5",
    "fcitx5-frontend-qt6",
    "fcitx5-config-qt",
];

pub const OPTIONAL_PACKAGES_RHEL: &[&str] = &[
    "fcitx5-gtk",
    "fcitx5-qt",
    "fcitx5-autostart",
    "fcitx5-configtool",
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct DeployOptions {
    /// When false, missing optional dependencies are tolerated and no package
    /// manager is invoked (used by "应用配置").
    pub install_dependencies: bool,
}

impl Default for DeployOptions {
    fn default() -> Self {
        Self {
            install_dependencies: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DeployReport {
    pub engine: String,
    pub engine_name: String,
    pub skipped_install: bool,
    pub installed_packages: Vec<String>,
    pub warnings: Vec<String>,
    pub duration_ms: u64,
    pub lua_available: bool,
}

/// Result of a lightweight skin / font-size refresh (no Rime recompilation).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AppearanceReport {
    /// "reloaded" | "restarted" | "not_running" | "pending_restart" | "failed"
    pub reload_action: String,
    pub message: String,
    /// True when the theme files were written and the running engine reloaded
    /// (or no engine is running); false only when a running engine failed to
    /// reload the new appearance.
    pub success: bool,
    pub files: Vec<String>,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SwitchReport {
    pub engine: String,
    pub engine_name: String,
    /// "im-config" | "xinputrc"
    pub method: String,
    /// "restarted" | "started" | "failed"
    pub restart_action: String,
    pub restart_message: String,
    pub logout_recommended: bool,
    pub warnings: Vec<String>,
    pub duration_ms: u64,
}

fn deploy_stage_event(
    progress: &dyn Fn(ProgressEvent),
    job: &str,
    stage_id: &str,
    fraction: f64,
    status: &str,
    message: impl Into<String>,
) -> u8 {
    let label = DEPLOY_STAGES
        .iter()
        .find(|s| s.id == stage_id)
        .map(|s| s.label)
        .unwrap_or(stage_id);
    let percent = stage_percent(stage_id, fraction);
    progress(ProgressEvent::stage(
        job, percent, stage_id, label, status, message,
    ));
    percent
}

fn switch_stage_event(
    progress: &dyn Fn(ProgressEvent),
    job: &str,
    stage_id: &str,
    fraction: f64,
    status: &str,
    message: impl Into<String>,
) -> u8 {
    let (label, percent) = SWITCH_STAGES
        .iter()
        .find(|(id, _, _, _)| *id == stage_id)
        .map(|(_, label, _, _)| (*label, switch_stage_percent(stage_id, fraction)))
        .unwrap_or((stage_id, 0));
    progress(ProgressEvent::stage(
        job, percent, stage_id, label, status, message,
    ));
    percent
}

fn log_line(
    progress: &dyn Fn(ProgressEvent),
    job: &str,
    percent: u8,
    stage: Option<&str>,
    level: &str,
    text: impl Into<String>,
) {
    let text: String = text.into();
    let text: String = text.chars().take(400).collect();
    progress(ProgressEvent::log(job, percent, stage, level, text));
}

fn classify_output_line(line: &str) -> &'static str {
    let lower = line.to_ascii_lowercase();
    if lower.starts_with("e:")
        || lower.contains("error")
        || lower.contains("failed")
        || lower.contains("无法")
    {
        "error"
    } else if lower.starts_with("w:")
        || lower.contains("warning")
        || lower.contains("deprecated")
    {
        "warn"
    } else {
        "info"
    }
}

/// Build the package-manager command for a list of packages.
fn install_command(distro: &DistroInfo, packages: &[String]) -> Result<(String, Vec<String>)> {
    match distro.family.as_str() {
        "debian" => {
            let mut args = vec!["install".to_string(), "-y".to_string(), "--no-install-recommends".to_string()];
            args.extend(packages.iter().cloned());
            Ok(("apt-get".into(), args))
        }
        "rhel" => {
            let program = if distro.package_manager == "yum" { "yum" } else { "dnf" };
            let mut args = vec!["install".to_string(), "-y".to_string()];
            args.extend(packages.iter().cloned());
            Ok((program.into(), args))
        }
        _ => Err(NiceImeError::msg(format!(
            "暂不支持当前发行版（{}）的软件包管理器。NiceIME 支持 Debian 系（apt-get）与 RedHat 系（dnf / yum）。",
            distro.pretty_name
        ))),
    }
}

/// Build the package-manager command to remove a list of packages. Uses
/// `remove` (not purge) so package configuration is preserved.
fn remove_command(distro: &DistroInfo, packages: &[String]) -> Result<(String, Vec<String>)> {
    match distro.family.as_str() {
        "debian" => {
            let mut args = vec!["remove".to_string(), "-y".to_string()];
            args.extend(packages.iter().cloned());
            Ok(("apt-get".into(), args))
        }
        "rhel" => {
            let program = if distro.package_manager == "yum" { "yum" } else { "dnf" };
            let mut args = vec!["remove".to_string(), "-y".to_string()];
            args.extend(packages.iter().cloned());
            Ok((program.into(), args))
        }
        _ => Err(NiceImeError::msg(format!(
            "暂不支持当前发行版（{}）的软件包管理器，无法自动移除软件包。",
            distro.pretty_name
        ))),
    }
}

/// Remove the packages NiceIME previously installed (recorded in state).
/// Returns `(removed, warnings)`. Only the tracked packages are touched; the
/// system's pre-existing packages are never removed.
pub fn remove_installed_packages(
    runner: &dyn Runner,
    distro: &DistroInfo,
    packages: &[String],
) -> (Vec<String>, Vec<String>) {
    if packages.is_empty() {
        return (Vec::new(), Vec::new());
    }
    let (program, args) = match remove_command(distro, packages) {
        Ok(cmd) => cmd,
        Err(err) => return (Vec::new(), vec![err.to_string()]),
    };
    let spec = match privileged_spec(runner, &program, &args) {
        Ok(spec) => spec,
        Err(err) => return (Vec::new(), vec![format!("无法提权移除软件包：{err}")]),
    };
    let out = runner.run(&spec);
    if out.success {
        (packages.to_vec(), Vec::new())
    } else {
        (
            Vec::new(),
            vec![format!(
                "移除软件包未成功（退出码 {:?}）：{}",
                out.code,
                out.tail(3).replace('\n', " ")
            )],
        )
    }
}

fn privileged_spec(runner: &dyn Runner, program: &str, args: &[String]) -> Result<RunSpec> {
    let abs = runner
        .find_program(program)
        .ok_or_else(|| NiceImeError::CommandNotFound(program.to_string()))?;
    let abs_str = abs.to_string_lossy().to_string();
    if is_root() {
        return Ok(RunSpec::new(abs_str)
            .args(args.iter().cloned())
            .env("DEBIAN_FRONTEND", "noninteractive")
            .env("LC_ALL", "C"));
    }
    let pkexec = runner
        .find_program("pkexec")
        .ok_or(NiceImeError::PrivilegeRequired)?;
    let mut full_args = vec![
        "env".to_string(),
        "DEBIAN_FRONTEND=noninteractive".to_string(),
        "LC_ALL=C".to_string(),
        format!("PATH={}", runner.path_env()),
        abs_str,
    ];
    full_args.extend(args.iter().cloned());
    Ok(RunSpec::new(pkexec.to_string_lossy().to_string()).args(full_args))
}

/// Run one package-manager command, streaming its output as log events.
/// Returns Ok(success) and advances `*percent` up to `cap`.
#[allow(clippy::too_many_arguments)]
fn run_pkg_command(
    runner: &dyn Runner,
    distro: &DistroInfo,
    program: &str,
    args: &[String],
    progress: &dyn Fn(ProgressEvent),
    job: &str,
    stage: &str,
    percent: &mut u8,
    cap: u8,
    label: &str,
) -> Result<bool> {
    let spec = privileged_spec(runner, program, args)?;
    let display_args: Vec<String> = args.iter().map(|a| shell_quote(a)).collect();
    log_line(
        progress,
        job,
        *percent,
        Some(stage),
        "info",
        format!("执行：{} {}", program, display_args.join(" ")),
    );

    let start = *percent;
    let span = cap.saturating_sub(start).max(1);
    let mut step: u8 = 0;
    let mut failure_hint = String::new();
    let out = runner.run_stream(&spec, &mut |kind, line| {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            return;
        }
        if step < span.saturating_sub(1) {
            step += 1;
        }
        let p = (start + step).min(cap.saturating_sub(1));
        let level = match classify_output_line(trimmed) {
            "error" => "error",
            _ => {
                if kind == StreamKind::Stderr {
                    "warn"
                } else {
                    "info"
                }
            }
        };
        if level == "error" && failure_hint.is_empty() {
            failure_hint = trimmed.chars().take(160).collect();
        }
        log_line(progress, job, p, Some(stage), level, trimmed);
    });
    *percent = (start + step).min(cap.saturating_sub(1));

    if out.not_found {
        return Err(NiceImeError::CommandNotFound(program.to_string()));
    }
    if out.success {
        log_line(
            progress,
            job,
            *percent,
            Some(stage),
            "success",
            format!("✔ {label}"),
        );
    } else if !failure_hint.is_empty() {
        log_line(
            progress,
            job,
            *percent,
            Some(stage),
            "warn",
            format!("{label}未成功（退出码 {:?}）：{failure_hint}", out.code),
        );
    }
    let _ = distro;
    Ok(out.success)
}

fn shell_quote(arg: &str) -> String {
    if arg.chars().all(|c| c.is_ascii_alphanumeric() || "-_./=:+".contains(c)) {
        arg.to_string()
    } else {
        format!("'{}'", arg.replace('\'', "'\\''"))
    }
}

fn packages_for_missing(deps: &DependencyReport, family: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for item in deps.items.iter().filter(|i| i.required && !i.installed) {
        let list = if family == "debian" {
            &item.packages_debian
        } else {
            &item.packages_rhel
        };
        for pkg in list {
            if !out.contains(pkg) {
                out.push(pkg.clone());
            }
        }
    }
    out
}

fn missing_required(deps: &DependencyReport) -> Vec<&crate::deps::DependencyInfo> {
    deps.items
        .iter()
        .filter(|i| i.required && !i.installed)
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn install_packages(
    paths: &Paths,
    runner: &dyn Runner,
    distro: &DistroInfo,
    deps: &mut DependencyReport,
    progress: &dyn Fn(ProgressEvent),
    job: &str,
    percent: &mut u8,
    warnings: &mut Vec<String>,
    installed: &mut Vec<String>,
) -> Result<()> {
    let missing = missing_required(deps);
    if missing.is_empty() {
        log_line(
            progress,
            job,
            *percent,
            Some("packages"),
            "success",
            "所有运行依赖均已就绪，跳过软件包安装。",
        );
        *percent = 37;
        return Ok(());
    }
    if distro.family == "unknown" || distro.package_manager == "unknown" {
        return Err(NiceImeError::msg(format!(
            "无法识别当前系统的软件包管理器（{}）。请手动安装 Rime 依赖后重试。",
            distro.pretty_name
        )));
    }

    let families_hint = missing
        .iter()
        .map(|d| d.name.as_str())
        .collect::<Vec<_>>()
        .join("、");
    log_line(
        progress,
        job,
        *percent,
        Some("packages"),
        "info",
        format!("检测到缺失依赖：{families_hint}"),
    );

    let mut packages = packages_for_missing(deps, &distro.family);
    let installing_fcitx5 = missing
        .iter()
        .any(|d| d.id == "fcitx5" || d.id == "fcitx5_rime");
    let optional: Vec<String> = if installing_fcitx5 {
        if distro.family == "debian" {
            OPTIONAL_PACKAGES_DEBIAN.iter().map(|s| s.to_string()).collect()
        } else {
            OPTIONAL_PACKAGES_RHEL.iter().map(|s| s.to_string()).collect()
        }
    } else {
        Vec::new()
    };
    log_line(
        progress,
        job,
        *percent,
        Some("packages"),
        "info",
        format!(
            "将使用 {} 安装：{}",
            distro.package_manager,
            packages.join(" ")
        ),
    );

    // ---- Debian: refresh package lists (non-fatal). ----------------------
    if distro.family == "debian" {
        let _ = run_pkg_command(
            runner,
            distro,
            "apt-get",
            &["update".to_string()],
            progress,
            job,
            "packages",
            percent,
            20,
            "刷新软件源索引",
        );
        *percent = (*percent).max(20);
    } else if !distro.is_fedora {
        // ---- RedHat family: EPEL + CRB repositories (all best effort). ----
        for (args, cap, label) in [
            (vec!["install".to_string(), "-y".to_string(), "epel-release".to_string()], 13u8, "启用 EPEL 软件源"),
            (vec!["install".to_string(), "-y".to_string(), "dnf-plugins-core".to_string()], 16u8, "安装 dnf 插件"),
            (vec!["config-manager".to_string(), "--set-enabled".to_string(), "crb".to_string()], 19u8, "启用 CRB 仓库"),
        ] {
            let ok = run_pkg_command(
                runner,
                distro,
                &distro.package_manager,
                &args,
                progress,
                job,
                "packages",
                percent,
                cap,
                label,
            )
            .unwrap_or(false);
            if !ok {
                log_line(
                    progress,
                    job,
                    *percent,
                    Some("packages"),
                    "warn",
                    format!("{label}未成功，继续尝试安装（部分包可能来自其它仓库）。"),
                );
            }
        }
        *percent = (*percent).max(19);
    }

    // ---- Core packages ----------------------------------------------------
    let core_ok = run_pkg_command(
        runner,
        distro,
        match distro.family.as_str() {
            "debian" => "apt-get",
            _ => {
                if distro.package_manager == "yum" {
                    "yum"
                } else {
                    "dnf"
                }
            }
        },
        &install_command(distro, &packages)?.1,
        progress,
        job,
        "packages",
        percent,
        31,
        "安装核心依赖",
    )?;

    if core_ok {
        installed.extend(packages.clone());
        packages.clear();
    } else {
        log_line(
            progress,
            job,
            *percent,
            Some("packages"),
            "warn",
            "批量安装未完全成功，改为逐个安装并重试…",
        );
        let family = distro.family.clone();
        for pkg in packages.clone() {
            let single = vec![pkg.clone()];
            let (prog, args) = install_command(distro, &single)?;
            let ok = run_pkg_command(
                runner,
                distro,
                &prog,
                &args,
                progress,
                job,
                "packages",
                percent,
                32,
                &format!("安装 {pkg}"),
            )
            .unwrap_or(false);
            if ok {
                installed.push(pkg);
            } else {
                let required_pkg = missing_required(deps).iter().any(|d| {
                    let list = if family == "debian" {
                        &d.packages_debian
                    } else {
                        &d.packages_rhel
                    };
                    list.contains(&pkg)
                });
                if required_pkg {
                    warnings.push(format!("核心软件包 {pkg} 安装失败"));
                }
                log_line(
                    progress,
                    job,
                    *percent,
                    Some("packages"),
                    "warn",
                    format!("软件包 {pkg} 安装失败，已跳过。"),
                );
            }
        }
    }

    // ---- Optional Fcitx 5 desktop integration packages --------------------
    if !optional.is_empty() {
        let (prog, args) = install_command(distro, &optional)?;
        let ok = run_pkg_command(
            runner,
            distro,
            &prog,
            &args,
            progress,
            job,
            "packages",
            percent,
            35,
            "安装 Fcitx 5 桌面集成组件",
        )
        .unwrap_or(false);
        if ok {
            installed.extend(optional.clone());
        } else {
            log_line(
                progress,
                job,
                *percent,
                Some("packages"),
                "info",
                "集成组件批量安装未成功，逐个尝试（失败不影响核心功能）…",
            );
            for pkg in &optional {
                let (prog, args) = install_command(distro, std::slice::from_ref(pkg))?;
                let ok = run_pkg_command(
                    runner,
                    distro,
                    &prog,
                    &args,
                    progress,
                    job,
                    "packages",
                    percent,
                    36,
                    &format!("安装可选组件 {pkg}"),
                )
                .unwrap_or(false);
                if ok {
                    installed.push(pkg.clone());
                } else {
                    warnings.push(format!("可选组件 {pkg} 未安装（不影响使用）"));
                }
            }
        }
    }

    // ---- Re-check dependencies after installation --------------------------
    *deps = check_dependencies(paths, runner);
    let still_missing = missing_required(deps);
    if !still_missing.is_empty() {
        let names = still_missing
            .iter()
            .map(|d| format!("{}（{}）", d.name, d.id))
            .collect::<Vec<_>>()
            .join("、");
        return Err(NiceImeError::msg(format!(
            "依赖安装后仍缺少：{names}。请检查上方日志中的包管理器错误信息，或手动安装后重试。"
        )));
    }
    log_line(
        progress,
        job,
        *percent,
        Some("packages"),
        "success",
        format!("依赖安装完成：{}/{} 项就绪。", deps.ready_count, deps.total),
    );
    *percent = 37;
    Ok(())
}

/// Pick the Rime directory to compile: the active engine when installed,
/// otherwise the desired engine, otherwise the first installed engine.
fn choose_target_engine(
    engines: &[EngineInfo],
    active: Option<&str>,
    desired: &str,
) -> Option<String> {
    let is_installed = |id: &str| engines.iter().any(|e| e.id == id && e.installed);
    if let Some(id) = active {
        if is_installed(id) {
            return Some(id.to_string());
        }
    }
    if is_installed(desired) {
        return Some(desired.to_string());
    }
    for id in ["fcitx5", "ibus", "fcitx"] {
        if is_installed(id) {
            return Some(id.to_string());
        }
    }
    None
}

fn deploy_inner(
    paths: &Paths,
    runner: &dyn Runner,
    settings: &Settings,
    options: &DeployOptions,
    job: &str,
    progress: &dyn Fn(ProgressEvent),
) -> Result<DeployReport> {
    let started = Instant::now();
    let mut warnings: Vec<String> = Vec::new();
    let mut installed: Vec<String> = Vec::new();

    // ------------------------------------------------------------ detect ---
    deploy_stage_event(progress, job, "detect", 0.0, "running", "正在检测系统环境与运行依赖…");
    let distro = detect_distro(&paths.os_release, runner);
    log_line(
        progress,
        job,
        stage_percent("detect", 0.3),
        Some("detect"),
        "info",
        format!(
            "系统：{}（{}，包管理器 {}）",
            distro.pretty_name,
            distro.family_label,
            distro.package_manager
        ),
    );
    let mut deps = check_dependencies(paths, runner);
    log_line(
        progress,
        job,
        stage_percent("detect", 0.7),
        Some("detect"),
        "info",
        format!("运行依赖检查：{}/{} 项就绪", deps.ready_count, deps.total),
    );
    deploy_stage_event(
        progress,
        job,
        "detect",
        1.0,
        "done",
        format!(
            "{} · {} · 依赖 {}/{} 项就绪",
            distro.pretty_name, distro.family_label, deps.ready_count, deps.total
        ),
    );

    // ---------------------------------------------------------- packages ---
    let mut percent = stage_percent("packages", 0.0);
    let packages_message;
    if options.install_dependencies {
        deploy_stage_event(progress, job, "packages", 0.0, "running", "正在检查并安装运行依赖…");
        install_packages(
            paths,
            runner,
            &distro,
            &mut deps,
            progress,
            job,
            &mut percent,
            &mut warnings,
            &mut installed,
        )?;
        let missing_before = installed.is_empty();
        packages_message = if missing_before {
            "依赖已全部就绪，无需安装".to_string()
        } else {
            format!("已安装 {} 个软件包", installed.len())
        };
    } else {
        deploy_stage_event(progress, job, "packages", 0.0, "running", "正在检查运行依赖…");
        let missing = missing_required(&deps);
        let hard_missing: Vec<&str> = missing
            .iter()
            .filter(|d| matches!(d.id.as_str(), "rime_deployer" | "rime_data"))
            .map(|d| d.id.as_str())
            .collect();
        if !hard_missing.is_empty() {
            return Err(NiceImeError::msg(format!(
                "缺少 Rime 基础依赖（{}）。请先到「部署引擎」页一键安装运行依赖，再回来应用配置。",
                hard_missing.join("、")
            )));
        }
        if !missing.is_empty() {
            let names = missing.iter().map(|d| d.name.as_str()).collect::<Vec<_>>().join("、");
            warnings.push(format!("以下依赖尚未安装，已跳过：{names}"));
            log_line(
                progress,
                job,
                percent,
                Some("packages"),
                "warn",
                format!("未安装：{names}（本次不联网安装，继续应用配置）。"),
            );
        }
        packages_message = if missing.is_empty() {
            "依赖已全部就绪".to_string()
        } else {
            format!("已跳过 {} 项未安装依赖", missing.len())
        };
    }
    deploy_stage_event(progress, job, "packages", 1.0, "done", packages_message);

    let lua_available = deps
        .get("lua")
        .map(|d| d.installed)
        .unwrap_or_else(|| has_lua_plugin(paths));
    if !lua_available {
        warnings.push("未检测到 librime-lua 插件：本次未启用联想输入".into());
        log_line(
            progress,
            job,
            stage_percent("packages", 1.0),
            Some("packages"),
            "warn",
            "未检测到 librime-lua 插件，将生成不含联想功能的方案（基础输入仍可用）。",
        );
    }

    // ------------------------------------------------------------ config ---
    deploy_stage_event(progress, job, "config", 0.0, "running", "正在写入 Rime 方案、词库与联想脚本…");
    let (engines, active) = detect_engines(paths, runner);
    let installed_engines: Vec<String> = engines
        .iter()
        .filter(|e| e.installed)
        .map(|e| e.id.clone())
        .collect();
    let target = choose_target_engine(&engines, active.as_deref(), &settings.engine).ok_or_else(
        || {
            NiceImeError::msg(
                "未检测到可用的输入法引擎（需要 Fcitx 5 或 IBus 及其 Rime 组件）。请先到「部署引擎」页安装运行依赖。",
            )
        },
    )?;
    let total = installed_engines.len().max(1);
    for (idx, id) in installed_engines.iter().enumerate() {
        let dir = paths
            .rime_dir_for_engine(id)
            .ok_or_else(|| NiceImeError::UnknownEngine(id.clone()))?;
        let written = write_rime_files(&dir, settings, lua_available)
            .map_err(|e| NiceImeError::msg(format!("写入 {} 的 Rime 配置失败：{e}", engine_name(id))))?;
        log_line(
            progress,
            job,
            stage_percent("config", ((idx + 1) as f64) / total as f64),
            Some("config"),
            "info",
            format!(
                "已写入 {} 配置：{}（{} 个文件）",
                engine_name(id),
                dir.display(),
                written.len()
            ),
        );
    }
    deploy_stage_event(
        progress,
        job,
        "config",
        1.0,
        "done",
        format!(
            "已为 {} 个引擎目录写入配置，将编译 {}",
            installed_engines.len(),
            engine_name(&target)
        ),
    );

    // ------------------------------------------------------------- build ---
    let target_dir: PathBuf = paths
        .rime_dir_for_engine(&target)
        .ok_or_else(|| NiceImeError::UnknownEngine(target.clone()))?;
    let shared = paths
        .shared_rime_dir
        .clone()
        .filter(|d| is_usable_shared_rime_dir(d))
        .ok_or(NiceImeError::RimeSharedDataMissing)?;
    deploy_stage_event(
        progress,
        job,
        "build",
        0.0,
        "running",
        format!(
            "正在编译 {} 方案与词库（{}）；首次编译约需十余秒…",
            engine_name(&target),
            crate::rime::SCHEMA_NAME
        ),
    );
    let last_build_percent = Cell::new(stage_percent("build", 0.0));
    let outcome = build_rime(&target_dir, &shared, runner, &mut |kind, line| {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            return;
        }
        let _ = kind;
        // Advance the bar through log output: 8 lines of logs ≈ 1% (capped at 94%).
        let current = last_build_percent.get();
        let next = (current + 1).min(stage_percent("build", 0.94));
        last_build_percent.set(next);
        let level = match classify_output_line(trimmed) {
            "error" => "warn",
            "warn" => "warn",
            _ => "info",
        };
        log_line(progress, job, next, Some("build"), level, trimmed);
    })
    .map_err(|e| match e {
        NiceImeError::Message(m) => NiceImeError::msg(format!(
            "编译 Rime 方案失败：{}",
            m.lines().take(16).collect::<Vec<_>>().join("\n")
        )),
        other => other,
    })?;
    for w in &outcome.warnings {
        warnings.push(format!("Rime 编译提示：{w}"));
    }
    deploy_stage_event(
        progress,
        job,
        "build",
        1.0,
        "done",
        format!(
            "已编译 {}.schema.yaml 与 niceime.table.bin（{:.1} 秒）",
            crate::rime::SCHEMA_ID,
            outcome.duration_ms as f64 / 1000.0
        ),
    );

    // ------------------------------------------------------------- theme ---
    let theme_name = find_theme(&settings.skin.preset)
        .map(|t| t.name)
        .unwrap_or_else(|| settings.skin.preset.clone());
    deploy_stage_event(
        progress,
        job,
        "theme",
        0.0,
        "running",
        format!("正在应用皮肤「{theme_name}」…"),
    );
    let theme_files = apply_skin(paths, settings)?;
    for file in &theme_files {
        log_line(
            progress,
            job,
            stage_percent("theme", 0.6),
            Some("theme"),
            "info",
            format!("已写入 {}", file.display()),
        );
    }
    deploy_stage_event(
        progress,
        job,
        "theme",
        1.0,
        "done",
        format!("皮肤「{theme_name}」已应用到 Fcitx 5 与 IBus 配置"),
    );

    // ------------------------------------------------------------ engine ---
    deploy_stage_event(progress, job, "engine", 0.0, "running", "正在启用 Rime 输入法…");
    // Make the framework survive logout/login on its own: session env vars
    // and an XDG autostart entry (GNOME Wayland does not run im-launch).
    match write_environment_d(paths, &target) {
        Ok(env_file) => log_line(
            progress,
            job,
            stage_percent("engine", 0.1),
            Some("engine"),
            "info",
            format!("已写入输入法环境变量：{}", env_file.display()),
        ),
        Err(err) => log_line(
            progress,
            job,
            stage_percent("engine", 0.1),
            Some("engine"),
            "warn",
            format!("写入输入法环境变量失败：{err}"),
        ),
    }
    match write_autostart(paths, &target) {
        Ok(file) => log_line(
            progress,
            job,
            stage_percent("engine", 0.2),
            Some("engine"),
            "info",
            format!(
                "已写入自启动项：{}（注销重登后自动启动 {}）",
                file.display(),
                engine_name(&target)
            ),
        ),
        Err(err) => log_line(
            progress,
            job,
            stage_percent("engine", 0.2),
            Some("engine"),
            "warn",
            format!("写入自启动项失败：{err}"),
        ),
    }
    // The target gets its autostart/D-Bus activation hooks back; every other
    // framework is suppressed so it cannot shadow this engine after logout.
    revive_engine_hooks(paths, &target);
    for other in ["fcitx5", "ibus", "fcitx"].iter().filter(|e| **e != target) {
        let _ = purge_engine_autostart(paths, other);
    }
    if target == "fcitx5" && engine_installed("fcitx5", paths, runner) {
        let profile = ensure_fcitx5_profile(paths)?;
        log_line(
            progress,
            job,
            stage_percent("engine", 0.4),
            Some("engine"),
            "info",
            format!("已更新 Fcitx 5 profile（默认输入法 rime）：{}", profile.display()),
        );
        let (reload_action, reload_message, reload_ok) = reload_runtime_for_appearance(runner);
        log_line(
            progress,
            job,
            stage_percent("engine", 0.6),
            Some("engine"),
            if reload_ok { "success" } else { "warn" },
            reload_message,
        );
        if reload_action == "reloaded" || reload_action == "restarted" {
            log_line(
                progress,
                job,
                stage_percent("engine", 0.65),
                Some("engine"),
                "info",
                "Fcitx 5 已重新加载：皮肤、字体与字号无需手动重启托盘即可生效",
            );
        }
        if trigger_fcitx5_rime_deploy(runner) {
            log_line(
                progress,
                job,
                stage_percent("engine", 0.75),
                Some("engine"),
                "success",
                "已通知 Fcitx 5 Rime 重新部署：新方案、联想开关与词库立即生效",
            );
        } else {
            log_line(
                progress,
                job,
                stage_percent("engine", 0.75),
                Some("engine"),
                "info",
                "未能通过 DBus 通知 Rime 重新部署；重新切换输入法或重启 Fcitx 5 后生效",
            );
        }
    }
    if target == "ibus" {
        match ensure_gnome_rime_source(runner) {
            Some("added") => log_line(
                progress,
                job,
                stage_percent("engine", 0.55),
                Some("engine"),
                "info",
                "已向 GNOME 输入来源添加 Rime（IBus）",
            ),
            Some(_) => {}
            None => {
                if runner.find_program("gsettings").is_some() {
                    warnings.push(
                        "未能在 GNOME 输入来源中登记 Rime（IBus），请在 设置 → 键盘 → 输入来源 手动添加。"
                            .to_string(),
                    );
                }
            }
        }
    }
    if target == "ibus" && engine_running("ibus", runner) {
        let out = runner.run(&RunSpec::new("ibus").args(["engine", "rime"]));
        if out.success {
            log_line(
                progress,
                job,
                stage_percent("engine", 0.6),
                Some("engine"),
                "success",
                "已通知 IBus 切换到 Rime 引擎",
            );
        } else {
            log_line(
                progress,
                job,
                stage_percent("engine", 0.6),
                Some("engine"),
                "warn",
                "未能自动切换 IBus 引擎到 rime，可注销重登后在系统托盘选择 Rime。",
            );
        }
    }
    let mut state = StateRecord::load(&paths.state_file);
    state.deployed_hash = Some(settings_hash(settings));
    state.last_deploy_at = Some(now_unix());
    state.last_deploy_engine = Some(target.clone());
    state.mark_built(&target);
    state.record_packages(&installed);
    state.save(&paths.state_file)?;
    deploy_stage_event(
        progress,
        job,
        "engine",
        1.0,
        "done",
        format!("{} 已就绪，默认输入法为 Rime", engine_name(&target)),
    );

    Ok(DeployReport {
        engine: target.clone(),
        engine_name: engine_name(&target).to_string(),
        skipped_install: installed.is_empty(),
        installed_packages: installed,
        warnings,
        duration_ms: started.elapsed().as_millis() as u64,
        lua_available,
    })
}

/// One-click deployment: detect → (install) → config → build → theme → engine.
/// Progress is reported through `progress`; the function returns after the
/// final "finish" event has been emitted.
pub fn deploy(
    paths: &Paths,
    runner: &dyn Runner,
    settings: &Settings,
    options: &DeployOptions,
    job: &str,
    progress: &dyn Fn(ProgressEvent),
) -> Result<DeployReport> {
    let last_percent = Cell::new(0u8);
    let tracked = |event: ProgressEvent| {
        last_percent.set(event.percent);
        progress(event);
    };
    progress(ProgressEvent::start(job, "开始准备中文全拼输入法…"));
    match deploy_inner(paths, runner, settings, options, job, &tracked) {
        Ok(report) => {
            let message = format!("{} 已就绪，共耗时 {:.1} 秒", report.engine_name, report.duration_ms as f64 / 1000.0);
            progress(ProgressEvent::finish(job, 100, true, message));
            Ok(report)
        }
        Err(err) => {
            progress(ProgressEvent::finish(job, last_percent.get().max(1), false, err.to_string()));
            Err(err)
        }
    }
}

/// Result of the "select default engine" step, separated out so it can be
/// exercised by tests without invoking a real daemon.
#[derive(Debug, Clone)]
pub struct SelectOutcome {
    pub method: String,
    pub notes: Vec<String>,
}

fn select_engine_impl(
    paths: &Paths,
    runner: &dyn Runner,
    engine: &str,
    progress: &dyn Fn(ProgressEvent),
    job: &str,
    warnings: &mut Vec<String>,
) -> Result<SelectOutcome> {
    let mut method = "xinputrc".to_string();
    let mut notes = Vec::new();
    if let Some(im_config) = runner.find_program("im-config") {
        let out = runner.run(&RunSpec::new(im_config.to_string_lossy().to_string()).args(["-n", engine]));
        let selected = active_from_xinputrc(paths).as_deref() == Some(engine);
        if out.success && selected {
            method = "im-config".to_string();
            log_line(
                progress,
                job,
                switch_stage_percent("select", 0.35),
                Some("select"),
                "info",
                format!("已通过 im-config 将默认输入法框架设为 {engine}"),
            );
        } else if selected {
            // im-config returned non-zero but the selection file is correct.
            method = "im-config".to_string();
        } else {
            warnings.push(format!(
                "im-config -n {engine} 未生效（{}），已直接写入 ~/.xinputrc",
                out.tail(2).replace('\n', " ")
            ));
        }
    }
    if method != "im-config" {
        write_xinputrc(paths, engine)?;
        log_line(
            progress,
            job,
            switch_stage_percent("select", 0.35),
            Some("select"),
            "info",
            format!("已写入 {}：run_im {engine}", paths.xinputrc.display()),
        );
    }
    let env_file = write_environment_d(paths, engine)?;
    notes.push(format!("已写入环境变量：{}", env_file.display()));
    let autostart = write_autostart(paths, engine)?;
    notes.push(format!("已写入自启动项：{}", autostart.display()));
    Ok(SelectOutcome { method, notes })
}

fn switch_inner(
    paths: &Paths,
    runner: &dyn Runner,
    settings: &Settings,
    engine: &str,
    job: &str,
    progress: &dyn Fn(ProgressEvent),
) -> Result<SwitchReport> {
    let started = Instant::now();
    if !KNOWN_ENGINES.contains(&engine) {
        return Err(NiceImeError::UnknownEngine(engine.to_string()));
    }
    let mut warnings: Vec<String> = Vec::new();

    // ------------------------------------------------------------- check ---
    switch_stage_event(progress, job, "check", 0.0, "running", format!("正在检查 {}…", engine_name(engine)));
    if !engine_installed(engine, paths, runner) {
        return Err(NiceImeError::EngineNotInstalled(engine_name(engine).to_string()));
    }
    let (engines_before, active_before) = detect_engines(paths, runner);
    let target_info = engines_before
        .iter()
        .find(|e| e.id == engine)
        .cloned()
        .ok_or_else(|| NiceImeError::EngineNotInstalled(engine_name(engine).to_string()))?;
    let version = target_info.version.clone().unwrap_or_else(|| "未知版本".into());
    let other_running: Vec<String> = engines_before
        .iter()
        .filter(|e| e.running && e.id != engine)
        .map(|e| e.name.clone())
        .collect();
    switch_stage_event(
        progress,
        job,
        "check",
        1.0,
        "done",
        format!("{} {} 已安装", target_info.name, version),
    );

    // ------------------------------------------------------------ config ---
    switch_stage_event(progress, job, "config", 0.0, "running", "正在写入 Rime 方案、词库与联想脚本…");
    let lua_available = has_lua_plugin(paths);
    let installed_engines: Vec<String> = engines_before
        .iter()
        .filter(|e| e.installed)
        .map(|e| e.id.clone())
        .collect();
    let total = installed_engines.len().max(1);
    for (idx, id) in installed_engines.iter().enumerate() {
        let dir = paths
            .rime_dir_for_engine(id)
            .ok_or_else(|| NiceImeError::UnknownEngine(id.clone()))?;
        let written = write_rime_files(&dir, settings, lua_available)
            .map_err(|e| NiceImeError::msg(format!("写入 {} 的 Rime 配置失败：{e}", engine_name(id))))?;
        log_line(
            progress,
            job,
            switch_stage_percent("config", ((idx + 1) as f64) / total as f64),
            Some("config"),
            "info",
            format!("已写入 {} 配置：{}（{} 个文件）", engine_name(id), dir.display(), written.len()),
        );
    }
    switch_stage_event(progress, job, "config", 1.0, "done", "Rime 配置文件已更新");

    // ------------------------------------------------------------- build ---
    let target_dir = paths
        .rime_dir_for_engine(engine)
        .ok_or_else(|| NiceImeError::UnknownEngine(engine.to_string()))?;
    let shared = paths
        .shared_rime_dir
        .clone()
        .filter(|d| is_usable_shared_rime_dir(d))
        .ok_or(NiceImeError::RimeSharedDataMissing)?;
    switch_stage_event(
        progress,
        job,
        "build",
        0.0,
        "running",
        format!("正在为 {} 编译方案与词库…", engine_name(engine)),
    );
    let build_pct = Cell::new(switch_stage_percent("build", 0.0));
    let build_start = switch_stage_percent("build", 0.0);
    let build_end = switch_stage_percent("build", 1.0);
    let outcome = build_rime(&target_dir, &shared, runner, &mut |_kind, line| {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            return;
        }
        let cur = build_pct.get();
        let mut next = cur.saturating_add(1).min(build_end.saturating_sub(1));
        if next <= build_start {
            next = build_start + 1;
        }
        build_pct.set(next);
        let level = if trimmed.starts_with('W') || trimmed.contains("WARNING") {
            "warn"
        } else {
            "info"
        };
        log_line(progress, job, next, Some("build"), level, trimmed);
    })
    .map_err(|e| match e {
        NiceImeError::Message(m) => NiceImeError::msg(format!(
            "编译 Rime 方案失败：{}",
            m.lines().take(16).collect::<Vec<_>>().join("\n")
        )),
        other => other,
    })?;
    for w in &outcome.warnings {
        warnings.push(format!("Rime 编译提示：{w}"));
    }
    switch_stage_event(
        progress,
        job,
        "build",
        1.0,
        "done",
        format!("{} 的方案已编译完成（{:.1} 秒）", engine_name(engine), outcome.duration_ms as f64 / 1000.0),
    );

    // ------------------------------------------------------------ select ---
    switch_stage_event(progress, job, "select", 0.0, "running", "正在设置默认输入法框架…");
    let selected = select_engine_impl(paths, runner, engine, progress, job, &mut warnings)?;
    for note in &selected.notes {
        log_line(
            progress,
            job,
            switch_stage_percent("select", 0.7),
            Some("select"),
            "info",
            note.clone(),
        );
    }
    let select_msg = if selected.method == "im-config" {
        format!("默认输入法框架已设为 {}", engine_name(engine))
    } else {
        format!("已写入 ~/.xinputrc，默认输入法框架设为 {}", engine_name(engine))
    };
    switch_stage_event(progress, job, "select", 1.0, "done", select_msg);

    // ----------------------------------------------------------- restart ---
    // The target must be able to autostart / D-Bus activate again.
    revive_engine_hooks(paths, engine);
    switch_stage_event(progress, job, "restart", 0.0, "running", format!("正在重启 {}…", engine_name(engine)));
    let restart = restart_engine_precise(engine, runner, true);
    let restart_action = restart.action.clone();
    let restart_message = restart.message.clone();
    if restart.success {
        log_line(
            progress,
            job,
            switch_stage_percent("restart", 0.8),
            Some("restart"),
            "success",
            restart.message.clone(),
        );
    } else {
        warnings.push(restart.message.clone());
        log_line(
            progress,
            job,
            switch_stage_percent("restart", 0.8),
            Some("restart"),
            "warn",
            format!("{}（配置已保存，注销重登后生效）", restart.message),
        );
    }
    let logout_recommended = active_before.as_deref().map(|p| p != engine).unwrap_or(false)
        || !other_running.is_empty()
        || engine == "ibus";
    if engine == "fcitx5" && restart.success && engine_running("fcitx5", runner) {
        if trigger_fcitx5_rime_deploy(runner) {
            log_line(
                progress,
                job,
                switch_stage_percent("restart", 0.82),
                Some("restart"),
                "success",
                "已通知 Fcitx 5 Rime 重新部署方案",
            );
        }
    }
    let other_ids: Vec<String> = engines_before
        .iter()
        .map(|e| e.id.clone())
        .filter(|id| id != engine)
        .collect();
    if restart.success {
        // Stop the frameworks we switched away from and remove every way they
        // had of coming back (autostart copies, system autostart, D-Bus
        // activation), so the new engine is never shadowed again.
        for other in &other_ids {
            if engine_running(other, runner) {
                if stop_engine(other, runner) {
                    log_line(
                        progress,
                        job,
                        switch_stage_percent("restart", 0.88),
                        Some("restart"),
                        "success",
                        format!("已停止 {}，输入会话已交给 {}", engine_name(other), engine_name(engine)),
                    );
                } else {
                    warnings.push(format!(
                        "{} 未能停止，注销并重新登录后只保留 {}",
                        engine_name(other),
                        engine_name(engine)
                    ));
                }
            }
            let purged = purge_engine_autostart(paths, other);
            if !purged.is_empty() {
                log_line(
                    progress,
                    job,
                    switch_stage_percent("restart", 0.9),
                    Some("restart"),
                    "info",
                    format!(
                        "已禁用 {} 的自启动与按需激活（处理 {} 项）",
                        engine_name(other),
                        purged.len()
                    ),
                );
            }
        }
    } else if !other_running.is_empty() {
        log_line(
            progress,
            job,
            switch_stage_percent("restart", 0.85),
            Some("restart"),
            "info",
            format!(
                "检测到 {} 仍在运行；注销并重新登录后只保留 {}。",
                other_running.join("、"),
                engine_name(engine)
            ),
        );
    }
    if engine == "ibus" && restart.success {
        match ensure_gnome_rime_source(runner) {
            Some("added") => log_line(
                progress,
                job,
                switch_stage_percent("restart", 0.92),
                Some("restart"),
                "success",
                "已向 GNOME 输入来源添加 Rime（IBus），可用 Super+Space 切换",
            ),
            Some(_) => log_line(
                progress,
                job,
                switch_stage_percent("restart", 0.92),
                Some("restart"),
                "info",
                "GNOME 输入来源已包含 Rime（IBus）",
            ),
            None => {
                if runner.find_program("gsettings").is_some() {
                    warnings.push(
                        "未能在 GNOME 输入来源中登记 Rime（IBus），请在 设置 → 键盘 → 输入来源 手动添加。"
                            .to_string(),
                    );
                }
            }
        }
    }
    if restart.success && !engine_running(engine, runner) {
        warnings.push(format!(
            "{} 暂未检测到运行进程；自启动已配置，注销重登后自动生效",
            engine_name(engine)
        ));
    }

    let mut state = StateRecord::load(&paths.state_file);
    state.deployed_hash = Some(settings_hash(settings));
    state.last_deploy_engine = Some(engine.to_string());
    state.last_switch_at = Some(now_unix());
    state.mark_built(engine);
    state.save(&paths.state_file)?;

    let final_message = if logout_recommended {
        format!("已切换到 {}；请注销并重新登录使所有应用生效", engine_name(engine))
    } else {
        format!("已切换到 {} 并重新加载配置", engine_name(engine))
    };
    switch_stage_event(progress, job, "restart", 1.0, "done", final_message);

    Ok(SwitchReport {
        engine: engine.to_string(),
        engine_name: engine_name(engine).to_string(),
        method: selected.method,
        restart_action,
        restart_message,
        logout_recommended,
        warnings,
        duration_ms: started.elapsed().as_millis() as u64,
    })
}

/// Switch the system input-method framework to `engine`: write Rime files for
/// all installed engines, compile the target engine, select it via im-config
/// (or `~/.xinputrc`), export environment variables and restart the engine.
pub fn switch_engine(
    paths: &Paths,
    runner: &dyn Runner,
    settings: &Settings,
    engine: &str,
    job: &str,
    progress: &dyn Fn(ProgressEvent),
) -> Result<SwitchReport> {
    let last_percent = Cell::new(0u8);
    let tracked = |event: ProgressEvent| {
        last_percent.set(event.percent);
        progress(event);
    };
    progress(ProgressEvent::start(job, format!("准备将输入法引擎切换为 {}…", engine_name(engine))));
    match switch_inner(paths, runner, settings, engine, job, &tracked) {
        Ok(report) => {
            let message = if report.logout_recommended {
                format!("已切换到 {}，注销并重新登录后生效", report.engine_name)
            } else {
                format!("已切换到 {} 并重新加载配置", report.engine_name)
            };
            progress(ProgressEvent::finish(job, 100, true, message));
            Ok(report)
        }
        Err(err) => {
            progress(ProgressEvent::finish(job, last_percent.get().max(1), false, err.to_string()));
            Err(err)
        }
    }
}

/// Restart (reload) an installed engine, used by the "重启引擎" button.
/// Reload the Classic UI addon inside a running Fcitx 5 process via its DBus
/// controller (`ReloadAddonConfig "classicui"`). `fcitx5-remote -r` only
/// reloads the *global* config in fcitx5 5.1.x — it does not re-read
/// `classicui.conf` or `theme.conf` — so we call the controller method
/// directly using whichever DBus CLI is available. Returns the tool name that
/// succeeded.
fn reload_fcitx5_classicui(runner: &dyn Runner) -> Option<String> {
    const DEST: &str = "org.fcitx.Fcitx5";
    const PATH: &str = "/controller";
    const IFACE: &str = "org.fcitx.Fcitx.Controller1";
    const METHOD: &str = "ReloadAddonConfig";
    let method_full = format!("{IFACE}.{METHOD}");
    let dest_arg = format!("--dest={DEST}");
    let candidates: [(&str, Vec<&str>); 3] = [
        (
            "gdbus",
            vec![
                "call",
                "--session",
                "--dest",
                DEST,
                "--object-path",
                PATH,
                "--method",
                &method_full,
                "classicui",
            ],
        ),
        (
            "dbus-send",
            vec![
                "--session",
                &dest_arg,
                "--type=method_call",
                "--print-reply",
                PATH,
                &method_full,
                "string:classicui",
            ],
        ),
        (
            "busctl",
            vec![
                "--user",
                "call",
                DEST,
                PATH,
                IFACE,
                METHOD,
                "s",
                "classicui",
            ],
        ),
    ];
    for (program, args) in candidates {
        if runner.find_program(program).is_none() {
            continue;
        }
        let out = runner.run(&RunSpec::new(program).args(args));
        if out.success {
            return Some(program.to_string());
        }
    }
    None
}

/// Ask the running Fcitx 5 Rime addon to redeploy its schemas via DBus
/// (`SetConfig "fcitx://config/addon/rime/deploy"`). Writing new schema files
/// and running `rime_deployer` on disk is not enough for an already running
/// fcitx5-rime session to pick them up immediately (including enabling or
/// disabling the Lua association processor).
fn trigger_fcitx5_rime_deploy(runner: &dyn Runner) -> bool {
    if runner.find_program("gdbus").is_none() {
        return false;
    }
    let out = runner.run(
        &RunSpec::new("gdbus").args([
            "call",
            "--session",
            "--dest",
            "org.fcitx.Fcitx5",
            "--object-path",
            "/controller",
            "--method",
            "org.fcitx.Fcitx.Controller1.SetConfig",
            "fcitx://config/addon/rime/deploy",
            "<@a{sv} {}>",
        ]),
    );
    out.success
}

/// Ask a running input-method engine to reload configuration without killing
/// the user's session. Fcitx 5 gets `ReloadAddonConfig classicui` via DBus so
/// `classicui.conf` and the active theme (including panel.png) reload in
/// place. If none of the DBus CLI tools exist or the call fails, we fall back
/// once to `fcitx5 -d --replace`.
pub(crate) fn reload_runtime_for_appearance(runner: &dyn Runner) -> (String, String, bool) {
    if engine_running("fcitx5", runner) {
        // Global config (`PreeditEnabledByDefault` for inline preedit) is
        // reloaded by `fcitx5-remote -r`; the Classic UI addon (theme, font,
        // margins) needs `ReloadAddonConfig "classicui"` separately.
        let _ = runner.run(&RunSpec::new("fcitx5-remote").arg("-r"));
        if let Some(_tool) = reload_fcitx5_classicui(runner) {
            return (
                "reloaded".into(),
                "已自动生效：Fcitx 5 已重新加载皮肤、候选字号与预编辑设置".into(),
                true,
            );
        }
        if let Ok(()) = runner.spawn_detached(&RunSpec::new("fcitx5").args(["-d", "--replace"])) {
            return (
                "restarted".into(),
                "已自动生效：已重新启动 Fcitx 5 应用皮肤与候选字号".into(),
                true,
            );
        }
        return (
            "failed".into(),
            "皮肤已写入，但重新加载 Fcitx 5 失败（无法调用 DBus 接口或重启）。请手动重启 Fcitx 5。"
                .into(),
            false,
        );
    }
    if engine_running("ibus", runner) {
        return (
            "pending_restart".into(),
            "外观配置已写入；IBus 样式提示将在下次重启 IBus 或注销重登后生效".into(),
            true,
        );
    }
    if engine_running("fcitx", runner) && runner.find_program("fcitx-remote").is_some() {
        let out = runner.run(&RunSpec::new("fcitx-remote").arg("-r"));
        if out.success {
            return (
                "reloaded".into(),
                "外观配置已写入，Fcitx 4 已重新加载".into(),
                true,
            );
        }
    }
    (
        "not_running".into(),
        "外观配置已写入，输入法引擎启动后自动生效".into(),
        true,
    )
}

/// Apply only the candidate-window appearance (theme, font, font size, layout,
/// corner radius, shadow) and reload the running engine immediately. This is
/// fast and deliberately does not touch Rime schemas or dictionaries.
pub fn apply_appearance(
    paths: &Paths,
    runner: &dyn Runner,
    settings: &Settings,
) -> Result<AppearanceReport> {
    let started = Instant::now();
    let written = apply_skin(paths, settings)?;
    let (action, message, success) = reload_runtime_for_appearance(runner);
    Ok(AppearanceReport {
        reload_action: action,
        message,
        success,
        files: written.iter().map(|p| p.display().to_string()).collect(),
        duration_ms: started.elapsed().as_millis() as u64,
    })
}

pub fn restart_engine(
    paths: &Paths,
    runner: &dyn Runner,
    engine: &str,
    job: &str,
    progress: &dyn Fn(ProgressEvent),
) -> Result<crate::engine::RestartReport> {
    if !KNOWN_ENGINES.contains(&engine) {
        return Err(NiceImeError::UnknownEngine(engine.to_string()));
    }
    if !engine_installed(engine, paths, runner) {
        return Err(NiceImeError::EngineNotInstalled(engine_name(engine).to_string()));
    }
    progress(ProgressEvent::start(job, format!("正在重启 {}…", engine_name(engine))));
    progress(ProgressEvent::stage(
        job,
        40,
        "restart",
        "重启输入法引擎",
        "running",
        format!("正在重启 {}…", engine_name(engine)),
    ));
    let report = restart_engine_precise(engine, runner, true);
    if report.success {
        progress(ProgressEvent::log(job, 85, Some("restart"), "success", report.message.clone()));
        if engine == "fcitx5" && engine_running("fcitx5", runner) {
            let _ = trigger_fcitx5_rime_deploy(runner);
        }
    } else {
        progress(ProgressEvent::log(job, 85, Some("restart"), "warn", report.message.clone()));
    }
    progress(ProgressEvent::log(
        job,
        90,
        Some("restart"),
        "info",
        "若正在运行的应用没有响应新的输入法配置，请注销并重新登录。",
    ));
    progress(ProgressEvent::finish(
        job,
        100,
        report.success,
        if report.success {
            report.message.clone()
        } else {
            format!("{}；配置已保存，注销重登后生效", report.message)
        },
    ));
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rime::SCHEMA_ID;
    use crate::skin::THEME_IDS;
    use crate::state::StateRecord;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::Path;
    use std::sync::{Arc, Mutex};
    use tempfile::TempDir;

    #[allow(dead_code)]
    struct FakeEnv {
        dir: TempDir,
        home: PathBuf,
        sysroot: PathBuf,
        bin: PathBuf,
        logs: PathBuf,
        runner: crate::process::RealRunner,
        paths: Paths,
        settings: Settings,
    }

    fn write_script(dir: &Path, name: &str, body: &str) {
        fs::create_dir_all(dir).unwrap();
        let path = dir.join(name);
        fs::write(&path, body).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    }

    fn touch(path: &Path) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "x").unwrap();
    }

    fn package_install_body(sysroot: &Path, family: &str) -> String {
        let sys = sysroot.display();
        let pre = if family == "debian" {
            ""
        } else {
            "if [ \"$1\" = install ] && [ $# -gt 6 ]; then echo 'Error: simulated batch failure' >&2; exit 1; fi\n\
             case \"$*\" in *epel-release*|*dnf-plugins-core*|*config-manager*) echo \"repo step\"; exit 0;; esac\n"
        };
        format!(
            "{pre}for pkg in \"$@\"; do\n\
               case \"$pkg\" in\n\
                 fcitx5-rime|fcitx5) mkdir -p \"{sys}/usr/lib/x86_64-linux-gnu/fcitx5\"; touch \"{sys}/usr/lib/x86_64-linux-gnu/fcitx5/librime.so\";;\n\
                 librime-plugin-lua|librime-lua|librime) mkdir -p \"{sys}/usr/lib/x86_64-linux-gnu/rime-plugins\"; touch \"{sys}/usr/lib/x86_64-linux-gnu/rime-plugins/librime-lua.so\"; mkdir -p \"{sys}/usr/share/rime-data\"; touch \"{sys}/usr/share/rime-data/default.yaml\" \"{sys}/usr/share/rime-data/luna_pinyin.dict.yaml\";;\n\
                 rime-prelude|rime-data-luna-pinyin) mkdir -p \"{sys}/usr/share/rime-data\"; touch \"{sys}/usr/share/rime-data/default.yaml\" \"{sys}/usr/share/rime-data/luna_pinyin.dict.yaml\";;\n\
                 libopencc-data|opencc) mkdir -p \"{sys}/usr/share/opencc\"; touch \"{sys}/usr/share/opencc/t2s.json\";;\n\
                 ibus-rime) mkdir -p \"{sys}/usr/lib/ibus-rime\" \"{sys}/usr/share/ibus/component\"; touch \"{sys}/usr/lib/ibus-rime/ibus-engine-rime\" \"{sys}/usr/share/ibus/component/rime.xml\";;\n\
               esac\n\
             done\n\
             echo \"Setting up $1 ...\"\n\
             echo \"Processing triggers ...\"\n\
             exit 0\n"
        )
    }

    /// Build a hermetic fake environment: temporary HOME, sysroot and PATH.
    fn fake_env(family: &str, installed: bool, with_im_config: bool) -> FakeEnv {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let home = root.join("home");
        let sysroot = root.join("sysroot");
        let bin = root.join("bin");
        let logs = root.join("logs");
        for d in [&home, &sysroot, &bin, &logs] {
            fs::create_dir_all(d).unwrap();
        }

        let os_release = root.join("os-release");
        let os_content = if family == "debian" {
            "ID=ubuntu\nID_LIKE=debian\nNAME=\"Ubuntu\"\nVERSION_ID=\"24.04\"\nPRETTY_NAME=\"Ubuntu 24.04 LTS\"\n"
        } else {
            "ID=\"rocky\"\nID_LIKE=\"rhel centos fedora\"\nNAME=\"Rocky Linux\"\nVERSION_ID=\"9.4\"\nPRETTY_NAME=\"Rocky Linux 9.4 (Blue Onyx)\"\n"
        };
        fs::write(&os_release, os_content).unwrap();

        let mut paths = Paths::for_home(&home).with_sysroot(&sysroot);
        paths.os_release = os_release;
        paths.shared_rime_dir = Some(sysroot.join("usr/share/rime-data"));

        if installed {
            for rel in [
                "usr/lib/x86_64-linux-gnu/fcitx5/librime.so",
                "usr/lib/x86_64-linux-gnu/rime-plugins/librime-lua.so",
                "usr/share/opencc/t2s.json",
                "usr/share/ibus/component/rime.xml",
                "usr/lib/ibus-rime/ibus-engine-rime",
                "usr/share/rime-data/default.yaml",
                "usr/share/rime-data/luna_pinyin.dict.yaml",
            ] {
                touch(&sysroot.join(rel));
            }
        }

        // pkexec: strip `env KEY=VAL ...` prefix and execute the rest.
        write_script(
            &bin,
            "pkexec",
            "#!/bin/sh\n\
             if [ \"$1\" = env ]; then shift; while [ $# -gt 0 ]; do case \"$1\" in *=*) shift;; *) break;; esac; done; fi\n\
             exec \"$@\"\n",
        );

        if family == "debian" {
            let body = format!(
                "#!/bin/sh\n\
                 echo \"apt-get $*\" >> {logs}/apt.log\n\
                 if [ \"$1\" = update ]; then echo 'Hit:1 http://archive.ubuntu.com fake'; exit 0; fi\n\
                 case \"$*\" in *fcitx5-frontend-qt6*) echo 'E: Unable to locate package fcitx5-frontend-qt6' >&2; exit 100;; esac\n",
                logs = logs.display()
            ) + &package_install_body(&sysroot, family);
            write_script(&bin, "apt-get", &body);
        } else {
            let body = format!(
                "#!/bin/sh\n\
                 echo \"dnf $*\" >> {logs}/dnf.log\n",
                logs = logs.display()
            ) + &package_install_body(&sysroot, family);
            write_script(&bin, "dnf", &body);
        }

        write_script(
            &bin,
            "fcitx5",
            &format!(
                "#!/bin/sh\n\
                 if [ \"$1\" = --version ]; then echo 5.1.19; exit 0; fi\n\
                 echo \"fcitx5 $*\" >> {logs}/engine.log\n\
                 exit 0\n",
                logs = logs.display()
            ),
        );
        write_script(
            &bin,
            "fcitx5-remote",
            &format!(
                "#!/bin/sh\n\
                 echo \"fcitx5-remote $*\" >> {logs}/engine.log\n\
                 if [ \"$1\" = -e ]; then touch {logs}/fcitx5-exited; exit 0; fi\n\
                 if [ -f {logs}/fcitx5-exited ]; then exit 1; fi\n\
                 echo 1\n\
                 exit 0\n",
                logs = logs.display()
            ),
        );
        write_script(
            &bin,
            "gdbus",
            &format!(
                "#!/bin/sh\n\
                 echo \"gdbus $*\" >> {logs}/engine.log\n\
                 exit 0\n",
                logs = logs.display()
            ),
        );
        write_script(
            &bin,
            "ibus",
            &format!(
                "#!/bin/sh\n\
                 if [ \"$1\" = address ]; then echo unix:path=/tmp/fake-ibus; exit 0; fi\n\
                 if [ \"$1\" = version ]; then echo 'IBus 1.5.34'; exit 0; fi\n\
                 echo \"ibus $*\" >> {logs}/ibus.log\n\
                 exit 0\n",
                logs = logs.display()
            ),
        );
        write_script(
            &bin,
            "ibus-daemon",
            &format!(
                "#!/bin/sh\n\
                 echo \"ibus-daemon $*\" >> {logs}/ibus.log\n\
                 exit 0\n",
                logs = logs.display()
            ),
        );
        write_script(
            &bin,
            "pgrep",
            &format!(
                "#!/bin/sh\n\
                 if [ \"$1\" = -x ]; then\n\
                   case \"$2\" in\n\
                     fcitx5) [ -f {logs}/fcitx5-exited ] || exit 0;;\n\
                     ibus-daemon) exit 0;;\n\
                   esac\n\
                 fi\n\
                 exit 1\n",
                logs = logs.display()
            ),
        );
        if with_im_config {
            write_script(
                &bin,
                "im-config",
                "#!/bin/sh\n\
                 if [ \"$1\" = -m ]; then printf 'default\\nnone\\nnone\\n'; exit 0; fi\n\
                 if [ \"$1\" = -n ] && [ -n \"$2\" ]; then printf '# im-config\\nrun_im %s\\n' \"$2\" > \"$HOME/.xinputrc\"; exit 0; fi\n\
                 exit 1\n",
            );
        }
        // Fake rime_deployer: verifies the generated schema exists, then writes
        // deterministic build artifacts. A marker file simulates build failure.
        write_script(
            &bin,
            "rime_deployer",
            "#!/bin/sh\n\
             if [ \"$1\" = --build ]; then\n\
               user=\"$2\"; shared=\"$3\"; build=\"$4\"\n\
               echo \"building $user\"\n\
               echo \"loading shared data from $shared\"\n\
               if [ -f \"$user/.fake_build_fail\" ]; then echo 'E: simulated build error' >&2; exit 3; fi\n\
               [ -f \"$user/niceime_pinyin.schema.yaml\" ] || { echo 'missing schema' >&2; exit 2; }\n\
               mkdir -p \"$build\"\n\
               cp \"$user/niceime_pinyin.schema.yaml\" \"$build/niceime_pinyin.schema.yaml\"\n\
               echo table > \"$build/niceime.table.bin\"\n\
               echo 'W: simulated non-fatal warning' >&2\n\
               echo done\n\
               exit 0\n\
             fi\n\
             if [ \"$1\" = --set-active-schema ]; then\n\
               printf 'var:\\n  previously_selected_schema: %s\\n' \"$2\" > user.yaml\n\
               exit 0\n\
             fi\n\
             exit 1\n",
        );

        // Expose only the basic file utilities the fake scripts need; the
        // fake PATH must not leak real package managers or input engines.
        let tools = root.join("tools");
        fs::create_dir_all(&tools).unwrap();
        for tool in ["mkdir", "cp", "touch", "cat", "rm", "mv", "chmod", "grep"] {
            if let Some(real) = ["/usr/bin", "/bin"]
                .iter()
                .map(|d| Path::new(d).join(tool))
                .find(|p| p.exists())
            {
                let _ = std::os::unix::fs::symlink(real, tools.join(tool));
            }
        }

        let runner = crate::process::RealRunner::new()
            .with_env("HOME", home.display().to_string())
            .with_env("XDG_CONFIG_HOME", home.join(".config").display().to_string())
            .with_env("XDG_DATA_HOME", home.join(".local/share").display().to_string())
            .with_env("PATH", format!("{}:{}", bin.display(), tools.display()));

        let settings = sample_settings();
        FakeEnv {
            dir,
            home,
            sysroot,
            bin,
            logs,
            runner,
            paths,
            settings,
        }
    }

    impl FakeEnv {
        fn log(&self, name: &str) -> String {
            fs::read_to_string(self.logs.join(name)).unwrap_or_default()
        }
    }

    fn sample_settings() -> Settings {
        Settings::default().normalized(THEME_IDS)
    }

    type EventLog = Arc<Mutex<Vec<ProgressEvent>>>;

    fn collect_events() -> (EventLog, impl Fn(ProgressEvent)) {
        let events = Arc::new(Mutex::new(Vec::new()));
        let sink = events.clone();
        (events, move |e: ProgressEvent| sink.lock().unwrap().push(e))
    }

    fn running_stage_order(events: &[ProgressEvent]) -> Vec<String> {
        events
            .iter()
            .filter(|e| e.action == "stage" && e.status.as_deref() == Some("running"))
            .filter_map(|e| e.stage.clone())
            .collect()
    }

    fn assert_percent_monotonic(events: &[ProgressEvent]) {
        for pair in events.windows(2) {
            assert!(
                pair[1].percent >= pair[0].percent,
                "percent went backwards: {} ({:?}) -> {} ({:?})",
                pair[0].percent,
                pair[0].action,
                pair[1].percent,
                pair[1].action
            );
        }
    }

    #[test]
    fn deploy_debian_installs_dependencies_and_writes_everything() {
        let env = fake_env("debian", false, true);
        let (events, sink) = collect_events();
        let report = deploy(
            &env.paths,
            &env.runner,
            &env.settings,
            &DeployOptions::default(),
            "deploy",
            &sink,
        )
        .expect("deploy should succeed");

        assert_eq!(report.engine, "fcitx5");
        assert_eq!(report.engine_name, "Fcitx 5");
        assert!(report.lua_available);
        assert!(!report.skipped_install);
        assert!(report.installed_packages.contains(&"fcitx5-rime".to_string()));
        assert!(report.installed_packages.contains(&"rime-prelude".to_string()));
        assert!(report.installed_packages.contains(&"librime-plugin-lua".to_string()));
        assert!(report.installed_packages.contains(&"ibus-rime".to_string()));
        assert!(report.installed_packages.contains(&"libopencc-data".to_string()));
        // The broken optional package is skipped individually, with a warning.
        assert!(report.installed_packages.contains(&"fcitx5-frontend-gtk3".to_string()));
        assert!(!report.installed_packages.contains(&"fcitx5-frontend-qt6".to_string()));
        assert!(report
            .warnings
            .iter()
            .any(|w| w.contains("fcitx5-frontend-qt6")));
        assert!(report.warnings.iter().any(|w| w.contains("simulated non-fatal warning")));

        // Package manager was invoked through pkexec (non-root) with env prefix.
        let apt_log = env.log("apt.log");
        assert!(apt_log.contains("apt-get update"));
        assert!(apt_log.contains("apt-get install -y --no-install-recommends"));
        assert!(apt_log.contains("rime-data-luna-pinyin"));
        assert!(apt_log.contains("fcitx5-rime"));

        // Rime files for every installed engine.
        for engine_dir in [&env.paths.fcitx5_rime_dir, &env.paths.ibus_rime_dir] {
            assert!(engine_dir.join("niceime_pinyin.schema.yaml").is_file());
            assert!(engine_dir.join("niceime.dict.yaml").is_file());
            assert!(engine_dir.join("niceime.extra.dict.yaml").is_file());
            for lua in [
                "niceime_predict_core.lua",
                "niceime_predict_processor.lua",
                "niceime_predict_translator.lua",
                "niceime_assoc_data.lua",
            ] {
                assert!(engine_dir.join("lua").join(lua).is_file(), "{lua}");
            }
            let custom: serde_yaml_ng::Value = serde_yaml_ng::from_str(
                &fs::read_to_string(engine_dir.join("default.custom.yaml")).unwrap(),
            )
            .unwrap();
            assert_eq!(
                custom["patch"]["schema_list"][0]["schema"],
                serde_yaml_ng::Value::from(SCHEMA_ID)
            );
            // Schema parses as YAML and includes Lua components.
            let schema: serde_yaml_ng::Value = serde_yaml_ng::from_str(
                &fs::read_to_string(engine_dir.join("niceime_pinyin.schema.yaml")).unwrap(),
            )
            .unwrap();
            assert_eq!(schema["schema"]["schema_id"], serde_yaml_ng::Value::from(SCHEMA_ID));
            assert_eq!(
                schema["engine"]["processors"][0],
                serde_yaml_ng::Value::from("lua_processor@*niceime_predict_processor")
            );
        }

        // Only the active engine's directory is compiled.
        assert!(env.paths.fcitx5_rime_dir.join("build/niceime_pinyin.schema.yaml").is_file());
        assert!(env.paths.fcitx5_rime_dir.join("build/niceime.table.bin").is_file());
        assert!(!env.paths.ibus_rime_dir.join("build").exists());
        let user_yaml = fs::read_to_string(env.paths.fcitx5_rime_dir.join("user.yaml")).unwrap();
        assert!(user_yaml.contains("previously_selected_schema: niceime_pinyin"));

        // Skin, profile, environment and state.
        assert!(env
            .paths
            .fcitx5_theme_dir
            .join("niceime-chenwu/theme.conf")
            .is_file());
        let classicui = fs::read_to_string(&env.paths.fcitx5_classicui_conf).unwrap();
        assert!(classicui.contains("Theme=niceime-chenwu"));
        assert!(classicui.contains("Vertical Candidate List=False"));
        let ibus_yaml: serde_yaml_ng::Value = serde_yaml_ng::from_str(
            &fs::read_to_string(env.paths.ibus_rime_dir.join("ibus_rime.yaml")).unwrap(),
        )
        .unwrap();
        assert_eq!(ibus_yaml["style"]["horizontal"], serde_yaml_ng::Value::from(true));
        let profile = fs::read_to_string(&env.paths.fcitx5_profile).unwrap();
        assert!(profile.contains("DefaultIM=rime"));
        assert!(profile.contains("Name=rime"));
        let state = StateRecord::load(&env.paths.state_file);
        assert_eq!(state.deployed_hash.as_deref(), Some(settings_hash(&env.settings).as_str()));
        assert_eq!(state.last_deploy_engine.as_deref(), Some("fcitx5"));
        assert_eq!(state.built_engines, vec!["fcitx5"]);
        assert!(state.last_deploy_at.unwrap() > 0);

        // Progress events: start -> stage(running) x6 -> logs -> finish.
        let events = events.lock().unwrap();
        assert_eq!(events.first().unwrap().action, "start");
        assert_eq!(events.first().unwrap().job, "deploy");
        let last = events.last().unwrap();
        assert_eq!(last.action, "finish");
        assert_eq!(last.status.as_deref(), Some("done"));
        assert_eq!(last.percent, 100);
        assert_eq!(
            running_stage_order(&events),
            vec!["detect", "packages", "config", "build", "theme", "engine"]
        );
        for stage in ["detect", "packages", "config", "build", "theme", "engine"] {
            assert!(
                events
                    .iter()
                    .any(|e| e.action == "stage" && e.stage.as_deref() == Some(stage) && e.status.as_deref() == Some("done")),
                "missing done event for {stage}"
            );
        }
        assert_percent_monotonic(&events);
        let labels: Vec<&str> = events
            .iter()
            .filter(|e| e.action == "stage" && e.stage.as_deref() == Some("packages"))
            .filter_map(|e| e.stage_label.as_deref())
            .collect();
        assert!(labels.iter().all(|l| *l == "安装依赖"));
        assert!(events
            .iter()
            .any(|e| e.action == "log" && e.text.as_deref().unwrap_or("").contains("apt-get install")));
        let engine_log = env.log("engine.log");
        assert!(
            engine_log.contains("fcitx://config/addon/rime/deploy"),
            "deploy should notify fcitx5-rime to redeploy: {engine_log}"
        );
    }

    #[test]
    fn deploy_skips_package_manager_when_dependencies_are_ready() {
        let env = fake_env("debian", true, true);
        let (events, sink) = collect_events();
        let report = deploy(
            &env.paths,
            &env.runner,
            &env.settings,
            &DeployOptions::default(),
            "deploy",
            &sink,
        )
        .unwrap();
        assert!(report.skipped_install);
        assert!(report.installed_packages.is_empty());
        assert!(!env.logs.join("apt.log").exists(), "apt-get must not be called when deps are ready");
        let events = events.lock().unwrap();
        assert!(events
            .iter()
            .any(|e| e.action == "log" && e.text.as_deref().unwrap_or("").contains("跳过软件包安装")));
        assert_eq!(running_stage_order(&events).len(), 6);
        assert_percent_monotonic(&events);
    }

    #[test]
    fn apply_without_install_fails_when_core_dependency_is_missing() {
        let env = fake_env("debian", false, true);
        let (events, sink) = collect_events();
        let options = DeployOptions {
            install_dependencies: false,
        };
        let err = deploy(&env.paths, &env.runner, &env.settings, &options, "apply", &sink)
            .expect_err("apply must fail without shared rime data");
        let message = err.to_string();
        assert!(message.contains("缺少 Rime 基础依赖"), "{message}");
        assert!(message.contains("rime_data"), "{message}");
        assert!(!env.logs.join("apt.log").exists(), "apply must never call the package manager");
        let events = events.lock().unwrap();
        let last = events.last().unwrap();
        assert_eq!(last.action, "finish");
        assert_eq!(last.job, "apply");
        assert_eq!(last.status.as_deref(), Some("failed"));
        assert!(last.message.as_deref().unwrap_or("").contains("缺少 Rime 基础依赖"));
        // Earlier stages emitted running events for detect and packages only.
        assert_eq!(running_stage_order(&events), vec!["detect", "packages"]);
    }

    #[test]
    fn apply_without_install_works_when_dependencies_exist() {
        let env = fake_env("debian", true, true);
        let mut settings = env.settings.clone();
        settings.fuzzy.zh_z = true;
        settings.prediction = false;
        settings.skin.preset = "songyan".into();
        settings.skin.layout = "vertical".into();
        let (events, sink) = collect_events();
        let options = DeployOptions {
            install_dependencies: false,
        };
        let report = deploy(&env.paths, &env.runner, &settings, &options, "apply", &sink).unwrap();
        assert!(report.skipped_install);
        assert!(report.installed_packages.is_empty());
        assert!(!env.logs.join("apt.log").exists());
        let schema = fs::read_to_string(env.paths.fcitx5_rime_dir.join("niceime_pinyin.schema.yaml")).unwrap();
        assert!(schema.contains("- derive/^([zcs])h/$1/"));
        // prediction=false must remove the Lua association components entirely.
        assert!(!schema.contains("name: prediction"));
        assert!(!schema.contains("lua_processor"));
        assert!(!schema.contains("lua_translator"));
        assert!(!schema.contains("niceime_predict:"));
        let classicui = fs::read_to_string(&env.paths.fcitx5_classicui_conf).unwrap();
        assert!(classicui.contains("Theme=niceime-songyan"));
        assert!(classicui.contains("Vertical Candidate List=True"));
        let state = StateRecord::load(&env.paths.state_file);
        assert_eq!(state.deployed_hash.as_deref(), Some(settings_hash(&settings).as_str()));
        let events = events.lock().unwrap();
        assert_eq!(events.last().unwrap().job, "apply");
        assert_eq!(events.last().unwrap().action, "finish");
        assert_eq!(events.last().unwrap().status.as_deref(), Some("done"));
        assert_eq!(running_stage_order(&events).len(), 6);
        assert_percent_monotonic(&events);
    }

    #[test]
    fn deploy_rhel_retries_packages_individually_and_enables_crb_epel() {
        let env = fake_env("rhel", false, true);
        let (events, sink) = collect_events();
        let report = deploy(
            &env.paths,
            &env.runner,
            &env.settings,
            &DeployOptions::default(),
            "deploy",
            &sink,
        )
        .expect("rhel deploy should succeed after individual retries");
        let dnf_log = env.log("dnf.log");
        assert!(dnf_log.contains("dnf install -y epel-release"));
        assert!(dnf_log.contains("dnf config-manager --set-enabled crb"));
        // Batch failed (too many args), then every package was retried singly.
        assert!(dnf_log.lines().any(|l| l == "dnf install -y librime"));
        assert!(dnf_log.lines().any(|l| l == "dnf install -y fcitx5-rime"));
        assert!(dnf_log.lines().any(|l| l == "dnf install -y ibus-rime"));
        assert!(dnf_log.lines().any(|l| l == "dnf install -y librime-lua"));
        assert!(report.installed_packages.contains(&"librime".to_string()));
        assert!(report.installed_packages.contains(&"fcitx5-rime".to_string()));
        assert_eq!(report.engine, "fcitx5");
        // Optional Fedora/RHEL integration packages were installed as a batch.
        assert!(dnf_log.contains("fcitx5-gtk"));
        let events = events.lock().unwrap();
        assert_eq!(events.last().unwrap().status.as_deref(), Some("done"));
        assert_percent_monotonic(&events);
        assert!(env.paths.fcitx5_rime_dir.join("build/niceime.table.bin").is_file());
    }

    #[test]
    fn deploy_failure_emits_failed_finish_and_keeps_needs_apply() {
        let env = fake_env("debian", true, true);
        fs::create_dir_all(&env.paths.fcitx5_rime_dir).unwrap();
        fs::write(env.paths.fcitx5_rime_dir.join(".fake_build_fail"), "1").unwrap();
        let (events, sink) = collect_events();
        let err = deploy(
            &env.paths,
            &env.runner,
            &env.settings,
            &DeployOptions::default(),
            "deploy",
            &sink,
        )
        .expect_err("build failure must surface");
        assert!(err.to_string().contains("编译 Rime 方案失败"), "{err}");
        assert!(err.to_string().contains("simulated build error"), "{err}");
        let events = events.lock().unwrap();
        let last = events.last().unwrap();
        assert_eq!(last.action, "finish");
        assert_eq!(last.status.as_deref(), Some("failed"));
        assert!(
            (52..=82).contains(&last.percent),
            "finish should report the last reached percent within the build window, got {}",
            last.percent
        );
        assert!(last.message.as_deref().unwrap_or("").contains("编译 Rime 方案失败"));
        assert_eq!(running_stage_order(&events), vec!["detect", "packages", "config", "build"]);
        drop(events);
        // No state hash written on failure.
        let state = StateRecord::load(&env.paths.state_file);
        assert!(state.deployed_hash.is_none());
        assert!(state.last_deploy_at.is_none());
    }

    #[test]
    fn switch_engine_uses_im_config_builds_target_and_restarts_ibus() {
        let env = fake_env("debian", true, true);
        let (events, sink) = collect_events();
        let report = switch_engine(&env.paths, &env.runner, &env.settings, "ibus", "switch", &sink)
            .expect("switch should succeed");
        assert_eq!(report.engine, "ibus");
        assert_eq!(report.engine_name, "IBus");
        assert_eq!(report.method, "im-config");
        assert_eq!(report.restart_action, "restarted");
        assert!(report.logout_recommended, "previous engine was fcitx5");
        assert!(
            report
                .warnings
                .iter()
                .all(|w| w.contains("simulated non-fatal warning")),
            "{:?}",
            report.warnings
        );

        let xinputrc = fs::read_to_string(&env.paths.xinputrc).unwrap();
        assert!(xinputrc.contains("run_im ibus"));
        let env_conf = fs::read_to_string(env.paths.environment_d_dir.join("80-niceime.conf")).unwrap();
        assert!(env_conf.contains("GTK_IM_MODULE=ibus"));
        assert!(env_conf.contains("XMODIFIERS=@im=ibus"));
        assert!(env_conf.contains("GLFW_IM_MODULE=ibus"));
        assert!(env.paths.autostart_dir.join("niceime-ime-ibus.desktop").is_file());

        // Target (ibus) built; fcitx5 sources rewritten but not compiled.
        assert!(env.paths.ibus_rime_dir.join("build/niceime_pinyin.schema.yaml").is_file());
        assert!(env.paths.ibus_rime_dir.join("build/niceime.table.bin").is_file());
        assert!(env.paths.fcitx5_rime_dir.join("niceime_pinyin.schema.yaml").is_file());
        assert!(!env.paths.fcitx5_rime_dir.join("build").exists());
        let ibus_log = env.log("ibus.log");
        assert!(ibus_log.contains("ibus restart"));
        assert!(ibus_log.contains("ibus engine rime"));

        let state = StateRecord::load(&env.paths.state_file);
        assert_eq!(state.last_deploy_engine.as_deref(), Some("ibus"));
        assert_eq!(state.deployed_hash.as_deref(), Some(settings_hash(&env.settings).as_str()));
        assert!(state.built_engines.contains(&"ibus".to_string()));
        assert!(state.last_switch_at.unwrap() > 0);

        // Changing settings.engine does not invalidate deployed config.
        let mut switched_settings = env.settings.clone();
        switched_settings.engine = "ibus".into();
        assert_eq!(settings_hash(&switched_settings), settings_hash(&env.settings));

        let events = events.lock().unwrap();
        assert_eq!(events.first().unwrap().job, "switch");
        assert_eq!(
            running_stage_order(&events),
            vec!["check", "config", "build", "select", "restart"]
        );
        let last = events.last().unwrap();
        assert_eq!(last.action, "finish");
        assert_eq!(last.status.as_deref(), Some("done"));
        assert_eq!(last.percent, 100);
        assert_percent_monotonic(&events);
    }

    #[test]
    fn switch_engine_falls_back_to_xinputrc_and_validates_engines() {
        let env = fake_env("debian", true, false);
        let (events, sink) = collect_events();
        let report = switch_engine(&env.paths, &env.runner, &env.settings, "fcitx5", "switch", &sink)
            .expect("switch should succeed without im-config");
        assert_eq!(report.method, "xinputrc");
        assert_eq!(report.restart_action, "restarted");
        // fcitx5 was already the running/active engine, but ibus is still running.
        assert!(report.logout_recommended);
        let xinputrc = fs::read_to_string(&env.paths.xinputrc).unwrap();
        assert!(xinputrc.contains("run_im fcitx5"));
        let engine_log = env.log("engine.log");
        assert!(engine_log.contains("fcitx5-remote -r"));
        assert!(env.paths.fcitx5_rime_dir.join("build/niceime.table.bin").is_file());

        let unknown = switch_engine(&env.paths, &env.runner, &env.settings, "gcin", "switch", &sink)
            .expect_err("unknown engine");
        assert!(matches!(unknown, NiceImeError::UnknownEngine(_)));
        let missing = switch_engine(&env.paths, &env.runner, &env.settings, "fcitx", "switch", &sink)
            .expect_err("fcitx4 is not installed");
        assert!(matches!(missing, NiceImeError::EngineNotInstalled(_)));
        let events = events.lock().unwrap();
        let failed = events.iter().rev().find(|e| e.action == "finish").unwrap();
        assert_eq!(failed.status.as_deref(), Some("failed"));
    }

    #[test]
    fn apply_appearance_rewrites_skin_and_reloads_fcitx5() {
        let env = fake_env("debian", true, true);
        let mut settings = env.settings.clone();
        settings.skin.preset = "zhehuang".into();
        settings.skin.font_size = 18;
        settings.skin.font_family = "Noto Serif CJK SC".into();
        settings.skin.corner_radius = 6;
        settings.skin.shadow = false;

        let report = apply_appearance(&env.paths, &env.runner, &settings).unwrap();
        assert!(report.success);
        assert_eq!(report.reload_action, "reloaded");
        assert!(report.message.contains("Fcitx 5"));
        assert!(report.files.iter().any(|f| f.ends_with("theme.conf")));
        assert!(report.files.iter().any(|f| f.ends_with("panel.png")));
        assert!(report.duration_ms < 10_000);

        let conf = fs::read_to_string(
            env.paths
                .fcitx5_theme_dir
                .join("niceime-zhehuang/theme.conf"),
        )
        .unwrap();
        assert!(conf.contains("Image=panel.png"));
        assert!(conf.contains("[InputPanel/Background/Margin]\nLeft=7\nRight=7\nTop=7\nBottom=7"));
        assert!(conf.contains("[InputPanel/ShadowMargin]\nLeft=0\nRight=0\nTop=0\nBottom=0"));
        assert!(env
            .paths
            .fcitx5_theme_dir
            .join("niceime-zhehuang/panel.png")
            .is_file());
        let classicui = fs::read_to_string(&env.paths.fcitx5_classicui_conf).unwrap();
        assert!(classicui.contains("Theme=niceime-zhehuang"));
        assert!(classicui.contains("Font=\"Noto Serif CJK SC 18\""));
        let log = env.log("engine.log");
        assert!(log.contains("ReloadAddonConfig classicui"), "{log}");
        let ibus = fs::read_to_string(env.paths.ibus_rime_dir.join("ibus_rime.yaml")).unwrap();
        assert!(ibus.contains("color_scheme: luna"));
    }

    #[test]
    fn restart_engine_emits_progress_and_reports_errors() {
        let env = fake_env("debian", true, true);
        let (events, sink) = collect_events();
        let report = restart_engine(&env.paths, &env.runner, "fcitx5", "switch", &sink).unwrap();
        assert!(report.success);
        assert_eq!(report.action, "restarted");
        let events = events.lock().unwrap();
        assert_eq!(events.first().unwrap().action, "start");
        assert!(events.iter().any(|e| e.action == "stage" && e.stage.as_deref() == Some("restart")));
        let last = events.last().unwrap();
        assert_eq!(last.action, "finish");
        assert_eq!(last.status.as_deref(), Some("done"));
        drop(events);

        let err = restart_engine(&env.paths, &env.runner, "fcitx", "switch", &sink).unwrap_err();
        assert!(matches!(err, NiceImeError::EngineNotInstalled(_)));
        let err = restart_engine(&env.paths, &env.runner, "nope", "switch", &sink).unwrap_err();
        assert!(matches!(err, NiceImeError::UnknownEngine(_)));
    }

    #[test]
    fn fcitx5_profile_is_merged_during_deploy() {
        let env = fake_env("debian", true, true);
        fs::create_dir_all(env.paths.fcitx5_profile.parent().unwrap()).unwrap();
        fs::write(
            &env.paths.fcitx5_profile,
            "[Groups/0]\nName=Default\nDefault Layout=us\nDefaultIM=pinyin\n\n[Groups/0/Items/0]\nName=keyboard-us\nLayout=\n\n[Groups/0/Items/1]\nName=pinyin\nLayout=\n",
        )
        .unwrap();
        let (_events, sink) = collect_events();
        deploy(
            &env.paths,
            &env.runner,
            &env.settings,
            &DeployOptions::default(),
            "deploy",
            &sink,
        )
        .unwrap();
        let profile = fs::read_to_string(&env.paths.fcitx5_profile).unwrap();
        assert!(profile.contains("DefaultIM=rime"));
        assert!(profile.contains("Name=pinyin"));
        assert!(profile.contains("[Groups/0/Items/2]\nName=rime\nLayout="));
        assert!(env.paths.fcitx5_profile.with_extension("niceime.bak").is_file());
    }
}
