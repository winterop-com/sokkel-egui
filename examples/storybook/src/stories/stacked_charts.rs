//! Charts of panels stacked on one shared axis: linked panels and candlesticks.

use eframe::egui::Ui;
use sokkel_egui_charts::data::{Cell, Row};
use sokkel_egui_charts::{ChartKind, ChartPanel, ChartSpec, LinkedPanel, Ohlc, PanelMark, Zoom};

use super::{State, section};

const DAYS: usize = 30;

/// A figure that wanders but always reads the same, from a few whole numbers.
fn wander(a: usize, spread: f64) -> f64 {
    ((a as f64 * 1.7).sin() + (a as f64 * 0.45).cos()) * spread
}

fn day(d: usize) -> String {
    format!("Oct {}", d + 1)
}

/// A day of the nightly export: its runs, how long the slowest took, and the runs that failed.
fn exports() -> Vec<Row> {
    (0..DAYS)
        .map(|d| {
            let weekend = if (d + 2) % 7 >= 5 { 0.6 } else { 1.0 };
            Row::of([
                ("day", Cell::from(day(d))),
                ("runs", Cell::Number((40.0 * weekend + wander(d, 6.0)).round())),
                (
                    "duration",
                    Cell::Number((210.0 + wander(d + 3, 30.0) + d as f64).round()),
                ),
                ("failed", Cell::Number((2.0 + wander(d + 7, 2.0)).max(0.0).round())),
            ])
        })
        .collect()
}

/// The queue's depth read every six hours: where each day opened, peaked, bottomed and closed,
/// and the runs it took in.
fn queue() -> Vec<Row> {
    let mut depth: f64 = 24.0;
    let mut rows = Vec::new();
    for d in 0..DAYS {
        for quarter in 0..4 {
            let open = depth;
            depth = (depth + wander(d * 4 + quarter, 3.0) + if d % 9 < 4 { 1.2 } else { -0.9 }).max(2.0);
            let close = depth;
            rows.push(Row::of([
                ("day", Cell::from(day(d))),
                ("open", Cell::Number(open.round())),
                (
                    "high",
                    Cell::Number((open.max(close) + 1.0 + wander(d + quarter, 1.0).abs()).round()),
                ),
                (
                    "low",
                    Cell::Number((open.min(close) - 1.0 - wander(d * 3 + quarter, 1.0).abs()).round()),
                ),
                ("close", Cell::Number(close.round())),
                ("taken", Cell::Number((30.0 + wander(d * 2 + quarter, 12.0)).round())),
            ]));
        }
    }
    rows
}

pub fn linked(_: &mut State, ui: &mut Ui) {
    section(ui, "A panel per field on one axis, pointed at and zoomed together");
    let spec = ChartSpec::new(exports())
        .x("day")
        .y("runs")
        .y("duration")
        .y("failed")
        .field_name("runs", "Runs")
        .field_name("duration", "Slowest run")
        .field_name("failed", "Failed")
        .panel("runs", LinkedPanel::new(PanelMark::Bar))
        .panel("duration", LinkedPanel::new(PanelMark::Area).weight(2.0))
        .panel("failed", LinkedPanel::new(PanelMark::Bar).hang(true))
        .zoom(Zoom::Between(day(9), day(29)));
    ChartPanel::new("nightly-export", ChartKind::Linked, &spec)
        .subtitle("October")
        .height(360.0)
        .show(ui);
}

pub fn candlestick(_: &mut State, ui: &mut Ui) {
    section(ui, "Candles with moving averages over a panel of volume");
    let fields = Ohlc::new("open", "high", "low", "close").volume("taken");
    let spec = ChartSpec::new(queue())
        .x("day")
        .ohlc(fields)
        .averages([5])
        .field_name("taken", "Runs taken in")
        .zoom(Zoom::Share(30.0, 100.0));
    ChartPanel::new("Queue depth", ChartKind::Candlestick, &spec)
        .subtitle("by day, read every six hours")
        .height(280.0)
        .show(ui);
    section(ui, "As bars: a tick left at the open and right at the close");
    let bars = ChartSpec::new(queue().into_iter().skip(10 * 4).collect())
        .x("day")
        .ohlc(Ohlc::new("open", "high", "low", "close").bars(true));
    ChartPanel::new("Queue depth", ChartKind::Candlestick, &bars)
        .subtitle("the last three weeks")
        .height(200.0)
        .show(ui);
}
