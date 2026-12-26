use super::{EXTENSION, Live, choices};
use crate::player;
use objc2_app_kit::NSWorkspace;
use objc2_foundation::{NSProcessInfo, NSString, NSURL};
use std::{
    env,
    ffi::{c_char, c_int, c_void},
    fs, io,
    path::PathBuf,
};

const FIRST_SYSTEM: isize = 26;
const CHOICES: &str = "Library/Application Support/com.apple.wallpaper/Store/Index.plist";
const SETTINGS_PAGE: &str = "x-apple.systempreferences:com.apple.Wallpaper-Settings.extension";

pub fn inside_app(path: &str) -> io::Result<PathBuf> {
    let program = env::current_exe()?;
    let contents = program.ancestors().nth(2).ok_or(io::ErrorKind::NotFound)?;
    Ok(contents.join(path))
}

fn choices_file() -> PathBuf {
    env::var_os("HOME").map(PathBuf::from).unwrap_or_default().join(CHOICES)
}

pub fn screens_left() -> Vec<String> {
    plist::from_file(choices_file()).map_or(vec![], |choices| choices::screens_left(&choices, &player::spots()))
}

pub fn status() -> Live {
    let is_new_enough = NSProcessInfo::processInfo().operatingSystemVersion().majorVersion >= FIRST_SYSTEM;
    let has_extension = inside_app("Extensions/MadoLive.appex").is_ok_and(|p| p.exists());
    if !is_new_enough || !has_extension {
        return Live::Unsupported;
    }
    let choices = fs::read(choices_file()).unwrap_or_default();
    let is_chosen = choices.windows(EXTENSION.len()).any(|part| part == EXTENSION.as_bytes());
    if is_chosen { Live::On } else { Live::NotChosen }
}

pub fn open_wallpaper_settings() {
    if let Some(page) = NSURL::URLWithString(&NSString::from_str(SETTINGS_PAGE)) {
        NSWorkspace::sharedWorkspace().openURL(&page);
    }
}

unsafe extern "C" {
    fn dlopen(path: *const c_char, mode: c_int) -> *mut c_void;
    fn dlsym(library: *mut c_void, name: *const c_char) -> *mut c_void;
}

pub fn lock_now() {
    const LAZY: c_int = 1;
    unsafe {
        let login = dlopen(c"/System/Library/PrivateFrameworks/login.framework/login".as_ptr(), LAZY);
        if login.is_null() {
            return;
        }
        let lock = dlsym(login, c"SACLockScreenImmediate".as_ptr());
        if !lock.is_null() {
            std::mem::transmute::<*mut c_void, extern "C" fn() -> c_int>(lock)();
        }
    }
}
