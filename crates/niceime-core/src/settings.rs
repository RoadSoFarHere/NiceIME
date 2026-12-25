use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::fuzzy::FuzzySettings;

pub const KNOWN_ENGINES: &[&str] = &["fcitx5", "ibus", "fcitx"];

/// Skin / appearance settings. `preset` and `dark_preset` reference theme ids.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct SkinSettings {
    pub preset: String,
    pub dark_preset: String,
    pub follow_system_dark: bool,
    /// "horizontal" | "vertical"
    pub layout: String,
    pub font_family: String,
    pub font_size: u8,
    pub inline_preedit: bool,
    /// IBus preedit display style: "preview" | "composition"
    pub preedit_style: String,
    /// Candidate panel corner radius in logical pixels (0–8); the selected
    /// candidate highlight keeps a concentric inner radius.
    pub corner_radius: u8,
    /// Draw a soft drop shadow behind the candidate panel
    pub shadow: bool,
}

impl Default for SkinSettings {
    fn default() -> Self {
        Self {
            preset: "chenwu".into(),
            dark_preset: "songyan".into(),
            follow_system_dark: false,
            layout: "horizontal".into(),
            font_family: "Noto Sans CJK SC".into(),
            font_size: 15,
            inline_preedit: true,
            preedit_style: "preview".into(),
            corner_radius: 8,
            shadow: true,
        }
    }
}

impl SkinSettings {
    pub fn normalize(&mut self, valid_theme_ids: &[&str]) {
        if !valid_theme_ids.contains(&self.preset.as_str()) {
            self.preset = "chenwu".into();
        }
        if !valid_theme_ids.contains(&self.dark_preset.as_str()) {
            self.dark_preset = "songyan".into();
        }
        if self.layout != "vertical" {
            self.layout = "horizontal".into();
        }
        if self.preedit_style != "composition" {
            self.preedit_style = "preview".into();
        }
        let family: String = self
            .font_family
            .chars()
            .filter(|c| *c != '"' && *c != '\n' && *c != '\r')
            .take(80)
            .collect();
        let family = family.trim();
        self.font_family = if family.is_empty() {
            "Noto Sans CJK SC".into()
        } else {
            family.to_string()
        };
        self.font_size = self.font_size.clamp(10, 28);
        self.corner_radius = self.corner_radius.clamp(0, 8);
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    /// Desired system input-method engine: fcitx5 | ibus | fcitx
    pub engine: String,
    pub fuzzy: FuzzySettings,
    /// Recomputed in `normalize`: none / lite / common / full / custom
    pub fuzzy_preset: String,
    pub prediction: bool,
    pub predict_max: u8,
    pub predict_rounds: u8,
    pub predict_learn: bool,
    pub sentence: bool,
    pub word_completion: bool,
    pub user_dict: bool,
    pub simplified: bool,
    pub chinese_punct: bool,
    pub page_size: u8,
    pub skin: SkinSettings,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            engine: "fcitx5".into(),
            fuzzy: FuzzySettings::default(),
            fuzzy_preset: "none".into(),
            prediction: true,
            predict_max: 5,
            predict_rounds: 1,
            predict_learn: true,
            sentence: true,
            word_completion: true,
            user_dict: true,
            simplified: true,
            chinese_punct: true,
            page_size: 7,
            skin: SkinSettings::default(),
        }
    }
}

impl Settings {
    /// Clamp ranges, derive the fuzzy preset, and validate engine/theme ids.
    pub fn normalize(&mut self, valid_theme_ids: &[&str]) {
        if !KNOWN_ENGINES.contains(&self.engine.as_str()) {
            self.engine = "fcitx5".into();
        }
        self.predict_max = self.predict_max.clamp(1, 9);
        self.predict_rounds = self.predict_rounds.clamp(1, 4);
        self.page_size = self.page_size.clamp(3, 9);
        self.fuzzy_preset = self.fuzzy.matching_preset().to_string();
        self.skin.normalize(valid_theme_ids);
    }

    pub fn normalized(mut self, valid_theme_ids: &[&str]) -> Self {
        self.normalize(valid_theme_ids);
        self
    }
}

