use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::process::Runner;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DistroInfo {
    pub id: String,
    pub name: String,
    pub version_id: String,
    pub pretty_name: String,
    /// "debian" | "rhel" | "unknown"
    pub family: String,
    /// 中文显示名：Debian 系 / RedHat 系 / 未知发行版
    pub family_label: String,
    /// "apt" | "dnf" | "yum" | "unknown"
    pub package_manager: String,
    pub id_like: String,
    pub is_fedora: bool,
}

impl DistroInfo {
    pub fn is_debian(&self) -> bool {
        self.family == "debian"
    }

    pub fn is_rhel(&self) -> bool {
        self.family == "rhel"
    }
}

const DEBIAN_IDS: &[&str] = &[
    "debian", "ubuntu", "linuxmint", "pop", "elementary", "zorin", "kali", "raspbian", "deepin",
    "devuan", "neon", "trisquel", "mx", "parrot", "ubuntu-core",
];

const RHEL_IDS: &[&str] = &[
    "rhel", "fedora", "centos", "rocky", "almalinux", "ol", "oracle", "euroLinux", "eurolinux",
    "scientific", "springdale", "circle", "navy", "tencentos",
];

/// Parse /etc/os-release style KEY=VALUE lines.
pub fn parse_os_release(content: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for raw in content.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let mut value = value.trim().to_string();
        if value.len() >= 2
            && ((value.starts_with('"') && value.ends_with('"'))
                || (value.starts_with('\'') && value.ends_with('\'')))
        {
            value = value[1..value.len() - 1].to_string();
        }
        value = value
            .replace("\\\"", "\"")
            .replace("\\'", "'")
            .replace("\\\\", "\\");
        map.insert(key.trim().to_string(), value);
    }
    map
}

fn family_from_tokens(id: &str, id_like: &str) -> Option<&'static str> {
    let tokens: Vec<String> = std::iter::once(id)
        .chain(id_like.split_whitespace())
        .map(|t| t.to_ascii_lowercase())
        .collect();
    for token in &tokens {
        if DEBIAN_IDS.contains(&token.as_str()) {
            return Some("debian");
        }
    }
    for token in &tokens {
        if RHEL_IDS.iter().any(|r| r.eq_ignore_ascii_case(token)) {
            return Some("rhel");
        }
    }
    None
}

pub fn family_label(family: &str) -> String {
    match family {
        "debian" => "Debian 系".into(),
        "rhel" => "RedHat 系".into(),
        _ => "未知发行版".into(),
    }
}

/// Detect the Linux distribution from os-release, falling back to available
/// package managers when the release file is missing or ambiguous.
pub fn detect_distro(os_release: &Path, runner: &dyn Runner) -> DistroInfo {
    let content = fs::read_to_string(os_release).unwrap_or_default();
    let map = parse_os_release(&content);
    let get = |key: &str| map.get(key).cloned().unwrap_or_default();

    let id = get("ID").to_ascii_lowercase();
    let id_like = get("ID_LIKE").to_ascii_lowercase();
    let name = {
        let n = get("NAME");
        if n.is_empty() { id.clone() } else { n }
    };
    let version_id = get("VERSION_ID");
    let pretty_name = {
        let p = get("PRETTY_NAME");
        if p.is_empty() {
            if version_id.is_empty() { name.clone() } else { format!("{name} {version_id}") }
        } else {
            p
        }
    };
    let is_fedora = id == "fedora";

    let mut family = family_from_tokens(&id, &id_like).unwrap_or("unknown").to_string();
    if family == "unknown" {
        if runner.find_program("apt-get").is_some() {
            family = "debian".into();
        } else if runner.find_program("dnf").is_some() || runner.find_program("yum").is_some() {
            family = "rhel".into();
        }
    }

    let package_manager = match family.as_str() {
        "debian" => {
            if runner.find_program("apt-get").is_some() {
                "apt".into()
            } else {
                "unknown".into()
            }
        }
        "rhel" => {
            if runner.find_program("dnf").is_some() {
                "dnf".into()
            } else if runner.find_program("yum").is_some() {
                "yum".into()
            } else {
                "unknown".into()
            }
        }
        _ => "unknown".into(),
    };

    DistroInfo {
        family_label: family_label(&family),
        family,
        package_manager,
        id_like,
        is_fedora,
        id,
        name,
        version_id,
        pretty_name,
    }
}

