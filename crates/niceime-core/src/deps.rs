use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::paths::{is_usable_shared_rime_dir, Paths};
use crate::process::Runner;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DependencyInfo {
    pub id: String,
    pub name: String,
    pub description: String,
    pub installed: bool,
    pub required: bool,
    /// "engine" | "core" | "plugin" | "data"
    pub category: String,
    pub packages_debian: Vec<String>,
    pub packages_rhel: Vec<String>,
    /// Detected path (for diagnostics) or `None`.
    pub detected_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DependencyReport {
    pub items: Vec<DependencyInfo>,
    pub all_ready: bool,
    pub ready_count: usize,
    pub total: usize,
}

impl DependencyReport {
    pub fn get(&self, id: &str) -> Option<&DependencyInfo> {
        self.items.iter().find(|i| i.id == id)
    }
}

const LIB_DIRS: &[&str] = &[
    "/usr/lib/x86_64-linux-gnu",
    "/usr/lib/aarch64-linux-gnu",
    "/usr/lib/arm-linux-gnueabihf",
    "/usr/lib/riscv64-linux-gnu",
    "/usr/lib/loongarch64-linux-gnu",
    "/usr/lib64",
    "/usr/lib",
    "/usr/local/lib",
    "/usr/libexec",
];

fn first_existing(candidates: &[PathBuf]) -> Option<PathBuf> {
    candidates.iter().find(|p| p.exists()).cloned()
}

fn sys_candidates(paths: &Paths, relatives: &[&str]) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for dir in LIB_DIRS {
        for rel in relatives {
            out.push(paths.sys_path(&format!("{dir}/{rel}")));
        }
    }
    out
}

pub fn fcitx5_rime_paths(paths: &Paths) -> Vec<PathBuf> {
    sys_candidates(paths, &["fcitx5/librime.so"])
}

pub fn ibus_engine_paths(paths: &Paths) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = [
        "/usr/lib/ibus-rime/ibus-engine-rime",
        "/usr/libexec/ibus-rime/ibus-engine-rime",
        "/usr/local/lib/ibus-rime/ibus-engine-rime",
    ]
    .iter()
    .map(|p| paths.sys_path(p))
    .collect();
    out.extend(sys_candidates(paths, &["ibus-rime/ibus-engine-rime"]));
    out
}

pub fn lua_plugin_paths(paths: &Paths) -> Vec<PathBuf> {
    let mut out = sys_candidates(paths, &["rime-plugins/librime-lua.so", "rime/librime-lua.so"]);
    // Non-multiarch / Fedora style layout.
    for extra in [
        "/usr/lib64/rime-plugins/librime-lua.so",
        "/usr/lib/rime-plugins/librime-lua.so",
    ] {
        out.push(paths.sys_path(extra));
    }
    out
}

pub fn lua_plugin_path(paths: &Paths) -> Option<PathBuf> {
    first_existing(&lua_plugin_paths(paths))
}

pub fn opencc_data_path(paths: &Paths) -> Option<PathBuf> {
    let candidates = [
        "/usr/share/opencc/t2s.json",
        "/usr/local/share/opencc/t2s.json",
        "/usr/share/rime-data/opencc/t2s.json",
        "/usr/share/opencc/t2s.ocd2",
    ];
    candidates
        .iter()
        .map(|p| paths.sys_path(p))
        .find(|p| p.is_file())
}

pub fn fcitx4_rime_path(paths: &Paths) -> Option<PathBuf> {
    let candidates = [
        "/usr/lib/x86_64-linux-gnu/fcitx/fcitx-rime.so",
        "/usr/lib/aarch64-linux-gnu/fcitx/fcitx-rime.so",
        "/usr/lib64/fcitx/fcitx-rime.so",
        "/usr/lib/fcitx/fcitx-rime.so",
    ];
    first_existing(
        &candidates
            .iter()
            .map(|p| paths.sys_path(p))
            .collect::<Vec<_>>(),
    )
}

pub fn ibus_rime_component(paths: &Paths) -> PathBuf {
    paths.sys_path("/usr/share/ibus/component/rime.xml")
}

