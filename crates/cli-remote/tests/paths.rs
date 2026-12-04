use super::*;

#[test]
fn parses_remote_target_without_consuming_local_paths() {
    assert_eq!(remote_target(None, "amd:~"), Some(("amd", "~")));
    assert_eq!(remote_target(None, "amd:/a:b"), Some(("amd", "/a:b")));
    assert_eq!(remote_target(Some("amd"), "a:b"), Some(("amd", "a:b")));
    assert_eq!(remote_target(None, "./a:b"), None);
    if cfg!(windows) {
        assert_eq!(remote_target(None, r"C:\project"), None);
    }
}

#[test]
fn resolves_paths_under_remote_home() {
    for path in ["", ".", "~", "~/"] {
        assert_eq!(join_remote_home("/home/remote".into(), path), "/home/remote");
    }
    for path in ["~/my project", "my project"] {
        assert_eq!(join_remote_home("/home/remote/".into(), path), "/home/remote/my project");
    }
}

#[test]
fn leaves_absolute_paths_unchanged_without_ssh() {
    assert_eq!(remote_absolute("localhost", "/mnt/x/project").unwrap(), "/mnt/x/project");
    assert!(remote_absolute("-invalid", "/mnt/x/project").is_err());
}

#[test]
fn converts_mapped_paths() {
    for (input, expected) in [
        ("/mnt/x", "/volume2/GitHub"),
        ("/mnt/z/", "/volume1/CMIP6/"),
        ("/mnt/y/my project/data.csv", "/volume1/Researches/my project/data.csv"),
        ("/mnt/o/水文", "/volume1/CUG-hydro/水文"),
    ] {
        assert_eq!(nas_path(input).unwrap(), expected);
    }
}

#[test]
fn rejects_unmapped_paths() {
    let paths = ["/mnt/xray/data", "/mnt/w", "/mnt/", "/mntx/x", "/tmp/mnt/x", "/volume2/GitHub"];
    for path in paths {
        assert!(nas_path(path).is_err(), "{path}");
    }
}