/// Human readable desktop name from XDG environment variables.
pub fn detect_desktop() -> String {
    let raw = ["XDG_CURRENT_DESKTOP", "XDG_SESSION_DESKTOP", "DESKTOP_SESSION"]
        .iter()
        .find_map(|k| env::var(k).ok().filter(|v| !v.trim().is_empty()))
        .unwrap_or_default();
    if raw.is_empty() {
        return "未知桌面环境".into();
    }
    let first = raw.split(':').next().unwrap_or(&raw).trim();
    match first.to_ascii_lowercase().as_str() {
        "ubuntu" => "Ubuntu GNOME".into(),
        "gnome" | "gnome-xorg" | "gnome-wayland" => "GNOME".into(),
        "kde" | "plasma" => "KDE Plasma".into(),
        "xfce" => "Xfce".into(),
        "x-cinnamon" | "cinnamon" => "Cinnamon".into(),
        "mate" => "MATE".into(),
        "lxqt" => "LXQt".into(),
        "lxde" => "LXDE".into(),
        "deepin" => "Deepin".into(),
        "sway" => "Sway".into(),
        "hyprland" => "Hyprland".into(),
        "budgie-desktop" | "budgie" => "Budgie".into(),
        "pantheon" => "Pantheon".into(),
        _ => first.to_string(),
    }
}

pub fn detect_session_type() -> String {
    env::var("XDG_SESSION_TYPE").unwrap_or_else(|_| "unknown".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::process::RealRunner;
    use tempfile::tempdir;

    fn distro_from(content: &str) -> DistroInfo {
        let dir = tempdir().unwrap();
        let path = dir.path().join("os-release");
        fs::write(&path, content).unwrap();
        // PATH with no package managers: relies purely on os-release tokens.
        let runner = RealRunner::new().with_env("PATH", dir.path().display().to_string());
        detect_distro(&path, &runner)
    }

    #[test]
    fn parses_quotes_and_escapes() {
        let map = parse_os_release("ID=ubuntu\nNAME=\"Ubuntu \\\"Resolute\\\"\"\nVERSION_ID='26.04'\n# c\n");
        assert_eq!(map["ID"], "ubuntu");
        assert_eq!(map["NAME"], "Ubuntu \"Resolute\"");
        assert_eq!(map["VERSION_ID"], "26.04");
    }

    #[test]
    fn detects_debian_family_distros() {
        for (content, id) in [
            ("ID=ubuntu\nID_LIKE=debian\nNAME=\"Ubuntu\"\nVERSION_ID=\"24.04\"\nPRETTY_NAME=\"Ubuntu 24.04 LTS\"\n", "ubuntu"),
            ("ID=debian\nVERSION_ID=\"12\"\nPRETTY_NAME=\"Debian GNU/Linux 12 (bookworm)\"\n", "debian"),
            ("ID=linuxmint\nID_LIKE=\"ubuntu debian\"\n", "linuxmint"),
            ("ID=pop\nID_LIKE=\"ubuntu debian\"\n", "pop"),
            ("ID=kali\nID_LIKE=debian\n", "kali"),
            ("ID=elementary\nID_LIKE=\"ubuntu debian\"\n", "elementary"),
        ] {
            let info = distro_from(content);
            assert_eq!(info.family, "debian", "{id}");
            assert_eq!(info.family_label, "Debian 系");
            assert_eq!(info.id, id);
        }
    }

    #[test]
    fn detects_rhel_family_distros() {
        for (content, id, fedora) in [
            ("ID=fedora\nVERSION_ID=43\n", "fedora", true),
            ("ID=rhel\nID_LIKE=\"fedora\"\nVERSION_ID=\"9.4\"\n", "rhel", false),
            ("ID=\"rocky\"\nID_LIKE=\"rhel centos fedora\"\nVERSION_ID=\"9.4\"\n", "rocky", false),
            ("ID=\"almalinux\"\nID_LIKE=\"rhel centos fedora\"\nVERSION_ID=\"9.4\"\n", "almalinux", false),
            ("ID=\"centos\"\nID_LIKE=\"rhel fedora\"\nVERSION_ID=\"10\"\n", "centos", false),
            ("ID=\"ol\"\nID_LIKE=\"fedora\"\nVERSION_ID=\"9.4\"\n", "ol", false),
        ] {
            let info = distro_from(content);
            assert_eq!(info.family, "rhel", "{id}");
            assert_eq!(info.family_label, "RedHat 系");
            assert_eq!(info.is_fedora, fedora, "{id}");
        }
    }

    #[test]
    fn falls_back_to_package_manager() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("os-release");
        fs::write(&path, "ID=somecustom\n").unwrap();
        let bin = dir.path().join("bin");
        fs::create_dir_all(&bin).unwrap();
        let dnf = bin.join("dnf");
        fs::write(&dnf, "#!/bin/sh\nexit 0\n").unwrap();
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&dnf, fs::Permissions::from_mode(0o755)).unwrap();
        let runner = RealRunner::new().with_env("PATH", bin.display().to_string());
        let info = detect_distro(&path, &runner);
        assert_eq!(info.family, "rhel");
        assert_eq!(info.package_manager, "dnf");
    }
}
