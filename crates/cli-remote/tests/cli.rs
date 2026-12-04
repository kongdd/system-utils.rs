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
fn maps_expanded_local_home_with_explicit_host() {
    for (args, expected) in [
        (["--host", "amd", "/Users/local"].as_slice(), "/home/remote"),
        (&["--host", "amd", "/Users/local/my project"], "/home/remote/my%20project"),
        (&["--host", "amd", "/Users/local-other/project"], "/Users/local-other/project"),
        (&["amd:/Users/local/project"], "/Users/local/project"),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_remote-editor"))
            .env("HOME", "/Users/local")
            .env("PATH", concat!(env!("CARGO_MANIFEST_DIR"), "/tests"))
            .arg("--zed")
            .args(args)
            .output()
            .unwrap();
        assert!(output.status.success(), "{args:?}: {:?}", output.stderr);
        assert_eq!(output.stdout, format!("ssh://amd{expected}\n").as_bytes());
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
