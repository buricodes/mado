use super::{path::url, screens::screen};
use crate::log::report;
use objc2_app_kit::NSWorkspace;
use objc2_foundation::NSDictionary;
use std::path::{Path, PathBuf};

pub fn system_picture(display: &str) -> Option<PathBuf> {
    let url = NSWorkspace::sharedWorkspace().desktopImageURLForScreen(&*screen(display)?)?;
    Some(PathBuf::from(url.path()?.to_string()))
}

pub fn set_system_picture(display: &str, picture: &Path) {
    let Some(screen) = screen(display) else { return };
    let options = NSDictionary::new();
    let result = unsafe {
        NSWorkspace::sharedWorkspace().setDesktopImageURL_forScreen_options_error(&url(picture), &screen, &options)
    };
    report("set the system picture", result);
}
