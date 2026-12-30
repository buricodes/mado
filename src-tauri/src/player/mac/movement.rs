use crate::library::Movement;
use objc2::{rc::Retained, runtime::AnyObject};
use objc2_core_foundation::{CFRetained, CGPoint, CGRect, CGSize};
use objc2_core_graphics::*;
use objc2_foundation::{NSArray, NSNumber, ns_string};
use objc2_quartz_core::*;

pub(super) fn add(stage: &CALayer, picture: &CALayer, movement: Movement, size: CGSize) {
    match movement {
        Movement::Still => {}
        Movement::Drift => drift(picture),
        _ => stage.addSublayer(&weather(movement, size)),
    }
}

fn drift(picture: &CALayer) {
    let drift = CABasicAnimation::animationWithKeyPath(Some(ns_string!("transform.scale")));
    unsafe {
        drift.setFromValue(Some(&NSNumber::new_f64(1.0)));
        drift.setToValue(Some(&NSNumber::new_f64(1.07)));
    }
    drift.setDuration(26.0);
    drift.setAutoreverses(true);
    drift.setRepeatCount(f32::INFINITY);
    drift.setTimingFunction(Some(&CAMediaTimingFunction::functionWithName(unsafe {
        kCAMediaTimingFunctionEaseInEaseOut
    })));
    picture.addAnimation_forKey(&drift, None);
}

fn particles(movement: Movement, size: CGSize) -> (Retained<CAEmitterCell>, CGPoint, CGSize) {
    let area = size.width * size.height / (1920.0 * 1080.0);
    let cell = CAEmitterCell::new();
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
        Movement::Snow => {
            set(16.0, size.height / 45.0, 60.0, 0.5, 0.85);
            cell.setEmissionLongitude(down);
            cell.setEmissionRange(0.5);
            (14.0, 14.0, above)
        }
        Movement::Rain => {
            set(170.0, size.height / 700.0, 1000.0, 0.8, 0.3);
            cell.setEmissionLongitude(down);
            (1.6, 34.0, above)
        }
        Movement::Stars => {
            set(14.0, 5.0, 0.0, 0.35, 0.0);
            cell.setAlphaSpeed(0.4);
            (8.0, 8.0, all_over)
        }
        _ => {
            set(0.5, 24.0, 16.0, 1.6, 0.0);
            cell.setAlphaSpeed(0.012);
            (
                700.0,
                420.0,
                (CGPoint::new(size.width / 2.0, size.height * 0.3), CGSize::new(size.width, size.height * 0.3)),
            )
        }
    };
    unsafe { cell.setContents(dot(width, height).as_deref().map(|i| &*(i as *const CGImage as *const AnyObject))) };
    (cell, place, spread)
}

fn weather(movement: Movement, size: CGSize) -> Retained<CAEmitterLayer> {
    let (cell, place, spread) = particles(movement, size);
    let emitter = CAEmitterLayer::new();
    emitter.setFrame(CGRect::new(CGPoint::new(0.0, 0.0), size));
    emitter.setEmitterPosition(place);
    emitter.setEmitterSize(spread);
    emitter.setEmitterShape(unsafe { kCAEmitterLayerRectangle });
    emitter.setEmitterCells(Some(&NSArray::from_retained_slice(&[cell])));
    emitter.setBeginTime(CACurrentMediaTime() - 30.0);
    emitter
}

fn dot(width: f64, height: f64) -> Option<CFRetained<CGImage>> {
    unsafe {
        let space = CGColorSpace::new_device_rgb()?;
        let context = CGBitmapContextCreate(
            std::ptr::null_mut(),
            width.ceil() as usize,
            height.ceil() as usize,
            8,
            0,
            Some(&space),
            CGImageAlphaInfo::PremultipliedLast.0,
        )?;
        let colours: [f64; 8] = [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.0];
        let gradient = CGGradient::with_color_components(Some(&space), colours.as_ptr(), std::ptr::null(), 2)?;
        CGContext::scale_ctm(Some(&context), width / 2.0, height / 2.0);
        let middle = CGPoint::new(1.0, 1.0);
        CGContext::draw_radial_gradient(
            Some(&context),
            Some(&gradient),
            middle,
            0.0,
            middle,
            1.0,
            CGGradientDrawingOptions(0),
        );
        CGBitmapContextCreateImage(Some(&context))
    }
}
