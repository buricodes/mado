use super::release::{Release, is_newer};
use std::{
    env, fs,
    os::unix::process::CommandExt,
    path::{Path, PathBuf},
    process::{self, Command},
};

const IDENTIFIER: &str = "app.mado.live";
const OPEN_AFTER: &str =
    r#"while kill -0 "$1" 2>/dev/null; do sleep 0.2; done; app="$2"; shift 2; exec open "$app" "$@""#;

fn run(program: &str, words: &[&str], paths: &[&Path]) -> Result<String, String> {
    let answer = Command::new(program).args(words).args(paths).output().map_err(|e| e.to_string())?;
    if !answer.status.success() {
        return Err(format!("{program}: {}", String::from_utf8_lossy(&answer.stderr).trim()));
    }
    Ok(String::from_utf8_lossy(&answer.stdout).trim().to_string())
}

fn own_app() -> Result<PathBuf, String> {
    let program = env::current_exe().map_err(|e| e.to_string())?;
    let app = program.ancestors().nth(3).filter(|path| path.extension().is_some_and(|e| e == "app"));
    app.map(Path::to_path_buf).ok_or("Mado is not running as an app".into())
}

fn clear(path: &Path) -> Result<(), String> {
    if !path.exists() {
        return Ok(());
    }
    fs::remove_dir_all(path).map_err(|e| e.to_string())
}

fn check_download(file: &Path, release: &Release) -> Result<(), String> {
    let found = run("/usr/bin/shasum", &["-a", "256"], &[file])?;
    if found.split_whitespace().next() != Some(release.fingerprint.as_str()) {
        return Err("The download does not match its fingerprint".into());
    }
    Ok(())
}

fn fact(app: &Path, name: &str) -> Result<String, String> {
    run("/usr/libexec/PlistBuddy", &["-c", &format!("Print {name}")], &[&app.join("Contents/Info.plist")])
}

fn check_app(app: &Path, release: &Release) -> Result<(), String> {
    run("/usr/bin/codesign", &["--verify", "--deep", "--strict"], &[app])?;
    if fact(app, "CFBundleIdentifier")? != IDENTIFIER {
        return Err("The download is a different app".into());
    }
    if fact(app, "CFBundleShortVersionString")? != release.version {
        return Err("The download is a different version".into());
    }
    let system = run("/usr/bin/sw_vers", &["-productVersion"], &[])?;
    if is_newer(&fact(app, "LSMinimumSystemVersion")?, &system) {
        return Err("The new version needs a newer macOS".into());
    }
    Ok(())
}

fn unpack(download: &Path, into: &Path) -> Result<(), String> {
    let disk = download.with_extension("disk");
    fs::create_dir_all(&disk).map_err(|e| e.to_string())?;
    run("/usr/bin/hdiutil", &["attach", "-quiet", "-nobrowse", "-readonly", "-mountpoint"], &[&disk, download])?;
    let copied = run("/usr/bin/ditto", &[], &[&disk.join("Mado.app"), into]);
    run("/usr/bin/hdiutil", &["detach", "-quiet", "-force"], &[&disk])?;
    copied.map(|_| ())
}

fn swap(app: &Path, new: &Path, old: &Path) -> Result<(), String> {
    fs::rename(app, old).map_err(|e| e.to_string())?;
    fs::rename(new, app).map_err(|problem| match fs::rename(old, app) {
        Ok(()) => problem.to_string(),
        Err(worse) => format!("{problem}, and the old version is at {}: {worse}", old.display()),
    })
}

pub fn install(download: &Path, release: &Release) -> Result<PathBuf, String> {
    let app = own_app()?;
    let (new, old) = (app.with_file_name(".Mado new.app"), app.with_file_name(".Mado old.app"));
    clear(&new)?;
    clear(&old)?;
    check_download(download, release)?;
    let ready = unpack(download, &new).and_then(|()| check_app(&new, release)).and_then(|()| swap(&app, &new, &old));
    clear(&new)?;
    ready?;
    clear(&old)?;
    Ok(app)
}

pub fn open_after_quitting(app: &Path) -> Result<(), String> {
    let mut command = Command::new("/bin/sh");
    command.args(["-c", OPEN_AFTER, "sh", &process::id().to_string()]).arg(app).process_group(0);
    if let Ok(home) = env::var("MADO_HOME") {
        command.args(["-n", "--env", &format!("MADO_HOME={home}")]);
    }
    command.spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failed_swap_puts_the_old_app_back() {
        let folder = env::temp_dir().join(format!("mado-swap-{}", process::id()));
        let app = folder.join("Mado.app");
        fs::create_dir_all(&app).unwrap();
        assert!(swap(&app, &folder.join("missing.app"), &folder.join("old.app")).is_err());
        assert!(app.exists() && !folder.join("old.app").exists());
        fs::create_dir_all(folder.join("new.app/inside")).unwrap();
        swap(&app, &folder.join("new.app"), &folder.join("old.app")).unwrap();
        assert!(app.join("inside").exists());
    }

    #[test]
    fn a_changed_download_is_refused() {
        let file = env::temp_dir().join(format!("mado-download-{}", process::id()));
        fs::write(&file, "abc").unwrap();
        let abc = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        let release =
            |fingerprint: &str| Release { version: "1".into(), file: String::new(), fingerprint: fingerprint.into() };
        assert!(check_download(&file, &release(abc)).is_ok());
        assert!(check_download(&file, &release(&"0".repeat(64))).is_err());
    }
}
