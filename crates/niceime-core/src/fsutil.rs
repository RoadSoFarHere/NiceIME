use std::fs;
use std::path::{Path, PathBuf};

use crate::error::Result;
use crate::settings::now_unix;

/// Write a file atomically (temp file in the same directory + rename).
pub fn atomic_write(path: &Path, content: &str) -> Result<()> {
    atomic_write_bytes(path, content.as_bytes())
}

/// Binary counterpart of [`atomic_write`] (used for generated theme images).
pub fn atomic_write_bytes(path: &Path, content: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let file_name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "niceime".into());
    let tmp = path.with_file_name(format!(".{file_name}.niceime.tmp"));
    fs::write(&tmp, content)?;
    fs::rename(&tmp, path)?;
    Ok(())
}

/// Copy `path` to `backup` once (only if the file exists and the backup does not).
pub fn backup_once(path: &Path, backup: &Path) -> Result<bool> {
    if path.is_file() && !backup.exists() {
        if let Some(parent) = backup.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(path, backup)?;
        return Ok(true);
    }
    Ok(false)
}

/// Copy `path` into `backup_dir` with a timestamped name. Returns the backup path.
pub fn backup_timestamped(path: &Path, backup_dir: &Path, label: &str) -> Result<Option<PathBuf>> {
    if !path.is_file() {
        return Ok(None);
    }
    fs::create_dir_all(backup_dir)?;
    let dest = backup_dir.join(format!("{label}-{}.bak", now_unix()));
    fs::copy(path, &dest)?;
    Ok(Some(dest))
}

/// One `key=value` update for an INI-like file.
#[derive(Debug, Clone)]
pub struct IniUpdate<'a> {
    pub section: &'a str,
    pub key: &'a str,
    pub value: &'a str,
}

#[derive(Debug, Default)]
struct IniSection {
    name: String,
    lines: Vec<String>,
}

/// Patch keys in an INI-style file (used for fcitx5 classicui.conf and profile),
/// preserving comments, ordering and unrelated keys.
///
/// An update with an empty `section` targets the unnamed root section (keys
/// before the first `[Section]` header). Fcitx 5's `classicui.conf` stores all
/// of its options at the root, while `theme.conf` and `profile` use groups.
pub fn patch_ini(content: &str, updates: &[IniUpdate<'_>]) -> String {
    // Always keep the root section (even when empty) so root-level updates have
    // somewhere to go and never leak into a preceding `[Section]` group.
    let mut sections: Vec<IniSection> = Vec::new();
    let mut current = IniSection::default();
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') && trimmed.len() >= 2 {
            sections.push(current);
            current = IniSection {
                name: trimmed[1..trimmed.len() - 1].to_string(),
                lines: Vec::new(),
            };
        } else {
            current.lines.push(line.to_string());
        }
    }
    sections.push(current);

    for update in updates {
        if let Some(section) = sections.iter_mut().find(|s| s.name == update.section) {
            let prefix = format!("{}=", update.key);
            let prefix_spaced = format!("{} =", update.key);
            let mut replaced = false;
            for line in section.lines.iter_mut() {
                let t = line.trim_start();
                if t.starts_with(&prefix) || t.starts_with(&prefix_spaced) {
                    let key_part = line.split('=').next().unwrap_or(update.key).to_string();
                    *line = format!("{}={}", key_part.trim_end(), update.value);
                    replaced = true;
                }
            }
            if !replaced {
                // Insert before trailing blank lines to keep the section tidy.
                let mut insert_at = section.lines.len();
                while insert_at > 0 && section.lines[insert_at - 1].trim().is_empty() {
                    insert_at -= 1;
                }
                section
                    .lines
                    .insert(insert_at, format!("{}={}", update.key, update.value));
            }
        } else {
            let new_section = IniSection {
                name: update.section.to_string(),
                lines: vec![format!("{}={}", update.key, update.value)],
            };
            if update.section.is_empty() {
                sections.insert(0, new_section);
            } else {
                sections.push(new_section);
            }
        }
    }

    let mut out = String::new();
    for (idx, section) in sections.iter().enumerate() {
        if section.name.is_empty() {
            for line in &section.lines {
                out.push_str(line);
                out.push('\n');
            }
        } else {
            if idx > 0 && !out.ends_with("\n\n") && !out.is_empty() {
                out.push('\n');
            }
            out.push('[');
            out.push_str(&section.name);
            out.push_str("]\n");
            for line in &section.lines {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atomic_write_creates_parents() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a/b/c.txt");
        atomic_write(&file, "你好\n").unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), "你好\n");
        atomic_write(&file, "世界\n").unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), "世界\n");
    }

    #[test]
    fn ini_patch_preserves_comments_and_adds_sections() {
        let original = "# 注释\n[InputPanel]\nNormalColor=#111111\n# tail\n\n[Other]\nA=1\n";
        let patched = patch_ini(
            original,
            &[
                IniUpdate {
                    section: "InputPanel",
                    key: "NormalColor",
                    value: "#222222",
                },
                IniUpdate {
                    section: "InputPanel",
                    key: "Font",
                    value: "\"Sans 12\"",
                },
                IniUpdate {
                    section: "Metadata",
                    key: "Name",
                    value: "niceime-test",
                },
            ],
        );
        assert!(patched.contains("# 注释"));
        assert!(patched.contains("NormalColor=#222222"));
        assert!(patched.contains("Font=\"Sans 12\""));
        assert!(patched.contains("[Metadata]\nName=niceime-test"));
        assert!(patched.contains("[Other]\nA=1"));
        assert!(!patched.contains("NormalColor=#111111"));
    }

    #[test]
    fn ini_patch_handles_root_keys_and_rootless_section_files() {
        // Flat fcitx5 classicui.conf: root keys updated in place, comments kept.
        let flat = "# 注释\nTheme=old\nFont=\"Sans 12\"\n# 主题\nTheme=duplicate-old\nOther=True\n";
        let patched = patch_ini(
            flat,
            &[
                IniUpdate { section: "", key: "Theme", value: "niceime-zhehuang" },
                IniUpdate { section: "", key: "DarkTheme", value: "niceime-songyan" },
            ],
        );
        assert!(patched.contains("# 注释"));
        assert!(patched.contains("# 主题"));
        assert!(patched.contains("Theme=niceime-zhehuang"));
        assert!(patched.contains("DarkTheme=niceime-songyan"));
        assert!(patched.contains("Other=True"));
        assert!(!patched.contains("Theme=old\n"));
        assert!(!patched.contains("Theme=duplicate-old"));
        assert!(!patched.contains('['));

        // A file that only has a `[Section]` must not swallow new root keys.
        let grouped = "[InputPanel]\nFont=\"Sans 12\"\n";
        let patched = patch_ini(
            grouped,
            &[IniUpdate { section: "", key: "Theme", value: "niceime-chenwu" }],
        );
        let root_pos = patched.find("Theme=niceime-chenwu").unwrap();
        let section_pos = patched.find("[InputPanel]").unwrap();
        assert!(root_pos < section_pos, "{patched}");
        assert!(patched.contains("[InputPanel]\nFont=\"Sans 12\""));
    }
}
