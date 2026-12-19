//! The alert ticker: which alert it shows and which comes next, a strip 40 tall with when and the
//! place at its end, moving on each interval (with motion off or the system asking for less too,
//! swapped in place) and holding while paused, under the pointer, with focus in it or with one
//! alert; the alert shown as a button that Tab reaches and Enter and Space press; and what a screen
//! reader hears.

use egui::accesskit::Role;
use egui::{Key, Rect};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use sokkel_egui::{
    AlertTicker, AlertTickerItem, AlertTickerWords, AlertTone, Appearance, Motion, alert_ticker_next,
    alert_ticker_shown, install, set_system_reduced_motion,
};

fn alerts() -> Vec<AlertTickerItem> {
    vec![
        AlertTickerItem::new("inventory-down", "sync-inventory failed")
            .tone(AlertTone::Critical)
            .when("14:21"),
        AlertTickerItem::new("export-slow", "nightly-export is slow")
            .tone(AlertTone::Warning)
            .when("14:12"),
        AlertTickerItem::new("export-done", "nightly-export finished").tone(AlertTone::Quiet),
    ]
}

#[test]
fn the_shown_alert_stays_in_range_and_the_next_wraps() {
    assert_eq!(alert_ticker_shown(0, 0), None);
    assert_eq!(alert_ticker_shown(1, 3), Some(1));
    assert_eq!(alert_ticker_shown(9, 3), Some(2), "past the end shows the last");
    assert_eq!(alert_ticker_next(0, 3), Some(1));
    assert_eq!(alert_ticker_next(2, 3), Some(0), "the first again after the last");
    assert_eq!(alert_ticker_next(0, 0), None);
}

/// What the test app holds: the index the app keeps, the moves reported, the alert pressed.
#[derive(Default)]
struct App {
    index: usize,
    moves: Vec<usize>,
    selected: Option<String>,
    strip: Option<Rect>,
    paused: bool,
    /// egui's time at the last frame, in seconds.
    time: f64,
}

/// Steps the harness until egui's time reaches `time`, a quarter second a frame.
fn until(harness: &mut Harness<'static, App>, time: f64) {
    while harness.state().time < time {
        harness.step();
    }
}

fn harness(
    items: Vec<AlertTickerItem>,
    interval: f32,
    selectable: bool,
    motion: Motion,
    paused: bool,
) -> Harness<'static, App> {
    harness_on(items, interval, selectable, motion, paused, Some(false))
}

/// The harness, the system taken to ask for less motion or not (`None` reads the machine's own).
fn harness_on(
    items: Vec<AlertTickerItem>,
    interval: f32,
    selectable: bool,
    motion: Motion,
    paused: bool,
    system_reduced: Option<bool>,
) -> Harness<'static, App> {
    let mut harness = Harness::builder().with_size([480.0, 120.0]).build_ui_state(
        move |ui, app: &mut App| {
            set_system_reduced_motion(ui.ctx(), system_reduced);
            install(
                ui.ctx(),
                &Appearance {
                    motion,
                    ..Default::default()
                },
            );
            let shown = AlertTicker::new("ticker", "Alerts", &items)
                .interval(interval)
                .index(&mut app.index)
                .paused(app.paused)
                .selectable(selectable)
                .show(ui);
            app.moves.extend(shown.moved);
            if shown.selected.is_some() {
                app.selected = shown.selected;
            }
            app.strip = Some(shown.response.rect);
            app.time = ui.input(|i| i.time);
        },
        App {
            paused,
            ..Default::default()
        },
    );
    harness.run_steps(2);
    harness
}

#[test]
fn the_strip_is_40_tall_with_when_and_the_place_at_its_end() {
    let harness = harness(alerts(), 5000.0, false, Motion::On, false);
    let strip = harness.state().strip.unwrap();
    assert_eq!(strip.height(), 40.0);
    let text = harness.get_by_label("sync-inventory failed").rect();
    let when = harness.get_by_label("14:21").rect();
    let place = harness.get_by_label("1 of 3").rect();
    assert!(
        (when.left() - text.right() - 12.0).abs() < 0.5,
        "the item 12 before when"
    );
    assert!(
        (place.left() - when.right() - 12.0).abs() < 0.5,
        "when 12 before the place"
    );
    assert!(
        (strip.right() - place.right() - 12.0).abs() < 0.5,
        "the place 12 in from the end"
    );
    assert!((text.left() - strip.left() - 12.0).abs() < 0.5, "the item 12 in");
}

// kittest steps a quarter second a frame; a new harness has drawn under two seconds of them.

#[test]
fn it_moves_on_each_interval_and_starts_over_after_the_last() {
    let mut harness = harness(alerts(), 3000.0, false, Motion::On, false);
    assert!(harness.state().moves.is_empty(), "the first alert stands its interval");
    until(&mut harness, 3.3);
    assert_eq!(harness.state().moves, vec![1]);
    assert_eq!(harness.state().index, 1, "the app's index follows");
    assert!(harness.query_by_label("nightly-export is slow").is_some());
    assert!(harness.query_by_label("2 of 3").is_some());
    until(&mut harness, 9.3);
    assert_eq!(harness.state().moves, vec![1, 2, 0]);
}

/// Where motion is off the ticker still moves on every interval, the next alert swapped in place
/// at once rather than sliding in.
#[test]
fn with_motion_off_it_still_moves_on_each_interval_swapping_in_place() {
    let mut still = harness(alerts(), 3000.0, false, Motion::Off, false);
    until(&mut still, 3.3);
    assert_eq!(still.state().moves, vec![1]);
    // no slide: the new alert's words stand at their place in the frame it moved
    assert!(still.query_by_label("nightly-export is slow").is_some());
    until(&mut still, 9.3);
    assert_eq!(still.state().moves, vec![1, 2, 0]);
}

