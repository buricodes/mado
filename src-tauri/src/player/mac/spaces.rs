use super::screens::{number, screens};
use objc2::{rc::Retained, runtime::AnyObject};
use objc2_foundation::*;
use std::{
    collections::HashMap,
    ffi::{CStr, c_char, c_int, c_void},
    mem::transmute,
};

const LAZY: c_int = 1;
const SKYLIGHT: &CStr = c"/System/Library/PrivateFrameworks/SkyLight.framework/SkyLight";
const COLOR_SYNC: &CStr = c"/System/Library/Frameworks/ColorSync.framework/ColorSync";
const ALL_TOGETHER: &str = "Main";

pub struct Spot {
    pub display: String,
    pub system_id: String,
    pub space: String,
}

type Dictionary = NSDictionary<NSString, AnyObject>;

unsafe extern "C" {
    fn dlopen(path: *const c_char, mode: c_int) -> *mut c_void;
    fn dlsym(library: *mut c_void, name: *const c_char) -> *mut c_void;
}

fn find(library: &CStr, name: &CStr) -> Option<*mut c_void> {
    let found = unsafe {
        let library = dlopen(library.as_ptr(), LAZY);
        if library.is_null() {
            return None;
        }
        dlsym(library, name.as_ptr())
    };
    (!found.is_null()).then_some(found)
}

fn text(of: &Dictionary, key: &str) -> Option<String> {
    of.objectForKey(&NSString::from_str(key))?.downcast::<NSString>().ok().map(|s| s.to_string())
}

fn current_spaces() -> Option<HashMap<String, String>> {
    let connect = find(SKYLIGHT, c"CGSMainConnectionID")?;
    let copy = find(SKYLIGHT, c"CGSCopyManagedDisplaySpaces")?;
    let list = unsafe {
        let connect: extern "C" fn() -> c_int = transmute(connect);
        let copy: extern "C" fn(c_int) -> *mut NSArray<Dictionary> = transmute(copy);
        Retained::from_raw(copy(connect()))?
    };
    let read = |display: Retained<Dictionary>| {
        let current = display.objectForKey(ns_string!("Current Space"))?.downcast::<NSDictionary>().ok()?;
        let current = unsafe { Retained::cast_unchecked::<Dictionary>(current) };
        Some((text(&display, "Display Identifier")?, text(&current, "uuid")?))
    };
    Some(list.iter().filter_map(read).collect())
}

fn system_id(display: u32) -> Option<String> {
    let create = find(COLOR_SYNC, c"CGDisplayCreateUUIDFromDisplayID")?;
    let id = unsafe {
        let create: extern "C" fn(u32) -> *mut objc2_core_foundation::CFUUID = transmute(create);
        objc2_core_foundation::CFRetained::from_raw(std::ptr::NonNull::new(create(display))?)
    };
    objc2_core_foundation::CFUUID::new_string(None, Some(&id)).map(|s| s.to_string())
}

pub fn spots() -> Vec<Spot> {
    let spaces = current_spaces().unwrap_or_default();
    screens()
        .into_iter()
        .filter_map(|(display, screen)| {
            let system_id = system_id(number(&screen))?;
            let space = spaces.get(&system_id).or_else(|| spaces.get(ALL_TOGETHER))?.clone();
            Some(Spot { display, system_id, space })
        })
        .collect()
}
