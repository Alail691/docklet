use thiserror::Error;

#[derive(Debug, Error)]
pub enum DockletError {
    #[error("容器不存在: {0}")]
    ContainerNotFound(String),

    #[error("镜像不存在: {0}")]
    ImageNotFound(String),

    #[error("非法状态转换: {from} -> {to}")]
    InvalidTransition { from: String, to: String },

    #[error("IO 错误: {0}")]
    Io(#[from] std::io::Error),

    #[error("序列化错误: {0}")]
    Serde(#[from] serde_json::Error),
}
