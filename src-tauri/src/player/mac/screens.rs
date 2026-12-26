use super::main_thread;
use crate::{geometry::Rect, player::Display};
use objc2::{rc::Retained, runtime::AnyObject};
use objc2_app_kit::NSScreen;
use objc2_core_foundation::{CFDictionary, CGRect};
use objc2_core_graphics::*;
use objc2_foundation::*;
use std::collections::HashMap;

pub(super) fn number(screen: &NSScreen) -> CGDirectDisplayID {
    let value = screen.deviceDescription().objectForKey(ns_string!("NSScreenNumber"));
    value.and_then(|v| v.downcast::<NSNumber>().ok()).map_or(0, |n| n.as_u32())
}

pub(super) fn screens() -> Vec<(String, Retained<NSScreen>)> {
    let mut seen: HashMap<String, usize> = HashMap::new();
    NSScreen::screens(main_thread())
        .iter()
        .map(|screen| {
            let n = number(&screen);
            let base = format!("{}-{}-{}", CGDisplayVendorNumber(n), CGDisplayModelNumber(n), CGDisplaySerialNumber(n));
            let count = seen.entry(base.clone()).or_default();
            *count += 1;
            (if *count == 1 { base } else { format!("{base}-{count}") }, screen)
        })
        .collect()
}

pub(super) fn screen(id: &str) -> Option<Retained<NSScreen>> {
    screens().into_iter().find(|(s, _)| s == id).map(|(_, screen)| screen)
}

pub fn displays() -> Vec<Display> {
    screens()
        .into_iter()
        .map(|(id, screen)| {
            let at = CGDisplayBounds(number(&screen));
            Display {
                id,
                name: screen.localizedName().to_string(),
                w: at.size.width,
                h: at.size.height,
                scale: screen.backingScaleFactor(),
                at: Rect { x: at.origin.x, y: at.origin.y, w: at.size.width, h: at.size.height },
            }
        })
        .collect()
}

pub fn windows() -> Vec<Rect> {
    let options = CGWindowListOption::OptionOnScreenOnly | CGWindowListOption::ExcludeDesktopElements;
    let Some(list) = CGWindowListCopyWindowInfo(options, 0) else { return vec![] };
    let list: &NSArray<NSDictionary<NSString, AnyObject>> = unsafe { &*(&*list as *const _ as *const _) };
    let own = std::process::id() as f64;
    list.iter()
        .filter_map(|window| {
            let read = |key: &str| window.objectForKey(&NSString::from_str(key));
            let value = |key: &str| read(key).and_then(|v| v.downcast::<NSNumber>().ok()).map(|n| n.as_f64());
            if value("kCGWindowLayer") != Some(0.0)
                || value("kCGWindowOwnerPID") == Some(own)
                || value("kCGWindowAlpha").unwrap_or(1.0) < 0.95
            {
                return None;
            }
            let bounds = read("kCGWindowBounds")?;
            let mut rect = CGRect::default();
            let ok = unsafe {
                CGRectMakeWithDictionaryRepresentation(
                    Some(&*(&*bounds as *const AnyObject as *const CFDictionary)),
                    &mut rect,
                )
            };
            ok.then_some(Rect { x: rect.origin.x, y: rect.origin.y, w: rect.size.width, h: rect.size.height })
        })
        .collect()
}