/// The top of the words `text` as the last frame painted them.
fn painted_top(harness: &Harness<'static, App>, text: &str) -> f32 {
    harness
        .output()
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(shape) if shape.galley.text() == text => Some(shape.pos.y),
            _ => None,
        })
        .unwrap_or_else(|| panic!("{text} is painted"))
}

/// Where the app leaves motion to the system and the system asks for less, the ticker moves on
/// every interval as with motion off, the next alert swapped in place; where the system asks for
/// nothing, it slides in from 8 below.
#[test]
fn with_motion_from_a_system_asking_for_less_it_swaps_in_place() {
    // where the new alert's words are painted on the first frame they are drawn, and once settled
    let moved = |system_reduced: bool| {
        let mut harness = harness_on(alerts(), 3000.0, false, Motion::System, false, Some(system_reduced));
        while harness.state().moves.is_empty() {
            harness.step();
        }
        harness.step();
        let still = harness.ctx.global_style().animation_time == 0.0;
        let first = painted_top(&harness, "nightly-export is slow");
        harness.run_steps(3);
        let settled = painted_top(&harness, "nightly-export is slow");
        assert_eq!(harness.state().moves, vec![1]);
        (still, first - settled)
    };
    let (still, lift) = moved(true);
    assert!(still, "a system asking for less motion holds every part still");
    assert!(lift.abs() < 0.5, "swapped in place, not {lift} below");
    let (still, lift) = moved(false);
    assert!(!still);
    assert!((lift - 8.0).abs() < 0.5, "slides up from 8 below, not {lift}");
}

#[test]
fn it_holds_while_paused_under_the_pointer_and_with_one_alert() {
    let mut paused = harness(alerts(), 3000.0, false, Motion::On, true);
    until(&mut paused, 10.0);
    assert!(paused.state().moves.is_empty(), "paused");
    paused.state_mut().paused = false;
    let from = paused.state().time;
    until(&mut paused, from + 2.6);
    assert!(paused.state().moves.is_empty(), "a full interval once it lets go");
    until(&mut paused, from + 3.6);
    assert_eq!(paused.state().moves, vec![1]);

    let mut hovered = harness(alerts(), 3000.0, false, Motion::On, false);
    let center = hovered.state().strip.unwrap().center();
    hovered.hover_at(center);
    until(&mut hovered, 10.0);
    assert!(hovered.state().moves.is_empty(), "under the pointer");

    let mut one = harness(alerts()[..1].to_vec(), 3000.0, false, Motion::On, false);
    until(&mut one, 10.0);
    assert!(one.state().moves.is_empty(), "one alert");
    assert!(one.query_by_label("1 of 1").is_none(), "one alert says no place");

    let mut never = harness(alerts(), 0.0, false, Motion::On, false);
    until(&mut never, 10.0);
    assert!(never.state().moves.is_empty(), "an interval of 0");
}

#[test]
fn tab_reaches_the_alert_shown_and_enter_and_space_press_it() {
    let mut harness = harness(alerts(), 3000.0, true, Motion::On, false);
    harness.key_press(Key::Tab);
    harness.run_steps(1);
    let button = harness.get_by_role_and_label(Role::Button, "sync-inventory failed");
    assert!(button.accesskit_node().is_focused());
    harness.key_press(Key::Enter);
    harness.run_steps(1);
    assert_eq!(harness.state().selected.as_deref(), Some("inventory-down"));
    harness.state_mut().selected = None;
    harness.key_press(Key::Space);
    harness.run_steps(1);
    assert_eq!(harness.state().selected.as_deref(), Some("inventory-down"));
    // focus in it holds it past many intervals
    until(&mut harness, 12.0);
    assert!(harness.state().moves.is_empty(), "focus holds the ticker");
}

#[test]
fn a_screen_reader_meets_a_region_named_by_its_label() {
    let harness = harness(alerts(), 5000.0, false, Motion::On, false);
    let region = harness.get_by_role_and_label(Role::Region, "Alerts");
    assert!(region.rect().height() >= 39.0);
    assert!(
        harness
            .query_by_role_and_label(Role::Label, "sync-inventory failed")
            .is_some()
    );
}

#[test]
fn no_alerts_says_so_in_its_words() {
    let mut harness = Harness::builder().with_size([480.0, 80.0]).build_ui(|ui| {
        install(ui.ctx(), &Default::default());
        AlertTicker::new("none", "Alerts", &[]).show(ui);
        AlertTicker::new("ingen", "Varsler", &[])
            .words(AlertTickerWords {
                empty: "Ingen varsler".into(),
                ..Default::default()
            })
            .show(ui);
    });
    harness.run_steps(2);
    assert!(harness.query_by_label("No alerts").is_some());
    assert!(harness.query_by_label("Ingen varsler").is_some());
}

#[test]
fn the_place_groups_its_thousands() {
    let items: Vec<AlertTickerItem> = (0..3400)
        .map(|i| AlertTickerItem::new(i.to_string(), format!("alert {i}")))
        .collect();
    let mut harness = Harness::builder().with_size([480.0, 80.0]).build_ui(move |ui| {
        install(ui.ctx(), &Default::default());
        let mut index = 1199;
        AlertTicker::new("many", "Alerts", &items)
            .index(&mut index)
            .paused(true)
            .show(ui);
    });
    harness.run_steps(2);
    assert!(harness.query_by_label("1,200 of 3,400").is_some());
}
