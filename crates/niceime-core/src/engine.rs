use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::deps::{fcitx4_rime_path, fcitx5_rime_paths, ibus_engine_paths, ibus_rime_component};
use crate::error::Result;
use crate::fsutil::{atomic_write, backup_once};
use crate::paths::Paths;
use crate::process::{RunSpec, Runner};
use crate::rime::rime_files_present;
use crate::settings::KNOWN_ENGINES;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct EngineInfo {
    pub id: String,
    pub name: String,
    pub tagline: String,
    pub description: String,
    pub installed: bool,
    pub running: bool,
    pub active: bool,
    pub version: Option<String>,
    pub binary_path: Option<String>,
    pub rime_dir: String,
    /// NiceIME's schema has been compiled in this engine's Rime directory.
    pub rime_ready: bool,
    pub recommended: bool,
    /// Engine-specific caveats shown on the engine page.
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RestartReport {
    /// "restarted" | "started" | "not_running"
    pub action: String,
    pub message: String,
    pub success: bool,
}

pub fn engine_name(id: &str) -> &'static str {
    match id {
        "fcitx5" => "Fcitx 5",
        "ibus" => "IBus",
        "fcitx" => "Fcitx 4",
        other => {
            // Leak-free static fallback is unnecessary: callers pass known ids.
            let _ = other;
            "未知引擎"
        }
    }
}

fn engine_tagline(id: &str) -> &'static str {
    match id {
        "fcitx5" => "现代、轻量，Wayland 与 X11 首选",
        "ibus" => "GNOME 原生集成，兼容性广",
        _ => "经典版本，仅适配旧桌面环境",
    }
}

fn engine_description(id: &str) -> &'static str {
    match id {
        "fcitx5" => "活跃维护的现代输入法框架，对 Rime 与 Lua 插件支持最完整，推荐在 KDE Plasma、Xfce、Wayland 等桌面使用。",
        "ibus" => "GNOME 默认输入法框架，与 GNOME Shell 集成度最高；候选窗口样式由 IBus 主题控制，能力较有限。",
        _ => "已停止维护的旧版框架，仅建议在仍使用 Fcitx 4 的旧系统上选择。NiceIME 只会检测已有安装，不会自动安装 Fcitx 4。",
    }
}

pub fn engine_notes(id: &str) -> Vec<String> {
    match id {
        "fcitx5" => vec![],
        "ibus" => vec![
            "IBus 候选窗的字体与配色由 IBus 自带主题控制，皮肤设置在这里仅生效排列方式、内嵌预编辑与配色方案。".into(),
            "GNOME 下切换后建议注销并重新登录，确保 IBus 成为当前输入法框架。".into(),
        ],
        _ => vec![
            "Fcitx 4 需要系统已安装 fcitx-rime，NiceIME 不会自动安装该框架。".into(),
            "部分新发行版已移除 Fcitx 4 相关软件包。".into(),
        ],
    }
}

pub fn engine_binary_path(id: &str, runner: &dyn Runner) -> Option<PathBuf> {
    match id {
        "fcitx5" => runner.find_program("fcitx5"),
        "ibus" => runner.find_program("ibus-daemon").or_else(|| runner.find_program("ibus")),
        "fcitx" => runner.find_program("fcitx"),
        _ => None,
    }
}

/// Whether the engine framework **and** its Rime integration are installed.
pub fn engine_installed(id: &str, paths: &Paths, runner: &dyn Runner) -> bool {
    match id {
        "fcitx5" => {
            runner.find_program("fcitx5").is_some()
                && fcitx5_rime_paths(paths).iter().any(|p| p.exists())
        }
        "ibus" => {
            (runner.find_program("ibus-daemon").is_some() || runner.find_program("ibus").is_some())
                && ibus_engine_paths(paths).iter().any(|p| p.exists())
                && ibus_rime_component(paths).is_file()
        }
        "fcitx" => runner.find_program("fcitx").is_some() && fcitx4_rime_path(paths).is_some(),
        _ => false,
    }
}

