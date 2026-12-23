//! A pet's window on macOS: a panel, which takes a click without making
//! Koharu the active app, on every space but a full-screen app's.
//!
//! macOS lets a click through a window or not as a whole, so the panel takes
//! the mouse only while the pointer is on the picture. It's AppKit's, so the
//! main thread shows each picture, and sees where the pointer is as it does.

use std::{
    mem::take,
    ptr::{NonNull, null},
    sync::Arc,
};

use anyhow::Result;
use block2::RcBlock;
use dispatch2::{DispatchQueue, MainThreadBound, run_on_main};
use koharu_pets::Picture;
use kurbo::{Point, Rect};
use objc2::{MainThreadMarker, MainThreadOnly as _, rc::Retained, runtime::AnyObject};
use objc2_app_kit::{
    NSBackingStoreType, NSColor, NSEvent, NSEventMask, NSEventType, NSFloatingWindowLevel, NSPanel,
    NSScreen, NSWindowCollectionBehavior, NSWindowStyleMask,
};
use objc2_core_foundation::{CFData, CFRetained};
use objc2_core_graphics::{
    CGBitmapInfo, CGColorRenderingIntent, CGColorSpace, CGDataProvider, CGImage, CGImageAlphaInfo,
    CGImageByteOrderInfo, kCGColorSpaceSRGB,
};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};
use objc2_quartz_core::{CALayer, CATransaction};
use parking_lot::Mutex;

use super::Input;

/// The desktop's pixels to a point, on every screen. macOS places screens by
/// points, so their own pixels don't line up from one to the next; it scales
/// her down on one that has fewer.
pub const SCALE: f64 = 2.0;

pub struct Surface {
    panel: Arc<MainThreadBound<Panel>>,
    heard: Arc<Mutex<Input>>,
}

struct Panel {
    window: Retained<NSPanel>,
    layer: Retained<CALayer>,
    /// Hears the clicks on the window until it's removed.
    monitor: Option<Retained<AnyObject>>,
}

impl Surface {
    /// A window that stays hidden until the first picture.
    pub fn open() -> Result<Self> {
        let heard = Arc::<Mutex<Input>>::default();
        let panel = run_on_main(|mtm| {
            let panel = Panel::new(Arc::clone(&heard), mtm);
            Arc::new(MainThreadBound::new(panel, mtm))
        });
        Ok(Self { panel, heard })
    }

    pub fn input(&mut self) -> Input {
        let mut heard = self.heard.lock();
        Input {
            pointer: heard.pointer,
            presses: take(&mut heard.presses),
        }
    }

    /// macOS leaves her off a full-screen app's space itself.
    pub fn covered(&mut self) -> bool {
        false
    }

    /// Has the main thread show `picture` where it goes.
    pub fn present(&mut self, picture: Picture) -> Result<()> {
        // The main thread is busy, and still has the last one.
        if Arc::strong_count(&self.panel) > 1 {
            return Ok(());
        }
        let (panel, heard) = (Arc::clone(&self.panel), Arc::clone(&self.heard));
        DispatchQueue::main().exec_async(move || {
            if let Some(mtm) = MainThreadMarker::new() {
                heard.lock().pointer = panel.get(mtm).show(&picture, mtm);
            }
        });
        Ok(())
    }
}

