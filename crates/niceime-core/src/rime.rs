use std::fs;
use std::path::{Path, PathBuf};

use serde_yaml_ng::{Mapping, Value};

use crate::error::{NiceImeError, Result};
use crate::fsutil::{atomic_write, backup_once};
use crate::fuzzy::{fuzzy_algebra_rules, fuzzy_rule_labels};
use crate::paths::is_usable_shared_rime_dir;
use crate::process::{RunSpec, Runner, StreamKind};
use crate::settings::{now_unix, Settings};

pub const SCHEMA_ID: &str = "niceime_pinyin";
pub const SCHEMA_NAME: &str = "NiceIME 全拼";
pub const DICT_NAME: &str = "niceime";
pub const PREDICT_DB: &str = "niceime_predict";

const LUA_CORE: &str = include_str!("../../../resources/rime/lua/niceime_predict_core.lua");
const LUA_PROCESSOR: &str =
    include_str!("../../../resources/rime/lua/niceime_predict_processor.lua");
const LUA_TRANSLATOR: &str =
    include_str!("../../../resources/rime/lua/niceime_predict_translator.lua");
const LUA_DATA: &str = include_str!("../../../resources/rime/lua/niceime_assoc_data.lua");
const EXTRA_DICT: &str = include_str!("../../../resources/rime/niceime.extra.dict.yaml");

/// Lua files deployed into `<rime_user_dir>/lua/`.
pub const LUA_FILES: &[(&str, &str)] = &[
    ("niceime_predict_core.lua", LUA_CORE),
    ("niceime_predict_processor.lua", LUA_PROCESSOR),
    ("niceime_predict_translator.lua", LUA_TRANSLATOR),
    ("niceime_assoc_data.lua", LUA_DATA),
];

fn bool_str(value: bool) -> &'static str {
    if value {
        "true"
    } else {
        "false"
    }
}

