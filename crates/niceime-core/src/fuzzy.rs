use serde::{Deserialize, Serialize};

/// Fuzzy pinyin switches exposed in the settings UI.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct FuzzySettings {
    /// zh/ch/sh ↔ z/c/s
    pub zh_z: bool,
    /// n ↔ l
    pub n_l: bool,
    /// f ↔ h
    pub f_h: bool,
    /// r → l
    pub r_l: bool,
    /// an ↔ ang
    pub an_ang: bool,
    /// en ↔ eng
    pub en_eng: bool,
    /// in ↔ ing
    pub in_ing: bool,
    /// ian ↔ iang
    pub ian_iang: bool,
    /// uan ↔ uang
    pub uan_uang: bool,
}

impl Default for FuzzySettings {
    fn default() -> Self {
        Self {
            zh_z: false,
            n_l: false,
            f_h: false,
            r_l: false,
            an_ang: false,
            en_eng: false,
            in_ing: false,
            ian_iang: false,
            uan_uang: false,
        }
    }
}

/// Identifiers of fuzzy options, in display order.
pub const FUZZY_IDS: &[&str] = &[
    "zh_z", "n_l", "f_h", "r_l", "an_ang", "en_eng", "in_ing", "ian_iang", "uan_uang",
];

impl FuzzySettings {
    pub fn from_preset(preset: &str) -> Self {
        let mut fuzzy = Self::default();
        match preset {
            "lite" => {
                fuzzy.zh_z = true;
                fuzzy.n_l = true;
                fuzzy.en_eng = true;
                fuzzy.in_ing = true;
            }
            "common" => {
                fuzzy.zh_z = true;
                fuzzy.n_l = true;
                fuzzy.f_h = true;
                fuzzy.r_l = true;
                fuzzy.an_ang = true;
                fuzzy.en_eng = true;
                fuzzy.in_ing = true;
            }
            "full" => {
                fuzzy = Self {
                    zh_z: true,
                    n_l: true,
                    f_h: true,
                    r_l: true,
                    an_ang: true,
                    en_eng: true,
                    in_ing: true,
                    ian_iang: true,
                    uan_uang: true,
                }
            }
            _ => {}
        }
        fuzzy
    }

    /// Names of enabled options, in display order.
    pub fn enabled_ids(&self) -> Vec<&'static str> {
        let flags = [
            ("zh_z", self.zh_z),
            ("n_l", self.n_l),
            ("f_h", self.f_h),
            ("r_l", self.r_l),
            ("an_ang", self.an_ang),
            ("en_eng", self.en_eng),
            ("in_ing", self.in_ing),
            ("ian_iang", self.ian_iang),
            ("uan_uang", self.uan_uang),
        ];
        flags
            .into_iter()
            .filter_map(|(id, on)| if on { Some(id) } else { None })
            .collect()
    }

    pub fn count(&self) -> usize {
        self.enabled_ids().len()
    }

    /// Derive the preset id matching the current toggles ("none" / "lite" / "common" / "full" / "custom").
    pub fn matching_preset(&self) -> &'static str {
        for preset in ["none", "lite", "common", "full"] {
            if *self == Self::from_preset(preset) {
                return preset;
            }
        }
        "custom"
    }

    pub fn set_by_id(&mut self, id: &str, value: bool) -> bool {
        match id {
            "zh_z" => self.zh_z = value,
            "n_l" => self.n_l = value,
            "f_h" => self.f_h = value,
            "r_l" => self.r_l = value,
            "an_ang" => self.an_ang = value,
            "en_eng" => self.en_eng = value,
            "in_ing" => self.in_ing = value,
            "ian_iang" => self.ian_iang = value,
            "uan_uang" => self.uan_uang = value,
            _ => return false,
        }
        true
    }
}

