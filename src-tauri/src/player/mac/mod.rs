mod movement;
mod path;
mod screens;
mod spaces;
mod surface;
mod system_picture;
mod video;

pub use screens::{displays, windows};
pub use spaces::{Spot, spots};
pub use system_picture::{set_system_picture, system_picture};
pub use video::can_play;

use super::{Clip, Display};
use block2::RcBlock;
use objc2::{MainThreadMarker, MainThreadOnly, rc::Retained};
use objc2_app_kit::*;
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_core_graphics::*;
use objc2_foundation::*;
use objc2_quartz_core::*;
use screens::{screen, screens};
use std::{cell::RefCell, collections::HashMap, rc::Rc};
use surface::{Surface, hold, put_pictures_in_place, surface};
use video::Reel;

const FIRST_FADE: f64 = 0.4;

type Desks = HashMap<String, Desk>;

struct Desk {
    window: Retained<NSWindow>,
    size: CGSize,
    surface: Option<Surface>,
    resting: bool,
}

thread_local! { static DESKS: RefCell<Desks> = RefCell::default(); }

fn main_thread() -> MainThreadMarker {
    MainThreadMarker::new().expect("the player runs on the main thread")
}

fn desk_window(frame: CGRect) -> Retained<NSWindow> {
    let mtm = main_thread();
    let window = unsafe {
        NSWindow::initWithContentRect_styleMask_backing_defer(
            NSWindow::alloc(mtm),
            frame,
            NSWindowStyleMask::Borderless,
            NSBackingStoreType::Buffered,
            false,
        )
    };
    window.setLevel(CGWindowLevelForKey(CGWindowLevelKey::DesktopWindowLevelKey) as isize + 1);
    window.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::Stationary
            | NSWindowCollectionBehavior::IgnoresCycle
            | NSWindowCollectionBehavior::FullScreenAuxiliary,
    );
    window.setIgnoresMouseEvents(true);
    unsafe { window.setReleasedWhenClosed(false) };
    window.setHasShadow(false);
    window.setOpaque(false);
    window.setBackgroundColor(Some(&NSColor::clearColor()));
    window.setAnimationBehavior(NSWindowAnimationBehavior::None);
    window.setTitle(ns_string!("Mado wallpaper"));
    if let Some(view) = window.contentView() {
        view.setWantsLayer(true);
    }
    window.setFrame_display(frame, false);
    window
}

pub fn show(display: &Display, clip: &Clip, fade: f64) {
    let Some(screen) = screen(&display.id) else { return };
    DESKS.with_borrow_mut(|desks| {
        let frame = screen.frame();
        let shared = reel_for(desks, clip);
        let desk = desks.entry(display.id.clone()).or_insert_with(|| Desk {
            window: desk_window(frame),
            size: frame.size,
            surface: None,
            resting: false,
        });
        let resized = desk.size != frame.size;
        desk.size = frame.size;
        put_in_place(desk, frame);
        if let Some(surface) =
            desk.surface.as_mut().filter(|s| !resized && s.clip == Clip { place: s.clip.place, ..clip.clone() })
        {
            if surface.clip.place != clip.place {
                surface.clip.place = clip.place;
                put_pictures_in_place(surface, frame.size);
            }
            return;
        }
        let Some(root) = desk.window.contentView().and_then(|v| v.layer()) else { return };

        let next = surface(clip, frame.size, shared);
        root.addSublayer(&next.layer);
        let old = desk.surface.replace(next);
        let next = desk.surface.as_ref().unwrap();
        fade_in(&next.layer, old.as_ref().map(|s| s.layer.clone()), fade);
        if desk.resting && next.reel.is_none() {
            hold(&next.stage, true)
        }
        desk.window.orderFrontRegardless();
        drop(old);
        run_reels(desks);
    });
}

fn fade_in(layer: &CALayer, old: Option<Retained<CALayer>>, fade: f64) {
    let seconds = if old.is_some() { fade } else { FIRST_FADE };
    let finish = RcBlock::new(move || {
        if let Some(layer) = &old {
            layer.removeFromSuperlayer()
        }
    });
    CATransaction::begin();
    unsafe { CATransaction::setCompletionBlock(Some(&finish)) };
    let appear = CABasicAnimation::animationWithKeyPath(Some(ns_string!("opacity")));
    unsafe { appear.setFromValue(Some(&NSNumber::new_f64(0.0))) };
    appear.setDuration(seconds);
    layer.addAnimation_forKey(&appear, None);
    CATransaction::commit();
}

