use super::*;
use std::ffi::OsStr;

#[test]
fn preserves_remote_shell_commands() {
    for script in [
        "printf '%s\\n' 'a b' | grep b",
        "open '/Volumes/共享文件/a.pdf'",
        r#"cmd /c "echo hello & ver""#,
        r#"powershell -NoProfile -Command "Write-Output '你好'""#,
    ] {
        let args = Args::try_parse_from(["remote-run", "--host", "my-server", script]).unwrap();
        let command = ssh_command(&args).unwrap();
        assert_eq!(command.get_program(), "ssh");
        assert_eq!(
            command.get_args().collect::<Vec<_>>(),
            ["--", "my-server", script].map(OsStr::new)
        );
    }
}

#[test]
fn rejects_invalid_hosts() {
    for host in ["", "-server", "user@server", "server;id", "server\n", "a b"] {
        let args = Args { host: host.into(), command: "echo hello".into() };
        assert!(ssh_command(&args).is_err(), "{host:?}");
    }
}

#[test]
fn rejects_empty_commands() {
    for script in ["", " \n\t"] {
        let args = Args { host: "my-server".into(), command: script.into() };
        assert!(ssh_command(&args).is_err());
    }
}

#[test]
fn requires_host_and_one_command() {
    assert!(Args::try_parse_from(["remote-run", "echo hello"]).is_err());
    assert!(Args::try_parse_from(["remote-run", "--host", "my-server"]).is_err());
    assert!(Args::try_parse_from(["remote-run", "--host", "my-server", "echo", "hello"]).is_err());
}
