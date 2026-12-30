use objc2::rc::Retained;
use objc2_foundation::{NSString, NSURL};
use std::path::Path;

pub(super) fn path_string(path: &Path) -> Retained<NSString> {
    NSString::from_str(&path.to_string_lossy())
}

pub(super) fn url(path: &Path) -> Retained<NSURL> {
    NSURL::fileURLWithPath(&path_string(path))
}
