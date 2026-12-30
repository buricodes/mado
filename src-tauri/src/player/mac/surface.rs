use super::{
    movement,
    path::path_string,
    video::{Reel, open_reel},
};
use crate::player::Clip;
use objc2::{AnyThread, rc::Retained};
use objc2_app_kit::NSImage;
use objc2_av_foundation::{AVLayerVideoGravityResizeAspectFill, AVPlayerLayer};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_quartz_core::*;
use std::rc::Rc;

pub(super) struct Surface {
    pub(super) layer: Retained<CALayer>,
    pub(super) stage: Retained<CALayer>,
    pub(super) pictures: Vec<Retained<CALayer>>,
    pub(super) shape: (f64, f64),
    pub(super) reel: Option<Rc<Reel>>,
    pub(super) clip: Clip,
}

pub(super) fn surface(clip: &Clip, size: CGSize, shared: Option<Rc<Reel>>) -> Surface {
    let whole = CGRect::new(CGPoint::new(0.0, 0.0), size);
    let (layer, stage, picture) = (CALayer::new(), CALayer::new(), CALayer::new());
    layer.setFrame(whole);
    layer.setMasksToBounds(true);
    picture.setContentsGravity(unsafe { kCAGravityResizeAspectFill });
    let mut shape = (size.width, size.height);
    if let Some(image) = NSImage::initWithContentsOfFile(NSImage::alloc(), &path_string(&clip.still)) {
        if image.size().width > 0.0 && image.size().height > 0.0 {
            shape = (image.size().width, image.size().height);
        }
        unsafe { picture.setContents(Some(&image)) }
    }
    stage.setFrame(whole);
    stage.addSublayer(&picture);
    layer.addSublayer(&stage);
    let mut made = Surface { layer, stage, pictures: vec![picture.clone()], shape, reel: None, clip: clip.clone() };
    if !clip.is_video {
        put_pictures_in_place(&made, size);
        movement::add(&made.stage, &picture, clip.movement, size);
        return made;
    }
    let reel = shared.unwrap_or_else(|| Rc::new(open_reel(clip)));
    let video = unsafe { AVPlayerLayer::playerLayerWithPlayer(Some(&reel.player)) };
    unsafe { video.setVideoGravity(AVLayerVideoGravityResizeAspectFill.unwrap()) };
    made.stage.addSublayer(&video);
    made.pictures.push(video.into_super());
    put_pictures_in_place(&made, size);
    made.reel = Some(reel);
    made
}

pub(super) fn put_pictures_in_place(surface: &Surface, size: CGSize) {
    let at = surface.clip.place.frame(surface.shape, (size.width, size.height));
    CATransaction::begin();
    CATransaction::setDisableActions(true);
    for picture in &surface.pictures {
        picture.setFrame(CGRect::new(CGPoint::new(at.x, size.height - at.y - at.h), CGSize::new(at.w, at.h)));
    }
    CATransaction::commit();
}

pub(super) fn hold(layer: &CALayer, still: bool) {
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