/// Generate the Rime schema (`niceime_pinyin.schema.yaml`) from user settings.
pub fn generate_schema(settings: &Settings, lua_available: bool) -> String {
    // Prediction is only wired into the schema when both the Lua plugin is
    // available and the user kept 联想输入 enabled. Omitting the processor,
    // translator, switch and hotkey entirely guarantees no association panel
    // can appear after a commit (even if an old Rime session remembered the
    // `prediction` option as on).
    let prediction_enabled = lua_available && settings.prediction;
    let mut s = String::new();
    let push = |s: &mut String, line: &str| {
        s.push_str(line);
        s.push('\n');
    };

    push(&mut s, "# Rime schema —— 由 NiceIME 自动生成，请勿手工修改。");
    push(&mut s, "# 修改设置请打开 NiceIME 设置中心；重新应用后本文件会被更新。");
    push(&mut s, "# 方案：标准全拼（niceime_pinyin）");
    push(&mut s, "schema:");
    push(&mut s, &format!("  schema_id: {SCHEMA_ID}"));
    push(&mut s, &format!("  name: {SCHEMA_NAME}"));
    push(&mut s, "  version: \"1.0.0\"");
    push(&mut s, "  author:");
    push(&mut s, "    - NiceIME");
    push(&mut s, "  description: |");
    push(&mut s, "    NiceIME 中文全拼输入法 · 标准普通话拼音");
    push(&mut s, "    支持模糊音、整句输入、智能补全、上屏联想与自学习。");
    push(&mut s, "");
    push(&mut s, "switches:");
    push(&mut s, "  - name: ascii_mode");
    push(&mut s, "    reset: 0");
    push(&mut s, "    states: [ 中文, 英文 ]");
    push(&mut s, "  - name: ascii_punct");
    push(
        &mut s,
        &format!("    reset: {}", if settings.chinese_punct { 0 } else { 1 }),
    );
    push(&mut s, "    states: [ 。，, ．， ]");
    push(&mut s, "  - name: simplification");
    push(
        &mut s,
        &format!("    reset: {}", if settings.simplified { 1 } else { 0 }),
    );
    push(&mut s, "    states: [ 原样, 简体 ]");
    push(&mut s, "  - name: full_shape");
    push(&mut s, "    reset: 0");
    push(&mut s, "    states: [ 半角, 全角 ]");
    if prediction_enabled {
        push(&mut s, "  - name: prediction");
        push(&mut s, "    reset: 1");
        push(&mut s, "    states: [ 关闭联想, 开启联想 ]");
    }
    push(&mut s, "");

    push(&mut s, "engine:");
    push(&mut s, "  processors:");
    if prediction_enabled {
        push(&mut s, "    - lua_processor@*niceime_predict_processor");
    }
    for p in [
        "ascii_composer",
        "recognizer",
        "key_binder",
        "speller",
        "punctuator",
        "selector",
        "navigator",
        "express_editor",
    ] {
        push(&mut s, &format!("    - {p}"));
    }
    push(&mut s, "  segmentors:");
    for p in [
        "ascii_segmentor",
        "matcher",
        "abc_segmentor",
        "punct_segmentor",
        "fallback_segmentor",
    ] {
        push(&mut s, &format!("    - {p}"));
    }
    push(&mut s, "  translators:");
    push(&mut s, "    - punct_translator");
    push(&mut s, "    - script_translator");
    if prediction_enabled {
        push(&mut s, "    - lua_translator@*niceime_predict_translator");
    }
    push(&mut s, "  filters:");
    push(&mut s, "    - simplifier");
    push(&mut s, "    - uniquifier");
    push(&mut s, "");

    push(&mut s, "menu:");
    push(&mut s, &format!("  page_size: {}", settings.page_size));
    push(&mut s, "");

    push(&mut s, "speller:");
    push(&mut s, "  alphabet: zyxwvutsrqponmlkjihgfedcba");
    push(&mut s, "  delimiter: \" '\"");
    push(&mut s, "  algebra:");
    push(&mut s, "    # 拼写容错：ü 的常见替代写法");
    push(&mut s, "    - derive/^([nl])ve$/$1ue/");
    push(&mut s, "    - derive/^([jqxy])u/$1v/");
    push(&mut s, "    - derive/un$/uen/");
    push(&mut s, "    - derive/ui$/uei/");
    push(&mut s, "    - derive/iu$/iou/");
    let labels = fuzzy_rule_labels(&settings.fuzzy);
    if !labels.is_empty() {
        push(&mut s, "    # 模糊音");
        for label in &labels {
            push(&mut s, &format!("    # {label}"));
        }
    }
    for rule in fuzzy_algebra_rules(&settings.fuzzy) {
        push(&mut s, &format!("    - {rule}"));
    }
    push(&mut s, "    # 简拼：支持声母首字母与 zh/ch/sh 双字母");
    push(&mut s, "    - abbrev/^([a-z]).+$/$1/");
    push(&mut s, "    - abbrev/^([zcs]h).+$/$1/");
    push(&mut s, "");

    push(&mut s, "translator:");
    push(&mut s, &format!("  dictionary: {DICT_NAME}"));
    push(&mut s, &format!("  prism: {SCHEMA_ID}"));
    push(
        &mut s,
        &format!("  enable_sentence: {}", bool_str(settings.sentence)),
    );
    push(&mut s, "  enable_completion: true");
    push(
        &mut s,
        &format!(
            "  enable_word_completion: {}",
            bool_str(settings.word_completion)
        ),
    );
    push(
        &mut s,
        &format!("  enable_user_dict: {}", bool_str(settings.user_dict)),
    );
    push(&mut s, "  initial_quality: 1.0");
    push(&mut s, "  preedit_format:");
    push(&mut s, "    - xform/([nl])v/$1ü/");
    push(&mut s, "    - xform/([nl])ue/$1üe/");
    push(&mut s, "    - xform/([jqxy])v/$1u/");
    push(&mut s, "");

    push(&mut s, "simplifier:");
    push(&mut s, "  option_name: simplification");
    push(&mut s, "  opencc_config: t2s.json");
    push(&mut s, "  tips: none");
    push(&mut s, "");

    push(&mut s, "punctuator:");
    push(&mut s, "  import_preset: default");
    push(&mut s, "");
    push(&mut s, "key_binder:");
    push(&mut s, "  import_preset: default");
    if prediction_enabled {
        push(&mut s, "  bindings:");
        push(
            &mut s,
            "    - { when: always, accept: Control+Shift+P, toggle: prediction }",
        );
    }
    push(&mut s, "");
    push(&mut s, "recognizer:");
    push(&mut s, "  import_preset: default");
    push(&mut s, "");
    push(&mut s, "ascii_composer:");
    push(&mut s, "  good_old_caps_lock: true");
    push(&mut s, "  switch_key:");
    push(&mut s, "    Shift_L: commit_code");
    push(&mut s, "    Shift_R: commit_code");
    push(&mut s, "    Control_L: noop");
    push(&mut s, "    Control_R: noop");
    push(&mut s, "    Caps_Lock: clear");
    push(&mut s, "    Eisu_toggle: clear");
    if prediction_enabled {
        push(&mut s, "");
        push(&mut s, "niceime_predict:");
        push(&mut s, &format!("  db_name: {PREDICT_DB}"));
        push(&mut s, &format!("  max_candidates: {}", settings.predict_max));
        push(
            &mut s,
            &format!("  max_iterations: {}", settings.predict_rounds),
        );
        push(&mut s, &format!("  learn: {}", bool_str(settings.predict_learn)));
    }
    s
}

