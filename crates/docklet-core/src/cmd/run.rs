use crate::cmd::not_implemented;

pub fn run(image: &str, cmd: &[String]) -> anyhow::Result<i32> {
    Err(not_implemented(
        &format!("run {image} {cmd:?}"),
        "Step 2",
    ))
}
