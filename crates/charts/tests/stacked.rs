//! Panels stacked on one shared axis: a candlestick's legend, and a linked chart pointed at across
//! its panels and dragged to another part of its axis.

use egui::{Pos2, vec2};
use egui_kittest::Harness;
use sokkel_egui::{Appearance, Tokens, install};
use sokkel_egui_charts::data::{Cell, Row};
use sokkel_egui_charts::{Chart, ChartKind, ChartSpec, LinkedPanel, Ohlc, PanelMark, Zoom, chart_legend};

fn days() -> Vec<Row> {
    (0..20)
        .map(|d| {
            let wave = (d as f64 * 0.7).sin();
            Row::of([
                ("day", Cell::from(format!("Oct {}", d + 1))),
                ("runs", Cell::Number(40.0 + 8.0 * wave)),
                ("duration", Cell::Number(220.0 + 30.0 * wave)),
                ("open", Cell::Number(30.0 + 4.0 * wave)),
                ("high", Cell::Number(38.0 + 4.0 * wave)),
                ("low", Cell::Number(24.0 + 4.0 * wave)),
                ("close", Cell::Number(30.0 + 4.0 * (d as f64 * 0.7 + 0.5).sin())),
            ])
        })
        .collect()
}

#[test]
fn a_candlesticks_legend_is_its_rises_its_falls_and_its_averages() {
    let t = Tokens::resolve(&Appearance::default(), false);
    let spec = ChartSpec::new(days())
        .x("day")
        .ohlc(Ohlc::new("open", "high", "low", "close"))
        .averages([3]);
    let items = chart_legend(&t, ChartKind::Candlestick, &spec);
    let labels: Vec<&str> = items.iter().map(|item| item.label.as_str()).collect();
    assert_eq!(labels, ["Rise", "Fall", "Average 3"]);
    assert_eq!(items[0].color, t.color("good"));
    assert_eq!(items[1].color, t.color("critical"));
    // a rise's figures are its changes from open to close, each at or above zero
    assert!(items[0].values.iter().flatten().all(|change| *change >= 0.0));
    assert!(items[1].values.iter().flatten().all(|change| *change < 0.0));
    // the spec names its own tones for the words
    let toned = spec.color("Rise", "info");
    assert_eq!(
        chart_legend(&t, ChartKind::Candlestick, &toned)[0].color,
        t.color("info")
    );
}

#[test]
fn linked_panels_pointed_at_and_dragged_together() {
    let mut harness = Harness::builder().with_size([600.0, 340.0]).build_ui(|ui| {
        install(ui.ctx(), &Appearance::default());
        let t = sokkel_egui::tokens(ui.ctx());
        egui::Frame::new()
            .fill(t.color("card"))
            .inner_margin(10)
            .show(ui, |ui| {
                let spec = ChartSpec::new(days())
                    .x("day")
                    .y("runs")
                    .y("duration")
                    .field_name("runs", "Runs")
                    .field_name("duration", "Slowest run")
                    .panel("runs", LinkedPanel::new(PanelMark::Bar))
                    .panel("duration", LinkedPanel::new(PanelMark::Area))
                    .zoom(Zoom::Share(0.0, 50.0));
                ui.add(Chart::new(ChartKind::Linked, &spec).height(320.0));
            });
    });
    harness.run();
    // over the first panel: the pointer's line runs through both, the tooltip writes both
    harness.hover_at(Pos2::new(300.0, 80.0));
    // held still past the tooltip's delay
    for _ in 0..60 {
        harness.step();
    }
    harness.run_steps(2);
    harness.snapshot("linked_pointed");
    // dragged left across the panels: the part in view moves on toward the axis' end
    let from = Pos2::new(400.0, 120.0);
    harness.hover_at(from);
    harness.drag_at(from);
    harness.run_steps(1);
    for step in 1..=6 {
        harness.hover_at(from - vec2(40.0 * step as f32, 0.0));
        harness.run_steps(1);
    }
    harness.drop_at(from - vec2(240.0, 0.0));
    harness.hover_at(Pos2::new(590.0, 335.0));
    harness.run_steps(3);
    harness.snapshot("linked_dragged");
}
