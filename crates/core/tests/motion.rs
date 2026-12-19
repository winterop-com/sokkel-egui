//! Motion as `install` wears it: `Motion::Off` holds every part still, `Motion::On` never does, and
//! `Motion::System` follows the system's reduced-motion setting, read where egui's animation time
//! is set, so a change in it is worn at the next install.

use egui::Context;
use sokkel_egui::{Appearance, Motion, install, set_system_reduced_motion, system_reduced_motion};

/// egui's animation time once `motion` is installed with the system taken to ask `system_reduced`.
fn animation_time(ctx: &Context, motion: Motion, system_reduced: bool) -> f32 {
    set_system_reduced_motion(ctx, Some(system_reduced));
    install(
        ctx,
        &Appearance {
            motion,
            ..Default::default()
        },
    );
    ctx.global_style().animation_time
}

#[test]
fn system_motion_holds_still_when_the_system_asks_for_less() {
    let ctx = Context::default();
    assert!(animation_time(&ctx, Motion::System, false) > 0.0);
    assert_eq!(
        animation_time(&ctx, Motion::System, true),
        0.0,
        "worn at the next install"
    );
    assert!(animation_time(&ctx, Motion::System, false) > 0.0, "and back");
}

#[test]
fn off_and_on_are_the_app_s_whatever_the_system_asks() {
    let ctx = Context::default();
    assert_eq!(animation_time(&ctx, Motion::Off, false), 0.0);
    assert_eq!(animation_time(&ctx, Motion::Off, true), 0.0);
    assert!(animation_time(&ctx, Motion::On, true) > 0.0);
    assert!(animation_time(&ctx, Motion::On, false) > 0.0);
}

#[test]
fn a_pinned_setting_is_what_the_app_reads_back() {
    let ctx = Context::default();
    set_system_reduced_motion(&ctx, Some(true));
    assert!(system_reduced_motion(&ctx));
    set_system_reduced_motion(&ctx, Some(false));
    assert!(!system_reduced_motion(&ctx));
}
