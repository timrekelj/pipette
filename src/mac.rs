//! macOS glue: the system color sampler (magnifier) and the Open at Login item.
//!
//! Everything here must run on the main thread; Rune's UI thread is the main thread on macOS.

use std::cell::RefCell;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2_app_kit::{NSColor, NSColorSampler, NSColorSpace};
use objc2_foundation::MainThreadMarker;
use objc2_service_management::{SMAppService, SMAppServiceStatus};

use crate::color::Rgb;

thread_local! {
    /// The sampler of the session in progress. AppKit retains it too ("retained until the
    /// session completes"), this just makes a second shortcut press ignorable.
    static ACTIVE: RefCell<Option<Retained<NSColorSampler>>> = const { RefCell::new(None) };
}

/// Shows the system magnifying loupe. `done` runs on the main thread with the clicked color, or
/// `None` when the user pressed Esc. Needs no Screen Recording permission. Does nothing while a
/// session is already open or off the main thread.
pub fn sample_color(done: impl Fn(Option<Rgb>) + 'static) {
    if MainThreadMarker::new().is_none() {
        eprintln!("pipette: color sampler must start on the main thread");
        return;
    }
    if ACTIVE.with_borrow(Option::is_some) {
        return;
    }
    let sampler = NSColorSampler::new();
    let handler = RcBlock::new(move |color: *mut NSColor| {
        ACTIVE.with_borrow_mut(|active| *active = None);
        // SAFETY: AppKit passes either null (cancelled) or a valid NSColor that outlives the call.
        let picked = unsafe { color.as_ref() }.and_then(srgb);
        done(picked);
    });
    ACTIVE.with_borrow_mut(|active| *active = Some(sampler.clone()));
    // SAFETY: called on the main thread (checked above) with a block that matches the
    // `void (^)(NSColor * _Nullable)` signature; AppKit copies the block.
    unsafe { sampler.showSamplerWithSelectionHandler(&handler) };
}

fn srgb(color: &NSColor) -> Option<Rgb> {
    let color = color.colorUsingColorSpace(&NSColorSpace::sRGBColorSpace())?;
    Some(Rgb::from_unit(
        color.redComponent(),
        color.greenComponent(),
        color.blueComponent(),
    ))
}

/// Whether the app is registered to open at login.
pub fn login_enabled() -> bool {
    // SAFETY: plain message sends to the shared main-app service object.
    unsafe { SMAppService::mainAppService().status() == SMAppServiceStatus::Enabled }
}

/// Registers or unregisters the app as a login item. Only works from the `.app` bundle; a
/// failure is logged and otherwise ignored.
pub fn set_login_enabled(enabled: bool) {
    // SAFETY: plain message sends to the shared main-app service object.
    let result = unsafe {
        let service = SMAppService::mainAppService();
        if enabled {
            service.registerAndReturnError()
        } else {
            service.unregisterAndReturnError()
        }
    };
    if let Err(err) = result {
        eprintln!(
            "pipette: could not {} login item: {err}",
            if enabled { "register" } else { "unregister" }
        );
    }
}
