//! The freshness mark: its state and words at each age, the thresholds an app sets, the clock it
//! reads again, the tooltip's time, the dot 6 across and 6 before the words, and what a screen
//! reader hears.

use std::sync::{Arc, Mutex};

use egui::Rect;
use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use sokkel_egui::{
    Freshness, FreshnessState, FreshnessThresholds, FreshnessWords, Zone, freshness_of, freshness_text, freshness_tick,
    freshness_time, freshness_time_in, install,
};

/// 2026-11-20T14:30:00Z.
const NOW: i64 = 1_795_185_000_000;
const SECOND: f64 = 1000.0;
const MINUTE: f64 = 60.0 * SECOND;
const HOUR: f64 = 60.0 * MINUTE;

#[test]
fn each_age_has_its_state() {
    let t = FreshnessThresholds::default();
    assert_eq!(freshness_of(Some(1.0 * SECOND), t), FreshnessState::Live);
    assert_eq!(freshness_of(Some(5.0 * SECOND), t), FreshnessState::Recent);
    assert_eq!(freshness_of(Some(2.0 * MINUTE), t), FreshnessState::Stale);
    assert_eq!(freshness_of(Some(5.0 * MINUTE), t), FreshnessState::Lost);
    assert_eq!(freshness_of(None, t), FreshnessState::Lost, "no reading is lost");
    let slow = FreshnessThresholds {
        live: MINUTE,
        stale: 10.0 * MINUTE,
        lost: 30.0 * MINUTE,
    };
    assert_eq!(freshness_of(Some(40.0 * SECOND), slow), FreshnessState::Live);
    assert_eq!(freshness_of(Some(12.0 * MINUTE), slow), FreshnessState::Stale);
    assert_eq!(freshness_of(Some(45.0 * MINUTE), slow), FreshnessState::Lost);
}

#[test]
fn the_words_say_the_largest_whole_unit() {
    let words = FreshnessWords::default();
    let live = FreshnessThresholds::default().live;
    let said = |age: Option<f64>| freshness_text(age, &words, live);
    assert_eq!(said(Some(1.0 * SECOND)), "Live");
    assert_eq!(
        said(Some(-3.0 * SECOND)),
        "Live",
        "a reading from the future is just in"
    );
    assert_eq!(said(Some(12.4 * SECOND)), "12 s ago");
    assert_eq!(said(Some(2.0 * MINUTE + 59.0 * SECOND)), "2 min ago");
    assert_eq!(said(Some(3.0 * HOUR)), "3 h ago");
    assert_eq!(said(Some(1200.0 * HOUR)), "50 d ago");
    assert_eq!(said(None), "No data");
    // the spec's samples, its count grouped as the web's toLocaleString
    assert_eq!(words.hours.replace("{count}", "1,200"), "1,200 h ago");
    let norsk = FreshnessWords {
        seconds: "for {count} s siden".into(),
        ..Default::default()
    };
    assert_eq!(freshness_text(Some(12.0 * SECOND), &norsk, live), "for 12 s siden");
}

#[test]
fn the_clock_is_read_less_often_as_the_reading_ages() {
    assert_eq!(freshness_tick(12.0 * SECOND), 1000.0);
    assert_eq!(freshness_tick(12.0 * MINUTE), 5000.0);
    assert_eq!(freshness_tick(3.0 * HOUR), 60_000.0);
}

#[test]
fn the_tooltip_spells_the_time_and_the_date_once_a_day_old() {
    assert_eq!(freshness_time(NOW - 1000, false), "2:29:59 PM");
    assert_eq!(freshness_time(NOW, true), "Nov 20, 2026, 2:30:00 PM");
    assert_eq!(freshness_time(NOW - 14 * 3_600_000 - 1_800_000, false), "12:00:00 AM");
}