fn pgrep_running(name: &str, runner: &dyn Runner) -> bool {
    if runner.find_program("pgrep").is_none() {
        return false;
    }
    runner
        .run(&RunSpec::new("pgrep").args(["-x", name]))
        .success
}

pub fn engine_running(id: &str, runner: &dyn Runner) -> bool {
    // Deliberately process-only: probing `fcitx5-remote` / `ibus address`
    // triggers D-Bus activation and would resurrect an engine we just stopped.
    match id {
        "fcitx5" => pgrep_running("fcitx5", runner),
        "ibus" => pgrep_running("ibus-daemon", runner),
        "fcitx" => pgrep_running("fcitx", runner),
        _ => false,
    }
}

/// Autostart .desktop names owned by each framework (user and system dirs).
fn autostart_names(engine: &str) -> &'static [&'static str] {
    match engine {
        "fcitx5" => &["org.fcitx.Fcitx5.desktop", "fcitx5.desktop", "fcitx5-autostart.desktop"],
        "ibus" => &["ibus.desktop"],
        "fcitx" => &["fcitx.desktop"],
        _ => &[],
    }
}

/// Session-bus services that would auto-activate the framework on demand.
fn dbus_activators(engine: &str) -> &'static [&'static str] {
    match engine {
        "fcitx5" => &["org.fcitx.Fcitx5.service"],
        "ibus" => &["org.freedesktop.IBus.service"],
        _ => &[],
    }
}

/// Make an engine unable to come back on its own: remove user autostart
/// copies, mask system autostart entries with Hidden=true, and shadow its
/// D-Bus activation service with a no-op Exec in the user directory.
pub fn purge_engine_autostart(paths: &Paths, engine: &str) -> Vec<String> {
    let mut purged: Vec<String> = Vec::new();
    for name in autostart_names(engine) {
        let user = paths.autostart_dir.join(name);
        if user.is_file() {
            if fs::remove_file(&user).is_ok() {
                purged.push(user.display().to_string());
            }
        }
        if std::path::Path::new("/etc/xdg/autostart").join(name).is_file() {
            let mask = format!("[Desktop Entry]\nType=Application\nName=disabled\nExec=true\nHidden=true\n");
            if atomic_write(&user, &mask).is_ok() {
                purged.push(format!("{} (已屏蔽系统自启动项)", user.display()));
            }
        }
    }
    let shadow_dir = paths.home.join(".local/share/dbus-1/services");
    for svc in dbus_activators(engine) {
        let shadow = shadow_dir.join(svc);
        let bus_name = svc.trim_end_matches(".service");
        let body = format!("[D-BUS Service]\nName={bus_name}\nExec=/bin/true\n");
        if atomic_write(&shadow, &body).is_ok() {
            purged.push(shadow.display().to_string());
        }
    }
    purged
}

/// True when an autostart file is a NiceIME Hidden mask created by
/// purge_engine_autostart (never a user-authored entry).
pub fn is_masked_autostart(path: &std::path::Path) -> bool {
    fs::read_to_string(path)
        .map(|c| c.contains("Hidden=true") && c.contains("Name=disabled"))
        .unwrap_or(false)
}

/// Undo purge_engine_autostart for the engine being switched to, so its
/// autostart and D-Bus activation work again.
pub fn revive_engine_hooks(paths: &Paths, engine: &str) {
    for name in autostart_names(engine) {
        let user = paths.autostart_dir.join(name);
        if user.is_file() {
            let _ = fs::remove_file(&user);
        }
    }
    let shadow_dir = paths.home.join(".local/share/dbus-1/services");
    for svc in dbus_activators(engine) {
        let shadow = shadow_dir.join(svc);
        if shadow.is_file() {
            let _ = fs::remove_file(&shadow);
        }
    }
}

fn parse_version(raw: &str) -> Option<String> {
    let line = raw.lines().map(str::trim).find(|l| !l.is_empty())?;
    let token = line
        .split_whitespace()
        .find(|t| t.chars().any(|c| c.is_ascii_digit()))
        .unwrap_or(line);
    let cleaned = token.trim_start_matches('v').trim_matches(|c| c == ',' || c == ';');
    if cleaned.is_empty() {
        None
    } else {
        Some(cleaned.chars().take(40).collect())
    }
}

