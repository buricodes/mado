//! The Mac player: one window behind the icons per display, with Apple's own video layer inside.
//! Everything here must run on the main thread.

use super::{Clip, Display};
use crate::{library::Movement, rest::Rect};
use block2::RcBlock;
use objc2::{AnyThread, MainThreadMarker, MainThreadOnly, rc::Retained, runtime::AnyObject};
use objc2_app_kit::*;
use objc2_av_foundation::*;
use objc2_core_foundation::{CFDictionary, CGPoint, CGRect, CGSize};
use objc2_core_graphics::*;
use objc2_core_media::{CMTime, CMTimeRange};
use objc2_foundation::*;
use objc2_quartz_core::*;
use std::{cell::RefCell, collections::HashMap, path::{Path, PathBuf}, rc::Rc};

/// One playing video. Displays showing the same video share it, so it is only decoded once.
struct Reel { player: Retained<AVQueuePlayer>, _looper: Retained<AVPlayerLooper>, has_sound: bool, speed: f32 }

impl Drop for Reel { fn drop(&mut self) { unsafe { self.player.pause() } } }

/// `layer` fades in and out. `stage` holds what moves, and is the only part that rests, so a covered display still changes at once.
struct Surface { layer: Retained<CALayer>, stage: Retained<CALayer>, reel: Option<Rc<Reel>>, clip: Clip }
type Desks = HashMap<String, Desk>;
struct Desk { window: Retained<NSWindow>, size: CGSize, surface: Option<Surface>, resting: bool }

thread_local! { static DESKS: RefCell<Desks> = RefCell::default(); }

fn main_thread() -> MainThreadMarker { MainThreadMarker::new().expect("the player runs on the main thread") }

fn number(screen: &NSScreen) -> CGDirectDisplayID {
    let value = screen.deviceDescription().objectForKey(ns_string!("NSScreenNumber"));
    value.and_then(|v| v.downcast::<NSNumber>().ok()).map_or(0, |n| n.as_u32())
}

/// The first part of a display's name stays put across restarts; the running number tells twins apart.
fn screens() -> Vec<(String, Retained<NSScreen>)> {
    let mut seen: HashMap<String, usize> = HashMap::new();
    NSScreen::screens(main_thread()).iter().map(|screen| {
        let n = number(&screen);
        let base = format!("{}-{}-{}", CGDisplayVendorNumber(n), CGDisplayModelNumber(n), CGDisplaySerialNumber(n));
        let count = seen.entry(base.clone()).or_default();
        *count += 1;
        (if *count == 1 { base } else { format!("{base}-{count}") }, screen)
    }).collect()
}

fn screen(id: &str) -> Option<Retained<NSScreen>> { screens().into_iter().find(|(s, _)| s == id).map(|(_, screen)| screen) }

pub fn displays() -> Vec<Display> {
    screens().into_iter().map(|(id, screen)| {
        let at = CGDisplayBounds(number(&screen));
        Display { id, name: screen.localizedName().to_string(), w: at.size.width, h: at.size.height, at: Rect { x: at.origin.x, y: at.origin.y, w: at.size.width, h: at.size.height } }
    }).collect()
}

/// Solid windows of other apps. Reading their positions needs no permission.
pub fn windows() -> Vec<Rect> {
    let options = CGWindowListOption::OptionOnScreenOnly | CGWindowListOption::ExcludeDesktopElements;
    let Some(list) = CGWindowListCopyWindowInfo(options, 0) else { return vec![] };
    let list: &NSArray<NSDictionary<NSString, AnyObject>> = unsafe { &*(&*list as *const _ as *const _) };
    let own = std::process::id() as f64;
    list.iter().filter_map(|window| {
        let read = |key: &str| window.objectForKey(&NSString::from_str(key));
        let value = |key: &str| read(key).and_then(|v| v.downcast::<NSNumber>().ok()).map(|n| n.as_f64());
        if value("kCGWindowLayer") != Some(0.0) || value("kCGWindowOwnerPID") == Some(own) || value("kCGWindowAlpha").unwrap_or(1.0) < 0.95 { return None }
        let bounds = read("kCGWindowBounds")?;
        let mut rect = CGRect::default();
        let ok = unsafe { CGRectMakeWithDictionaryRepresentation(Some(&*(&*bounds as *const AnyObject as *const CFDictionary)), &mut rect) };
        ok.then_some(Rect { x: rect.origin.x, y: rect.origin.y, w: rect.size.width, h: rect.size.height })
    }).collect()
}

