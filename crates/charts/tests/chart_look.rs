//! The look every chart shares: a run state's status color, a hidden series, a legend that hides and emphasizes its series by a press, a key or the pointer, every
//! paint the look reads, and the legend and the tooltip as they are drawn.

use std::cell::RefCell;

use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use sokkel_egui::{Appearance, Scheme, Tokens, install, themes};
use sokkel_egui_charts::data::{Cell, Row};
use sokkel_egui_charts::{ChartKind, ChartLegend, ChartSpec, LegendItem, LegendState, PAINTS_READ, chart_legend};

fn runs() -> Vec<Row> {
    [
        ("nightly-export", "succeeded", 120.0),
        ("nightly-export", "failed", 40.0),
        ("sync-inventory", "succeeded", 60.0),
        ("sync-inventory", "cancelled", 12.0),
        ("rebuild-index", "succeeded", 30.0),
        ("rebuild-index", "pending", 8.0),
    ]
    .into_iter()
    .map(|(job, state, runs)| {
        Row::of([
            ("job", Cell::from(job)),
            ("state", Cell::from(state)),
            ("runs", Cell::Number(runs)),
        ])
    })
    .collect()
}

fn tokens() -> Tokens {
    Tokens::resolve(&Appearance::default(), false)
}

#[test]
fn a_run_state_is_drawn_in_its_status_color() {
    let t = tokens();
    let spec = ChartSpec::new(runs()).x("job").y("runs").series("state");
    // without statuses a state takes its place in the theme's order
    assert_eq!(spec.color_of(&t, "failed", 1), t.color("chart-3"));
    let spec = spec.statuses(true);
    assert_eq!(spec.color_of(&t, "failed", 1), t.color("status-failed"));
    assert_eq!(spec.color_of(&t, "succeeded", 0), t.color("status-succeeded"));
    // a name the spec colors itself keeps its token; a name no state has takes its place
    let spec = spec.color("failed", "chart-5");
    assert_eq!(spec.color_of(&t, "failed", 1), t.color("chart-5"));
    assert_eq!(spec.color_of(&t, "harbor", 2), t.color("chart-4"));
    // the app's own states, in a kind color or a run state's
    let own = ChartSpec::new(runs())
        .status("ok", "good")
        .status("fail", "critical")
        .status("parked", "cancelled")
        .status("unknown", "neutral");
    assert_eq!(own.color_of(&t, "ok", 0), t.color("good"));
    assert_eq!(own.color_of(&t, "fail", 1), t.color("critical"));
    assert_eq!(own.color_of(&t, "parked", 2), t.color("status-cancelled"));
    assert_eq!(own.color_of(&t, "unknown", 3), t.color("faint"));
    assert_eq!(own.color_of(&t, "queued", 4), t.color("status-queued"));
    // the legend lists each series in the color it is drawn in
    let legend = chart_legend(
        &t,
        ChartKind::Bar,
        &ChartSpec::new(runs()).x("job").y("runs").series("state").statuses(true),
    );
    assert_eq!(legend[1].key, "failed");
    assert_eq!(legend[1].color, t.color("status-failed"));
}

#[test]
fn a_hidden_series_is_left_out_and_keeps_the_others_colors() {
    let t = tokens();
    let spec = ChartSpec::new(runs())
        .x("job")
        .y("runs")
        .series("state")
        .hidden(["failed"]);
    assert!(!spec.shown("failed"));
    assert!(spec.shown("cancelled"));
    // the legend still lists it, in its own color, for its entry to show it again
    let legend = chart_legend(&t, ChartKind::Line, &spec);
    assert_eq!(legend.len(), 4);
    assert_eq!(legend[2].color, t.color("chart-4"));
}