/// Main dictionary: luna_pinyin plus the NiceIME extra vocabulary.
pub fn generate_dict() -> String {
    format!(
        "# Rime dictionary —— 由 NiceIME 自动生成\n\
         # encoding: utf-8\n\
         #\n\
         # 在朙月拼音（luna_pinyin）词库之上叠加 NiceIME 现代补充词库。\n\
         # import_tables 中靠前的词库在重码时优先。\n\
         \n\
         ---\n\
         name: {DICT_NAME}\n\
         version: \"1.0.0\"\n\
         sort: by_weight\n\
         use_preset_vocabulary: true\n\
         import_tables:\n\
         \x20 - luna_pinyin\n\
         \x20 - niceime.extra\n\
         ...\n"
    )
}

/// Merge `schema_list` into an existing `default.custom.yaml` so NiceIME 全拼
/// becomes the first schema while other installed schemas remain selectable.
pub fn merge_default_custom(existing: &str) -> std::result::Result<String, serde_yaml_ng::Error> {
    let mut root: Mapping = if existing.trim().is_empty() {
        Mapping::new()
    } else {
        match serde_yaml_ng::from_str::<Value>(existing)? {
            Value::Mapping(map) => map,
            Value::Null => Mapping::new(),
            _ => {
                return Err(<serde_yaml_ng::Error as serde::de::Error>::custom(
                    "default.custom.yaml 顶层必须是映射",
                ))
            }
        }
    };

    let mut patch = root
        .get(Value::from("patch"))
        .and_then(|v| v.as_mapping())
        .cloned()
        .unwrap_or_default();

    let mut schemas: Vec<String> = Vec::new();
    if let Some(list) = patch.get(Value::from("schema_list")).and_then(|v| v.as_sequence()) {
        for item in list {
            let id = match item {
                Value::Mapping(map) => map
                    .get(Value::from("schema"))
                    .and_then(|v| v.as_str())
                    .map(str::to_string),
                Value::String(s) => Some(s.clone()),
                _ => None,
            };
            if let Some(id) = id {
                let id = id.trim().to_string();
                if !id.is_empty() && id != SCHEMA_ID && !schemas.contains(&id) {
                    schemas.push(id);
                }
            }
        }
    }
    schemas.insert(0, SCHEMA_ID.to_string());
    let sequence: Vec<Value> = schemas
        .into_iter()
        .map(|id| {
            let mut m = Mapping::new();
            m.insert(Value::from("schema"), Value::from(id));
            Value::Mapping(m)
        })
        .collect();
    patch.insert(Value::from("schema_list"), Value::Sequence(sequence));
    root.insert(Value::from("patch"), Value::Mapping(patch));

    let yaml = serde_yaml_ng::to_string(&Value::Mapping(root))?;
    Ok(format!(
        "# 本文件中的 schema_list 由 NiceIME 合并更新；其它补丁保持原样。\n\
         # 首次修改前的原始文件已备份为 default.custom.yaml.niceime.bak。\n\
         {yaml}"
    ))
}