pub fn engine_version(id: &str, runner: &dyn Runner) -> Option<String> {
    let spec = match id {
        "fcitx5" => RunSpec::new("fcitx5").arg("--version"),
        "ibus" => RunSpec::new("ibus").arg("version"),
        "fcitx" => RunSpec::new("fcitx").arg("--version"),
        _ => return None,
    };
    let out = runner.run(&spec);
    if out.not_found {
        return None;
    }
    let combined = if out.stdout.trim().is_empty() { out.stderr } else { out.stdout };
    parse_version(&combined)
}

/// Read the engine selected in `~/.xinputrc` (`run_im <id>`).
pub fn active_from_xinputrc(paths: &Paths) -> Option<String> {
    let content = fs::read_to_string(&paths.xinputrc).ok()?;
    for line in content.lines() {
        let line = line.trim();
        if line.starts_with('#') {
            continue;
        }
        if let Some(rest) = line.strip_prefix("run_im") {
            let token = rest.split_whitespace().next()?.to_ascii_lowercase();
            let mapped = match token.as_str() {
                "fcitx5" | "fcitx5-wayland" => Some("fcitx5"),
                "ibus" => Some("ibus"),
                "fcitx" => Some("fcitx"),
                _ => None,
            };
            if let Some(id) = mapped {
                return Some(id.to_string());
            }
        }
    }
    None
}

fn active_from_im_config(runner: &dyn Runner) -> Option<String> {
    if runner.find_program("im-config").is_none() {
        return None;
    }
    let out = runner.run(&RunSpec::new("im-config").arg("-m"));
    if !out.success {
        return None;
    }
    // `im-config -m` prints the default / current framework as separate lines.
    for line in out.stdout.lines().skip(1) {
        let token = line.trim().to_ascii_lowercase();
        if let Some(id) = KNOWN_ENGINES.iter().find(|id| **id == token) {
            return Some((*id).to_string());
        }
    }
    None
}

/// Detect the input-method engine currently selected for the user session.
pub fn detect_active_engine(paths: &Paths, runner: &dyn Runner) -> Option<String> {
    if let Some(id) = active_from_xinputrc(paths) {
        return Some(id);
    }
    if let Some(id) = active_from_im_config(runner) {
        return Some(id);
    }
    // Fall back to whichever engine is actually running.
    for id in ["fcitx5", "ibus", "fcitx"] {
        if engine_running(id, runner) {
            return Some(id.to_string());
        }
    }
    None
}

/// Build the full engine list (in display order: fcitx5, ibus, fcitx).
pub fn detect_engines(paths: &Paths, runner: &dyn Runner) -> (Vec<EngineInfo>, Option<String>) {
    let active = detect_active_engine(paths, runner);
    let mut engines = Vec::new();
    for id in ["fcitx5", "ibus", "fcitx"] {
        let installed = engine_installed(id, paths, runner);
        let running = if installed { engine_running(id, runner) } else { false };
        let rime_dir = paths
            .rime_dir_for_engine(id)
            .map(|p| p.display().to_string())
            .unwrap_or_default();
        engines.push(EngineInfo {
            id: id.to_string(),
            name: engine_name(id).to_string(),
            tagline: engine_tagline(id).to_string(),
            description: engine_description(id).to_string(),
            installed,
            running,
            active: active.as_deref() == Some(id),
            version: if installed { engine_version(id, runner) } else { None },
            binary_path: if installed {
                engine_binary_path(id, runner).map(|p| p.display().to_string())
            } else {
                None
            },
            rime_dir,
            rime_ready: rime_files_present(&paths.rime_dir_for_engine(id).unwrap_or_default()),
            recommended: id == "fcitx5",
            notes: engine_notes(id),
        });
    }
    (engines, active)
}

