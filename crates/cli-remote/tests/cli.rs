use std::process::Command;

#[test]
fn prints_help() {
    for bin in [
        env!("CARGO_BIN_EXE_nas-path"),
        env!("CARGO_BIN_EXE_remote-editor"),
        env!("CARGO_BIN_EXE_remote-open"),
        env!("CARGO_BIN_EXE_remote-run"),
    ] {
        let output = Command::new(bin).arg("--help").output().unwrap();
        assert!(output.status.success(), "{bin}");
        assert!(String::from_utf8(output.stdout).unwrap().contains("Usage:"), "{bin}");
    }
}

#[cfg(unix)]
#[test]
fn resolves_paths_under_remote_home() {
    for (path, expected) in [
        ("", "/home/remote"),
        (".", "/home/remote"),
        ("~", "/home/remote"),
        ("~/", "/home/remote"),
        ("~/my file", "/home/remote/my file"),
        ("my file", "/home/remote/my file"),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_remote-open"))
            .env("PATH", concat!(env!("CARGO_MANIFEST_DIR"), "/tests"))
            .arg(format!("amd:{path}"))
            .output()
            .unwrap();
        assert!(output.status.success(), "{path:?}");
        assert_eq!(output.stdout, format!("open -- '{expected}'\n").as_bytes());
    }
}
