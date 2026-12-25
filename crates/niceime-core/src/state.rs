use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::fsutil::atomic_write;

/// Persistent record of what NiceIME has deployed. Lives in
/// `~/.config/niceime/state.json`.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct StateRecord {
    /// Hash of the settings that were last written & compiled.
    pub deployed_hash: Option<String>,
    pub last_deploy_at: Option<u64>,
    /// Engine whose Rime directory was compiled in the last deploy / switch.
    pub last_deploy_engine: Option<String>,
    pub built_engines: Vec<String>,
    pub last_switch_at: Option<u64>,
    /// Packages NiceIME installed through the system package manager during
    /// deploy, tracked so uninstall can optionally remove exactly these.
    pub installed_packages: Vec<String>,
}

impl StateRecord {
    pub fn load(path: &Path) -> Self {
        fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str::<StateRecord>(&text).ok())
            .map(|mut state| {
                state.built_engines.sort();
                state.built_engines.dedup();
                state.installed_packages.sort();
                state.installed_packages.dedup();
                state
            })
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        let mut body = serde_json::to_string_pretty(self)
            .map_err(|e| crate::error::NiceImeError::msg(format!("序列化状态失败：{e}")))?;
        body.push('\n');
        atomic_write(path, &body)
    }

    pub fn mark_built(&mut self, engine: &str) {
        if !self.built_engines.iter().any(|e| e == engine) {
            self.built_engines.push(engine.to_string());
            self.built_engines.sort();
        }
    }

    /// Merge newly installed packages into the tracked list (deduplicated).
    pub fn record_packages(&mut self, packages: &[String]) {
        for pkg in packages {
            if !self.installed_packages.iter().any(|p| p == pkg) {
                self.installed_packages.push(pkg.clone());
            }
        }
        self.installed_packages.sort();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn round_trip_and_missing_file() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("state.json");
        assert_eq!(StateRecord::load(&path), StateRecord::default());
        let mut state = StateRecord {
            deployed_hash: Some("abc".into()),
            last_deploy_at: Some(10),
            last_deploy_engine: Some("fcitx5".into()),
            ..Default::default()
        };
        state.mark_built("ibus");
        state.mark_built("fcitx5");
        state.mark_built("ibus");
        state.save(&path).unwrap();
        let loaded = StateRecord::load(&path);
        assert_eq!(loaded, state);
        assert_eq!(loaded.built_engines, vec!["fcitx5", "ibus"]);
    }
}