/// Write `~/.config/environment.d/80-niceime.conf` so toolkits pick the right
/// input module after the next login.
pub fn write_environment_d(paths: &Paths, engine: &str) -> Result<PathBuf> {
    let path = paths.environment_d_dir.join("80-niceime.conf");
    let body = match engine {
        "ibus" => "# 由 NiceIME 生成：IBus 输入法环境变量\n\
                     GTK_IM_MODULE=ibus\n\
                     QT_IM_MODULE=ibus\n\
                     XMODIFIERS=@im=ibus\n\
                     SDL_IM_MODULE=ibus\n\
                     GLFW_IM_MODULE=ibus\n",
        _ => "# 由 NiceIME 生成：Fcitx 输入法环境变量\n\
              GTK_IM_MODULE=fcitx\n\
              QT_IM_MODULE=fcitx\n\
              XMODIFIERS=@im=fcitx\n\
              SDL_IM_MODULE=fcitx\n\
              GLFW_IM_MODULE=fcitx\n",
    };
    atomic_write(&path, body)?;
    Ok(path)
}

/// Write `run_im <engine>` into `~/.xinputrc` (im-config compatible fallback).
pub fn write_xinputrc(paths: &Paths, engine: &str) -> Result<PathBuf> {
    backup_once(&paths.xinputrc, &paths.xinputrc.with_extension("niceime.bak"))?;
    let body = format!(
        "# im-config compatible selection written by NiceIME\n\
         # 原始文件已备份为 ~/.xinputrc.niceime.bak\n\
         run_im {engine}\n"
    );
    atomic_write(&paths.xinputrc, &body)?;
    Ok(paths.xinputrc.clone())
}

fn autostart_desktop(engine: &str) -> (&'static str, String, &'static str) {
    match engine {
        "ibus" => (
            "NiceIME Input Method (IBus)",
            "ibus-daemon -drx".to_string(),
            "IBus",
        ),
        "fcitx" => (
            "NiceIME Input Method (Fcitx 4)",
            "fcitx -d".to_string(),
            "Fcitx 4",
        ),
        _ => (
            "NiceIME Input Method (Fcitx 5)",
            "fcitx5 -d --replace".to_string(),
            "Fcitx 5",
        ),
    }
}

/// Create an XDG autostart entry for the chosen engine and remove stale
/// NiceIME-managed entries for other engines.
pub fn write_autostart(paths: &Paths, engine: &str) -> Result<PathBuf> {
    fs::create_dir_all(&paths.autostart_dir)?;
    if let Ok(entries) = fs::read_dir(&paths.autostart_dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with("niceime-ime-") && name.ends_with(".desktop") {
                let _ = fs::remove_file(entry.path());
            }
        }
    }
    let (title, exec, short) = autostart_desktop(engine);
    let body = format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name={title}\n\
         Comment=Start {short} with NiceIME Rime schema\n\
         Exec={exec}\n\
         Terminal=false\n\
         NoDisplay=true\n\
         X-GNOME-Autostart-enabled=true\n\
         X-GNOME-Autostart-Delay=2\n\
         X-KDE-autostart-after=panel\n"
    );
    let path = paths.autostart_dir.join(format!("niceime-ime-{engine}.desktop"));
    atomic_write(&path, &body)?;
    Ok(path)
}

const PROFILE_FRESH: &str = "# 由 NiceIME 生成：Fcitx 5 profile\n\
[Groups/0]\n\
Name=Default\n\
Default Layout=us\n\
DefaultIM=rime\n\
\n\
[Groups/0/Items/0]\n\
Name=keyboard-us\n\
Layout=\n\
\n\
[Groups/0/Items/1]\n\
Name=rime\n\
Layout=\n";

