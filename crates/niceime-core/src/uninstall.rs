use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::paths::Paths;
use crate::process::Runner;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct UninstallReport {
    pub removed: Vec<String>,
    pub restored: Vec<String>,
    pub removed_packages: Vec<String>,
    pub warnings: Vec<String>,
}

/// True when `name` belongs to NiceIME's own namespace.
fn is_niceime_file(name: &str) -> bool {
    name.starts_with("niceime")
}

fn remove_path(report: &mut UninstallReport, path: &Path, dir: bool) {
    let res = if dir {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    };
    match res {
        Ok(()) => report.removed.push(path.display().to_string()),
        Err(err) => report.warnings.push(format!("删除 {} 失败：{err}", path.display())),
    }
}

/// Delete every file matching NiceIME's namespace inside `dir` (and its
/// `build/` subdirectory). Only `niceime*` entries are touched.
fn scrub_rime_dir(report: &mut UninstallReport, dir: &Path) {
    if !dir.is_dir() {
        return;
    }
    for sub in [dir.to_path_buf(), dir.join("build")] {
        let Ok(entries) = fs::read_dir(&sub) else { continue };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if is_niceime_file(&name) {
                remove_path(report, &entry.path(), entry.path().is_dir());
            }
        }
    }
    // default.custom.yaml: restore the pre-NiceIME version when a backup
    // exists; otherwise drop the file only if it is unmistakably ours.
    let custom = dir.join("default.custom.yaml");
    let bak = dir.join("default.custom.yaml.niceime.bak");
    if bak.is_file() {
        match fs::rename(&bak, &custom) {
            Ok(()) => report.restored.push(custom.display().to_string()),
            Err(err) => report.warnings.push(format!("恢复 {} 失败：{err}", custom.display())),
        }
    } else if custom.is_file() {
        let owned = fs::read_to_string(&custom)
            .map(|c| c.contains("NiceIME"))
            .unwrap_or(false);
        if owned {
            remove_path(report, &custom, false);
        }
    }
    // ibus_rime.yaml is only removed when it carries the NiceIME marker.
    let ibus_yaml = dir.join("ibus_rime.yaml");
    if ibus_yaml.is_file() {
        let owned = fs::read_to_string(&ibus_yaml)
            .map(|c| c.contains("NiceIME"))
            .unwrap_or(false);
        if owned {
            remove_path(report, &ibus_yaml, false);
        }
    }
}

/// Restore `<file>.niceime.bak` siblings written by backup_once.
fn restore_backup(report: &mut UninstallReport, file: &Path) {
    let Some(stem) = file.file_name().and_then(|n| n.to_str()) else { return };
    let bak = file.with_file_name(format!("{stem}.niceime.bak"));
    if bak.is_file() {
        match fs::rename(&bak, file) {
            Ok(()) => report.restored.push(file.display().to_string()),
            Err(err) => report.warnings.push(format!("恢复 {} 失败：{err}", file.display())),
        }
    }
}

fn remove_if_signed(report: &mut UninstallReport, path: &Path, marker: &str) {
    if !path.is_file() {
        return;
    }
    let Ok(content) = fs::read_to_string(path) else { return };
    if content.contains(marker) {
        remove_path(report, path, false);
    }
}

