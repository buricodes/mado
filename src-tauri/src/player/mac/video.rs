use super::{main_thread, path::url};
use crate::player::Clip;
use objc2::rc::Retained;
use objc2_av_foundation::*;
use objc2_core_media::{CMTime, CMTimeRange};
use objc2_foundation::NSArray;
use std::path::Path;

pub(super) struct Reel {
    pub(super) player: Retained<AVQueuePlayer>,
    pub(super) _looper: Retained<AVPlayerLooper>,
    pub(super) has_sound: bool,
    pub(super) speed: f32,
}

impl Drop for Reel {
    fn drop(&mut self) {
        unsafe { self.player.pause() }
    }
}

pub(super) fn open_reel(clip: &Clip) -> Reel {
    let mtm = main_thread();
    unsafe {
        let item = AVPlayerItem::playerItemWithURL(&url(&clip.file), mtm);
        let player = AVQueuePlayer::queuePlayerWithItems(&NSArray::new(), mtm);
        player.setMuted(true);
        player.setPreventsDisplaySleepDuringVideoPlayback(false);
        player.setAllowsExternalPlayback(false);
        let end = clip.end.min(length(&clip.file));
        let looper = if end - clip.start > 0.1 {
            let range = CMTimeRange {
                start: CMTime::with_seconds(clip.start, 600),
                duration: CMTime::with_seconds(end - clip.start, 600),
            };
            AVPlayerLooper::playerLooperWithPlayer_templateItem_timeRange(&player, &item, range)
        } else {
            AVPlayerLooper::playerLooperWithPlayer_templateItem(&player, &item)
        };
        Reel { player, _looper: looper, has_sound: has(&clip.file, AVMediaTypeAudio.unwrap()), speed: clip.speed }
    }
}

#[allow(deprecated)]
pub fn can_play(path: &Path) -> bool {
    unsafe {
        let asset = AVURLAsset::URLAssetWithURL_options(&url(path), None);
        asset.isPlayable() && has(path, AVMediaTypeVideo.unwrap())
    }
}

#[allow(deprecated)]
fn has(path: &Path, track: &AVMediaType) -> bool {
    unsafe { !AVURLAsset::URLAssetWithURL_options(&url(path), None).tracksWithMediaType(track).is_empty() }
}

#[allow(deprecated)]
fn length(path: &Path) -> f64 {
    let seconds = unsafe { AVURLAsset::URLAssetWithURL_options(&url(path), None).duration().seconds() };
    if seconds.is_finite() { seconds } else { 0.0 }
}
