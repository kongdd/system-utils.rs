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