/// Remove everything NiceIME installed. Every deletion is restricted to the
/// niceime namespace, files carrying the NiceIME marker, or backups NiceIME
/// itself created (which are restored, not deleted). User data belonging to
/// other programs is never touched.
pub fn uninstall(
    paths: &Paths,
    app_dirs: Vec<PathBuf>,
    runner: &dyn Runner,
    remove_packages: bool,
) -> Result<UninstallReport> {
    let mut report = UninstallReport::default();
    let state = crate::state::StateRecord::load(&paths.state_file);

    // 1. Rime user directories of every framework.
    for dir in [
        &paths.fcitx5_rime_dir,
        &paths.ibus_rime_dir,
        &paths.fcitx_rime_dir,
    ] {
        scrub_rime_dir(&mut report, dir);
    }

    // 2. Fcitx 5 themes: niceime-* directories only.
    if let Ok(entries) = fs::read_dir(&paths.fcitx5_theme_dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with("niceime-") {
                remove_path(&mut report, &entry.path(), true);
            }
        }
    }

    // 3. Restore files NiceIME merged into, from their sibling backups.
    restore_backup(&mut report, &paths.fcitx5_classicui_conf);
    restore_backup(&mut report, &paths.fcitx5_config_file);
    restore_backup(&mut report, &paths.fcitx5_profile);
    restore_backup(&mut report, &paths.xinputrc);

    // 4. Autostart entries: NiceIME's own launchers and its Hidden masks
    // (mask files are recognised by their content before deletion).
    if let Ok(entries) = fs::read_dir(&paths.autostart_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with("niceime-ime-") && name.ends_with(".desktop") {
                remove_path(&mut report, &path, false);
            } else if crate::engine::is_masked_autostart(&path) {
                remove_path(&mut report, &path, false);
            }
        }
    }

    // 5. environment.d and D-Bus activation shadows created by NiceIME.
    remove_if_signed(
        &mut report,
        &paths.environment_d_dir.join("80-niceime.conf"),
        "NiceIME",
    );
    let dbus_dir = paths.home.join(".local/share/dbus-1/services");
    for svc in ["org.fcitx.Fcitx5.service", "org.freedesktop.IBus.service"] {
        remove_if_signed(&mut report, &dbus_dir.join(svc), "Exec=/bin/true");
    }

    // 6. NiceIME's own configuration + app storage (last, including self).
    if paths.config_dir.is_dir() {
        remove_path(&mut report, &paths.config_dir, true);
    }
    for dir in app_dirs {
        if dir.is_dir() {
            remove_path(&mut report, &dir, true);
        }
    }

    // 7. Optionally remove the packages NiceIME installed during deploy. Only
    // the packages recorded in state are touched (never system-pre-existing
    // ones), and `remove` keeps their configuration. Done last so file cleanup
    // succeeds even if the package manager call fails.
    if remove_packages && !state.installed_packages.is_empty() {
        let distro = crate::distro::detect_distro(&paths.os_release, runner);
        let (removed, warnings) =
            crate::deploy::remove_installed_packages(runner, &distro, &state.installed_packages);
        report.removed_packages.extend(removed);
        report.warnings.extend(warnings);
    }

    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn uninstall_removes_only_niceime_files_and_restores_backups() {
        let dir = tempdir().unwrap();
        let paths = Paths::for_home(dir.path());

        fs::create_dir_all(paths.fcitx5_rime_dir.join("build")).unwrap();
        fs::write(paths.fcitx5_rime_dir.join("niceime_pinyin.schema.yaml"), "x").unwrap();
        fs::write(paths.fcitx5_rime_dir.join("luna_pinyin.schema.yaml"), "user").unwrap();
        fs::write(paths.fcitx5_rime_dir.join("build/niceime.table.bin"), "x").unwrap();
        fs::write(paths.fcitx5_rime_dir.join("default.custom.yaml"), "# 由 NiceIME 合并更新").unwrap();

        fs::create_dir_all(paths.fcitx5_classicui_conf.parent().unwrap()).unwrap();
        fs::write(&paths.fcitx5_classicui_conf, "Theme=niceime").unwrap();
        fs::write(
            paths.fcitx5_classicui_conf.with_file_name("classicui.conf.niceime.bak"),
            "Theme=Plata",
        )
        .unwrap();

        fs::create_dir_all(&paths.autostart_dir).unwrap();
        fs::write(paths.autostart_dir.join("niceime-ime-ibus.desktop"), "[Desktop Entry]\nExec=x").unwrap();
        fs::write(
            paths.autostart_dir.join("org.fcitx.Fcitx5.desktop"),
            "[Desktop Entry]\nType=Application\nName=disabled\nExec=true\nHidden=true\n",
        )
        .unwrap();
        fs::write(paths.autostart_dir.join("my-app.desktop"), "[Desktop Entry]\nName=Mine\n").unwrap();

        fs::create_dir_all(paths.home.join(".local/share/dbus-1/services")).unwrap();
        fs::write(
            paths.home.join(".local/share/dbus-1/services/org.fcitx.Fcitx5.service"),
            "[D-BUS Service]\nName=org.fcitx.Fcitx5\nExec=/bin/true\n",
        )
        .unwrap();
        fs::create_dir_all(&paths.environment_d_dir).unwrap();
        fs::write(paths.environment_d_dir.join("80-niceime.conf"), "# 由 NiceIME 生成").unwrap();
        fs::create_dir_all(&paths.config_dir).unwrap();
        fs::write(paths.config_dir.join("settings.json"), "{}").unwrap();

        let report = uninstall(
            &paths,
            vec![paths.home.join("appdata")],
            &crate::process::RealRunner::new(),
            false,
        )
        .unwrap();

        assert!(!paths.fcitx5_rime_dir.join("niceime_pinyin.schema.yaml").exists());
        assert!(!paths.fcitx5_rime_dir.join("build/niceime.table.bin").exists());
        assert!(paths.fcitx5_rime_dir.join("luna_pinyin.schema.yaml").exists());
        assert!(!paths.fcitx5_rime_dir.join("default.custom.yaml").exists());
        assert_eq!(fs::read_to_string(&paths.fcitx5_classicui_conf).unwrap(), "Theme=Plata");
        assert!(!paths.autostart_dir.join("niceime-ime-ibus.desktop").exists());
        assert!(!paths.autostart_dir.join("org.fcitx.Fcitx5.desktop").exists());
        assert!(paths.autostart_dir.join("my-app.desktop").exists());
        assert!(!paths.home.join(".local/share/dbus-1/services/org.fcitx.Fcitx5.service").exists());
        assert!(!paths.environment_d_dir.join("80-niceime.conf").exists());
        assert!(!paths.config_dir.exists());
        assert_eq!(report.restored.len(), 1);
        assert!(report.warnings.is_empty(), "{:?}", report.warnings);
    }
}