/// Write schema, dictionary, Lua scripts and default.custom.yaml into a Rime
/// user directory. Never touches user dictionaries (`.userdb`) or unrelated files.
pub fn write_rime_files(
    user_dir: &Path,
    settings: &Settings,
    lua_available: bool,
) -> Result<Vec<PathBuf>> {
    let mut written = Vec::new();

    let schema_path = user_dir.join(format!("{SCHEMA_ID}.schema.yaml"));
    atomic_write(&schema_path, &generate_schema(settings, lua_available))?;
    written.push(schema_path);

    let dict_path = user_dir.join(format!("{DICT_NAME}.dict.yaml"));
    atomic_write(&dict_path, &generate_dict())?;
    written.push(dict_path);

    let extra_path = user_dir.join("niceime.extra.dict.yaml");
    atomic_write(&extra_path, EXTRA_DICT)?;
    written.push(extra_path);

    if lua_available {
        for (name, content) in LUA_FILES {
            let path = user_dir.join("lua").join(name);
            atomic_write(&path, content)?;
            written.push(path);
        }
    }

    let custom_path = user_dir.join("default.custom.yaml");
    let backup_path = user_dir.join("default.custom.yaml.niceime.bak");
    backup_once(&custom_path, &backup_path)?;
    let existing = fs::read_to_string(&custom_path).unwrap_or_default();
    let merged = match merge_default_custom(&existing) {
        Ok(merged) => merged,
        Err(_) => {
            // Preserve an unparseable user file before writing a clean one.
            let invalid = user_dir.join(format!("default.custom.yaml.invalid-{}", now_unix()));
            let _ = fs::copy(&custom_path, invalid);
            merge_default_custom("").map_err(|e| NiceImeError::Yaml {
                path: custom_path.clone(),
                source: e,
            })?
        }
    };
    atomic_write(&custom_path, &merged)?;
    written.push(custom_path);

    Ok(written)
}

/// Update `user.yaml` (in the Rime user dir) to select NiceIME 全拼 as the
/// active schema. Used as a fallback when `rime_deployer` is unavailable.
pub fn set_active_schema_fallback(user_dir: &Path) -> Result<()> {
    let user_yaml = user_dir.join("user.yaml");
    let mut root = fs::read_to_string(&user_yaml)
        .ok()
        .and_then(|text| serde_yaml_ng::from_str::<Value>(&text).ok())
        .and_then(|v| v.as_mapping().cloned())
        .unwrap_or_default();
    let mut var = root
        .get(Value::from("var"))
        .and_then(|v| v.as_mapping())
        .cloned()
        .unwrap_or_default();
    var.insert(
        Value::from("previously_selected_schema"),
        Value::from(SCHEMA_ID),
    );
    root.insert(Value::from("var"), Value::Mapping(var));
    let yaml = serde_yaml_ng::to_string(&Value::Mapping(root))
        .map_err(|e| NiceImeError::msg(format!("写入 user.yaml 失败：{e}")))?;
    atomic_write(&user_yaml, &yaml)
}

/// True when the schema source and compiled build artifacts exist.
pub fn rime_files_present(user_dir: &Path) -> bool {
    user_dir.join(format!("{SCHEMA_ID}.schema.yaml")).is_file()
        && user_dir
            .join("build")
            .join(format!("{SCHEMA_ID}.schema.yaml"))
            .is_file()
        && user_dir
            .join("build")
            .join(format!("{DICT_NAME}.table.bin"))
            .is_file()
}

