//! The system's reduced-motion setting, which egui and winit do not report: read here for
//! `Motion::System`, where [`crate::install`] sets egui's animation time, so every part that holds
//! still with motion off holds still when the system asks for less motion too.
//!
//! - macOS: `NSWorkspace`'s `accessibilityDisplayShouldReduceMotion`.
//! - Windows: the client area animation setting (`SPI_GETCLIENTAREAANIMATION`), off asking for less.
//! - Linux: GNOME's `org.gnome.desktop.interface enable-animations`, through `gsettings`; where it
//!   cannot be read (another desktop, no `gsettings`) the system is taken to ask for nothing.
//! - The browser (wasm): the `prefers-reduced-motion: reduce` media query.
//!
//! It is read once when first installed and again at most every [`REREAD_SECONDS`] after, never on
//! every frame; [`refresh_system_motion`] reads it at the next install, and
//! [`set_system_reduced_motion`] pins it, for a test or an app that reads the setting itself.

use egui::{Context, Id};

use crate::tokens::Motion;

/// How long a reading of the system's setting stands before the next install reads it again.
pub const REREAD_SECONDS: f64 = 5.0;

/// What was read of the system, when, and what a test or the app pinned in its place.
#[derive(Clone, Copy, Debug, Default)]
struct SystemMotion {
    reduced: bool,
    read_at: Option<f64>,
    pinned: Option<bool>,
}

fn system_motion_id() -> Id {
    Id::unique("sokkel-egui/system-motion")
}

/// Takes the system to ask for less motion (`Some(true)`) or not (`Some(false)`) in place of
/// reading it, as a test does to draw the same whatever the machine's setting; `None` reads the
/// system again at the next [`crate::install`].
pub fn set_system_reduced_motion(ctx: &Context, reduced: Option<bool>) {
    ctx.data_mut(|d| {
        let kept = d.get_temp_mut_or_default::<SystemMotion>(system_motion_id());
        kept.pinned = reduced;
        if reduced.is_none() {
            kept.read_at = None;
        }
    });
}

/// Reads the system's setting again at the next [`crate::install`] rather than when the last
/// reading has stood [`REREAD_SECONDS`]; for an app told the setting changed.
pub fn refresh_system_motion(ctx: &Context) {
    ctx.data_mut(|d| d.get_temp_mut_or_default::<SystemMotion>(system_motion_id()).read_at = None);
}

/// Whether the system asks for less motion, as last read (or pinned); reads it when it never was.
pub fn system_reduced_motion(ctx: &Context) -> bool {
    let now = ctx.input(|i| i.time);
    let mut kept = ctx
        .data(|d| d.get_temp::<SystemMotion>(system_motion_id()))
        .unwrap_or_default();
    if let Some(pinned) = kept.pinned {
        return pinned;
    }
    let stale = kept.read_at.is_none_or(|at| now < at || now - at >= REREAD_SECONDS);
    if stale {
        kept.reduced = read_system().unwrap_or(false);
        kept.read_at = Some(now);
        ctx.data_mut(|d| d.insert_temp(system_motion_id(), kept));
    }
    kept.reduced
}

/// Whether parts hold still: always with `Motion::Off`, never with `Motion::On`, and with
/// `Motion::System` when the system asks for less motion.
pub fn motion_still(motion: Motion, system_reduced: bool) -> bool {
    match motion {
        Motion::Off => true,
        Motion::On => false,
        Motion::System => system_reduced,
    }
}

#[cfg(target_os = "macos")]
fn read_system() -> Option<bool> {
    Some(objc2_app_kit::NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion())
}

#[cfg(windows)]
fn read_system() -> Option<bool> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{SPI_GETCLIENTAREAANIMATION, SystemParametersInfoW};
    let mut animates: windows_sys::core::BOOL = 1;
    // SAFETY: SPI_GETCLIENTAREAANIMATION writes one BOOL through `pvparam`, which points at one.
    let read = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            (&mut animates as *mut windows_sys::core::BOOL).cast(),
            0,
        )
    };
    (read != 0).then_some(animates == 0)
}

#[cfg(target_os = "linux")]
fn read_system() -> Option<bool> {
    let out = std::process::Command::new("gsettings")
        .args(["get", "org.gnome.desktop.interface", "enable-animations"])
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    match String::from_utf8_lossy(&out.stdout).trim() {
        "false" => Some(true),
        "true" => Some(false),
        _ => None,
    }
}

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
fn read_system() -> Option<bool> {
    let query = web_sys::window()?
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()??;
    Some(query.matches())
}

#[cfg(not(any(
    target_os = "macos",
    windows,
    target_os = "linux",
    all(target_arch = "wasm32", target_os = "unknown")
)))]
fn read_system() -> Option<bool> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn off_always_holds_still_on_never_and_system_as_the_system_asks() {
        assert!(motion_still(Motion::Off, false));
        assert!(motion_still(Motion::Off, true));
        assert!(!motion_still(Motion::On, false));
        assert!(!motion_still(Motion::On, true));
        assert!(!motion_still(Motion::System, false));
        assert!(motion_still(Motion::System, true));
    }

    #[test]
    fn a_pinned_setting_stands_in_for_the_system_until_unpinned() {
        let ctx = Context::default();
        set_system_reduced_motion(&ctx, Some(true));
        assert!(system_reduced_motion(&ctx));
        set_system_reduced_motion(&ctx, Some(false));
        assert!(!system_reduced_motion(&ctx));
        set_system_reduced_motion(&ctx, None);
        let kept = ctx.data(|d| d.get_temp::<SystemMotion>(system_motion_id())).unwrap();
        assert!(
            kept.pinned.is_none() && kept.read_at.is_none(),
            "unpinned, read again next"
        );
    }

    #[test]
    fn the_system_is_read_once_and_again_after_its_period_or_a_refresh() {
        let ctx = Context::default();
        let read_at = |ctx: &Context| ctx.data(|d| d.get_temp::<SystemMotion>(system_motion_id())?.read_at);
        let _ = system_reduced_motion(&ctx);
        assert_eq!(read_at(&ctx), Some(0.0), "read on first asking");
        // a reading at a time that has not come stands until the period has passed
        ctx.data_mut(|d| d.get_temp_mut_or_default::<SystemMotion>(system_motion_id()).read_at = Some(-1.0));
        let _ = system_reduced_motion(&ctx);
        assert_eq!(read_at(&ctx), Some(-1.0), "a fresh reading stands");
        ctx.data_mut(|d| d.get_temp_mut_or_default::<SystemMotion>(system_motion_id()).read_at = Some(-REREAD_SECONDS));
        let _ = system_reduced_motion(&ctx);
        assert_eq!(read_at(&ctx), Some(0.0), "read again once the period has passed");
        refresh_system_motion(&ctx);
        assert_eq!(read_at(&ctx), None);
        let _ = system_reduced_motion(&ctx);
        assert_eq!(read_at(&ctx), Some(0.0), "read again after a refresh");
    }
}
