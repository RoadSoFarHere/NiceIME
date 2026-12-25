use serde::{Deserialize, Serialize};

use crate::settings::now_unix;

/// Unified progress payload sent to the UI (Tauri event `niceime-progress`).
/// `action`: "start" | "stage" | "log" | "finish".
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ProgressEvent {
    /// "deploy" | "apply" | "switch"
    pub job: String,
    pub action: String,
    pub percent: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stage: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stage_label: Option<String>,
    /// "running" | "done" | "failed" | "skipped"
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// "info" | "warn" | "error" | "success"
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    pub timestamp: u64,
}

impl ProgressEvent {
    fn base(job: &str, action: &str, percent: u8) -> Self {
        Self {
            job: job.to_string(),
            action: action.to_string(),
            percent: percent.min(100),
            stage: None,
            stage_label: None,
            status: None,
            message: None,
            level: None,
            text: None,
            timestamp: now_unix(),
        }
    }

    pub fn start(job: &str, message: impl Into<String>) -> Self {
        let mut e = Self::base(job, "start", 0);
        e.status = Some("running".into());
        e.message = Some(message.into());
        e
    }

    pub fn stage(
        job: &str,
        percent: u8,
        stage: &str,
        stage_label: &str,
        status: &str,
        message: impl Into<String>,
    ) -> Self {
        let mut e = Self::base(job, "stage", percent);
        e.stage = Some(stage.to_string());
        e.stage_label = Some(stage_label.to_string());
        e.status = Some(status.to_string());
        e.message = Some(message.into());
        e
    }

    pub fn log(
        job: &str,
        percent: u8,
        stage: Option<&str>,
        level: &str,
        text: impl Into<String>,
    ) -> Self {
        let mut e = Self::base(job, "log", percent);
        e.stage = stage.map(str::to_string);
        e.level = Some(level.to_string());
        e.text = Some(text.into());
        e
    }

    pub fn finish(job: &str, percent: u8, ok: bool, message: impl Into<String>) -> Self {
        let mut e = Self::base(job, "finish", percent);
        e.status = Some(if ok { "done".into() } else { "failed".into() });
        e.message = Some(message.into());
        e
    }
}

/// Stages of the deployment pipeline, with the percentage window each one owns.
pub struct StageDef {
    pub id: &'static str,
    pub label: &'static str,
    pub start: u8,
    pub end: u8,
}

pub const DEPLOY_STAGES: &[StageDef] = &[
    StageDef { id: "detect", label: "环境检测", start: 0, end: 8 },
    StageDef { id: "packages", label: "安装依赖", start: 8, end: 38 },
    StageDef { id: "config", label: "写入 Rime 配置", start: 38, end: 52 },
    StageDef { id: "build", label: "编译方案与词库", start: 52, end: 82 },
    StageDef { id: "theme", label: "应用皮肤", start: 82, end: 92 },
    StageDef { id: "engine", label: "启用输入法", start: 92, end: 100 },
];

/// Map a fraction (0.0..=1.0) inside a named deploy stage to an overall percent.
pub fn stage_percent(stage_id: &str, fraction: f64) -> u8 {
    let Some(def) = DEPLOY_STAGES.iter().find(|s| s.id == stage_id) else {
        return 0;
    };
    let f = fraction.clamp(0.0, 1.0);
    (def.start as f64 + (def.end - def.start) as f64 * f).round() as u8
}

/// Stages of the engine switch flow.
pub const SWITCH_STAGES: &[(&str, &str, u8, u8)] = &[
    ("check", "检测目标引擎", 0, 10),
    ("config", "写入 Rime 配置", 10, 28),
    ("build", "编译方案与词库", 28, 72),
    ("select", "设置默认输入法", 72, 86),
    ("restart", "重启输入法引擎", 86, 100),
];

pub fn switch_stage_percent(stage_id: &str, fraction: f64) -> u8 {
    let Some((_, _, start, end)) = SWITCH_STAGES.iter().find(|(id, _, _, _)| *id == stage_id) else {
        return 0;
    };
    let f = fraction.clamp(0.0, 1.0);
    (*start as f64 + (*end - *start) as f64 * f).round() as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percent_windows_are_monotonic_and_cover_100() {
        let mut last = 0u8;
        for stage in DEPLOY_STAGES {
            assert!(stage.start >= last);
            assert!(stage.end > stage.start);
            last = stage.end;
        }
        assert_eq!(last, 100);
        assert_eq!(stage_percent("detect", 0.0), 0);
        assert_eq!(stage_percent("detect", 1.0), 8);
        assert_eq!(stage_percent("engine", 1.0), 100);
        assert_eq!(stage_percent("unknown", 1.0), 0);
        assert_eq!(stage_percent("build", 2.0), 82);
    }

    #[test]
    fn events_serialize_with_camel_case_and_omit_empty_fields() {
        let e = ProgressEvent::stage("deploy", 38, "config", "写入 Rime 配置", "running", "正在写入");
        let json = serde_json::to_value(&e).unwrap();
        assert_eq!(json["job"], "deploy");
        assert_eq!(json["action"], "stage");
        assert_eq!(json["stageLabel"], "写入 Rime 配置");
        assert!(json.get("text").is_none());
        assert!(json["timestamp"].as_u64().unwrap() > 0);
    }
}