/// A legend of the run states, kept as a chart's frame keeps it.
fn legend_harness(state: &'static std::thread::LocalKey<RefCell<LegendState>>) -> Harness<'static> {
    Harness::builder().with_size([360.0, 48.0]).build_ui(move |ui| {
        install(ui.ctx(), &Appearance::default());
        let t = sokkel_egui::tokens(ui.ctx());
        let spec = ChartSpec::new(runs()).x("job").y("runs").series("state").statuses(true);
        let items: Vec<LegendItem> = chart_legend(&t, ChartKind::Bar, &spec);
        state.with(|held| {
            let hidden = held.borrow().hidden.clone();
            let answer = ChartLegend::new(&items).hidden(&hidden).show(ui);
            held.borrow_mut().answer(&answer);
        });
    })
}

thread_local! {
    static PRESSED: RefCell<LegendState> = RefCell::new(LegendState::default());
    static KEYED: RefCell<LegendState> = RefCell::new(LegendState::default());
}

#[test]
fn a_press_on_an_entry_hides_its_series_and_another_shows_it() {
    let mut harness = legend_harness(&PRESSED);
    harness.run();
    let entry = harness.get_by_label("failed");
    assert_eq!(entry.accesskit_node().role(), Role::Button);
    entry.click();
    harness.run();
    assert_eq!(PRESSED.with(|s| s.borrow().hidden.clone()), ["failed"]);
    harness.get_by_label("failed").click();
    harness.run();
    assert!(PRESSED.with(|s| s.borrow().hidden.is_empty()));
}

#[test]
fn a_focused_entry_emphasizes_its_series_and_space_hides_it() {
    let mut harness = legend_harness(&KEYED);
    harness.run();
    harness.get_by_label("cancelled").focus();
    harness.run();
    assert_eq!(KEYED.with(|s| s.borrow().hovered.clone()).as_deref(), Some("cancelled"));
    harness.key_press(egui::Key::Space);
    harness.run();
    let state = KEYED.with(|s| s.borrow().clone());
    assert_eq!(state.hidden, ["cancelled"]);
    // a hidden series is not emphasized
    assert_eq!(state.hovered, None);
}

#[test]
fn every_paint_the_look_reads_is_in_every_theme_and_scheme() {
    let mut missing = Vec::new();
    for theme in themes() {
        for scheme in [Scheme::Light, Scheme::Dark] {
            let tokens = Tokens::resolve(
                &Appearance {
                    theme: theme.name.clone(),
                    scheme,
                    ..Default::default()
                },
                false,
            );
            for key in PAINTS_READ {
                if tokens.paint(key).is_none() {
                    missing.push(format!("{} {scheme:?} {key}", theme.name));
                }
            }
        }
    }
    assert!(missing.is_empty(), "paints the tokens lack:\n{}", missing.join("\n"));
}

/// The legend with one series hidden and another focused from the keyboard, in light and dark.
#[test]
fn the_legend_hidden_and_focused() {
    let mut results = egui_kittest::SnapshotResults::new();
    for (scheme, name) in [
        (Scheme::Light, "chart_legend_hidden_focused"),
        (Scheme::Dark, "chart_legend_hidden_focused_dark"),
    ] {
        let mut harness = Harness::builder().with_size([400.0, 44.0]).build_ui(move |ui| {
            install(
                ui.ctx(),
                &Appearance {
                    scheme,
                    ..Appearance::default()
                },
            );
            let t = sokkel_egui::tokens(ui.ctx());
            egui::Frame::new()
                .fill(t.color("card"))
                .inner_margin(10)
                .show(ui, |ui| {
                    let spec = ChartSpec::new(runs()).x("job").y("runs").series("state").statuses(true);
                    let items = chart_legend(&t, ChartKind::Bar, &spec);
                    let hidden = ["failed".to_owned()];
                    let _ = ChartLegend::new(&items).hidden(&hidden).figures(true).show(ui);
                });
        });
        harness.run();
        harness.get_by_label("cancelled").focus();
        harness.run();
        results.add(harness.try_snapshot(name));
    }
}