/// Ensure Fcitx 5's `profile` has a `rime` item in the first group and sets it
/// as the default input method, keeping all other groups/items intact.
pub fn ensure_fcitx5_profile(paths: &Paths) -> Result<PathBuf> {
    let path = &paths.fcitx5_profile;
    backup_once(path, &path.with_extension("niceime.bak"))?;
    let existing = fs::read_to_string(path).unwrap_or_default();
    if existing.trim().is_empty() {
        atomic_write(path, PROFILE_FRESH)?;
        return Ok(path.clone());
    }

    // Parse into sections preserving order and raw lines.
    let mut preamble: Vec<String> = Vec::new();
    let mut sections: Vec<(String, Vec<String>)> = Vec::new();
    for line in existing.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') && trimmed.len() >= 2 {
            sections.push((trimmed[1..trimmed.len() - 1].to_string(), Vec::new()));
        } else if let Some(last) = sections.last_mut() {
            last.1.push(line.to_string());
        } else {
            preamble.push(line.to_string());
        }
    }

    let group_index = sections.iter().position(|(name, _)| name == "Groups/0");
    if group_index.is_none() {
        // No group at all: prepend a minimal group with rime as default.
        let lines: Vec<String> = [
            "Name=Default",
            "Default Layout=us",
            "DefaultIM=rime",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        sections.insert(0, ("Groups/0".into(), lines));
    }
    let group_index = sections.iter().position(|(name, _)| name == "Groups/0").unwrap();
    {
        let lines = &mut sections[group_index].1;
        let mut found_default = false;
        for line in lines.iter_mut() {
            if line.trim_start().starts_with("DefaultIM=") {
                *line = "DefaultIM=rime".to_string();
                found_default = true;
            }
        }
        if !found_default {
            let mut at = lines.len();
            while at > 0 && lines[at - 1].trim().is_empty() {
                at -= 1;
            }
            lines.insert(at, "DefaultIM=rime".to_string());
        }
    }

    // Existing items under Groups/0/Items/* that select rime?
    let prefix = "Groups/0/Items/";
    let mut rime_item_present = false;
    let mut max_item: Option<u32> = None;
    for (name, lines) in &sections {
        if let Some(rest) = name.strip_prefix(prefix) {
            if let Ok(idx) = rest.parse::<u32>() {
                max_item = Some(max_item.map_or(idx, |m| m.max(idx)));
            }
            if lines.iter().any(|l| l.trim() == "Name=rime") {
                rime_item_present = true;
            }
        }
    }
    if !rime_item_present {
        let next = max_item.map_or(0, |m| m + 1);
        sections.push((
            format!("Groups/0/Items/{next}"),
            vec!["Name=rime".to_string(), "Layout=".to_string()],
        ));
    }

    let mut out = String::new();
    for line in &preamble {
        out.push_str(line);
        out.push('\n');
    }
    for (name, lines) in &sections {
        out.push('[');
        out.push_str(name);
        out.push_str("]\n");
        let mut trimmed_end = lines.len();
        while trimmed_end > 0 && lines[trimmed_end - 1].trim().is_empty() {
            trimmed_end -= 1;
        }
        for line in &lines[..trimmed_end] {
            out.push_str(line);
            out.push('\n');
        }
        out.push('\n');
    }
    atomic_write(path, &(out.trim_end().to_string() + "\n"))?;
    Ok(path.clone())
}