fn desk_window(frame: CGRect) -> Retained<NSWindow> {
    let mtm = main_thread();
    let window = unsafe { NSWindow::initWithContentRect_styleMask_backing_defer(NSWindow::alloc(mtm), frame, NSWindowStyleMask::Borderless, NSBackingStoreType::Buffered, false) };
    window.setLevel(CGWindowLevelForKey(CGWindowLevelKey::DesktopWindowLevelKey) as isize + 1);
    window.setCollectionBehavior(NSWindowCollectionBehavior::CanJoinAllSpaces | NSWindowCollectionBehavior::Stationary | NSWindowCollectionBehavior::IgnoresCycle | NSWindowCollectionBehavior::FullScreenAuxiliary);
    window.setIgnoresMouseEvents(true);
    unsafe { window.setReleasedWhenClosed(false) };
    window.setHasShadow(false);
    window.setOpaque(false);
    window.setBackgroundColor(Some(&NSColor::clearColor()));
    window.setAnimationBehavior(NSWindowAnimationBehavior::None);
    window.setTitle(ns_string!("Mado wallpaper"));
    if let Some(view) = window.contentView() { view.setWantsLayer(true); }
    window.setFrame_display(frame, false);
    window
}

/// Shows a wallpaper. The still is there from the first moment, so a change never flashes black.
pub fn show(display: &Display, clip: &Clip, fade: f64) {
    let Some(screen) = screen(&display.id) else { return };
    DESKS.with_borrow_mut(|desks| {
        let frame = screen.frame();
        let shared = reel_for(desks, clip);
        let desk = desks.entry(display.id.clone()).or_insert_with(|| Desk { window: desk_window(frame), size: frame.size, surface: None, resting: false });
        let resized = desk.size != frame.size;
        desk.size = frame.size;
        put_in_place(desk, frame);
        if !resized && desk.surface.as_ref().is_some_and(|s| s.clip == *clip) { return }
        let Some(root) = desk.window.contentView().and_then(|v| v.layer()) else { return };

        let next = surface(clip, frame.size, shared);
        root.addSublayer(&next.layer);
        let old = desk.surface.replace(next);
        let next = desk.surface.as_ref().unwrap();
        let finish = RcBlock::new({
            let old = old.as_ref().map(|s| s.layer.clone());
            move || if let Some(layer) = &old { layer.removeFromSuperlayer() }
        });
        CATransaction::begin();
        unsafe { CATransaction::setCompletionBlock(Some(&finish)) };
        let appear = CABasicAnimation::animationWithKeyPath(Some(ns_string!("opacity")));
        unsafe { appear.setFromValue(Some(&NSNumber::new_f64(0.0))) };
        appear.setDuration(if old.is_some() { fade } else { 0.4 });
        next.layer.addAnimation_forKey(&appear, None);
        CATransaction::commit();
        if desk.resting && next.reel.is_none() { hold(&next.stage, true) }
        desk.window.orderFrontRegardless();
        drop(old);
        run_reels(desks);
    });
}

fn put_in_place(desk: &Desk, frame: CGRect) { if desk.window.frame() != frame { desk.window.setFrame_display(frame, true); } }

/// macOS moves windows to another display when theirs sleeps or drops out, and doesn't always move them back.
pub fn stay_in_place() {
    let screens = screens();
    DESKS.with_borrow(|desks| for (id, screen) in &screens { if let Some(desk) = desks.get(id) { put_in_place(desk, screen.frame()); } });
}

/// Test builds only: does to every wallpaper what macOS does when a display drops out.
#[cfg(debug_assertions)]
pub fn knock_out_of_place() {
    DESKS.with_borrow(|desks| for desk in desks.values() { desk.window.setFrame_display(CGRect::new(CGPoint::new(0.0, 0.0), desk.size), true); });
}