/// Check all Rime-related runtime dependencies without installing anything.
pub fn check_dependencies(paths: &Paths, runner: &dyn Runner) -> DependencyReport {
    let rime_deployer = runner.find_program("rime_deployer");
    let shared_dir = paths
        .shared_rime_dir
        .clone()
        .filter(|d| is_usable_shared_rime_dir(d));
    let fcitx5_bin = runner.find_program("fcitx5");
    let fcitx5_rime = first_existing(&fcitx5_rime_paths(paths));
    let ibus_bin = runner
        .find_program("ibus-daemon")
        .or_else(|| runner.find_program("ibus"));
    let ibus_component = ibus_rime_component(paths);
    let ibus_engine = first_existing(&ibus_engine_paths(paths));
    let ibus_rime_ok = ibus_bin.is_some() && ibus_engine.is_some() && ibus_component.is_file();
    let lua = lua_plugin_path(paths);
    let opencc = opencc_data_path(paths);

    let mk = |id: &str,
              name: &str,
              description: &str,
              installed: bool,
              required: bool,
              category: &str,
              detected: Option<PathBuf>,
              pkg_deb: &[&str],
              pkg_rpm: &[&str]| DependencyInfo {
        id: id.into(),
        name: name.into(),
        description: description.into(),
        installed,
        required,
        category: category.into(),
        packages_debian: pkg_deb.iter().map(|s| s.to_string()).collect(),
        packages_rhel: pkg_rpm.iter().map(|s| s.to_string()).collect(),
        detected_path: detected.map(|p| p.display().to_string()),
    };

    let items = vec![
        mk(
            "rime_deployer",
            "Rime 部署工具",
            "rime_deployer：编译方案与词库",
            rime_deployer.is_some(),
            true,
            "core",
            rime_deployer,
            &["librime-bin"],
            &["librime-tools"],
        ),
        mk(
            "rime_data",
            "Rime 基础数据",
            "default.yaml、朙月拼音词库与标点配置",
            shared_dir.is_some(),
            true,
            "data",
            shared_dir,
            &["rime-prelude", "rime-data-luna-pinyin"],
            &["librime"],
        ),
        mk(
            "fcitx5",
            "Fcitx 5 框架",
            "现代化输入法框架，Wayland / X11 均适用",
            fcitx5_bin.is_some() && fcitx5_rime.is_some(),
            true,
            "engine",
            fcitx5_bin.clone(),
            &["fcitx5"],
            &["fcitx5"],
        ),
        mk(
            "fcitx5_rime",
            "Fcitx 5 · Rime",
            "Fcitx 5 的中州韵引擎封装",
            fcitx5_bin.is_some() && fcitx5_rime.is_some(),
            true,
            "engine",
            fcitx5_rime,
            &["fcitx5-rime"],
            &["fcitx5-rime"],
        ),
        mk(
            "ibus",
            "IBus 框架",
            "GNOME 原生集成，兼容多数桌面环境",
            ibus_bin.is_some(),
            true,
            "engine",
            ibus_bin,
            &["ibus"],
            &["ibus"],
        ),
        mk(
            "ibus_rime",
            "IBus · Rime",
            "IBus 的 Rime 输入法引擎",
            ibus_rime_ok,
            true,
            "engine",
            ibus_engine,
            &["ibus-rime"],
            &["ibus-rime"],
        ),
        mk(
            "lua",
            "librime-lua 插件",
            "为 Rime 提供 Lua 扩展，驱动联想输入",
            lua.is_some(),
            true,
            "plugin",
            lua,
            &["librime-plugin-lua"],
            &["librime-lua"],
        ),
        mk(
            "opencc",
            "OpenCC 简繁数据",
            "简体输出所需的 OpenCC 转换数据",
            opencc.is_some(),
            true,
            "data",
            opencc,
            &["libopencc-data"],
            &["opencc"],
        ),
    ];
    let ready_count = items.iter().filter(|i| i.installed).count();
    let all_ready = items.iter().filter(|i| i.required).all(|i| i.installed);
    DependencyReport {
        total: items.len(),
        ready_count,
        all_ready,
        items,
    }
}

/// Whether the Lua plugin is available (controls whether prediction code is
/// included in the generated schema).
pub fn has_lua_plugin(paths: &Paths) -> bool {
    lua_plugin_path(paths).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::process::RealRunner;
    use tempfile::tempdir;

    #[test]
    fn lua_paths_are_clean() {
        let dir = tempdir().unwrap();
        let paths = Paths::for_home(dir.path()).with_sysroot(dir.path());
        for path in lua_plugin_paths(&paths) {
            let s = path.to_string_lossy();
            assert!(s.ends_with("librime-lua.so"), "{s}");
            assert!(path.starts_with(dir.path()));
        }
    }

    #[test]
    fn report_has_eight_items_and_reflects_sysroot_contents() {
        let dir = tempdir().unwrap();
        let paths = Paths::for_home(dir.path()).with_sysroot(dir.path());
        let runner = RealRunner::new().with_env("PATH", dir.path().display().to_string());
        let report = check_dependencies(&paths, &runner);
        assert_eq!(report.total, 8);
        assert_eq!(report.ready_count, report.items.iter().filter(|i| i.installed).count());
        assert!(!report.get("rime_deployer").unwrap().installed);
        assert!(!report.all_ready);
        for item in &report.items {
            assert!(!item.packages_debian.is_empty(), "{}", item.id);
            assert!(!item.packages_rhel.is_empty(), "{}", item.id);
        }

        // Populate the sysroot with every required artifact.
        let root = dir.path();
        for rel in [
            "usr/lib/x86_64-linux-gnu/fcitx5/librime.so",
            "usr/lib/x86_64-linux-gnu/rime-plugins/librime-lua.so",
            "usr/share/opencc/t2s.json",
            "usr/share/ibus/component/rime.xml",
            "usr/lib/ibus-rime/ibus-engine-rime",
            "usr/share/rime-data/default.yaml",
            "usr/share/rime-data/luna_pinyin.dict.yaml",
        ] {
            let p = root.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(&p, "x").unwrap();
        }
        let bin = dir.path().join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        for tool in ["rime_deployer", "fcitx5", "ibus"] {
            let p = bin.join(tool);
            std::fs::write(&p, "#!/bin/sh\nexit 0\n").unwrap();
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        let runner = RealRunner::new().with_env("PATH", bin.display().to_string());
        let mut paths = paths;
        paths.shared_rime_dir = Some(root.join("usr/share/rime-data"));
        let report = check_dependencies(&paths, &runner);
        assert!(report.all_ready, "{:#?}", report.items.iter().filter(|i| !i.installed).collect::<Vec<_>>());
        assert_eq!(report.ready_count, 8);
    }
}
