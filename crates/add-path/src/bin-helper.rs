use std::{env, io, path::Path, process::ExitCode};

#[cfg(windows)]
use std::{ffi::OsString, path::PathBuf};
#[cfg(windows)]
use winreg::{RegKey, enums::HKEY_CURRENT_USER, types::FromRegValue};

const USAGE: &str = "用法：bin-helper install <目录> | bin-helper list";
#[cfg(windows)]
const SOURCES: &str = r"Software\bin-helper\Sources";

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    let result = match (args.next(), args.next(), args.next()) {
        (Some(cmd), None, None) if cmd == "--help" || cmd == "-h" => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        (Some(cmd), None, None) if cmd == "list" => list(),
        (Some(cmd), Some(dir), None) if cmd == "install" => {
            install(Path::new(&dir)).map(|()| println!("安装完成，请重新打开终端。"))
        }
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("bin-helper: {err}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(windows)]
fn bin_dir() -> io::Result<PathBuf> {
    let home = env::var_os("USERPROFILE")
        .filter(|s| !s.is_empty())
        .ok_or_else(|| io::Error::other("无法确定用户目录"))?;
    Ok(PathBuf::from(home).join(".local").join("bin"))
}

#[cfg(windows)]
fn list() -> io::Result<()> {
    let sources = match RegKey::predef(HKEY_CURRENT_USER).open_subkey(SOURCES) {
        Ok(key) => key,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(err) => return Err(err),
    };
    for (name, source) in managed_tools(&sources, &bin_dir()?)? {
        println!("{}\t{}", name.to_string_lossy(), source.to_string_lossy());
    }
    Ok(())
}

#[cfg(windows)]
fn managed_tools(sources: &RegKey, destination: &Path) -> io::Result<Vec<(OsString, OsString)>> {
    let mut tools = Vec::new();
    for entry in sources.enum_values_os_string() {
        let (name, value) = entry?;
        if destination.join(&name).is_file() {
            tools.push((name, OsString::from_reg_value(&value)?));
        }
    }
    tools.sort_unstable();
    Ok(tools)
}

#[cfg(windows)]
fn install(source: &Path) -> io::Result<()> {
    let destination = bin_dir()?;
    let (sources, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(SOURCES)?;
    copy_exes(&std::path::absolute(source)?, &destination, &sources)?;
    add_path::add_to_path(&destination)?;
    Ok(())
}

#[cfg(windows)]
fn copy_exes(source: &Path, destination: &Path, sources: &RegKey) -> io::Result<()> {
    use std::{fs, io};

    let entries = fs::read_dir(source).map_err(|err| {
        io::Error::new(err.kind(), format!("无法读取 {}：{err}", source.display()))
    })?;
    fs::create_dir_all(destination)?;
    if source.canonicalize()? == destination.canonicalize()? {
        return Err(io::Error::other("源目录与安装目录相同"));
    }
    let mut count = 0;
    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        if path.is_file() && path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("exe")) {
            let target = destination.join(entry.file_name());
            fs::copy(&path, &target).map_err(|err| {
                io::Error::new(
                    err.kind(),
                    format!(
                        "无法复制到 {}：{err}。若程序正在运行，请关闭后重试。",
                        target.display()
                    ),
                )
            })?;
            sources.set_value(entry.file_name(), &path.as_os_str())?;
            count += 1;
        }
    }
    if count == 0 {
        return Err(io::Error::other("源目录中没有 exe 文件"));
    }
    Ok(())
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn reports_locked_executable() -> std::io::Result<()> {
        use std::os::windows::fs::OpenOptionsExt;

        let temp = tempfile::tempdir()?;
        let destination = temp.path().join("bin");
        fs::create_dir(&destination)?;
        fs::write(temp.path().join("tool.exe"), "new")?;
        let target = destination.join("tool.exe");
        let _lock = fs::File::options().write(true).create_new(true).share_mode(0).open(&target)?;
        let sources = RegKey::load_app_key(temp.path().join("sources.dat"), true)?;
        let err = copy_exes(temp.path(), &destination, &sources).unwrap_err();
        assert!(managed_tools(&sources, &destination)?.is_empty());
        assert!(err.to_string().contains(target.to_string_lossy().as_ref()));
        Ok(())
    }

    #[test]
    fn copies_only_exes_and_replaces_existing_files() -> std::io::Result<()> {
        let temp = tempfile::tempdir()?;
        let source = temp.path().join("install");
        let destination = temp.path().join("bin");
        fs::create_dir(&source)?;
        fs::create_dir(&destination)?;
        fs::write(source.join("tool.EXE"), "new")?;
        fs::write(source.join("readme.txt"), "ignored")?;
        fs::write(destination.join("tool.EXE"), "old")?;
        let sources = RegKey::load_app_key(temp.path().join("sources.dat"), true)?;
        fs::write(destination.join("unmanaged.exe"), "other")?;
        copy_exes(&source, &destination, &sources)?;
        assert_eq!(
            managed_tools(&sources, &destination)?,
            [(OsString::from("tool.EXE"), source.join("tool.EXE").into_os_string())]
        );
        assert_eq!(fs::read(destination.join("tool.EXE"))?, b"new");
        assert!(!destination.join("readme.txt").exists());
        fs::remove_file(source.join("tool.EXE"))?;
        assert!(copy_exes(&source, &destination, &sources).is_err());
        fs::remove_file(destination.join("tool.EXE"))?;
        assert!(managed_tools(&sources, &destination)?.is_empty());
        Ok(())
    }
}

#[cfg(not(windows))]
fn install(_: &Path) -> io::Result<()> {
    Err(io::Error::new(io::ErrorKind::Unsupported, "仅支持 Windows"))
}

#[cfg(not(windows))]
fn list() -> io::Result<()> {
    Err(io::Error::new(io::ErrorKind::Unsupported, "仅支持 Windows"))
}