impl Panel {
    fn new(heard: Arc<Mutex<Input>>, mtm: MainThreadMarker) -> Self {
        let window = NSPanel::initWithContentRect_styleMask_backing_defer(
            NSPanel::alloc(mtm),
            NSRect::ZERO,
            NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel,
            NSBackingStoreType::Buffered,
            false,
        );
        // SAFETY: `window` keeps it past its closing.
        unsafe { window.setReleasedWhenClosed(false) };
        window.setTitle(&NSString::from_str("Koharu pet"));
        window.setLevel(NSFloatingWindowLevel);
        window.setHidesOnDeactivate(false);
        window.setCollectionBehavior(
            NSWindowCollectionBehavior::CanJoinAllSpaces
                | NSWindowCollectionBehavior::Stationary
                | NSWindowCollectionBehavior::IgnoresCycle,
        );
        window.setOpaque(false);
        window.setHasShadow(false);
        window.setBackgroundColor(Some(&NSColor::clearColor()));
        window.setIgnoresMouseEvents(true);
        let layer = CALayer::new();
        if let Some(view) = window.contentView() {
            view.setWantsLayer(true);
            if let Some(root) = view.layer() {
                root.addSublayer(&layer);
            }
        }

        let number = window.windowNumber();
        let handler = RcBlock::new(move |event: NonNull<NSEvent>| -> *mut NSEvent {
            // SAFETY: AppKit hands a monitor a live event.
            let click = unsafe { event.as_ref() };
            if click.windowNumber() == number {
                let down = click.r#type() == NSEventType::LeftMouseDown;
                heard.lock().presses.push(down);
            }
            event.as_ptr()
        });
        // SAFETY: the handler returns the event it was given.
        let monitor = unsafe {
            NSEvent::addLocalMonitorForEventsMatchingMask_handler(
                NSEventMask::LeftMouseDown | NSEventMask::LeftMouseUp,
                &handler,
            )
        };
        Self {
            window,
            layer,
            monitor,
        }
    }

    /// Shows `picture` where it goes, moved and drawn in one step, and
    /// answers where the pointer is.
    fn show(&self, picture: &Picture, mtm: MainThreadMarker) -> Option<Point> {
        let (frame, covered) = (picture.frame, picture.covered);
        // AppKit counts up from the first screen's bottom.
        let top = NSScreen::screens(mtm).firstObject()?.frame().size.height;
        let points = |rect: Rect, top: f64| {
            NSRect::new(
                NSPoint::new(rect.x0 / SCALE, top - rect.y1 / SCALE),
                NSSize::new(rect.width() / SCALE, rect.height() / SCALE),
            )
        };
        let image = image(picture);
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        self.window.setFrame_display(points(frame, top), false);
        self.layer.setFrame(points(covered, frame.height() / SCALE));
        // SAFETY: a layer's contents may be a `CGImage`.
        unsafe { self.layer.setContents(image.as_deref().map(AsRef::as_ref)) };
        CATransaction::commit();
        if !self.window.isVisible() {
            self.window.orderFrontRegardless();
        }

        let at = NSEvent::mouseLocation();
        let pointer = Point::new(at.x * SCALE, (top - at.y) * SCALE);
        // A press keeps to the window it began on, or off it.
        if NSEvent::pressedMouseButtons() & 1 == 0 {
            let on = pointer - frame.origin().to_vec2();
            let alpha = covered.contains(on).then(|| {
                let on = (on - covered.origin()).floor();
                let pixel = on.y as usize * covered.width() as usize + on.x as usize;
                picture.pixels.get(pixel * 4 + 3).copied()
            });
            self.window
                .setIgnoresMouseEvents(alpha.flatten().unwrap_or(0) == 0);
        }
        Some(pointer)
    }
}

impl Drop for Panel {
    fn drop(&mut self) {
        if let Some(monitor) = &self.monitor {
            // SAFETY: it's the monitor AppKit gave, removed once.
            unsafe { NSEvent::removeMonitor(monitor) };
        }
        self.window.close();
    }
}

/// The part of `picture` she covers, as Core Animation takes it.
fn image(picture: &Picture) -> Option<CFRetained<CGImage>> {
    let size = picture.covered.size();
    let (width, height) = (size.width as usize, size.height as usize);
    let provider = CGDataProvider::with_cf_data(Some(&CFData::from_bytes(&picture.pixels)))?;
    // SAFETY: a constant of Core Graphics'.
    let space = CGColorSpace::with_name(Some(unsafe { kCGColorSpaceSRGB }))?;
    // SAFETY: the provider holds `height` rows of `width` pixels, blue first
    // in memory, and no decoding array is given.
    unsafe {
        CGImage::new(
            width,
            height,
            8,
            32,
            width * 4,
            Some(&space),
            CGBitmapInfo(
                CGImageAlphaInfo::PremultipliedFirst.0 | CGImageByteOrderInfo::Order32Little.0,
            ),
            Some(&provider),
            null(),
            false,
            CGColorRenderingIntent::RenderingIntentDefault,
        )
    }
}