#[derive(Debug, Clone, Default)]
pub struct BuildOutcome {
    pub duration_ms: u64,
    pub warnings: Vec<String>,
    pub output_tail: String,
}

/// Compile and deploy the NiceIME schema with `rime_deployer --build`, then
/// mark it as the active schema. Progress lines are forwarded to `on_line`.
pub fn build_rime(
    user_dir: &Path,
    shared_dir: &Path,
    runner: &dyn Runner,
    on_line: &mut dyn FnMut(StreamKind, &str),
) -> Result<BuildOutcome> {
    if !is_usable_shared_rime_dir(shared_dir) {
        return Err(NiceImeError::RimeSharedDataMissing);
    }
    let deployer = runner
        .find_program("rime_deployer")
        .ok_or_else(|| NiceImeError::CommandNotFound("rime_deployer".into()))?;
    let build_dir = user_dir.join("build");
    fs::create_dir_all(&build_dir)?;

    let spec = RunSpec::new(deployer.to_string_lossy().to_string())
        .args([
            "--build".to_string(),
            user_dir.to_string_lossy().to_string(),
            shared_dir.to_string_lossy().to_string(),
            build_dir.to_string_lossy().to_string(),
        ])
        .env("LC_ALL", "C")
        .cwd(user_dir);
    let mut warnings: Vec<String> = Vec::new();
    let mut all_lines: Vec<String> = Vec::new();
    let output = runner.run_stream(&spec, &mut |_kind, line| {
        let trimmed = line.trim();
        if (trimmed.starts_with('W') || trimmed.contains("WARNING")) && !trimmed.is_empty() {
            let short: String = trimmed.chars().take(240).collect();
            if warnings.len() < 8 && !warnings.contains(&short) {
                warnings.push(short);
            }
        }
        if all_lines.len() < 400 {
            all_lines.push(line.to_string());
        }
        on_line(StreamKind::Stdout, line);
    });

    if output.not_found {
        return Err(NiceImeError::CommandNotFound("rime_deployer".into()));
    }
    if !output.success {
        let tail = if all_lines.is_empty() {
            output.tail(12)
        } else {
            all_lines
                .iter()
                .rev()
                .take(12)
                .rev()
                .cloned()
                .collect::<Vec<_>>()
                .join("\n")
        };
        return Err(NiceImeError::msg(format!(
            "rime_deployer 编译失败（退出码 {:?}）\n{}",
            output.code, tail
        )));
    }
    if !rime_files_present(user_dir) {
        return Err(NiceImeError::msg(
            "rime_deployer 执行完成，但未生成编译产物（build/niceime_pinyin.schema.yaml）。请检查 Rime 基础数据是否完整。",
        ));
    }

    // Select NiceIME as the active schema. `rime_deployer --set-active-schema`
    // operates on user.yaml in the current working directory.
    let active_spec = RunSpec::new(deployer.to_string_lossy().to_string())
        .args(["--set-active-schema", SCHEMA_ID])
        .env("LC_ALL", "C")
        .cwd(user_dir);
    let active_out = runner.run(&active_spec);
    let selected = fs::read_to_string(user_dir.join("user.yaml"))
        .map(|text| text.contains(SCHEMA_ID))
        .unwrap_or(false);
    if !active_out.success || !selected {
        set_active_schema_fallback(user_dir)?;
    }

    Ok(BuildOutcome {
        duration_ms: output.duration_ms,
        warnings,
        output_tail: all_lines
            .iter()
            .rev()
            .take(12)
            .rev()
            .cloned()
            .collect::<Vec<_>>()
            .join("\n"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fuzzy::FuzzySettings;
    use crate::skin::THEME_IDS;
    use tempfile::tempdir;

    fn sample_settings() -> Settings {
        Settings::default().normalized(THEME_IDS)
    }

    #[test]
    fn schema_contains_core_sections_and_settings() {
        let mut settings = sample_settings();
        settings.page_size = 9;
        settings.sentence = false;
        settings.chinese_punct = false;
        settings.simplified = false;
        settings.predict_max = 7;
        settings.predict_rounds = 3;
        settings.fuzzy.zh_z = true;
        settings.fuzzy.in_ing = true;
        let schema = generate_schema(&settings, true);

        assert!(schema.contains("schema_id: niceime_pinyin"));
        assert!(schema.contains("page_size: 9"));
        assert!(schema.contains("enable_sentence: false"));
        assert!(schema.contains("lua_processor@*niceime_predict_processor"));
        assert!(schema.contains("lua_translator@*niceime_predict_translator"));
        assert!(schema.contains("max_candidates: 7"));
        assert!(schema.contains("max_iterations: 3"));
        assert!(schema.contains("- derive/^([zcs])h/$1/"));
        assert!(schema.contains("- derive/ing$/in/"));
        assert!(schema.contains("opencc_config: t2s.json"));
        assert!(schema.contains("toggle: prediction"));

        // chinese_punct=false -> ascii_punct reset 1; simplified=false -> reset 0
        assert!(schema.contains("name: ascii_punct\n    reset: 1"));
        assert!(schema.contains("name: simplification\n    reset: 0"));

        // Must parse as YAML and produce expected nested structure.
        let value: Value = serde_yaml_ng::from_str(&schema).unwrap();
        assert_eq!(value["schema"]["schema_id"], Value::from("niceime_pinyin"));
        assert_eq!(value["menu"]["page_size"], Value::from(9));
        assert_eq!(value["translator"]["dictionary"], Value::from("niceime"));
        assert_eq!(value["niceime_predict"]["max_iterations"], Value::from(3));
        let processors = value["engine"]["processors"].as_sequence().unwrap();
        assert_eq!(processors[0], Value::from("lua_processor@*niceime_predict_processor"));
    }

    #[test]
    fn schema_with_prediction_disabled_omits_all_association_components() {
        let mut settings = sample_settings();
        settings.prediction = false;
        let schema = generate_schema(&settings, true);
        assert!(!schema.contains("lua_processor"));
        assert!(!schema.contains("lua_translator"));
        assert!(!schema.contains("name: prediction"));
        assert!(!schema.contains("toggle: prediction"));
        assert!(!schema.contains("niceime_predict:"));
        // Core schema still valid and parses as YAML.
        let value: Value = serde_yaml_ng::from_str(&schema).unwrap();
        assert_eq!(value["schema"]["schema_id"], Value::from("niceime_pinyin"));
        assert!(value["engine"]["processors"]
            .as_sequence()
            .unwrap()
            .iter()
            .all(|p| p.as_str().map(|s| !s.starts_with("lua_")).unwrap_or(true)));
        assert!(!value["switches"]
            .as_sequence()
            .unwrap()
            .iter()
            .any(|s| s["name"].as_str() == Some("prediction")));

        // Re-enabling prediction restores the Lua components.
        settings.prediction = true;
        let enabled = generate_schema(&settings, true);
        assert!(enabled.contains("lua_processor@*niceime_predict_processor"));
        assert!(enabled.contains("lua_translator@*niceime_predict_translator"));
        assert!(enabled.contains("name: prediction"));
        assert!(enabled.contains("toggle: prediction"));
    }

    #[test]
    fn schema_without_lua_omits_prediction_components() {
        let mut settings = sample_settings();
        settings.fuzzy = FuzzySettings::from_preset("common");
        let schema = generate_schema(&settings, false);
        assert!(!schema.contains("lua_processor"));
        assert!(!schema.contains("lua_translator"));
        assert!(!schema.contains("name: prediction"));
        assert!(!schema.contains("niceime_predict:"));
        // Fuzzy algebra still present.
        assert!(schema.contains("- derive/an$/ang/"));
        let value: Value = serde_yaml_ng::from_str(&schema).unwrap();
        assert!(value["engine"]["processors"]
            .as_sequence()
            .unwrap()
            .iter()
            .all(|p| p.as_str().map(|s| !s.starts_with("lua_")).unwrap_or(true)));
    }

    #[test]
    fn default_custom_is_merged_and_deduped() {
        let existing = "patch:\n  schema_list:\n    - schema: luna_pinyin_simp\n    - schema: niceime_pinyin\n    - schema: double_pinyin\n  switcher:\n    hotkeys:\n      - F4\n  menu:\n    page_size: 9\n";
        let merged = merge_default_custom(existing).unwrap();
        let value: Value = serde_yaml_ng::from_str(&merged).unwrap();
        let list = value["patch"]["schema_list"].as_sequence().unwrap();
        let ids: Vec<&str> = list
            .iter()
            .map(|v| v["schema"].as_str().unwrap())
            .collect();
        assert_eq!(ids, vec!["niceime_pinyin", "luna_pinyin_simp", "double_pinyin"]);
        assert_eq!(value["patch"]["menu"]["page_size"], Value::from(9));
        assert_eq!(value["patch"]["switcher"]["hotkeys"][0], Value::from("F4"));

        let fresh = merge_default_custom("").unwrap();
        let value: Value = serde_yaml_ng::from_str(&fresh).unwrap();
        assert_eq!(value["patch"]["schema_list"][0]["schema"], Value::from("niceime_pinyin"));
    }

    #[test]
    fn write_files_preserves_other_schemas_and_backs_up_once() {
        let dir = tempdir().unwrap();
        let user_dir = dir.path().join("rime");
        fs::create_dir_all(&user_dir).unwrap();
        let original = "patch:\n  schema_list:\n    - schema: luna_pinyin\n  menu:\n    page_size: 5\n";
        fs::write(user_dir.join("default.custom.yaml"), original).unwrap();

        let settings = sample_settings();
        let written = write_rime_files(&user_dir, &settings, true).unwrap();
        assert!(written.iter().any(|p| p.ends_with("niceime_pinyin.schema.yaml")));
        assert!(written.iter().any(|p| p.ends_with("lua/niceime_predict_core.lua")));
        assert!(written.iter().any(|p| p.ends_with("niceime_assoc_data.lua")));

        let custom = fs::read_to_string(user_dir.join("default.custom.yaml")).unwrap();
        assert!(custom.contains("schema: niceime_pinyin"));
        assert!(custom.contains("schema: luna_pinyin"));
        assert!(custom.contains("page_size: 5"));
        let backup = fs::read_to_string(user_dir.join("default.custom.yaml.niceime.bak")).unwrap();
        assert_eq!(backup, original);

        // Second write must not overwrite the original backup.
        let mut settings2 = settings.clone();
        settings2.page_size = 9;
        write_rime_files(&user_dir, &settings2, false).unwrap();
        assert_eq!(
            fs::read_to_string(user_dir.join("default.custom.yaml.niceime.bak")).unwrap(),
            original
        );
        let schema = fs::read_to_string(user_dir.join("niceime_pinyin.schema.yaml")).unwrap();
        assert!(schema.contains("page_size: 9"));
        assert!(!schema.contains("lua_processor"));
    }

    #[test]
    fn invalid_default_custom_is_preserved() {
        let dir = tempdir().unwrap();
        let user_dir = dir.path().join("rime");
        fs::create_dir_all(&user_dir).unwrap();
        fs::write(user_dir.join("default.custom.yaml"), "patch: [unterminated\n").unwrap();
        let settings = sample_settings();
        write_rime_files(&user_dir, &settings, true).unwrap();
        let invalid_count = fs::read_dir(&user_dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().contains("invalid-"))
            .count();
        assert_eq!(invalid_count, 1);
        let custom: Value = serde_yaml_ng::from_str(
            &fs::read_to_string(user_dir.join("default.custom.yaml")).unwrap(),
        )
        .unwrap();
        assert_eq!(custom["patch"]["schema_list"][0]["schema"], Value::from("niceime_pinyin"));
    }

    #[test]
    fn active_schema_fallback_updates_user_yaml() {
        let dir = tempdir().unwrap();
        let user_dir = dir.path();
        fs::write(
            user_dir.join("user.yaml"),
            "var:\n  last_build_time: 123\n  previously_selected_schema: luna_pinyin\n  option:\n    simplification: true\n",
        )
        .unwrap();
        set_active_schema_fallback(user_dir).unwrap();
        let value: Value =
            serde_yaml_ng::from_str(&fs::read_to_string(user_dir.join("user.yaml")).unwrap())
                .unwrap();
        assert_eq!(value["var"]["previously_selected_schema"], Value::from("niceime_pinyin"));
        assert_eq!(value["var"]["option"]["simplification"], Value::from(true));
    }

    #[test]
    fn build_reports_missing_deployer_or_shared_data() {
        use crate::process::RealRunner;
        let dir = tempdir().unwrap();
        let runner = RealRunner::new().with_env("PATH", dir.path().display().to_string());
        let err = build_rime(dir.path(), dir.path(), &runner, &mut |_, _| {}).unwrap_err();
        assert!(matches!(err, NiceImeError::RimeSharedDataMissing));

        let shared = PathBuf::from("/usr/share/rime-data");
        if is_usable_shared_rime_dir(&shared) {
            let err = build_rime(dir.path(), &shared, &runner, &mut |_, _| {}).unwrap_err();
            assert!(matches!(err, NiceImeError::CommandNotFound(_)));
        }
    }

    /// End-to-end check against a real `rime_deployer` + librime-lua when the
    /// host provides them (skipped silently otherwise, e.g. in minimal CI).
    #[test]
    fn compiles_schema_with_real_rime_deployer_when_available() {
        use crate::deps::{has_lua_plugin, lua_plugin_path};
        use crate::paths::Paths;
        use crate::process::RealRunner;

        let shared = PathBuf::from("/usr/share/rime-data");
        let runner = RealRunner::new();
        if !is_usable_shared_rime_dir(&shared) || runner.find_program("rime_deployer").is_none() {
            eprintln!("skipping real rime_deployer test: deployer or shared data missing");
            return;
        }
        let dir = tempdir().unwrap();
        let home = dir.path().join("home");
        let user_dir = home.join(".local/share/fcitx5/rime");
        fs::create_dir_all(&user_dir).unwrap();
        let paths = Paths::for_home(&home);
        let lua = has_lua_plugin(&paths);
        let mut settings = sample_settings();
        settings.fuzzy_preset = "common".into();
        settings.fuzzy.zh_z = true;
        settings.fuzzy.an_ang = true;
        settings.prediction = true;

        let written = write_rime_files(&user_dir, &settings, lua).unwrap();
        assert!(written.iter().any(|p| p.ends_with("niceime_pinyin.schema.yaml")));

        let mut lines = Vec::new();
        let outcome = build_rime(&user_dir, &shared, &runner, &mut |_kind, line| {
            lines.push(line.to_string());
        })
        .expect("real rime_deployer build should succeed");
        let build = user_dir.join("build");
        assert!(build.join("niceime_pinyin.schema.yaml").is_file());
        assert!(build.join("niceime_pinyin.prism.bin").is_file(), "lines: {lines:?}");
        assert!(build.join("niceime.table.bin").is_file() || build.join("niceime.reverse.bin").is_file());
        assert!(
            !outcome.output_tail.is_empty() || outcome.duration_ms > 0,
            "deployer should report something"
        );
        let user_yaml = fs::read_to_string(user_dir.join("user.yaml")).unwrap();
        assert!(user_yaml.contains("previously_selected_schema: niceime_pinyin"));
        if lua {
            assert!(lua_plugin_path(&paths).is_some());
            let schema = fs::read_to_string(user_dir.join("niceime_pinyin.schema.yaml")).unwrap();
            assert!(schema.contains("lua_processor@*niceime_predict_processor"));
        }
    }
}
