//! The playback timeline: live, Play and Step forward shut and the readout saying Live; a step
//! back, the keys on the playhead (a step, a tick with Shift, ten steps, Home and End), a press on
//! the axis and one near the live edge; the Live button; playing on to the live edge; the words.

use std::sync::{Arc, Mutex};

use egui::accesskit::Role;
use egui::{Key, Modifiers};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use sokkel_egui::{PlaybackTimeline, PlaybackTimelineWords, Zone, install, playback_readout};

const MINUTE: i64 = 60_000;
const HOUR: i64 = 60 * MINUTE;
/// 2026-11-20T14:30:00Z.
const NOW: i64 = 1_795_185_000_000;
const FROM: i64 = NOW - 6 * HOUR;

struct Held {
    value: Option<i64>,
    heard: Vec<Option<i64>>,
}

fn harness(start: Option<i64>, words: PlaybackTimelineWords) -> (Harness<'static, ()>, Arc<Mutex<Held>>) {
    let held = Arc::new(Mutex::new(Held {
        value: start,
        heard: Vec::new(),
    }));
    let inside = held.clone();
    let activity: Vec<f64> = (0..36).map(|i| (i % 7) as f64).collect();
    let mut harness = Harness::builder().with_size([800.0, 200.0]).build_ui(move |ui| {
        install(ui.ctx(), &Default::default());
        let value = inside.lock().unwrap().value;
        let out = PlaybackTimeline::new("watch", (FROM, NOW), value)
            .label("Harbor watch")
            .activity(&activity)
            .words(words.clone())
            .show(ui);
        if let Some(next) = out.value {
            let mut held = inside.lock().unwrap();
            held.value = next;
            held.heard.push(next);
        }
    });
    harness.run_steps(3);
    (harness, held)
}

fn value(held: &Arc<Mutex<Held>>) -> Option<i64> {
    held.lock().unwrap().value
}

fn focus_playhead(harness: &mut Harness<'static, ()>) {
    for _ in 0..8 {
        harness.key_press(Key::Tab);
        harness.run_steps(1);
        if harness.get_by_label("Harbor watch").accesskit_node().is_focused() {
            return;
        }
    }
    panic!("Tab never reached the playhead");
}

#[test]
fn live_shuts_play_and_step_forward_and_the_readout_says_live() {
    let (harness, _) = harness(None, Default::default());
    assert!(harness.get_by_label("Play").accesskit_node().is_disabled());
    assert!(harness.get_by_label("Step forward").accesskit_node().is_disabled());
    assert!(!harness.get_by_label("Step back").accesskit_node().is_disabled());
    harness.get_by_role_and_label(Role::Label, "Live");
    let head = harness.get_by_role_and_label(Role::Slider, "Harbor watch");
    assert_eq!(head.accesskit_node().value().as_deref(), Some("Live"));
}

#[test]
fn a_step_back_from_live_plays_back_and_the_readout_says_the_time() {
    let (mut harness, held) = harness(None, Default::default());
    harness.get_by_label("Step back").click();
    harness.run_steps(3);
    assert_eq!(value(&held), Some(NOW - MINUTE));
    harness.get_by_role_and_label(Role::Label, &playback_readout(NOW - MINUTE, 0));
    assert!(!harness.get_by_label("Play").accesskit_node().is_disabled());
    harness.get_by_label("Live").click();
    harness.run_steps(3);
    assert_eq!(value(&held), None);
}

#[test]
fn the_playheads_keys_move_a_step_a_tick_ten_steps_and_to_either_end() {
    let (mut harness, held) = harness(Some(NOW - 2 * HOUR), Default::default());
    focus_playhead(&mut harness);
    harness.key_press(Key::ArrowLeft);
    harness.run_steps(2);
    assert_eq!(value(&held), Some(NOW - 2 * HOUR - MINUTE));
    harness.key_press(Key::ArrowUp);
    harness.run_steps(2);
    assert_eq!(value(&held), Some(NOW - 2 * HOUR));
    // six hours over this width ticks every hour
    harness.key_press_modifiers(Modifiers::SHIFT, Key::ArrowLeft);
    harness.run_steps(2);
    assert_eq!(value(&held), Some(NOW - 3 * HOUR));
    harness.key_press(Key::PageUp);
    harness.run_steps(2);
    assert_eq!(value(&held), Some(NOW - 3 * HOUR + 10 * MINUTE));
    harness.key_press(Key::Home);
    harness.run_steps(2);
    assert_eq!(value(&held), Some(FROM));
    harness.key_press(Key::End);
    harness.run_steps(2);
    assert_eq!(value(&held), None);
}