/// Restart (or start) an input-method engine. Never errors for a missing
/// engine; callers decide how to surface `success == false`.
pub fn restart_engine_precise(id: &str, runner: &dyn Runner, want_start: bool) -> RestartReport {
    if !KNOWN_ENGINES.contains(&id) {
        return RestartReport {
            action: "failed".into(),
            message: format!("不支持的输入法引擎：{id}"),
            success: false,
        };
    }
    let running = engine_running(id, runner);
    match id {
        "fcitx5" => {
            if running {
                let out = runner.run(&RunSpec::new("fcitx5-remote").arg("-r"));
                if out.success {
                    return RestartReport {
                        action: "restarted".into(),
                        message: "已重新加载 Fcitx 5 配置".into(),
                        success: true,
                    };
                }
                // Fall through to starting a fresh daemon with --replace.
            }
            if running && !want_start {
                let out = runner.run(&RunSpec::new("fcitx5-remote").arg("-r"));
                let detail = out.tail(3);
                return RestartReport {
                    action: "failed".into(),
                    message: format!(
                        "重新加载 Fcitx 5 失败：{}",
                        if detail.is_empty() {
                            "fcitx5-remote -r 返回非零退出码".to_string()
                        } else {
                            detail
                        }
                    ),
                    success: false,
                };
            }
            match runner.spawn_detached(&RunSpec::new("fcitx5").args(["-d", "--replace"])) {
                Ok(()) => RestartReport {
                    action: if running { "restarted".into() } else { "started".into() },
                    message: if running {
                        "已使用 --replace 重新启动 Fcitx 5".into()
                    } else {
                        "Fcitx 5 未在运行，已启动".into()
                    },
                    success: true,
                },
                Err(e) => RestartReport {
                    action: "failed".into(),
                    message: format!("无法启动 Fcitx 5：{e}"),
                    success: false,
                },
            }
        }
        "ibus" => {
            if running {
                let out = runner.run(&RunSpec::new("ibus").args(["restart"]));
                if out.success {
                    // Make sure Rime is the active IBus engine.
                    let _ = runner.run(&RunSpec::new("ibus").args(["engine", "rime"]));
                    return RestartReport {
                        action: "restarted".into(),
                        message: "已重启 IBus 并尝试切换到 Rime 引擎".into(),
                        success: true,
                    };
                }
                if !want_start {
                    return RestartReport {
                        action: "failed".into(),
                        message: format!("重启 IBus 失败：{}", out.tail(3)),
                        success: false,
                    };
                }
            }
            match runner.spawn_detached(&RunSpec::new("ibus-daemon").args(["-drx"])) {
                Ok(()) => {
                    std::thread::sleep(std::time::Duration::from_millis(250));
                    let _ = runner.run(&RunSpec::new("ibus").args(["engine", "rime"]));
                    RestartReport {
                        action: if running { "restarted".into() } else { "started".into() },
                        message: if running {
                            "已启动新的 IBus 守护进程并选择 Rime 引擎".into()
                        } else {
                            "IBus 未在运行，已启动并选择 Rime 引擎".into()
                        },
                        success: true,
                    }
                }
                Err(e) => RestartReport {
                    action: "failed".into(),
                    message: format!("无法启动 ibus-daemon：{e}"),
                    success: false,
                },
            }
        }
        _ => {
            if running {
                let out = runner.run(&RunSpec::new("fcitx-remote").arg("-r"));
                if out.success {
                    return RestartReport {
                        action: "restarted".into(),
                        message: "已重新加载 Fcitx 4 配置".into(),
                        success: true,
                    };
                }
                if !want_start {
                    return RestartReport {
                        action: "failed".into(),
                        message: format!("重新加载 Fcitx 4 失败：{}", out.tail(3)),
                        success: false,
                    };
                }
            }
            match runner.spawn_detached(&RunSpec::new("fcitx").arg("-d")) {
                Ok(()) => RestartReport {
                    action: if running { "restarted".into() } else { "started".into() },
                    message: if running { "已重新启动 Fcitx 4".into() } else { "Fcitx 4 未在运行，已启动".into() },
                    success: true,
                },
                Err(e) => RestartReport {
                    action: "failed".into(),
                    message: format!("无法启动 Fcitx 4：{e}"),
                    success: false,
                },
            }
        }
    }
}

/// Terminate a running framework. Used after switching to another engine so
/// the old candidate window stops shadowing the new one without a logout.
pub fn stop_engine(id: &str, runner: &dyn Runner) -> bool {
    let graceful = match id {
        "ibus" => Some(RunSpec::new("ibus").arg("exit")),
        "fcitx5" => Some(RunSpec::new("fcitx5-remote").arg("-e")),
        "fcitx" => Some(RunSpec::new("fcitx-remote").arg("-e")),
        _ => None,
    };
    if let Some(spec) = graceful {
        let out = runner.run(&spec);
        if out.success && !engine_running(id, runner) {
            return true;
        }
    }
    let out = runner.run(&RunSpec::new("pkill").args(["-x", id]));
    out.success || !engine_running(id, runner)
}