/// Stable FNV-1a hash of the normalized Rime-affecting settings JSON, used to
/// detect configuration changes that have not been deployed yet.
///
/// The selected engine and the appearance (`skin`) settings are excluded:
/// switching engines compiles the target engine's directory directly, and
/// appearance changes are applied and reloaded live without recompiling Rime,
/// so neither invalidates already deployed Rime configuration.
pub fn settings_hash(settings: &Settings) -> String {
    let mut value = serde_json::to_value(settings).unwrap_or(serde_json::Value::Null);
    if let Some(object) = value.as_object_mut() {
        object.remove("engine");
        object.remove("skin");
    }
    let json = serde_json::to_string(&value).unwrap_or_default();
    fnv1a_hex(json.as_bytes())
}

/// Hash format used by NiceIME 1.0.0 before `skin` was excluded from the Rime
/// config hash. Kept only so an existing `state.json` can be migrated without
/// showing a spurious "needs apply" badge after upgrading.
pub fn legacy_settings_hash(settings: &Settings) -> String {
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct LegacySkin<'a> {
        preset: &'a str,
        dark_preset: &'a str,
        follow_system_dark: bool,
        layout: &'a str,
        font_family: &'a str,
        font_size: u8,
        inline_preedit: bool,
        preedit_style: &'a str,
    }
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct LegacySettings<'a> {
        engine: &'a str,
        fuzzy: &'a FuzzySettings,
        fuzzy_preset: &'a str,
        prediction: bool,
        predict_max: u8,
        predict_rounds: u8,
        predict_learn: bool,
        sentence: bool,
        word_completion: bool,
        user_dict: bool,
        simplified: bool,
        chinese_punct: bool,
        page_size: u8,
        skin: LegacySkin<'a>,
    }
    let legacy = LegacySettings {
        engine: "",
        fuzzy: &settings.fuzzy,
        fuzzy_preset: &settings.fuzzy_preset,
        prediction: settings.prediction,
        predict_max: settings.predict_max,
        predict_rounds: settings.predict_rounds,
        predict_learn: settings.predict_learn,
        sentence: settings.sentence,
        word_completion: settings.word_completion,
        user_dict: settings.user_dict,
        simplified: settings.simplified,
        chinese_punct: settings.chinese_punct,
        page_size: settings.page_size,
        skin: LegacySkin {
            preset: &settings.skin.preset,
            dark_preset: &settings.skin.dark_preset,
            follow_system_dark: settings.skin.follow_system_dark,
            layout: &settings.skin.layout,
            font_family: &settings.skin.font_family,
            font_size: settings.skin.font_size,
            inline_preedit: settings.skin.inline_preedit,
            preedit_style: &settings.skin.preedit_style,
        },
    };
    let json = serde_json::to_string(&legacy).unwrap_or_default();
    fnv1a_hex(json.as_bytes())
}

fn fnv1a_hex(bytes: &[u8]) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

pub fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub struct SettingsStore;

impl SettingsStore {
    /// Load settings, or create defaults on first launch. Corrupted files are
    /// backed up and replaced by defaults instead of blocking the application.
    pub fn load_or_init(path: &Path, valid_theme_ids: &[&str]) -> Result<Settings> {
        if path.is_file() {
            let content = fs::read_to_string(path)?;
            match serde_json::from_str::<Settings>(&content) {
                Ok(mut settings) => {
                    settings.normalize(valid_theme_ids);
                    return Ok(settings);
                }
                Err(_) => {
                    let backup = path.with_extension(format!("json.broken-{}", now_unix()));
                    let _ = fs::copy(path, backup);
                }
            }
        }
        let settings = Settings::default().normalized(valid_theme_ids);
        Self::save(path, &settings)?;
        Ok(settings)
    }

