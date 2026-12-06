use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "docklet", version, about = "A container runtime written in Rust")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// 由 Dockfile 构建镜像
    Build {
        #[arg(short, long)]
        tag: String,
        #[arg(short, long, default_value = "Dockfile")]
        file: String,
        #[arg(default_value = ".")]
        context: String,
    },
    /// 创建并运行容器
    Run {
        #[arg(short, long)]
        detach: bool,
        #[arg(long)]
        rm: bool,
        #[arg(long)]
        name: Option<String>,
        #[arg(short, long)]
        publish: Vec<String>,
        #[arg(short, long)]
        memory: Option<String>,
        #[arg(long)]
        cpus: Option<f64>,
        image: String,
        #[arg(trailing_var_arg = true)]
        cmd: Vec<String>,
    },
    /// 列出容器
    Ps {
        #[arg(short, long)]
        all: bool,
    },
    /// 列出镜像
    Images,
    /// 查看容器日志
    Logs { container: String },
    /// 停止容器
    Stop { container: String },
    /// 删除容器
    Rm { container: String },
    /// 把容器提交成镜像
    Commit {
        container: String,
        #[arg(short, long)]
        tag: String,
    },
    /// 回滚容器到快照
    Rollback { container: String, index: u32 },
}

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Build { tag, file, context } => {
            docklet_core::cmd::build::build(&tag, &file, &context)?;
        }
        Cmd::Run { image, cmd, .. } => {
            let code = docklet_core::cmd::run::run(&image, &cmd)?;
            std::process::exit(code);
        }
        Cmd::Ps { .. } => return Err(docklet_core::cmd::not_implemented("ps", "Step 11")),
        Cmd::Images => return Err(docklet_core::cmd::not_implemented("images", "Step 4")),
        Cmd::Logs { .. } => return Err(docklet_core::cmd::not_implemented("logs", "Step 11")),
        Cmd::Stop { .. } => return Err(docklet_core::cmd::not_implemented("stop", "Step 11")),
        Cmd::Rm { .. } => return Err(docklet_core::cmd::not_implemented("rm", "Step 11")),
        Cmd::Commit { .. } => return Err(docklet_core::cmd::not_implemented("commit", "Step 16")),
        Cmd::Rollback { .. } => return Err(docklet_core::cmd::not_implemented("rollback", "Step 16")),
    }
    Ok(())
}
