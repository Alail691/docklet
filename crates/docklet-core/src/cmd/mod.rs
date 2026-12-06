pub mod build;
pub mod run;

pub fn not_implemented(what: &str, step: &str) -> anyhow::Error {
    anyhow::anyhow!("`{what}` 尚未实现，见 Docklet-实现步骤 {step}")
}