#[test]
fn the_tooltip_spells_the_time_in_the_locale_and_the_zone() {
    let utc = Zone::utc();
    let oslo = Zone::fixed("Europe/Oslo", 60);
    assert_eq!(freshness_time_in(NOW, true, "en-US", &oslo), "Nov 20, 2026, 3:30:00 PM");
    assert_eq!(freshness_time_in(NOW, true, "en-GB", &utc), "20 Nov 2026, 14:30:00");
    assert_eq!(freshness_time_in(NOW, true, "nb-NO", &oslo), "20. nov. 2026, 15:30:00");
    assert_eq!(freshness_time_in(NOW, true, "sv-SE", &utc), "20 nov. 2026 14:30:00");
    assert_eq!(freshness_time_in(NOW, false, "da-DK", &utc), "14.30.00");
    assert_eq!(freshness_time_in(NOW, true, "de-DE", &utc), "20.11.2026, 14:30:00");
    assert_eq!(freshness_time_in(NOW, true, "fr-FR", &utc), "20 nov. 2026, 14:30:00");
    assert_eq!(freshness_time_in(NOW, true, "ja-JP", &utc), "2026/11/20 14:30:00");
    // a reading at 09:04:07 keeps its leading zero where the locale writes one
    let morning = NOW - 5 * 3_600_000 - 25 * 60_000 - 53_000;
    assert_eq!(freshness_time_in(morning, false, "en-GB", &utc), "09:04:07");
    assert_eq!(freshness_time_in(morning, false, "ja-JP", &utc), "9:04:07");
    assert_eq!(freshness_time_in(morning, false, "xx", &utc), "9:04:07 AM");
}

#[test]
fn the_mark_writes_its_time_in_the_app_locale_and_its_zone() {
    let mut harness = Harness::builder().with_size([320.0, 120.0]).build_ui(|ui| {
        install(ui.ctx(), &Default::default());
        sokkel_egui::install_locale(ui.ctx(), "nb-NO");
        ui.add(
            Freshness::new(Some(NOW - 120_000))
                .now(NOW)
                .zone(Zone::fixed("Europe/Oslo", 60)),
        );
    });
    harness.run_steps(2);
    let mark = harness.get_by_role_and_label(Role::Time, "2 min ago");
    assert_eq!(mark.accesskit_node().description(), Some("Updated 15:28:00".to_owned()));
}

#[test]
fn the_dot_stands_6_before_the_words_and_is_gone_while_recent() {
    let drawn: Arc<Mutex<Vec<(&'static str, Rect)>>> = Arc::default();
    let into = drawn.clone();
    let mut harness = Harness::builder().with_size([320.0, 240.0]).build_ui(move |ui| {
        install(ui.ctx(), &Default::default());
        let mut rects = Vec::new();
        for (name, ago, dot) in [
            ("live", 1_000, true),
            ("recent", 12_000, true),
            ("recent bare", 12_000, false),
            ("stale", 120_000, true),
            ("stale bare", 120_000, false),
        ] {
            rects.push((name, ui.add(Freshness::new(Some(NOW - ago)).now(NOW).dot(dot)).rect));
        }
        *into.lock().unwrap() = rects;
    });
    harness.run_steps(3);
    let rects = drawn.lock().unwrap().clone();
    let rect = |name: &str| rects.iter().find(|(n, _)| *n == name).unwrap().1;
    // the same words with the dot and without it: 6 across and 6 apart
    assert!((rect("stale").width() - rect("stale bare").width() - 12.0).abs() < 0.01);
    assert_eq!(
        rect("recent").width(),
        rect("recent bare").width(),
        "no dot while recent"
    );
    assert_eq!(rect("live").height(), 20.0, "one line of text.help");
}

#[test]
fn a_screen_reader_hears_the_words_and_the_time_of_the_reading() {
    let mut harness = Harness::builder().with_size([320.0, 120.0]).build_ui(|ui| {
        install(ui.ctx(), &Default::default());
        ui.add(Freshness::new(Some(NOW - 120_000)).now(NOW));
        ui.add(Freshness::new(None).now(NOW));
    });
    harness.run_steps(2);
    let mark = harness.get_by_role_and_label(Role::Time, "2 min ago");
    assert_eq!(
        mark.accesskit_node().description(),
        Some("Updated 2:28:00 PM".to_owned())
    );
    let never = harness.get_by_role_and_label(Role::Time, "No data");
    assert_eq!(
        never.accesskit_node().description(),
        None,
        "no reading has no time to say"
    );
}