/// GNOME Wayland only routes input through registered input sources, so an
/// ibus switch must add the Rime source or the tray stays empty. Returns
/// "already" / "added" / None (no gsettings or the write failed).
pub fn ensure_gnome_rime_source(runner: &dyn Runner) -> Option<&'static str> {
    if runner.find_program("gsettings").is_none() {
        return None;
    }
    let current = runner.run(&RunSpec::new("gsettings").args([
        "get",
        "org.gnome.desktop.input-sources",
        "sources",
    ]));
    if !current.success {
        return None;
    }
    if current.stdout.contains("'rime'") {
        return Some("already");
    }
    let list = current.stdout.trim();
    if !list.starts_with('[') || !list.ends_with(']') {
        return None;
    }
    let body = list[1..list.len() - 1].trim();
    let updated = if body.is_empty() {
        "[('ibus', 'rime')]".to_string()
    } else {
        format!("[{body}, ('ibus', 'rime')]")
    };
    let out = runner.run(&RunSpec::new("gsettings").args([
        "set",
        "org.gnome.desktop.input-sources",
        "sources",
        &updated,
    ]));
    if out.success {
        Some("added")
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    use crate::process::RealRunner;
    use std::os::unix::fs::PermissionsExt;
    use tempfile::tempdir;

    fn write_script(dir: &Path, name: &str, body: &str) {
        fs::create_dir_all(dir).unwrap();
        let path = dir.join(name);
        fs::write(&path, body).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    }

    #[test]
    fn parses_versions_from_various_tools() {
        assert_eq!(parse_version("5.1.19\n").as_deref(), Some("5.1.19"));
        assert_eq!(parse_version("IBus 1.5.34-rc2\n").as_deref(), Some("1.5.34-rc2"));
        assert_eq!(parse_version("fcitx version: 4.2.9.9\n").as_deref(), Some("4.2.9.9"));
        assert_eq!(parse_version(""), None);
    }

    #[test]
    fn fresh_profile_enables_rime() {
        let dir = tempdir().unwrap();
        let paths = Paths::for_home(dir.path());
        ensure_fcitx5_profile(&paths).unwrap();
        let content = fs::read_to_string(&paths.fcitx5_profile).unwrap();
        assert!(content.contains("DefaultIM=rime"));
        assert!(content.contains("[Groups/0/Items/1]\nName=rime"));
    }

    #[test]
    fn profile_merge_keeps_groups_and_adds_rime_once() {
        let dir = tempdir().unwrap();
        let paths = Paths::for_home(dir.path());
        fs::create_dir_all(paths.fcitx5_profile.parent().unwrap()).unwrap();
        let original = "[Groups/0]\n\
Name=Default\n\
Default Layout=us\n\
DefaultIM=pinyin\n\
\n\
[Groups/0/Items/0]\n\
Name=keyboard-us\n\
Layout=\n\
\n\
[Groups/0/Items/1]\n\
Name=pinyin\n\
Layout=\n\
\n\
[Groups/1]\n\
Name=Work\n\
Default Layout=us\n\
DefaultIM=keyboard-us\n\
\n\
[Groups/1/Items/0]\n\
Name=keyboard-us\n\
Layout=\n";
        fs::write(&paths.fcitx5_profile, original).unwrap();
        ensure_fcitx5_profile(&paths).unwrap();
        ensure_fcitx5_profile(&paths).unwrap();
        let content = fs::read_to_string(&paths.fcitx5_profile).unwrap();
        assert_eq!(content.matches("DefaultIM=rime").count(), 1);
        assert_eq!(content.matches("Name=rime").count(), 1);
        assert!(content.contains("[Groups/0/Items/2]\nName=rime\nLayout="));
        assert!(content.contains("Name=pinyin"));
        assert!(content.contains("[Groups/1]\nName=Work\nDefault Layout=us\nDefaultIM=keyboard-us"));
        // Backup holds the original once.
        let backup = fs::read_to_string(paths.fcitx5_profile.with_extension("niceime.bak")).unwrap();
        assert_eq!(backup, original);
    }

    #[test]
    fn xinputrc_and_environment_and_autostart() {
        let dir = tempdir().unwrap();
        let paths = Paths::for_home(dir.path());
        fs::write(&paths.xinputrc, "run_im ibus\n").unwrap();
        write_xinputrc(&paths, "fcitx5").unwrap();
        assert_eq!(active_from_xinputrc(&paths).as_deref(), Some("fcitx5"));
        assert!(paths.xinputrc.with_extension("niceime.bak").exists());

        let env_path = write_environment_d(&paths, "ibus").unwrap();
        let env = fs::read_to_string(env_path).unwrap();
        assert!(env.contains("GTK_IM_MODULE=ibus"));
        assert!(env.contains("XMODIFIERS=@im=ibus"));

        write_autostart(&paths, "fcitx5").unwrap();
        write_autostart(&paths, "ibus").unwrap();
        assert!(paths.autostart_dir.join("niceime-ime-ibus.desktop").exists());
        assert!(!paths.autostart_dir.join("niceime-ime-fcitx5.desktop").exists());
        let desktop = fs::read_to_string(paths.autostart_dir.join("niceime-ime-ibus.desktop")).unwrap();
        assert!(desktop.contains("Exec=ibus-daemon -drx"));
    }

    #[test]
    fn detects_engines_and_running_state_with_fake_binaries() {
        let dir = tempdir().unwrap();
        let bin = dir.path().join("bin");
        write_script(&bin, "fcitx5", "#!/bin/sh\necho 5.1.19\n");
        write_script(&bin, "fcitx5-remote", "#!/bin/sh\necho 1\n");
        write_script(&bin, "ibus", "#!/bin/sh\n[ \"$1\" = address ] && { echo unix:path=/tmp/x; exit 0; }\nexit 1\n");
        write_script(
            &bin,
            "pgrep",
            "#!/bin/sh\nif [ \"$2\" = fcitx5 ] || [ \"$2\" = ibus-daemon ]; then exit 0; fi\nexit 1\n",
        );
        let runner = RealRunner::new().with_env("PATH", bin.display().to_string());
        let paths = Paths::for_home(dir.path());

        let running_ids: Vec<&str> = ["fcitx5", "ibus", "fcitx"]
            .into_iter()
            .filter(|id| engine_running(id, &runner))
            .collect();
        assert_eq!(running_ids, vec!["fcitx5", "ibus"]);
        assert_eq!(engine_version("fcitx5", &runner).as_deref(), Some("5.1.19"));
        assert_eq!(engine_version("ibus", &runner), None);

        write_script(&bin, "im-config", "#!/bin/sh\nprintf 'default\\nibus\\nnone\\n'\n");
        assert_eq!(detect_active_engine(&paths, &runner).as_deref(), Some("ibus"));
        fs::write(&paths.xinputrc, "run_im fcitx5\n").unwrap();
        assert_eq!(detect_active_engine(&paths, &runner).as_deref(), Some("fcitx5"));
    }

    #[test]
    fn restart_uses_replace_when_running_and_spawns_when_not() {
        let dir = tempdir().unwrap();
        let bin = dir.path().join("bin");
        let log = dir.path().join("calls.log");
        let state = dir.path().join("running");
        write_script(
            &bin,
            "pgrep",
            &format!("#!/bin/sh\n[ -f {} ] && exit 0\nexit 1\n", state.display()),
        );
        fs::write(&state, "1").unwrap();
        write_script(
            &bin,
            "fcitx5-remote",
            &format!("#!/bin/sh\necho \"remote:$*\" >> {}\nexit 0\n", log.display()),
        );
        write_script(
            &bin,
            "fcitx5",
            &format!("#!/bin/sh\necho \"fcitx5:$*\" >> {}\n", log.display()),
        );
        let runner = RealRunner::new().with_env("PATH", bin.display().to_string());
        let report = restart_engine_precise("fcitx5", &runner, true);
        assert!(report.success);
        assert_eq!(report.action, "restarted");
        let calls = fs::read_to_string(&log).unwrap();
        assert!(calls.contains("remote:-r"));

        // Not running: pgrep fails, daemon gets spawned.
        let _ = fs::remove_file(&log);
        let _ = fs::remove_file(&state);
        let report = restart_engine_precise("fcitx5", &runner, true);
        assert!(report.success);
        assert_eq!(report.action, "started");
        // Wait briefly for the detached process to write its log line.
        std::thread::sleep(std::time::Duration::from_millis(150));
        let calls = fs::read_to_string(&log).unwrap();
        assert!(calls.contains("fcitx5:-d --replace"));
    }
}
