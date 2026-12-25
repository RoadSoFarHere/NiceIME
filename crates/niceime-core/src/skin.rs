use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_yaml_ng::{Mapping, Value};

use crate::error::Result;
use crate::fsutil::{atomic_write, atomic_write_bytes, backup_once, patch_ini, IniUpdate};
use crate::panel_png::{
    highlight_radius, panel_metrics, render_highlight_png, render_panel_png, PanelArt,
    HIGHLIGHT_MARGIN_X, HIGHLIGHT_MARGIN_Y,
};
use crate::paths::Paths;
use crate::settings::{Settings, SkinSettings};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ThemeTokens {
    /// Candidate panel background
    pub background: String,
    /// Secondary surfaces (chips, association row, input field)
    pub surface: String,
    pub text: String,
    pub muted: String,
    pub accent: String,
    pub highlight_bg: String,
    pub highlight_text: String,
    pub border: String,
    pub preedit: String,
    pub page: String,
    /// CSS box-shadow value used by the in-app preview
    pub shadow: String,
    /// One of IBus' built-in color schemes: aqua | azure | ink | luna | none
    pub ibus_scheme: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ThemePreset {
    pub id: String,
    pub name: String,
    pub subtitle: String,
    pub is_dark: bool,
    pub tokens: ThemeTokens,
}

pub const THEME_IDS: &[&str] = &[
    "chenwu", "songyan", "zhehuang", "qingci", "yingxia", "mohui", "yuebai", "dailan", "jiangtan",
    "shuanghua", "xuanjin", "chabai",
];

fn preset(
    id: &str,
    name: &str,
    subtitle: &str,
    is_dark: bool,
    tokens: ThemeTokens,
) -> ThemePreset {
    ThemePreset {
        id: id.into(),
        name: name.into(),
        subtitle: subtitle.into(),
        is_dark,
        tokens,
    }
}

/// Built-in candidate-window themes. The same palette drives the Fcitx 5
/// theme.conf, the IBus style hints and the in-app live preview.
pub fn presets() -> Vec<ThemePreset> {
    vec![
        preset(
            "chenwu",
            "晨雾",
            "米白纸感 · 柿红点睛",
            false,
            ThemeTokens {
                background: "#FFFDF8".into(),
                surface: "#F6F0E6".into(),
                text: "#26231E".into(),
                muted: "#8A8175".into(),
                accent: "#C15B3F".into(),
                highlight_bg: "#F6E2D7".into(),
                highlight_text: "#A8432B".into(),
                border: "#E5DACB".into(),
                preedit: "#B0533A".into(),
                page: "#A39A8C".into(),
                shadow: "rgba(41, 31, 20, 0.16)".into(),
                ibus_scheme: "azure".into(),
            },
        ),
        preset(
            "songyan",
            "松烟",
            "深墨绿底 · 暖金高亮",
            true,
            ThemeTokens {
                background: "#14211D".into(),
                surface: "#1D2E29".into(),
                text: "#F2EDE1".into(),
                muted: "#96A79E".into(),
                accent: "#E3B07A".into(),
                highlight_bg: "#2B463D".into(),
                highlight_text: "#F8D9A9".into(),
                border: "#31483F".into(),
                preedit: "#E3B07A".into(),
                page: "#7F9389".into(),
                shadow: "rgba(0, 0, 0, 0.38)".into(),
                ibus_scheme: "ink".into(),
            },
        ),
        preset(
            "zhehuang",
            "蔗黄",
            "暖蔗糖色 · 琥珀高亮",
            false,
            ThemeTokens {
                background: "#FFF7E5".into(),
                surface: "#F9EBCD".into(),
                text: "#3B2B16".into(),
                muted: "#957A52".into(),
                accent: "#B6731F".into(),
                highlight_bg: "#F2C76F".into(),
                highlight_text: "#4A2D0A".into(),
                border: "#E8D2A3".into(),
                preedit: "#9A5B12".into(),
                page: "#B29A70".into(),
                shadow: "rgba(73, 48, 10, 0.16)".into(),
                ibus_scheme: "luna".into(),
            },
        ),
        preset(
            "qingci",
            "青瓷",
            "雨过天青 · 温润如玉",
            false,
            ThemeTokens {
                background: "#F5FBF7".into(),
                surface: "#E7F3ED".into(),
                text: "#1F3A32".into(),
                muted: "#6B877D".into(),
                accent: "#2C7A65".into(),
                highlight_bg: "#D3ECE1".into(),
                highlight_text: "#185E4C".into(),
                border: "#C8DFD6".into(),
                preedit: "#236B58".into(),
                page: "#7B978D".into(),
                shadow: "rgba(21, 55, 44, 0.14)".into(),
                ibus_scheme: "aqua".into(),
            },
        ),
        preset(
            "yingxia",
            "樱霞",
            "浅樱粉调 · 温柔酒红",
            false,
            ThemeTokens {
                background: "#FFF9F8".into(),
                surface: "#FBECEE".into(),
                text: "#3D2A31".into(),
                muted: "#957882".into(),
                accent: "#B24A66".into(),
                highlight_bg: "#F6DADD".into(),
                highlight_text: "#9C3350".into(),
                border: "#EED6DA".into(),
                preedit: "#A03D58".into(),
                page: "#B1949C".into(),
                shadow: "rgba(80, 35, 48, 0.14)".into(),
                ibus_scheme: "luna".into(),
            },
        ),
        preset(
            "mohui",
            "墨灰",
            "极简黑白 · 纸墨分明",
            true,
            ThemeTokens {
                background: "#1E1E21".into(),
                surface: "#2A2A2E".into(),
                text: "#F2EFE8".into(),
                muted: "#A19D95".into(),
                accent: "#E7DFCF".into(),
                highlight_bg: "#EAE5DA".into(),
                highlight_text: "#1C1C1F".into(),
                border: "#38383E".into(),
                preedit: "#D8CFBE".into(),
                page: "#858178".into(),
                shadow: "rgba(0, 0, 0, 0.42)".into(),
                ibus_scheme: "ink".into(),
            },
        ),
        preset(
            "yuebai",
            "月白",
            "macOS 通透风 · 晴空蓝高亮",
            false,
            ThemeTokens {
                background: "#F5F5F7".into(),
                surface: "#E8E8ED".into(),
                text: "#1D1D1F".into(),
                muted: "#86868B".into(),
                accent: "#007AFF".into(),
                highlight_bg: "#007AFF".into(),
                highlight_text: "#FFFFFF".into(),
                border: "#D2D2D7".into(),
                preedit: "#0066CC".into(),
                page: "#8E8E93".into(),
                shadow: "rgba(20, 28, 42, 0.18)".into(),
                ibus_scheme: "azure".into(),
            },
        ),
        preset(
            "dailan",
            "黛蓝",
            "深邃黛蓝 · 香槟金高亮",
            true,
            ThemeTokens {
                background: "#0F1826".into(),
                surface: "#172335".into(),
                text: "#EEF3FA".into(),
                muted: "#8CA0BC".into(),
                accent: "#D9B36C".into(),
                highlight_bg: "#243B5C".into(),
                highlight_text: "#F5DDB2".into(),
                border: "#263A57".into(),
                preedit: "#E4C487".into(),
                page: "#7F95B4".into(),
                shadow: "rgba(0, 0, 0, 0.45)".into(),
                ibus_scheme: "ink".into(),
            },
        ),
        preset(
            "jiangtan",
            "绛檀",
            "暗绛檀木 · 暖绯高亮",
            true,
            ThemeTokens {
                background: "#211419".into(),
                surface: "#2C1B22".into(),
                text: "#F7ECE8".into(),
                muted: "#B99AA1".into(),
                accent: "#E0A08C".into(),
                highlight_bg: "#472B35".into(),
                highlight_text: "#FFD9CE".into(),
                border: "#4A2E39".into(),
                preedit: "#E8B4A4".into(),
                page: "#A88790".into(),
                shadow: "rgba(0, 0, 0, 0.42)".into(),
                ibus_scheme: "ink".into(),
            },
        ),
        preset(
            "shuanghua",
            "霜华",
            "冷调霜紫 · 藤萝高亮",
            false,
            ThemeTokens {
                background: "#F8F7FB".into(),
                surface: "#EFECF6".into(),
                text: "#24212B".into(),
                muted: "#88819A".into(),
                accent: "#6E5BC9".into(),
                highlight_bg: "#E6E1F7".into(),
                highlight_text: "#4E3BA6".into(),
                border: "#DDD8EC".into(),
                preedit: "#5C49B8".into(),
                page: "#9891AA".into(),
                shadow: "rgba(30, 24, 52, 0.14)".into(),
                ibus_scheme: "azure".into(),
            },
        ),
        preset(
            "xuanjin",
            "玄金",
            "玄黑鎏金 · 沉静奢华",
            true,
            ThemeTokens {
                background: "#15161A".into(),
                surface: "#1E2026".into(),
                text: "#F0EDE6".into(),
                muted: "#9C988E".into(),
                accent: "#C7A76C".into(),
                highlight_bg: "#2E2A22".into(),
                highlight_text: "#EAD3A7".into(),
                border: "#34322D".into(),
                preedit: "#D6B984".into(),
                page: "#8A867D".into(),
                shadow: "rgba(0, 0, 0, 0.5)".into(),
                ibus_scheme: "ink".into(),
            },
        ),
        preset(
            "chabai",
            "茶白",
            "温润奶咖 · 焦糖点睛",
            false,
            ThemeTokens {
                background: "#FAF7F2".into(),
                surface: "#F1EAE0".into(),
                text: "#2D2822".into(),
                muted: "#918677".into(),
                accent: "#A97142".into(),
                highlight_bg: "#EADBC8".into(),
                highlight_text: "#74471F".into(),
                border: "#E2D6C4".into(),
                preedit: "#996234".into(),
                page: "#A19686".into(),
                shadow: "rgba(50, 37, 22, 0.15)".into(),
                ibus_scheme: "luna".into(),
            },
        ),
    ]
}

pub fn find_theme(id: &str) -> Option<ThemePreset> {
    presets().into_iter().find(|t| t.id == id)
}

impl ThemePreset {
    pub fn fcitx_name(&self) -> String {
        format!("niceime-{}", self.id)
    }
}

/// Generate a complete Fcitx 5 Classic UI `theme.conf`.
///
/// The candidate panel background is a generated nine-slice PNG (`panel.png`)
/// that carries the configurable corner radius, border and soft drop shadow.
/// `ContentMargin` is expanded by the shadow padding so text stays inside the
/// visible panel body, and `ShadowMargin` keeps the panel aligned to the cursor.
pub fn fcitx_theme_conf(theme: &ThemePreset, skin: &SkinSettings) -> String {
    let t = &theme.tokens;
    let dark = if theme.is_dark { "True" } else { "False" };
    let name = theme.fcitx_name();
    let metrics = panel_metrics(skin.corner_radius, skin.shadow);
    let pad = metrics.pad;
    let margin = metrics.margin;
    let mut s = String::new();
    let push = |s: &mut String, text: &str| {
        s.push_str(text);
        s.push('\n');
    };

    push(&mut s, "[Metadata]");
    push(&mut s, &format!("Name={name}"));
    push(&mut s, &format!("Name[zh_CN]={} · NiceIME", theme.name));
    push(&mut s, &format!("Description=\"NiceIME skin: {name}\""));
    push(
        &mut s,
        &format!("Description[zh_CN]=\"NiceIME 输入法皮肤：{} · {}\"", theme.name, theme.subtitle),
    );
    push(&mut s, "Version=1");
    push(&mut s, "Author=NiceIME");
    push(&mut s, &format!("DarkTheme={dark}"));
    push(&mut s, "ScaleWithDPI=True");
    push(&mut s, "");

    push(&mut s, "[InputPanel]");
    push(&mut s, &format!("NormalColor={}", t.text));
    push(&mut s, &format!("HighlightColor={}", t.highlight_text));
    push(&mut s, &format!("HighlightCandidateColor={}", t.highlight_text));
    push(&mut s, &format!("HighlightBackgroundColor={}", t.highlight_bg));
    push(&mut s, "EnableBlur=False");
    push(&mut s, "BlurMask=");
    push(&mut s, "FullWidthHighlight=False");
    push(&mut s, "PageButtonAlignment=\"Last Candidate\"");
    push(&mut s, "");
    push(&mut s, "[InputPanel/BlurMargin]");
    push(&mut s, "Left=0\nRight=0\nTop=0\nBottom=0\n");

    push(&mut s, "[InputPanel/Background]");
    push(&mut s, "Image=panel.png");
    push(&mut s, &format!("Color={}", t.background));
    push(&mut s, &format!("BorderColor={}", t.border));
    push(&mut s, "BorderWidth=1");
    push(&mut s, "Overlay=");
    push(&mut s, "Gravity=\"Top Left\"");
    push(&mut s, "OverlayOffsetX=0");
    push(&mut s, "OverlayOffsetY=0");
    push(&mut s, "HideOverlayIfOversize=False");
    push(&mut s, "");
    push(&mut s, "[InputPanel/Background/Margin]");
    push(
        &mut s,
        &format!("Left={margin}\nRight={margin}\nTop={margin}\nBottom={margin}\n"),
    );
    push(&mut s, "[InputPanel/Background/OverlayClipMargin]");
    push(&mut s, "Left=0\nRight=0\nTop=0\nBottom=0\n");

    push(&mut s, "[InputPanel/Highlight]");
    push(&mut s, "Image=highlight.png");
    push(&mut s, &format!("Color={}", t.highlight_bg));
    push(&mut s, &format!("BorderColor={}", t.highlight_bg));
    push(&mut s, "BorderWidth=0");
    push(&mut s, "Overlay=");
    push(&mut s, "Gravity=\"Top Left\"");
    push(&mut s, "OverlayOffsetX=0");
    push(&mut s, "OverlayOffsetY=0");
    push(&mut s, "HideOverlayIfOversize=False");
    push(&mut s, "");
    push(&mut s, "[InputPanel/Highlight/Margin]");
    push(
        &mut s,
        &format!(
            "Left={HIGHLIGHT_MARGIN_X}\nRight={HIGHLIGHT_MARGIN_X}\nTop={HIGHLIGHT_MARGIN_Y}\nBottom={HIGHLIGHT_MARGIN_Y}\n"
        ),
    );
    push(&mut s, "[InputPanel/Highlight/OverlayClipMargin]");
    push(&mut s, "Left=0\nRight=0\nTop=0\nBottom=0\n");
    push(&mut s, "[InputPanel/Highlight/HighlightClickMargin]");
    push(&mut s, "Left=0\nRight=0\nTop=0\nBottom=0\n");

    push(&mut s, "[InputPanel/ContentMargin]");
    let content = 4 + pad;
    push(
        &mut s,
        &format!(
            "Left={content}\nRight={content}\nTop={content}\nBottom={content}\n"
        ),
    );
    push(&mut s, "[InputPanel/TextMargin]");
    // Symmetric with the 4px content margin: the 4px gap from the panel edge to
    // the highlight is identical on all four sides, and highlight vertical
    // padding stays compact (4px).
    push(&mut s, "Left=8\nRight=8\nTop=4\nBottom=4\n");

    push(&mut s, "[InputPanel/PrevPage]");
    push(&mut s, "Image=");
    push(&mut s, "[InputPanel/PrevPage/ClickMargin]");
    push(&mut s, "Left=6\nRight=6\nTop=4\nBottom=4\n");
    push(&mut s, "[InputPanel/NextPage]");
    push(&mut s, "Image=");
    push(&mut s, "[InputPanel/NextPage/ClickMargin]");
    push(&mut s, "Left=6\nRight=6\nTop=4\nBottom=4\n");
    push(&mut s, "[InputPanel/ShadowMargin]");
    push(
        &mut s,
        &format!("Left={pad}\nRight={pad}\nTop={pad}\nBottom={pad}\n"),
    );

    push(&mut s, "[Menu]");
    push(&mut s, &format!("NormalColor={}", t.text));
    push(&mut s, &format!("HighlightCandidateColor={}", t.highlight_text));
    push(&mut s, "Spacing=2");
    push(&mut s, "");
    push(&mut s, "[Menu/Background]");
    push(&mut s, "Image=");
    push(&mut s, &format!("Color={}", t.background));
    push(&mut s, &format!("BorderColor={}", t.border));
    push(&mut s, "BorderWidth=1");
    push(&mut s, "Overlay=");
    push(&mut s, "Gravity=\"Top Left\"");
    push(&mut s, "OverlayOffsetX=0");
    push(&mut s, "OverlayOffsetY=0");
    push(&mut s, "HideOverlayIfOversize=False");
    push(&mut s, "");
    push(&mut s, "[Menu/Background/Margin]");
    push(&mut s, "Left=10\nRight=10\nTop=8\nBottom=8\n");
    push(&mut s, "[Menu/Background/OverlayClipMargin]");
    push(&mut s, "Left=0\nRight=0\nTop=0\nBottom=0\n");
    push(&mut s, "[Menu/Highlight]");
    push(&mut s, "Image=");
    push(&mut s, &format!("Color={}", t.highlight_bg));
    push(&mut s, &format!("BorderColor={}", t.highlight_bg));
    push(&mut s, "BorderWidth=0");
    push(&mut s, "Overlay=");
    push(&mut s, "Gravity=\"Top Left\"");
    push(&mut s, "OverlayOffsetX=0");
    push(&mut s, "OverlayOffsetY=0");
    push(&mut s, "HideOverlayIfOversize=False");
    push(&mut s, "");
    push(&mut s, "[Menu/Highlight/Margin]");
    push(&mut s, "Left=8\nRight=8\nTop=4\nBottom=4\n");
    push(&mut s, "[Menu/Highlight/OverlayClipMargin]");
    push(&mut s, "Left=0\nRight=0\nTop=0\nBottom=0\n");
    push(&mut s, "[Menu/Separator]");
    push(&mut s, "Image=");
    push(&mut s, &format!("Color={}", t.border));
    push(&mut s, &format!("BorderColor={}", t.border));
    push(&mut s, "BorderWidth=0");
    push(&mut s, "Overlay=");
    push(&mut s, "Gravity=\"Top Left\"");
    push(&mut s, "OverlayOffsetX=0");
    push(&mut s, "OverlayOffsetY=0");
    push(&mut s, "HideOverlayIfOversize=False");
    push(&mut s, "");
    push(&mut s, "[Menu/Separator/Margin]");
    push(&mut s, "Left=0\nRight=0\nTop=0\nBottom=0\n");
    push(&mut s, "[Menu/Separator/OverlayClipMargin]");
    push(&mut s, "Left=0\nRight=0\nTop=0\nBottom=0\n");
    push(&mut s, "[Menu/CheckBox]");
    push(&mut s, "Image=");
    push(&mut s, &format!("Color={}", t.accent));
    push(&mut s, &format!("BorderColor={}", t.accent));
    push(&mut s, "BorderWidth=0");
    push(&mut s, "Overlay=");
    push(&mut s, "Gravity=\"Top Left\"");
    push(&mut s, "OverlayOffsetX=0");
    push(&mut s, "OverlayOffsetY=0");
    push(&mut s, "HideOverlayIfOversize=False");
    push(&mut s, "");
    push(&mut s, "[Menu/CheckBox/Margin]");
    push(&mut s, "Left=0\nRight=0\nTop=0\nBottom=0\n");
    push(&mut s, "[Menu/CheckBox/OverlayClipMargin]");
    push(&mut s, "Left=0\nRight=0\nTop=0\nBottom=0\n");
    push(&mut s, "[Menu/SubMenu]");
    push(&mut s, "Image=");
    push(&mut s, &format!("Color={}", t.text));
    push(&mut s, &format!("BorderColor={}", t.text));
    push(&mut s, "BorderWidth=0");
    push(&mut s, "Overlay=");
    push(&mut s, "Gravity=\"Top Left\"");
    push(&mut s, "OverlayOffsetX=0");
    push(&mut s, "OverlayOffsetY=0");
    push(&mut s, "HideOverlayIfOversize=False");
    push(&mut s, "");
    push(&mut s, "[Menu/SubMenu/Margin]");
    push(&mut s, "Left=0\nRight=0\nTop=0\nBottom=0\n");
    push(&mut s, "[Menu/SubMenu/OverlayClipMargin]");
    push(&mut s, "Left=0\nRight=0\nTop=0\nBottom=0\n");
    push(&mut s, "[Menu/ContentMargin]");
    push(&mut s, "Left=6\nRight=6\nTop=4\nBottom=4\n");
    push(&mut s, "[Menu/TextMargin]");
    push(&mut s, "Left=8\nRight=8\nTop=6\nBottom=6\n");
    push(&mut s, "[AccentColorField]");
    push(&mut s, "0=\"Input Panel Border\"");
    push(&mut s, "1=\"Input Panel Highlight Candidate Background\"");
    push(&mut s, "2=\"Input Panel Highlight\"");
    push(&mut s, "3=\"Menu Border\"");
    push(&mut s, "4=\"Menu Separator\"");
    push(&mut s, "5=\"Menu Selected Item Background\"");
    s
}

/// Classic UI options managed by NiceIME. Fcitx 5 reads these from the root of
/// `classicui.conf` (no section header).
const CLASSICUI_MANAGED_KEYS: &[&str] = &[
    "Vertical Candidate List",
    "Font",
    "MenuFont",
    "Theme",
    "DarkTheme",
    "UseDarkTheme",
    "UseAccentColor",
];

/// Older NiceIME builds wrote Classic UI keys under a `[InputPanel]` group,
/// which Fcitx 5 ignores. Strip those managed keys from the legacy group (and
/// drop the group when nothing else remains) so the file stays clean after the
/// root keys are written.
fn strip_legacy_classicui_group(content: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut legacy: Vec<String> = Vec::new();
    let mut legacy_has_keys = false;
    let mut in_legacy = false;

    let flush = |out: &mut Vec<String>, legacy: &mut Vec<String>, has_keys: &mut bool| {
        if *has_keys {
            out.append(legacy);
        } else {
            legacy.clear();
        }
        *has_keys = false;
    };

    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') && trimmed.len() >= 2 {
            if in_legacy {
                flush(&mut out, &mut legacy, &mut legacy_has_keys);
                in_legacy = false;
            }
            if trimmed[1..trimmed.len() - 1].trim() == "InputPanel" {
                in_legacy = true;
                legacy.push(line.to_string());
                continue;
            }
            out.push(line.to_string());
            continue;
        }
        if in_legacy {
            let managed = trimmed
                .split_once('=')
                .map(|(k, _)| {
                    CLASSICUI_MANAGED_KEYS
                        .iter()
                        .any(|m| m.eq_ignore_ascii_case(k.trim()))
                })
                .unwrap_or(false);
            if managed {
                continue;
            }
            if !trimmed.is_empty() && !trimmed.starts_with('#') && !trimmed.starts_with(';') {
                legacy_has_keys = true;
            }
            legacy.push(line.to_string());
        } else {
            out.push(line.to_string());
        }
    }
    if in_legacy {
        flush(&mut out, &mut legacy, &mut legacy_has_keys);
    }
    out.join("\n")
}

