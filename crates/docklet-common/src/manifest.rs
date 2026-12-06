use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const SCHEMA: &str = "docklet/v1";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    pub schema: String,
    pub name: String,
    pub tag: String,
    pub created: String,
    pub config: ImageConfig,
    pub layers: Vec<LayerRef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageConfig {
    pub cmd: Vec<String>,
    #[serde(default)]
    pub entrypoint: Vec<String>,
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    #[serde(default = "default_workdir")]
    pub working_dir: String,
    #[serde(default)]
    pub exposed_ports: Vec<u16>,
}

fn default_workdir() -> String {
    "/".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayerRef {
    /// "sha256:<hex>"
    pub digest: String,
    pub size: u64,
    pub created_by: String,
}
