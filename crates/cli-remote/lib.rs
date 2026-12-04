use std::process::{Command, Stdio};

pub fn valid_host(host: &str) -> bool {
    !host.is_empty()
        && !host.starts_with('-')
        && host.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
}

/// 优先使用显式主机，否则识别 SSH别名:路径。
pub fn remote_target<'a>(host: Option<&'a str>, path: &'a str) -> Option<(&'a str, &'a str)> {
    if let Some(host) = host {
        return Some((host, path));
    }
    let (host, path) = path.split_once(':')?;
    if cfg!(windows) && host.len() == 1 && host.as_bytes()[0].is_ascii_alphabetic() {
        return None;
    }
    valid_host(host).then_some((host, path))
}

/// 相对路径和 `~` 按 SSH 主机的主目录解析；绝对路径原样返回。
pub fn remote_absolute(host: &str, path: &str) -> Result<String, String> {
    if !valid_host(host) {
        return Err("远程主机须为 SSH 别名".into());
    }
    if path.starts_with('/') {
        return Ok(path.to_owned());
    }
    Ok(join_remote_home(remote_home(host)?, path))
}

fn remote_home(host: &str) -> Result<String, String> {
    let output = Command::new("ssh")
        .args(["-T", "--", host, "printf '%s\\n' \"$HOME\""])
        .stderr(Stdio::inherit())
        .output()
        .map_err(|e| format!("无法启动 ssh：{e}"))?;
    if !output.status.success() {
        return Err(format!("无法查询 {host} 的主目录：ssh 退出 {}", output.status));
    }
    let invalid = || format!("{host} 返回的主目录不是有效的 Unix 绝对路径");
    let mut home = String::from_utf8(output.stdout).map_err(|_| invalid())?;
    if home.ends_with('\n') {
        home.pop();
    }
    if !home.starts_with('/') || home.contains(['\n', '\0']) {
        return Err(invalid());
    }
    Ok(home)
}

fn join_remote_home(home: String, path: &str) -> String {
    let relative = match path {
        "." | "~" => "",
        _ => path.strip_prefix("~/").unwrap_or(path),
    };
    if relative.is_empty() {
        home
    } else {
        format!("{}/{relative}", home.trim_end_matches('/'))
    }
}

/// 将受支持的 /mnt 挂载路径转换为 NAS 上的绝对路径。
pub fn nas_path(path: &str) -> Result<String, &'static str> {
    let rest = path.strip_prefix("/mnt/").ok_or("路径必须以 /mnt/ 开头")?;
    let (mount, suffix) = rest.split_at(rest.find('/').unwrap_or(rest.len()));
    let volume = match mount {
        "x" => "/volume2/GitHub",
        "z" => "/volume1/CMIP6",
        "y" => "/volume1/Researches",
        "o" => "/volume1/CUG-hydro",
        _ => return Err("不支持的挂载点，仅支持 /mnt/x、/mnt/z、/mnt/y、/mnt/o"),
    };
    Ok(format!("{volume}{suffix}"))
}

#[cfg(test)]
mod tests {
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
        let paths =
            ["/mnt/xray/data", "/mnt/w", "/mnt/", "/mntx/x", "/tmp/mnt/x", "/volume2/GitHub"];
        for path in paths {
            assert!(nas_path(path).is_err(), "{path}");
        }
    }
}
