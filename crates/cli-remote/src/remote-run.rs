use clap::Parser;
use cli_remote::valid_host;
use std::process::{Command, ExitCode};

#[derive(Parser)]
#[command(
    about = "通过 SSH 执行远程命令（Linux、macOS、Windows）",
    after_help = "示例：remote-run --host my-server 'python script.py --flag'\n命令须作为一个参数传入，语法取决于远程默认 Shell；工作目录为远程登录目录。"
)]
struct Args {
    /// SSH 配置中的主机别名
    #[arg(long)]
    host: String,
    /// 由远程默认 Shell 解释的完整命令
    #[arg(value_name = "COMMAND")]
    command: String,
}

fn ssh_command(args: &Args) -> Result<Command, String> {
    if !valid_host(&args.host) {
        return Err("远程主机须为 SSH 别名".into());
    }
    if args.command.trim().is_empty() {
        return Err("远程命令不能为空".into());
    }
    // 不套用本机 Shell 的转义规则，由远程默认 Shell 解析。
    let mut command = Command::new("ssh");
    command.args(["--", &args.host, &args.command]);
    Ok(command)
}

fn run(args: Args) -> Result<ExitCode, String> {
    let status = ssh_command(&args)?.status().map_err(|e| format!("无法启动 ssh：{e}"))?;
    Ok(ExitCode::from(status.code().unwrap_or(1) as u8))
}

fn main() -> ExitCode {
    match run(Args::parse()) {
        Ok(code) => code,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
#[path = "../tests/remote-run.rs"]
mod tests;