/// Apply the candidate-window theme to Fcitx 5 and IBus style hints.
/// Returns the files that were written.
pub fn apply_skin(paths: &Paths, settings: &Settings) -> Result<Vec<PathBuf>> {
    let skin = &settings.skin;
    let main = find_theme(&skin.preset).unwrap_or_else(|| presets()[0].clone());
    let mut themes = vec![main.clone()];
    if skin.follow_system_dark {
        let dark = find_theme(&skin.dark_preset).unwrap_or_else(|| presets()[1].clone());
        if dark.id != main.id {
            themes.push(dark);
        }
    }
    let mut written = Vec::new();
    for theme in &themes {
        let dir = paths.fcitx5_theme_dir.join(theme.fcitx_name());
        let path = dir.join("theme.conf");
        atomic_write(&path, &fcitx_theme_conf(theme, skin))?;
        written.push(path);
        let image = render_panel_png(&PanelArt {
            background: &theme.tokens.background,
            border: &theme.tokens.border,
            shadow: &theme.tokens.shadow,
            radius: skin.corner_radius,
            shadow_enabled: skin.shadow,
        });
        let image_path = dir.join("panel.png");
        atomic_write_bytes(&image_path, &image.png)?;
        written.push(image_path);
        let highlight_path = dir.join("highlight.png");
        let highlight = render_highlight_png(
            &theme.tokens.highlight_bg,
            highlight_radius(skin.corner_radius),
        );
        atomic_write_bytes(&highlight_path, &highlight)?;
        written.push(highlight_path);
    }

    // ---- Fcitx 5 Classic UI settings -------------------------------------
    let classicui = &paths.fcitx5_classicui_conf;
    backup_once(classicui, &classicui.with_extension("conf.niceime.bak"))?;
    let existing = strip_legacy_classicui_group(&fs::read_to_string(classicui).unwrap_or_default());
    let dark = find_theme(&skin.dark_preset).unwrap_or_else(|| presets()[1].clone());
    let sanitized_family = skin
        .font_family
        .replace(['"', '\n', '\r'], "")
        .trim()
        .to_string();
    let font = format!("\"{} {}\"", sanitized_family, skin.font_size);
    let vertical = if skin.layout == "vertical" { "True" } else { "False" };
    let follow_dark = if skin.follow_system_dark { "True" } else { "False" };
    // Fcitx 5 Classic UI reads all of these from the root of classicui.conf
    // (there is no `[InputPanel]` section in Fcitx 5; that was Fcitx 4 layout).
    let updates = [
        IniUpdate { section: "", key: "Vertical Candidate List", value: vertical },
        IniUpdate { section: "", key: "Font", value: &font },
        IniUpdate { section: "", key: "MenuFont", value: &font },
        IniUpdate { section: "", key: "Theme", value: &format!("niceime-{}", main.id) },
        IniUpdate {
            section: "",
            key: "DarkTheme",
            value: &format!("niceime-{}", dark.id),
        },
        IniUpdate { section: "", key: "UseDarkTheme", value: follow_dark },
        IniUpdate { section: "", key: "UseAccentColor", value: "False" },
    ];
    let patched = patch_ini(&existing, &updates);
    atomic_write(classicui, &patched)?;
    written.push(classicui.clone());

    // ---- Fcitx 5 global behavior: inline preedit -------------------------
    // Fcitx 5 shows the preedit inline in the focused client when
    // `PreeditEnabledByDefault=True`; when false the preedit is drawn inside
    // the candidate window instead. Keep every other key/section untouched.
    let config_file = &paths.fcitx5_config_file;
    backup_once(config_file, &config_file.with_extension("niceime.bak"))?;
    let existing_config = fs::read_to_string(config_file).unwrap_or_default();
    let preedit_value = if skin.inline_preedit { "True" } else { "False" };
    let patched_config = patch_ini(
        &existing_config,
        &[IniUpdate {
            section: "Behavior",
            key: "PreeditEnabledByDefault",
            value: preedit_value,
        }],
    );
    atomic_write(config_file, &patched_config)?;
    written.push(config_file.clone());

    // ---- IBus Rime style hints -------------------------------------------
    let ibus_path = paths.ibus_rime_dir.join("ibus_rime.yaml");
    let mut root = fs::read_to_string(&ibus_path)
        .ok()
        .and_then(|text| serde_yaml_ng::from_str::<Value>(&text).ok())
        .and_then(|v| v.as_mapping().cloned())
        .unwrap_or_else(|| {
            let mut m = Mapping::new();
            m.insert(Value::from("config_version"), Value::from("1.0"));
            m
        });
    if !root.contains_key(Value::from("config_version")) {
        root.insert(Value::from("config_version"), Value::from("1.0"));
    }
    let mut style = root
        .get(Value::from("style"))
        .and_then(|v| v.as_mapping().cloned())
        .unwrap_or_default();
    style.insert(Value::from("horizontal"), Value::from(skin.layout != "vertical"));
    style.insert(Value::from("inline_preedit"), Value::from(skin.inline_preedit));
    style.insert(Value::from("preedit_style"), Value::from(skin.preedit_style.as_str()));
    style.insert(Value::from("cursor_type"), Value::from("select"));
    if main.tokens.ibus_scheme == "none" {
        style.insert(Value::from("color_scheme"), Value::Null);
    } else {
        style.insert(Value::from("color_scheme"), Value::from(main.tokens.ibus_scheme.as_str()));
    }
    root.insert(Value::from("style"), Value::Mapping(style));
    let yaml = serde_yaml_ng::to_string(&Value::Mapping(root)).unwrap_or_default();
    let mut body = String::from("# ibus-rime configuration — 由 NiceIME 更新（排列 / 内嵌预编辑 / 配色方案）\n");
    body.push_str(&yaml);
    atomic_write(&ibus_path, &body)?;
    written.push(ibus_path);

    Ok(written)
}

