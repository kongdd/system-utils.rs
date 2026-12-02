use super::*;

#[test]
fn appends_without_overwriting_or_duplicating() -> io::Result<()> {
    let sandbox = tempfile::tempdir()?;
    let bin = sandbox.path().join("bin");

    // 使用临时注册表项，不写真实的 HKCU\Environment。
    let user = RegKey::predef(HKEY_CURRENT_USER);
    let name = format!("Software\\add-path-test-{}", sandbox.path().file_name().unwrap().display());
    let (key, _) = user.create_subkey(&name)?;
    let result = (|| -> io::Result<_> {
        let original = r"%LOCALAPPDATA%\Tools;C:\Other";
        let mut value = original.to_reg_value();
        value.vtype = REG_EXPAND_SZ;
        key.set_raw_value("Path", &value)?;
        let added = append_to_path(&key, &bin)?;
        let added_again = append_to_path(&key, &bin.join(""))?;
        let path: OsString = key.get_value("Path")?;
        let value = key.get_raw_value("Path")?;
        Ok((added, added_again, path, value.vtype))
    })();
    drop(key);
    user.delete_subkey_all(name)?;

    let (added, added_again, path, kind) = result?;
    assert!(added && !added_again);
    assert_eq!(kind, REG_EXPAND_SZ);
    let paths: Vec<_> = std::env::split_paths(&path).collect();
    assert_eq!(paths, [r"%LOCALAPPDATA%\Tools".into(), r"C:\Other".into(), bin]);
    Ok(())
}

#[test]
fn does_not_append_process_path_entry() -> io::Result<()> {
    let entry = env::split_paths(&env::var_os("PATH").expect("PATH is set"))
        .find(|entry| entry.is_absolute())
        .expect("PATH contains an absolute directory");
    let sandbox = tempfile::tempdir()?;
    let user = RegKey::predef(HKEY_CURRENT_USER);
    let name = format!("Software\\add-path-test-{}", sandbox.path().file_name().unwrap().display());
    let (key, _) = user.create_subkey(&name)?;
    key.set_value("Path", &"C:\\Other")?;
    let result = append_to_path(&key, &entry);
    let path: String = key.get_value("Path")?;
    drop(key);
    user.delete_subkey_all(name)?;

    assert!(!result?);
    assert_eq!(path, r"C:\Other");
    Ok(())
}

#[test]
fn does_not_append_expanded_user_path_entry() -> io::Result<()> {
    let profile = env::var_os("USERPROFILE").expect("USERPROFILE is set");
    let sandbox = tempfile::tempdir()?;
    let suffix = sandbox.path().file_name().unwrap();
    let entry = Path::new(&profile).join(suffix);
    let mut original = OsString::from(r"%USERPROFILE%\");
    original.push(suffix);
    let user = RegKey::predef(HKEY_CURRENT_USER);
    let name = format!("Software\\add-path-test-{}", suffix.display());
    let (key, _) = user.create_subkey(&name)?;
    let mut value = original.to_reg_value();
    value.vtype = REG_EXPAND_SZ;
    key.set_raw_value("Path", &value)?;
    let result = append_to_path(&key, &entry);
    let stored = key.get_raw_value("Path")?;
    drop(key);
    user.delete_subkey_all(name)?;

    assert!(!result?);
    assert_eq!(stored.vtype, REG_EXPAND_SZ);
    assert_eq!(OsString::from_reg_value(&stored)?, original);
    Ok(())
}
