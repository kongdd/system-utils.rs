use clap::Parser;
use cli_remote::{remote_absolute, remote_target};
use std::process::{Command, ExitCode};

#[derive(Parser)]
#[command(about = "在远程 macOS 上用默认程序打开文件")]
struct Args {
    /// SSH 配置中的主机别名
    #[arg(long)]
    host: Option<String>,
    /// 文件路径，支持 SSH别名:路径；相对路径和 ~ 按远程主目录解析
    file: String,
}

fn run(args: Args) -> Result<(), String> {
    let (host, path) = remote_target(args.host.as_deref(), &args.file)
        .ok_or("请使用 --host 或 SSH别名:路径 指定远程主机")?;
    let path = remote_absolute(host, path)?;
    let command = format!("open -- '{}'", path.replace('\'', "'\\''"));
    let status = Command::new("ssh")
        .args(["--", host, &command])
        .status()
        .map_err(|e| format!("无法启动 ssh：{e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("ssh 退出：{status}"))
    }
}

fn main() -> ExitCode {
    match run(Args::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