/// The font string written to Fcitx 5 config, exposed for diagnostics/UI.
pub fn fcitx_font_string(skin: &SkinSettings) -> String {
    format!("\"{} {}\"", skin.font_family, skin.font_size)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn all_presets_are_distinct_and_valid() {
        let themes = presets();
        assert_eq!(themes.len(), THEME_IDS.len());
        for (theme, id) in themes.iter().zip(THEME_IDS) {
            assert_eq!(&theme.id, id);
            for color in [
                &theme.tokens.background,
                &theme.tokens.text,
                &theme.tokens.accent,
                &theme.tokens.highlight_bg,
            ] {
                assert!(color.starts_with('#') && color.len() == 7, "{color}");
            }
        }
    }

    #[test]
    fn new_macos_and_premium_themes_are_available() {
        let themes = presets();
        assert_eq!(themes.len(), 12);
        let mut ids: Vec<&str> = themes.iter().map(|t| t.id.as_str()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 12, "theme ids must be unique");
        for (id, name) in [
            ("yuebai", "月白"),
            ("dailan", "黛蓝"),
            ("jiangtan", "绛檀"),
            ("shuanghua", "霜华"),
            ("xuanjin", "玄金"),
            ("chabai", "茶白"),
        ] {
            let theme = find_theme(id).unwrap_or_else(|| panic!("missing theme {id}"));
            assert_eq!(theme.name, name);
            assert!(theme.tokens.background.starts_with('#'));
            assert!(theme.tokens.highlight_bg.starts_with('#'));
            let conf = fcitx_theme_conf(&theme, &SkinSettings::default());
            assert!(conf.contains(&format!("Name=niceime-{id}")));
            assert!(conf.contains("Image=panel.png"));
            assert!(conf.contains("Image=highlight.png"));
        }
        // macOS-style light palette uses Apple blue + white selected text.
        let mac = find_theme("yuebai").unwrap();
        assert_eq!(mac.tokens.highlight_bg, "#007AFF");
        assert_eq!(mac.tokens.highlight_text, "#FFFFFF");
        assert!(!mac.is_dark);
        assert!(find_theme("dailan").unwrap().is_dark);
        assert!(find_theme("jiangtan").unwrap().is_dark);
        assert!(find_theme("xuanjin").unwrap().is_dark);
    }

    #[test]
    fn fcitx_theme_contains_metadata_and_palette() {
        let theme = find_theme("songyan").unwrap();
        let conf = fcitx_theme_conf(&theme, &SkinSettings::default());
        assert!(conf.contains("Name=niceime-songyan"));
        assert!(conf.contains("DarkTheme=True"));
        assert!(conf.contains("NormalColor=#F2EDE1"));
        assert!(conf.contains("[InputPanel/Background]"));
        assert!(conf.contains("Image=panel.png"));
        assert!(conf.contains("Image=highlight.png"));
        assert!(conf.contains("Color=#14211D"));
        assert!(conf.contains("[AccentColorField]"));
        // Default skin: 8px radius + shadow padding (9px).
        let pad = crate::panel_png::SHADOW_PAD;
        let margin = pad + 8 + 1;
        assert!(conf.contains(&format!(
            "[InputPanel/Background/Margin]\nLeft={margin}\nRight={margin}\nTop={margin}\nBottom={margin}"
        )));
        assert!(conf.contains(&format!(
            "[InputPanel/ContentMargin]\nLeft={0}\nRight={0}\nTop={0}\nBottom={0}",
            4 + pad
        )));
        assert!(conf.contains(&format!(
            "[InputPanel/ShadowMargin]\nLeft={pad}\nRight={pad}\nTop={pad}\nBottom={pad}"
        )));
    }

    #[test]
    fn theme_conf_reflects_radius_and_shadow_toggle() {
        let theme = find_theme("chenwu").unwrap();
        let mut skin = SkinSettings {
            corner_radius: 4,
            shadow: false,
            ..SkinSettings::default()
        };
        let conf = fcitx_theme_conf(&theme, &skin);
        assert!(conf.contains("Image=panel.png"));
        assert!(conf.contains("[InputPanel/Background/Margin]\nLeft=5\nRight=5\nTop=5\nBottom=5"));
        assert!(conf.contains("[InputPanel/ShadowMargin]\nLeft=0\nRight=0\nTop=0\nBottom=0"));
        assert!(conf.contains("[InputPanel/ContentMargin]\nLeft=4\nRight=4\nTop=4\nBottom=4"));

        skin.shadow = true;
        skin.corner_radius = 8;
        let conf = fcitx_theme_conf(&theme, &skin);
        let margin = crate::panel_png::SHADOW_PAD + 8 + 1;
        assert!(conf.contains(&format!(
            "[InputPanel/Background/Margin]\nLeft={margin}\nRight={margin}\nTop={margin}\nBottom={margin}"
        )));
    }

    #[test]
    fn theme_conf_uses_rounded_highlight_image_with_matching_margins() {
        let theme = find_theme("zhehuang").unwrap();
        let skin = SkinSettings::default();
        let conf = fcitx_theme_conf(&theme, &skin);
        assert!(conf.contains("[InputPanel/Highlight]\nImage=highlight.png"));
        assert!(conf.contains(
            "[InputPanel/Highlight/Margin]\nLeft=8\nRight=8\nTop=4\nBottom=4"
        ));
        assert!(conf.contains(
            "[InputPanel/TextMargin]\nLeft=8\nRight=8\nTop=4\nBottom=4"
        ));
        assert_eq!(highlight_radius(8), 4);
    }

    #[test]
    fn apply_skin_writes_theme_and_preserves_classicui() {
        let dir = tempdir().unwrap();
        let paths = Paths::for_home(dir.path());
        fs::create_dir_all(paths.fcitx5_classicui_conf.parent().unwrap()).unwrap();
        fs::write(
            &paths.fcitx5_classicui_conf,
            "# my comment\n[InputPanel]\nFont=\"Sans 12\"\nPerScreenDPI=False\nUseAccentColor=True\n",
        )
        .unwrap();
        fs::create_dir_all(&paths.ibus_rime_dir).unwrap();
        fs::write(
            paths.ibus_rime_dir.join("ibus_rime.yaml"),
            "config_version: '1.0'\nstyle:\n  inline_preedit: false\n  custom_key: 1\n",
        )
        .unwrap();

        let mut settings = Settings::default();
        settings.skin.preset = "qingci".into();
        settings.skin.dark_preset = "mohui".into();
        settings.skin.follow_system_dark = true;
        settings.skin.layout = "vertical".into();
        settings.skin.font_family = "Noto Serif CJK SC".into();
        settings.skin.font_size = 18;
        let written = apply_skin(&paths, &settings).unwrap();
        assert!(written.len() >= 4);

        let classicui = fs::read_to_string(&paths.fcitx5_classicui_conf).unwrap();
        assert!(classicui.contains("# my comment"));
        assert!(classicui.contains("PerScreenDPI=False"));
        assert!(classicui.contains("Theme=niceime-qingci"));
        assert!(classicui.contains("DarkTheme=niceime-mohui"));
        assert!(classicui.contains("UseDarkTheme=True"));
        assert!(classicui.contains("UseAccentColor=False"));
        assert!(classicui.contains("Vertical Candidate List=True"));
        assert!(classicui.contains("Font=\"Noto Serif CJK SC 18\""));
        // Fcitx 5 reads classicui options from the root: every managed key must
        // appear before the legacy `[InputPanel]` group, which keeps only
        // unrelated options.
        let section_pos = classicui.find("[InputPanel]").unwrap();
        for key in [
            "Theme=",
            "DarkTheme=",
            "Font=",
            "MenuFont=",
            "Vertical Candidate List=",
            "UseDarkTheme=",
            "UseAccentColor=",
        ] {
            let pos = classicui.find(key).unwrap_or_else(|| panic!("missing {key}"));
            assert!(pos < section_pos, "{key} must be at root:\n{classicui}");
        }
        let legacy = &classicui[section_pos..];
        assert!(!legacy.contains("Font="), "legacy group should be migrated:\n{classicui}");
        assert!(!legacy.contains("UseAccentColor="), "{classicui}");
        assert!(!legacy.contains("Theme="), "{classicui}");
        assert!(paths.fcitx5_classicui_conf.with_extension("conf.niceime.bak").exists());
        assert!(paths
            .fcitx5_theme_dir
            .join("niceime-qingci/theme.conf")
            .exists());
        assert!(paths
            .fcitx5_theme_dir
            .join("niceime-qingci/panel.png")
            .exists());
        assert!(paths
            .fcitx5_theme_dir
            .join("niceime-qingci/highlight.png")
            .exists());
        assert!(paths
            .fcitx5_theme_dir
            .join("niceime-mohui/theme.conf")
            .exists());
        assert!(paths
            .fcitx5_theme_dir
            .join("niceime-mohui/panel.png")
            .exists());
        assert!(paths
            .fcitx5_theme_dir
            .join("niceime-mohui/highlight.png")
            .exists());
        let fcitx5_behavior = fs::read_to_string(&paths.fcitx5_config_file).unwrap();
        assert!(fcitx5_behavior.contains("[Behavior]"));
        assert!(fcitx5_behavior.contains("PreeditEnabledByDefault=True"));
        let png = fs::read(paths.fcitx5_theme_dir.join("niceime-qingci/panel.png")).unwrap();
        assert!(png.starts_with(&[0x89, b'P', b'N', b'G']));

        let ibus: Value = serde_yaml_ng::from_str(
            &fs::read_to_string(paths.ibus_rime_dir.join("ibus_rime.yaml")).unwrap(),
        )
        .unwrap();
        assert_eq!(ibus["style"]["horizontal"], Value::from(false));
        assert_eq!(ibus["style"]["inline_preedit"], Value::from(true));
        assert_eq!(ibus["style"]["custom_key"], Value::from(1));
        assert_eq!(ibus["style"]["color_scheme"], Value::from("aqua"));
    }

    #[test]
    fn apply_skin_syncs_inline_preedit_to_fcitx5_and_preserves_config() {
        let dir = tempdir().unwrap();
        let paths = Paths::for_home(dir.path());
        fs::create_dir_all(paths.fcitx5_config_file.parent().unwrap()).unwrap();
        fs::write(
            &paths.fcitx5_config_file,
            "# keep me\n[Hotkey]\nTriggerKeys=Control+space\n\n[Behavior]\n# 注释\nActiveByDefault=False\nPreeditEnabledByDefault=True\nShowInputMethodInformation=True\n",
        )
        .unwrap();
        fs::create_dir_all(&paths.ibus_rime_dir).unwrap();

        let mut settings = Settings::default();
        settings.skin.inline_preedit = false;
        apply_skin(&paths, &settings).unwrap();
        let conf = fs::read_to_string(&paths.fcitx5_config_file).unwrap();
        assert!(conf.contains("# keep me"));
        assert!(conf.contains("# 注释"));
        assert!(conf.contains("TriggerKeys=Control+space"));
        assert!(conf.contains("ActiveByDefault=False"));
        assert!(conf.contains("ShowInputMethodInformation=True"));
        assert!(conf.contains("PreeditEnabledByDefault=False"));
        assert!(!conf.contains("PreeditEnabledByDefault=True"));
        assert!(paths.fcitx5_config_file.with_extension("niceime.bak").exists());

        settings.skin.inline_preedit = true;
        apply_skin(&paths, &settings).unwrap();
        let conf = fs::read_to_string(&paths.fcitx5_config_file).unwrap();
        assert_eq!(conf.matches("PreeditEnabledByDefault=True").count(), 1);
        assert!(!conf.contains("PreeditEnabledByDefault=False"));

        // IBus hint mirrors the same switch.
        let ibus: Value = serde_yaml_ng::from_str(
            &fs::read_to_string(paths.ibus_rime_dir.join("ibus_rime.yaml")).unwrap(),
        )
        .unwrap();
        assert_eq!(ibus["style"]["inline_preedit"], Value::from(true));
    }

    #[test]
    fn apply_skin_updates_flat_classicui_and_drops_legacy_group() {
        let dir = tempdir().unwrap();
        let paths = Paths::for_home(dir.path());
        fs::create_dir_all(paths.fcitx5_classicui_conf.parent().unwrap()).unwrap();
        // Real fcitx5 classicui.conf: root keys with comments, no sections.
        fs::write(
            &paths.fcitx5_classicui_conf,
            "# 垂直候选列表\nVertical Candidate List=False\n# 字体\nFont=\"Sans 12\"\n# 主题\nTheme=niceinput-amber\nDarkTheme=niceinput-ink\nUseAccentColor=True\nPerScreenDPI=False\n",
        )
        .unwrap();
        fs::create_dir_all(&paths.ibus_rime_dir).unwrap();

        let mut settings = Settings::default();
        settings.skin.preset = "zhehuang".into();
        settings.skin.dark_preset = "songyan".into();
        settings.skin.font_size = 15;
        apply_skin(&paths, &settings).unwrap();

        let classicui = fs::read_to_string(&paths.fcitx5_classicui_conf).unwrap();
        assert!(!classicui.contains("[InputPanel]"), "{classicui}");
        assert!(classicui.contains("# 主题"));
        assert!(classicui.contains("Font=\"Noto Sans CJK SC 15\""));
        assert!(classicui.contains("Theme=niceime-zhehuang"));
        assert!(classicui.contains("DarkTheme=niceime-songyan"));
        assert!(classicui.contains("UseAccentColor=False"));
        assert!(classicui.contains("PerScreenDPI=False"));
        assert!(!classicui.contains("niceinput-amber"));

        // Now simulate a file written by an older NiceIME (only a legacy group).
        fs::write(
            &paths.fcitx5_classicui_conf,
            "[InputPanel]\nVertical Candidate List=False\nFont=\"Sans 12\"\nMenuFont=\"Sans 12\"\nTheme=niceime-chenwu\nDarkTheme=niceime-songyan\nUseDarkTheme=False\nUseAccentColor=False\n",
        )
        .unwrap();
        settings.skin.preset = "qingci".into();
        apply_skin(&paths, &settings).unwrap();
        let classicui = fs::read_to_string(&paths.fcitx5_classicui_conf).unwrap();
        assert!(!classicui.contains("InputPanel"), "{classicui}");
        assert!(classicui.starts_with("Vertical Candidate List=False\n"), "{classicui}");
        assert!(classicui.contains("Theme=niceime-qingci"));
        assert!(!classicui.contains("niceime-chenwu"), "{classicui}");
    }
}