    pub fn save(path: &Path, settings: &Settings) -> Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let tmp = path.with_extension("json.tmp");
        let mut body = serde_json::to_string_pretty(settings)
            .map_err(|e| crate::error::NiceImeError::msg(format!("序列化设置失败：{e}")))?;
        body.push('\n');
        fs::write(&tmp, body)?;
        fs::rename(&tmp, path)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn normalize_clamps_and_derives_preset() {
        let mut s = Settings::default();
        s.page_size = 99;
        s.predict_max = 0;
        s.predict_rounds = 9;
        s.engine = "unknown".into();
        s.fuzzy.zh_z = true;
        s.fuzzy.n_l = true;
        s.skin.font_size = 2;
        s.normalize(&["chenwu", "songyan"]);
        assert_eq!(s.page_size, 9);
        assert_eq!(s.predict_max, 1);
        assert_eq!(s.predict_rounds, 4);
        assert_eq!(s.engine, "fcitx5");
        assert_eq!(s.fuzzy_preset, "custom");
        assert_eq!(s.skin.font_size, 10);
        s.skin.corner_radius = 200;
        s.normalize(&["chenwu", "songyan"]);
        assert_eq!(s.skin.corner_radius, 8);
    }

    #[test]
    fn legacy_hash_reproduces_pre_1_0_1_rime_hash() {
        // Equivalent to the old FNV hash over Settings minus engine, with skin
        // serialized in the old field order (no cornerRadius / shadow).
        let s = Settings::default().normalized(&["chenwu", "songyan", "zhehuang", "qingci", "yingxia", "mohui"]);
        let legacy = legacy_settings_hash(&s);
        let manual = r#"{"engine":"","fuzzy":{"zhZ":false,"nL":false,"fH":false,"rL":false,"anAng":false,"enEng":false,"inIng":false,"ianIang":false,"uanUang":false},"fuzzyPreset":"none","prediction":true,"predictMax":5,"predictRounds":1,"predictLearn":true,"sentence":true,"wordCompletion":true,"userDict":true,"simplified":true,"chinesePunct":true,"pageSize":7,"skin":{"preset":"chenwu","darkPreset":"songyan","followSystemDark":false,"layout":"horizontal","fontFamily":"Noto Sans CJK SC","fontSize":15,"inlinePreedit":true,"preeditStyle":"preview"}}"#;
        assert_eq!(legacy, fnv1a_hex(manual.as_bytes()));
        assert_ne!(legacy, settings_hash(&s));
    }

    #[test]
    fn old_skin_settings_get_appearance_defaults() {
        let raw = r#"{
            "engine": "fcitx5",
            "skin": {
                "preset": "zhehuang",
                "darkPreset": "songyan",
                "fontSize": 15
            }
        }"#;
        let parsed: Settings = serde_json::from_str(raw).unwrap();
        assert_eq!(parsed.skin.preset, "zhehuang");
        assert_eq!(parsed.skin.corner_radius, 8);
        assert!(parsed.skin.shadow);
    }

    #[test]
    fn hash_changes_with_settings() {
        let a = Settings::default();
        let mut b = a.clone();
        assert_eq!(settings_hash(&a), settings_hash(&b));
        b.fuzzy.zh_z = true;
        assert_ne!(settings_hash(&a), settings_hash(&b));
        // Engine selection and appearance are not part of the Rime hash.
        let mut c = a.clone();
        c.engine = "ibus".into();
        assert_eq!(settings_hash(&a), settings_hash(&c));
        let mut d = a.clone();
        d.skin.preset = "qingci".into();
        d.skin.font_size = 20;
        d.skin.corner_radius = 4;
        d.skin.shadow = false;
        assert_eq!(settings_hash(&a), settings_hash(&d));
        // Rime-affecting settings still change the hash.
        let mut e = a.clone();
        e.page_size = 9;
        assert_ne!(settings_hash(&a), settings_hash(&e));
    }

    #[test]
    fn store_round_trip_and_recovers_from_corruption() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("niceime/settings.json");
        let mut s = Settings::default();
        s.fuzzy_preset = "ignored".into();
        s.fuzzy = FuzzySettings::from_preset("common");
        SettingsStore::save(&path, &s).unwrap();
        let loaded = SettingsStore::load_or_init(&path, &["chenwu", "songyan"]).unwrap();
        assert_eq!(loaded.fuzzy_preset, "common");
        assert_eq!(loaded.fuzzy, FuzzySettings::from_preset("common"));

        fs::write(&path, "{ not json").unwrap();
        let recovered = SettingsStore::load_or_init(&path, &["chenwu", "songyan"]).unwrap();
        assert_eq!(recovered.engine, "fcitx5");
        let broken: Vec<_> = fs::read_dir(path.parent().unwrap())
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().contains("broken"))
            .collect();
        assert_eq!(broken.len(), 1);
    }
}