fn reel_for(desks: &Desks, clip: &Clip) -> Option<Rc<Reel>> {
    let same = |c: &Clip| c.file == clip.file && c.start == clip.start && c.end == clip.end && c.speed == clip.speed;
    desks.values().filter_map(|d| d.surface.as_ref()).find(|s| same(&s.clip)).and_then(|s| s.reel.clone())
}

/// A video plays while at least one of its displays can be seen.
fn run_reels(desks: &Desks) {
    let reels = |awake: bool| desks.values().filter(move |d| d.resting != awake).filter_map(|d| d.surface.as_ref()?.reel.as_ref());
    for reel in reels(false) { if !reels(true).any(|r| Rc::ptr_eq(r, reel)) { unsafe { reel.player.pause() } } }
    for reel in reels(true) { unsafe { if reel.player.rate() == 0.0 { reel.player.playImmediatelyAtRate(reel.speed) } } }
}

fn surface(clip: &Clip, size: CGSize, shared: Option<Rc<Reel>>) -> Surface {
    let whole = CGRect::new(CGPoint::new(0.0, 0.0), size);
    let (layer, stage, picture) = (CALayer::new(), CALayer::new(), CALayer::new());
    layer.setFrame(whole);
    layer.setMasksToBounds(true);
    picture.setFrame(whole);
    picture.setContentsGravity(unsafe { kCAGravityResizeAspectFill });
    if let Some(image) = NSImage::initWithContentsOfFile(NSImage::alloc(), &path_string(&clip.still)) { unsafe { picture.setContents(Some(&image)) } }
    stage.setFrame(whole);
    stage.addSublayer(&picture);
    layer.addSublayer(&stage);
    let mut made = Surface { layer, stage, reel: None, clip: clip.clone() };
    if !clip.is_video { add_movement(&made.stage, &picture, clip.movement, size); return made }
    let reel = shared.unwrap_or_else(|| Rc::new(open_reel(clip)));
    let video = unsafe { AVPlayerLayer::playerLayerWithPlayer(Some(&reel.player)) };
    unsafe { video.setVideoGravity(AVLayerVideoGravityResizeAspectFill.unwrap()) };
    video.setFrame(whole);
    made.stage.addSublayer(&video);
    made.reel = Some(reel);
    made
}

fn open_reel(clip: &Clip) -> Reel {
    let mtm = main_thread();
    unsafe {
        let item = AVPlayerItem::playerItemWithURL(&url(&clip.file), mtm);
        let player = AVQueuePlayer::queuePlayerWithItems(&NSArray::new(), mtm);
        // Silent until `hear` picks one video.
        player.setMuted(true);
        player.setPreventsDisplaySleepDuringVideoPlayback(false);
        player.setAllowsExternalPlayback(false);
        // Apple's looper crashes the app if the part runs past the end of the video, so never trust the saved times.
        let end = clip.end.min(length(&clip.file));
        let looper = if end - clip.start > 0.1 {
            let range = CMTimeRange { start: CMTime::with_seconds(clip.start, 600), duration: CMTime::with_seconds(end - clip.start, 600) };
            AVPlayerLooper::playerLooperWithPlayer_templateItem_timeRange(&player, &item, range)
        } else {
            AVPlayerLooper::playerLooperWithPlayer_templateItem(&player, &item)
        };
        Reel { player, _looper: looper, has_sound: has(&clip.file, AVMediaTypeAudio.unwrap()), speed: clip.speed }
    }
}

