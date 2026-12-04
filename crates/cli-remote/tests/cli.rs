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
