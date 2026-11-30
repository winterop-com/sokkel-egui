//! A live feed in the player: once it runs its controls stay up with Live where the position
//! would be, the skips, play and the speed left out, and a press on its picture does not pause it.

use egui::{Event, PointerButton, pos2};
use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{Appearance, VideoPlayer, install};

#[derive(Default)]
struct Feed {
    live: bool,
    playing: Option<bool>,
}

fn feed(live: bool) -> Harness<'static, Feed> {
    let appearance = Appearance::default();
    let mut harness = Harness::builder().with_size([528.0, 318.0]).build_ui_state(
        move |ui, feed: &mut Feed| {
            install(ui.ctx(), &appearance);
            egui::Frame::NONE.inner_margin(24).show(ui, |ui| {
                ui.set_width(480.0);
                let shown = VideoPlayer::new("feed")
                    .title("Harbor gate")
                    .live(feed.live)
                    .position(4.0, 12.0)
                    .playing(true)
                    .started(true)
                    .show(ui);
                if shown.playing.is_some() {
                    feed.playing = shown.playing;
                }
            });
        },
        Feed { live, playing: None },
    );
    harness.run_steps(3);
    harness
}

fn press_picture(harness: &mut Harness<'static, Feed>) {
    let at = pos2(120.0, 90.0);
    harness.event(Event::PointerMoved(at));
    harness.step();
    for pressed in [true, false] {
        harness.event(Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        });
        harness.step();
    }
    harness.run_steps(2);
}

#[test]
fn a_live_feed_keeps_its_controls_up_and_says_live() {
    let harness = feed(true);
    assert!(harness.query_by_label("Live").is_some());
    assert!(harness.query_by_label("Seek").is_none());
    assert!(harness.query_by_label("Pause").is_none());
    assert!(harness.query_by_label("Mute").is_some() || harness.query_by_label("Unmute").is_some());
}

#[test]
fn a_press_on_a_live_picture_does_not_pause_it() {
    let mut harness = feed(true);
    press_picture(&mut harness);
    assert_eq!(harness.state().playing, None);
    let mut harness = feed(false);
    press_picture(&mut harness);
    assert_eq!(harness.state().playing, Some(false));
}