fn put_in_place(desk: &Desk, frame: CGRect) {
    if desk.window.frame() != frame {
        desk.window.setFrame_display(frame, true);
    }
}

pub fn stay_in_place() {
    let screens = screens();
    DESKS.with_borrow(|desks| {
        for (id, screen) in &screens {
            if let Some(desk) = desks.get(id) {
                put_in_place(desk, screen.frame());
            }
        }
    });
}

#[cfg(debug_assertions)]
pub fn knock_out_of_place() {
    DESKS.with_borrow(|desks| {
        for desk in desks.values() {
            desk.window.setFrame_display(CGRect::new(CGPoint::ZERO, desk.size), true);
        }
    });
}

fn reel_for(desks: &Desks, clip: &Clip) -> Option<Rc<Reel>> {
    let same = |c: &Clip| c.file == clip.file && c.start == clip.start && c.end == clip.end && c.speed == clip.speed;
    desks.values().filter_map(|d| d.surface.as_ref()).find(|s| same(&s.clip)).and_then(|s| s.reel.clone())
}

fn run_reels(desks: &Desks) {
    let reels = |awake: bool| {
        desks.values().filter(move |d| d.resting != awake).filter_map(|d| d.surface.as_ref()?.reel.as_ref())
    };
    for reel in reels(false) {
        if !reels(true).any(|r| Rc::ptr_eq(r, reel)) {
            unsafe { reel.player.pause() }
        }
    }
    for reel in reels(true) {
        unsafe {
            if reel.player.rate() == 0.0 {
                reel.player.playImmediatelyAtRate(reel.speed)
            }
        }
    }
}

pub fn rest(display: &str, resting: bool) {
    DESKS.with_borrow_mut(|desks| {
        let Some(desk) = desks.get_mut(display) else { return };
        if desk.resting == resting {
            return;
        }
        desk.resting = resting;
        if let Some(Surface { stage, reel: None, .. }) = &desk.surface {
            hold(stage, resting)
        }
        run_reels(desks);
    });
}

pub fn hear(displays: &[&str], volume: f32) {
    DESKS.with_borrow(|desks| {
        let reel = |desk: &Desk| desk.surface.as_ref().and_then(|s| s.reel.clone());
        let speaker = displays.iter().filter_map(|id| reel(desks.get(*id)?)).find(|r| volume > 0.0 && r.has_sound);
        for reel in desks.values().filter_map(reel) {
            let is_speaker = speaker.as_ref().is_some_and(|s| Rc::ptr_eq(s, &reel));
            unsafe {
                if is_speaker {
                    reel.player.setVolume(volume);
                }
                if reel.player.isMuted() == is_speaker {
                    reel.player.setMuted(!is_speaker);
                }
            }
        }
        #[cfg(debug_assertions)]
        tell_state(desks);
    });
}

#[cfg(debug_assertions)]
fn tell_state(desks: &Desks) {
    let mut all: Vec<String> = desks
        .iter()
        .filter_map(|(id, desk)| {
            let reel = desk.surface.as_ref()?.reel.as_ref()?;
            let (rate, muted, volume) = unsafe { (reel.player.rate(), reel.player.isMuted(), reel.player.volume()) };
            let sound = if muted { 0.0 } else { volume };
            let video = Rc::as_ptr(reel) as usize & 0xffff;
            Some(format!("{} video {video:x} rate {rate} sound {sound}", &id[..4]))
        })
        .collect();
    all.sort();
    eprintln!("{}", all.join(" | "));
}

pub fn keep_only(displays: &[Display]) {
    DESKS.with_borrow_mut(|desks| {
        desks.retain(|id, desk| {
            let stays = displays.iter().any(|d| d.id == *id);
            if !stays {
                desk.window.close();
            }
            stays
        });
        run_reels(desks);
    });
}