/// Rime speller/algebra rules contributed by the enabled fuzzy options.
///
/// Rules are expressed in Rime's "derive" syntax: each rule derives an extra
/// accepted spelling from every dictionary syllable.
pub fn fuzzy_algebra_rules(fuzzy: &FuzzySettings) -> Vec<String> {
    let mut rules: Vec<String> = Vec::new();
    if fuzzy.zh_z {
        rules.push("derive/^([zcs])h/$1/".into()); // zh, ch, sh => z, c, s
        rules.push("derive/^([zcs])([^h])/$1h$2/".into()); // z, c, s => zh, ch, sh
    }
    if fuzzy.n_l {
        rules.push("derive/^n/l/".into()); // n => l
        rules.push("derive/^l/n/".into()); // l => n
    }
    if fuzzy.f_h {
        rules.push("derive/^f/h/".into()); // f => h
        rules.push("derive/^h/f/".into()); // h => f
    }
    if fuzzy.r_l {
        rules.push("derive/^r/l/".into()); // r => l
    }
    if fuzzy.an_ang {
        rules.push("derive/an$/ang/".into()); // an => ang
        rules.push("derive/ang$/an/".into()); // ang => an
    }
    if fuzzy.en_eng {
        rules.push("derive/en$/eng/".into()); // en => eng
        rules.push("derive/eng$/en/".into()); // eng => en
    }
    if fuzzy.in_ing {
        rules.push("derive/in$/ing/".into()); // in => ing
        rules.push("derive/ing$/in/".into()); // ing => in
    }
    if fuzzy.ian_iang {
        rules.push("derive/ian$/iang/".into()); // ian => iang
        rules.push("derive/iang$/ian/".into()); // iang => ian
    }
    if fuzzy.uan_uang {
        rules.push("derive/uan$/uang/".into()); // uan => uang
        rules.push("derive/uang$/uan/".into()); // uang => uan
    }
    rules
}

/// Human readable explanation appended as comments in the generated schema.
pub fn fuzzy_rule_labels(fuzzy: &FuzzySettings) -> Vec<&'static str> {
    let flags = [
        ("zh_z", fuzzy.zh_z, "平翘舌 zh/ch/sh ↔ z/c/s"),
        ("n_l", fuzzy.n_l, "鼻边音 n ↔ l"),
        ("f_h", fuzzy.f_h, "唇齿音 f ↔ h"),
        ("r_l", fuzzy.r_l, "卷舌音 r → l"),
        ("an_ang", fuzzy.an_ang, "前鼻音 an ↔ ang"),
        ("en_eng", fuzzy.en_eng, "后鼻音 en ↔ eng"),
        ("in_ing", fuzzy.in_ing, "前后鼻音 in ↔ ing"),
        ("ian_iang", fuzzy.ian_iang, "韵母 ian ↔ iang"),
        ("uan_uang", fuzzy.uan_uang, "韵母 uan ↔ uang"),
    ];
    flags
        .into_iter()
        .filter_map(|(_, on, label)| if on { Some(label) } else { None })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_round_trip() {
        for id in ["none", "lite", "common", "full"] {
            let fuzzy = FuzzySettings::from_preset(id);
            assert_eq!(fuzzy.matching_preset(), id, "preset {id}");
        }
        let mut fuzzy = FuzzySettings::from_preset("common");
        fuzzy.uan_uang = true;
        assert_eq!(fuzzy.matching_preset(), "custom");
    }

    #[test]
    fn rules_follow_flags() {
        let mut fuzzy = FuzzySettings::default();
        assert!(fuzzy_algebra_rules(&fuzzy).is_empty());

        fuzzy.zh_z = true;
        fuzzy.in_ing = true;
        let rules = fuzzy_algebra_rules(&fuzzy);
        assert_eq!(
            rules,
            vec![
                "derive/^([zcs])h/$1/",
                "derive/^([zcs])([^h])/$1h$2/",
                "derive/in$/ing/",
                "derive/ing$/in/",
            ]
        );
    }

    #[test]
    fn full_preset_enables_nine_groups() {
        let fuzzy = FuzzySettings::from_preset("full");
        assert_eq!(fuzzy.count(), 9);
        assert_eq!(fuzzy.enabled_ids().len(), 9);
        assert_eq!(fuzzy_algebra_rules(&fuzzy).len(), 17);
    }
}