/// Snow, rain, mist and stars are drawn by the system's own particle layer, so Mado does no work per frame.
fn add_movement(layer: &CALayer, picture: &CALayer, movement: Movement, size: CGSize) {
    if movement == Movement::Still { return }
    if movement == Movement::Drift {
        let drift = CABasicAnimation::animationWithKeyPath(Some(ns_string!("transform.scale")));
        unsafe { drift.setFromValue(Some(&NSNumber::new_f64(1.0))); drift.setToValue(Some(&NSNumber::new_f64(1.07))); }
        drift.setDuration(26.0);
        drift.setAutoreverses(true);
        drift.setRepeatCount(f32::INFINITY);
        drift.setTimingFunction(Some(&CAMediaTimingFunction::functionWithName(unsafe { kCAMediaTimingFunctionEaseInEaseOut })));
        picture.addAnimation_forKey(&drift, None);
        return;
    }
    let area = size.width * size.height / (1920.0 * 1080.0);
    let (cell, emitter) = (CAEmitterCell::new(), CAEmitterLayer::new());
    let set = |rate: f64, life: f64, speed: f64, scale: f64, alpha: f64| {
        cell.setBirthRate((rate * area) as f32);
        cell.setLifetime(life as f32);
        cell.setVelocity(speed);
        cell.setVelocityRange(speed * 0.4);
        cell.setScale(scale);
        cell.setScaleRange(scale * 0.6);
        cell.setColor(Some(&CGColor::new_generic_rgb(1.0, 1.0, 1.0, alpha)));
    };
    let down = -std::f64::consts::FRAC_PI_2;
    let above = (CGPoint::new(size.width / 2.0, size.height + 20.0), CGSize::new(size.width * 1.1, 1.0));
    let all_over = (CGPoint::new(size.width / 2.0, size.height * 0.68), CGSize::new(size.width, size.height * 0.62));
    let (width, height, (place, spread)) = match movement {
        Movement::Snow => { set(16.0, size.height / 45.0, 60.0, 0.5, 0.85); cell.setEmissionLongitude(down); cell.setEmissionRange(0.5); (14.0, 14.0, above) }
        Movement::Rain => { set(170.0, size.height / 700.0, 1000.0, 0.8, 0.3); cell.setEmissionLongitude(down); (1.6, 34.0, above) }
        Movement::Stars => { set(14.0, 5.0, 0.0, 0.35, 0.0); cell.setAlphaSpeed(0.4); (8.0, 8.0, all_over) }
        _ => { set(0.5, 24.0, 16.0, 1.6, 0.0); cell.setAlphaSpeed(0.012); (700.0, 420.0, (CGPoint::new(size.width / 2.0, size.height * 0.3), CGSize::new(size.width, size.height * 0.3))) }
    };
    unsafe { cell.setContents(dot(width, height).as_deref().map(|i| &*(i as *const CGImage as *const AnyObject))) };
    emitter.setFrame(CGRect::new(CGPoint::new(0.0, 0.0), size));
    emitter.setEmitterPosition(place);
    emitter.setEmitterSize(spread);
    emitter.setEmitterShape(unsafe { kCAEmitterLayerRectangle });
    emitter.setEmitterCells(Some(&NSArray::from_retained_slice(&[cell])));
    // Start as if it had been snowing for a while, not from an empty sky.
    emitter.setBeginTime(CACurrentMediaTime() - 30.0);
    layer.addSublayer(&emitter);
}

/// A soft white dot (or streak) to draw particles with.
fn dot(width: f64, height: f64) -> Option<objc2_core_foundation::CFRetained<CGImage>> {
    unsafe {
        let space = CGColorSpace::new_device_rgb()?;
        let context = CGBitmapContextCreate(std::ptr::null_mut(), width.ceil() as usize, height.ceil() as usize, 8, 0, Some(&space), CGImageAlphaInfo::PremultipliedLast.0)?;
        let colours: [f64; 8] = [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.0];
        let gradient = CGGradient::with_color_components(Some(&space), colours.as_ptr(), std::ptr::null(), 2)?;
        CGContext::scale_ctm(Some(&context), width / 2.0, height / 2.0);
        let middle = CGPoint::new(1.0, 1.0);
        CGContext::draw_radial_gradient(Some(&context), Some(&gradient), middle, 0.0, middle, 1.0, CGGradientDrawingOptions(0));
        CGBitmapContextCreateImage(Some(&context))
    }
}

