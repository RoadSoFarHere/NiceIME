use std::fs;
use std::path::PathBuf;

use crate::engine::{engine_name, engine_running, restart_engine_precise};
use crate::error::{NiceImeError, Result};
use crate::paths::Paths;
use crate::process::Runner;

const SIZES: [(u32, &[u8]); 6] = [
    (16, include_bytes!("../assets/tray/niceime-16.png")),
    (22, include_bytes!("../assets/tray/niceime-22.png")),
    (24, include_bytes!("../assets/tray/niceime-24.png")),
    (32, include_bytes!("../assets/tray/niceime-32.png")),
    (48, include_bytes!("../assets/tray/niceime-48.png")),
    (64, include_bytes!("../assets/tray/niceime-64.png")),
];

/// Icon names the tray looks up for the Rime input method, per framework.
/// Fcitx 5 resolves `fcitx-rime` (plus the flatpak-style prefixed name);
/// IBus resolves `ibus-rime`.
const ICON_NAMES: [&str; 3] = ["fcitx-rime", "org.fcitx.Fcitx5.fcitx-rime", "ibus-rime"];

fn override_paths(paths: &Paths) -> Vec<PathBuf> {
    let root = paths.home.join(".local/share/icons/hicolor");
    let mut out = Vec::new();
    for (size, _) in SIZES {
        let dir = format!("{size}x{size}");
        for name in ICON_NAMES {
            out.push(root.join(&dir).join("apps").join(format!("{name}.png")));
        }
    }
    out
}

/// "niceime" while override icons exist, otherwise the framework default.
pub fn tray_icon_mode(paths: &Paths) -> String {
    if override_paths(paths).iter().any(|p| p.is_file()) {
        "niceime".into()
    } else {
        "default".into()
    }
}

/// Install or remove the NiceIME tray icon overrides. The tray artwork is
/// cached by the engine process at startup, so a soft config reload is not
/// enough — the running framework is fully restarted here.
pub fn set_tray_icon(paths: &Paths, runner: &dyn Runner, mode: &str) -> Result<String> {
    let targets = override_paths(paths);
    if mode == "niceime" {
        for path in &targets {
            let size = path
                .parent()
                .and_then(|d| d.parent())
                .and_then(|d| d.file_name())
                .and_then(|n| n.to_str())
                .and_then(|s| s.split('x').next())
                .and_then(|s| s.parse::<u32>().ok())
                .ok_or_else(|| NiceImeError::msg("无法解析托盘图标尺寸"))?;
            let bytes = SIZES
                .iter()
                .find(|(s, _)| *s == size)
                .map(|(_, b)| *b)
                .ok_or_else(|| NiceImeError::msg(format!("缺少 {size}px 托盘图标素材")))?;
            if let Some(dir) = path.parent() {
                fs::create_dir_all(dir)?;
            }
            fs::write(path, bytes)?;
        }
    } else {
        for path in &targets {
            if path.is_file() {
                fs::remove_file(path)?;
            }
        }
    }
    // Refresh the user icon-theme cache so newly written/removed overrides
    // are picked up by processes that consult the cache file.
    if runner.find_program("gtk-update-icon-cache").is_some() {
        let theme_dir = paths.home.join(".local/share/icons/hicolor");
        if theme_dir.is_dir() {
            let _ = runner.run(&crate::process::RunSpec::new("gtk-update-icon-cache").arg(theme_dir.display().to_string()));
        }
    }
    for engine in ["fcitx5", "ibus", "fcitx"] {
        if engine_running(engine, runner) {
            let report = restart_engine_precise(engine, runner, true);
            if !report.success {
                return Err(NiceImeError::msg(format!(
                    "图标文件已更新，但重启 {} 失败：{}。请手动重启输入法框架。",
                    engine, report.message
                )));
            }
            return Ok(format!(
                "{} 已重启；若状态栏托盘图标未变化，注销并重新登录后生效",
                engine_name(engine)
            ));
        }
    }
    Ok("图标覆盖已更新，输入法框架启动后自动生效".into())
}
