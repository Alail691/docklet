use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// 父进程通过 fd 传给 docklet-init 的启动配置。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InitConfig {
    pub rootfs: String,
    pub hostname: Option<String>,
    pub cmd: Vec<String>,
    pub env: BTreeMap<String, String>,
    pub working_dir: String,
    pub ready_fd: i32,
}