/// Stops or restarts one display. A resting wallpaper uses no power.
pub fn rest(display: &str, resting: bool) {
    DESKS.with_borrow_mut(|desks| {
        let Some(desk) = desks.get_mut(display) else { return };
        if desk.resting == resting { return }
        desk.resting = resting;
        if let Some(Surface { stage, reel: None, .. }) = &desk.surface { hold(stage, resting) }
        run_reels(desks);
    });
}

/// Plays sound from the first of these displays that has any, and silences every other video.
pub fn hear(displays: &[&str], volume: f32) {
    DESKS.with_borrow(|desks| {
        let reel = |desk: &Desk| desk.surface.as_ref().and_then(|s| s.reel.clone());
        let speaker = displays.iter().filter_map(|id| reel(desks.get(*id)?)).find(|r| volume > 0.0 && r.has_sound);
        for reel in desks.values().filter_map(reel) {
            let is_speaker = speaker.as_ref().is_some_and(|s| Rc::ptr_eq(s, &reel));
            unsafe {
                if is_speaker { reel.player.setVolume(volume); }
                if reel.player.isMuted() == is_speaker { reel.player.setMuted(!is_speaker); }
            }
        }
        #[cfg(debug_assertions)]
        eprintln!("{}", {
            let mut all: Vec<_> = desks.iter().filter_map(|(id, d)| { let r = reel(d)?; Some(format!("{} video {:x} rate {} sound {}", &id[..4], Rc::as_ptr(&r) as usize & 0xffff, unsafe { r.player.rate() }, if unsafe { r.player.isMuted() } { 0.0 } else { unsafe { r.player.volume() } })) }).collect();
            all.sort();
            all.join(" | ")
        });
    });
}

/// Freezes a moving picture where it is, or lets it carry on from there.
fn hold(layer: &CALayer, still: bool) {
    if still {
        let now = layer.convertTime_fromLayer(CACurrentMediaTime(), None);
        layer.setSpeed(0.0);
        layer.setTimeOffset(now);
    } else {
        let paused = layer.timeOffset();
        layer.setSpeed(1.0);
        layer.setTimeOffset(0.0);
        layer.setBeginTime(0.0);
        layer.setBeginTime(layer.convertTime_fromLayer(CACurrentMediaTime(), None) - paused);
    }
}

/// Closes windows for displays that were unplugged.
pub fn keep_only(displays: &[Display]) {
    DESKS.with_borrow_mut(|desks| {
        desks.retain(|id, desk| {
        let stays = displays.iter().any(|d| d.id == *id);
        if !stays { desk.window.close(); }
        stays
        });
        run_reels(desks);
    });
}

fn path_string(path: &Path) -> Retained<NSString> { NSString::from_str(&path.to_string_lossy()) }
fn url(path: &Path) -> Retained<NSURL> { NSURL::fileURLWithPath(&path_string(path)) }

#[allow(deprecated)]
pub fn can_play(path: &Path) -> bool {
    unsafe {
        let asset = AVURLAsset::URLAssetWithURL_options(&url(path), None);
        asset.isPlayable() && has(path, AVMediaTypeVideo.unwrap())
    }
}

#[allow(deprecated)]
fn has(path: &Path, track: &AVMediaType) -> bool { unsafe { !AVURLAsset::URLAssetWithURL_options(&url(path), None).tracksWithMediaType(track).is_empty() } }

#[allow(deprecated)]
fn length(path: &Path) -> f64 {
    let seconds = unsafe { AVURLAsset::URLAssetWithURL_options(&url(path), None).duration().seconds() };
    if seconds.is_finite() { seconds } else { 0.0 }
}

pub fn system_picture(display: &str) -> Option<PathBuf> {
    let url = NSWorkspace::sharedWorkspace().desktopImageURLForScreen(&*screen(display)?)?;
    Some(PathBuf::from(url.path()?.to_string()))
}

pub fn set_system_picture(display: &str, picture: &Path) {
    let Some(screen) = screen(display) else { return };
    let options = NSDictionary::new();
    let result = unsafe { NSWorkspace::sharedWorkspace().setDesktopImageURL_forScreen_options_error(&url(picture), &screen, &options) };
    if let Err(problem) = result { eprintln!("Mado could not set the system picture: {problem}"); }
}
