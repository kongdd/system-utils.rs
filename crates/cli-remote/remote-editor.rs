use clap::Parser;
use cli_remote::{nas_path, remote_absolute, remote_target};
use std::{
    fmt::Write,
    process::{Command, ExitCode},
};

#[derive(Parser)]
#[command(
    about = "用 VSCode 或 Zed 打开本地或 SSH 远程路径",
    after_help = "示例：\n  remote-editor .\n  remote-editor amd:~\n  remote-editor amd:~/project --zed\n  remote-editor /mnt/x/project --host nas\n\n远程相对路径和 ~ 按远程主目录解析。NAS 的绝对路径按 nas-path 规则转换。"
)]
struct Args {
    /// 项目路径，支持 SSH别名:路径，默认为当前目录
    #[arg(default_value = ".")]
    path: String,
    /// 使用 VSCode（默认）
    #[arg(long, conflicts_with = "zed")]
    code: bool,
    /// 使用 Zed
    #[arg(long)]
    zed: bool,
    /// 使用 SSH 配置中的主机别名连接远程主机
    #[arg(long, value_name = "SSH别名")]
    host: Option<String>,
}

fn remote_uri(host: &str, path: &str, zed: bool) -> String {
    let mut uri =
        if zed { format!("ssh://{host}") } else { format!("vscode-remote://ssh-remote+{host}") };
    for b in path.bytes() {
        if b.is_ascii_alphanumeric() || b"/._~-".contains(&b) {
            uri.push(b as char);
        } else {
            write!(uri, "%{b:02X}").unwrap();
        }
    }
    uri
}

fn run(args: Args) -> Result<(), String> {
    let editor = if args.zed {
        "zed"
    } else if cfg!(windows) {
        "code.cmd"
    } else {
        "code"
    };
    let mut cmd = Command::new(editor);
    if let Some((host, path)) = remote_target(args.host.as_deref(), &args.path) {
        let path = if host == "nas" && path.starts_with('/') {
            nas_path(path)?
        } else {
            remote_absolute(host, path)?
        };
        let uri = remote_uri(host, &path, args.zed);
        if !args.zed {
            cmd.arg("--folder-uri");
        }
        cmd.arg(uri);
    } else {
        let path = std::path::absolute(&args.path).map_err(|e| format!("无效路径：{e}"))?;
        cmd.arg("--").arg(path);
    }
    let status = cmd.status().map_err(|e| format!("无法启动 {editor}：{e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{editor} 退出：{status}"))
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

#[cfg(test)]
mod tests {
    use super::remote_uri;

    #[test]
    fn encodes_remote_paths() {
        assert_eq!(
            remote_uri("amd", "/home/remote/my project", false),
            "vscode-remote://ssh-remote+amd/home/remote/my%20project"
        );
        assert_eq!(
            remote_uri("nas", "/volume2/GitHub/my project", true),
            "ssh://nas/volume2/GitHub/my%20project"
        );
    }
}
