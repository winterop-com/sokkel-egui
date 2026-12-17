//! The kinds along an axis do what their legend says: a hidden series is left out, the others
//! keeping their colors and the axis fitting them, and the hovered one is emphasized, the others
//! blurred.

use egui_kittest::Harness;
use sokkel_egui::{Appearance, install};
use sokkel_egui_charts::data::{Cell, Row};
use sokkel_egui_charts::{AxisSide, Chart, ChartKind, ChartLayer, ChartSpec, LayerMark};

/// Run durations by project: harbor's are short, juniper's long, larkspur's in between.
fn durations() -> Vec<Row> {
    let mut rows = Vec::new();
    for (project, base) in [("harbor", 40.0), ("juniper", 160.0), ("larkspur", 100.0)] {
        for i in 0..24 {
            let seconds = base + f64::from(i % 8) * 9.0 + f64::from(i / 8) * 4.0;
            rows.push(Row::of([
                ("project", Cell::from(project)),
                ("seconds", Cell::Number(seconds)),
            ]));
        }
    }
    rows
}

/// Runs and failures a day, with a goal for the failures.
fn days() -> Vec<Row> {
    (1..=7)
        .map(|day| {
            Row::of([
                ("day", Cell::from(format!("Oct {day}"))),
                ("runs", Cell::Number(120.0 + f64::from(day % 3) * 20.0)),
                ("failed", Cell::Number(3.0 + f64::from(day % 4))),
                ("goal", Cell::Number(4.0)),
            ])
        })
        .collect()
}

fn harness(spec: ChartSpec, kind: ChartKind) -> Harness<'static> {
    Harness::builder().with_size([420.0, 220.0]).build_ui(move |ui| {
        install(ui.ctx(), &Appearance::default());
        let t = sokkel_egui::tokens(ui.ctx());
        egui::Frame::new()
            .fill(t.color("card"))
            .inner_margin(10)
            .show(ui, |ui| {
                ui.add(Chart::new(kind, &spec).height(196.0));
            });
    })
}

/// A histogram with juniper hidden and harbor hovered, and a two-axis chart with its goal hidden
/// and its failures hovered.
#[test]
fn axis_kinds_hidden_and_hovered() {
    let mut results = egui_kittest::SnapshotResults::new();
    let histogram = ChartSpec::new(durations())
        .x("seconds")
        .series("project")
        .hidden(["juniper"])
        .hovered(Some("harbor"));
    let dual = ChartSpec::new(days())
        .x("day")
        .y("runs")
        .y("failed")
        .y("goal")
        .layer(
            "goal",
            ChartLayer {
                mark: Some(LayerMark::Line),
                axis: Some(AxisSide::Right),
            },
        )
        .dashed("goal")
        .hidden(["goal"])
        .hovered(Some("failed"));
    for (spec, kind, name) in [
        (histogram, ChartKind::Histogram, "axis_histogram_hidden_hovered"),
        (dual, ChartKind::Dual, "axis_dual_hidden_hovered"),
    ] {
        let mut harness = harness(spec, kind);
        harness.run();
        results.add(harness.try_snapshot(name));
    }
}
