use std::path::PathBuf;

/// Errors surfaced by NiceIME core. Messages are user-facing (Chinese).
#[derive(Debug, thiserror::Error)]
pub enum NiceImeError {
    #[error("文件操作失败：{0}")]
    Io(#[from] std::io::Error),

    #[error("{0}")]
    Message(String),

    #[error("未找到命令 `{0}`，请先在「部署引擎」页安装依赖")]
    CommandNotFound(String),

    #[error("未找到 Rime 共享数据目录（需要 default.yaml 与 luna_pinyin.dict.yaml）")]
    RimeSharedDataMissing,

    #[error("需要管理员权限才能安装系统依赖：未找到 pkexec。请以 root 运行 NiceIME，或在终端手动安装依赖")]
    PrivilegeRequired,

    #[error("不支持的输入法引擎：{0}")]
    UnknownEngine(String),

    #[error("输入法引擎 {0} 尚未安装，无法切换")]
    EngineNotInstalled(String),

    #[error("内部任务锁异常：{0}")]
    Lock(String),

    #[error("配置解析失败（{path}）：{source}")]
    Yaml {
        path: PathBuf,
        source: serde_yaml_ng::Error,
    },
}

pub type Result<T> = std::result::Result<T, NiceImeError>;

impl NiceImeError {
    pub fn msg(message: impl Into<String>) -> Self {
        Self::Message(message.into())
    }
}
