use std::env;
use std::path::{Path, PathBuf};

/// Filesystem layout used by NiceIME. Everything is derived from a home directory
/// (plus optional XDG overrides) so tests can run against a temporary home.
#[derive(Debug, Clone)]
pub struct Paths {
    pub home: PathBuf,
    pub config_root: PathBuf,
    pub data_root: PathBuf,

    /// `~/.config/niceime`
    pub config_dir: PathBuf,
    pub settings_file: PathBuf,
    pub state_file: PathBuf,
    pub backups_dir: PathBuf,

    /// Fcitx 5 / Fcitx 4 / IBus
    pub fcitx5_config_dir: PathBuf,
    pub fcitx5_data_dir: PathBuf,
    pub fcitx5_theme_dir: PathBuf,
    pub fcitx5_classicui_conf: PathBuf,
    pub fcitx5_config_file: PathBuf,
    pub fcitx5_profile: PathBuf,
    pub fcitx5_rime_dir: PathBuf,
    pub ibus_rime_dir: PathBuf,
    pub fcitx_rime_dir: PathBuf,

    /// im-config / environment.d / XDG autostart
    pub xinputrc: PathBuf,
    pub environment_d_dir: PathBuf,
    pub autostart_dir: PathBuf,

    /// Shared Rime data, e.g. `/usr/share/rime-data`
    pub shared_rime_dir: Option<PathBuf>,
    pub os_release: PathBuf,
    /// Optional prefix for system paths (libraries, OpenCC data, IBus
    /// components). Used by tests to simulate installed/uninstalled packages
    /// without touching the host system. `None` means the real root.
    pub sysroot: Option<PathBuf>,
}

/// Candidate locations for the system-wide Rime data directory.
pub const SHARED_RIME_CANDIDATES: &[&str] = &[
    "/usr/share/rime-data",
    "/usr/local/share/rime-data",
    "/usr/share/rime",
    "/usr/local/share/rime",
];

impl Paths {
    pub fn from_env() -> Self {
        let env_home = env::var_os("NICEIME_HOME").filter(|v| !v.is_empty());
        let home = env_home
            .clone()
            .or_else(|| env::var_os("HOME"))
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("/tmp"));

        let (config_root, data_root, shared_dir) = if env_home.is_some() {
            (
                home.join(".config"),
                home.join(".local/share"),
                home.join(".local/share/niceime/shared-rime"),
            )
        } else {
            let config_root = env::var_os("XDG_CONFIG_HOME")
                .filter(|v| !v.is_empty())
                .map(PathBuf::from)
                .unwrap_or_else(|| home.join(".config"));
            let data_root = env::var_os("XDG_DATA_HOME")
                .filter(|v| !v.is_empty())
                .map(PathBuf::from)
                .unwrap_or_else(|| home.join(".local/share"));
            let shared_dir = detect_shared_rime_dir();
            (config_root, data_root, shared_dir)
        };

        Self::with_roots(home, config_root, data_root, Some(shared_dir))
    }

    /// Build paths entirely inside `home`, ignoring process env for XDG roots.
    pub fn for_home(home: impl Into<PathBuf>) -> Self {
        let home = home.into();
        let config_root = home.join(".config");
        let data_root = home.join(".local/share");
        let shared = detect_shared_rime_dir();
        Self::with_roots(home, config_root, data_root, Some(shared))
    }

    fn with_roots(
        home: PathBuf,
        config_root: PathBuf,
        data_root: PathBuf,
        shared_rime_dir: Option<PathBuf>,
    ) -> Self {
        let config_dir = config_root.join("niceime");
        let fcitx5_config_dir = config_root.join("fcitx5");
        let fcitx5_data_dir = data_root.join("fcitx5");
        let os_release = env::var_os("NICEIME_OS_RELEASE")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("/etc/os-release"));
        let sysroot = env::var_os("NICEIME_SYSROOT")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from);

        Self {
            sysroot,
            settings_file: config_dir.join("settings.json"),
            state_file: config_dir.join("state.json"),
            backups_dir: config_dir.join("backups"),
            config_dir,
            fcitx5_classicui_conf: fcitx5_config_dir.join("conf/classicui.conf"),
            fcitx5_config_file: fcitx5_config_dir.join("config"),
            fcitx5_profile: fcitx5_config_dir.join("profile"),
            fcitx5_theme_dir: fcitx5_data_dir.join("themes"),
            fcitx5_rime_dir: fcitx5_data_dir.join("rime"),
            ibus_rime_dir: config_root.join("ibus/rime"),
            fcitx_rime_dir: config_root.join("fcitx/rime"),
            xinputrc: home.join(".xinputrc"),
            environment_d_dir: config_root.join("environment.d"),
            autostart_dir: config_root.join("autostart"),
            shared_rime_dir,
            os_release,
            fcitx5_config_dir,
            fcitx5_data_dir,
            config_root,
            data_root,
            home,
        }
    }

    /// Prefix an absolute system path with the optional sysroot.
    pub fn sys_path(&self, absolute: &str) -> PathBuf {
        match &self.sysroot {
            Some(root) => root.join(absolute.trim_start_matches('/')),
            None => PathBuf::from(absolute),
        }
    }

    /// Attach a sysroot prefix (builder style, mainly for tests).
    pub fn with_sysroot(mut self, root: impl Into<PathBuf>) -> Self {
        self.sysroot = Some(root.into());
        self
    }

    /// Rime user directory for a given engine id.
    pub fn rime_dir_for_engine(&self, engine: &str) -> Option<PathBuf> {
        match engine {
            "fcitx5" => Some(self.fcitx5_rime_dir.clone()),
            "ibus" => Some(self.ibus_rime_dir.clone()),
            "fcitx" => Some(self.fcitx_rime_dir.clone()),
            _ => None,
        }
    }
}

/// Find the first candidate directory that contains Rime's default.yaml.
pub fn detect_shared_rime_dir() -> PathBuf {
    if let Some(dir) = env::var_os("NICEIME_SHARED_RIME_DIR").filter(|v| !v.is_empty()) {
        return PathBuf::from(dir);
    }
    for candidate in SHARED_RIME_CANDIDATES {
        let path = Path::new(candidate);
        if path.join("default.yaml").is_file() && path.join("luna_pinyin.dict.yaml").is_file() {
            return path.to_path_buf();
        }
    }
    for candidate in SHARED_RIME_CANDIDATES {
        let path = Path::new(candidate);
        if path.join("default.yaml").is_file() {
            return path.to_path_buf();
        }
    }
    PathBuf::from(SHARED_RIME_CANDIDATES[0])
}

/// True when `dir` looks like a usable Rime shared data directory.
pub fn is_usable_shared_rime_dir(dir: &Path) -> bool {
    dir.join("default.yaml").is_file() && dir.join("luna_pinyin.dict.yaml").is_file()
}
