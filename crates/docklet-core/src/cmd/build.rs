use crate::cmd::not_implemented;

pub fn build(tag: &str, file: &str, context: &str) -> anyhow::Result<()> {
    Err(not_implemented(
        &format!("build -t {tag} -f {file} {context}"),
        "Step 12",
    ))
}