#[test]
fn a_step_on_past_the_live_edge_returns_to_live() {
    let (mut harness, held) = harness(Some(NOW - 30_000), Default::default());
    harness.get_by_label("Step forward").click();
    harness.run_steps(3);
    assert_eq!(value(&held), None);
    assert_eq!(held.lock().unwrap().heard, vec![None]);
}

#[test]
fn a_press_on_the_axis_plays_back_to_its_time_and_one_near_the_live_edge_is_live() {
    let (mut harness, held) = harness(None, Default::default());
    let strip = harness.get_by_label("Harbor watch").rect();
    // the axis spans the box less 13 on either side
    let left = 13.0_f32;
    let right = 800.0 - 13.0;
    let middle = (left + right) / 2.0;
    harness.drag_at(egui::pos2(middle, strip.center().y));
    harness.drop_at(egui::pos2(middle, strip.center().y));
    harness.run_steps(3);
    let at = value(&held).expect("played back");
    assert!((at - (FROM + 3 * HOUR)).abs() < 2 * MINUTE, "{at}");
    harness.drag_at(egui::pos2(right - 4.0, strip.center().y));
    harness.drop_at(egui::pos2(right - 4.0, strip.center().y));
    harness.run_steps(3);
    assert_eq!(value(&held), None);
}

#[test]
fn playing_moves_the_time_on_and_stops_at_the_live_edge() {
    let (mut harness, held) = harness(Some(NOW - 30_000), Default::default());
    harness.get_by_label("Play").click();
    harness.run_steps(2);
    harness.get_by_label("Pause");
    // a frame of a quarter second at 60 times real time is 15 seconds; two reach the edge
    for _ in 0..40 {
        harness.step();
        std::thread::sleep(std::time::Duration::from_millis(20));
        if value(&held).is_none() {
            break;
        }
    }
    assert_eq!(value(&held), None);
    harness.run_steps(2);
    assert!(harness.get_by_label("Play").accesskit_node().is_disabled());
}

#[test]
fn the_words_are_the_apps() {
    let words = PlaybackTimelineWords {
        live: "Direkte".into(),
        go_live: "Tilbake til direkte".into(),
        play: "Spill".into(),
        pause: "Pause".into(),
        step_back: "Steg tilbake".into(),
        step_forward: "Steg frem".into(),
        position: "Tid vist".into(),
        months: [
            "jan.", "feb.", "mar.", "apr.", "mai", "jun.", "jul.", "aug.", "sep.", "okt.", "nov.", "des.",
        ]
        .map(String::from),
        day: "{day}. {month}".into(),
    };
    let (harness, _) = harness(Some(NOW - HOUR), words);
    harness.get_by_label("Steg tilbake");
    harness.get_by_label("Spill");
    harness.get_by_label("Steg frem");
    harness.get_by_role_and_label(Role::Button, "Direkte");
    // the day in the app's words, in its order
    harness.get_by_role_and_label(Role::Label, "20. nov., 13:30:00");
}

/// A zone an hour ahead of UTC until 2026-11-20T12:00:00Z, two after: its clock changes inside
/// the axis.
fn shifting_zone() -> Zone {
    Zone::with_rules("Test/Shift", |at| if at < NOW - 150 * MINUTE { HOUR } else { 2 * HOUR })
}

#[test]
fn the_readout_follows_a_zones_clock_across_a_change_of_its_offset() {
    let held = Arc::new(Mutex::new(Some(NOW - 5 * HOUR)));
    let inside = held.clone();
    let mut harness = Harness::builder().with_size([800.0, 200.0]).build_ui(move |ui| {
        install(ui.ctx(), &Default::default());
        let value = *inside.lock().unwrap();
        PlaybackTimeline::new("watch", (FROM, NOW), value)
            .zone(shifting_zone())
            .show(ui);
    });
    harness.run_steps(3);
    // 09:30 UTC, an hour ahead
    harness.get_by_role_and_label(Role::Label, "Nov 20, 10:30:00");
    *held.lock().unwrap() = Some(NOW - HOUR);
    harness.run_steps(3);
    // 13:30 UTC, two hours ahead
    harness.get_by_role_and_label(Role::Label, "Nov 20, 15:30:00");
}
