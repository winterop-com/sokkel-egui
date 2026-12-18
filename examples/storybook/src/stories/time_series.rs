//! A time series panel's steps, scale, targets and legend, and the key to a threshold scale.

use eframe::egui::Ui;
use sokkel_egui::{
    ChangeDirection, DashboardGrid, PanelFigure, PanelSpan, Threshold, ThresholdLayout, ThresholdLegend,
};
use sokkel_egui_charts::{ChartTarget, LegendStat, Series, TimeSeriesPanel};

use super::{State, section};

/// How long the nightly export took, a run every hour, in seconds.
const EXPORT: [f64; 12] = [
    182.0, 176.0, 191.0, 214.0, 238.0, 226.0, 251.0, 244.0, 262.0, 233.0, 219.0, 204.0,
];
/// How long the inventory sync took, a run every hour, in seconds.
const SYNC: [f64; 12] = [
    121.0, 118.0, 133.0, 140.0, 152.0, 149.0, 161.0, 158.0, 166.0, 150.0, 143.0, 137.0,
];
/// Runs waiting in the queue, read every hour.
const QUEUED: [f64; 12] = [3.0, 3.0, 5.0, 8.0, 8.0, 6.0, 11.0, 9.0, 9.0, 4.0, 2.0, 2.0];
/// How long a run may take before it is slow, and before it is late.
const DURATION: [Threshold; 3] = [
    Threshold::base("good"),
    Threshold::from(200.0, "warning"),
    Threshold::from(240.0, "critical"),
];
/// How much of the runs succeeded, in percent.
const SUCCEEDED: [Threshold; 3] = [
    Threshold::base("critical"),
    Threshold::from(90.0, "warning"),
    Threshold::from(95.0, "good"),
];

fn hours() -> Vec<String> {
    (0..12).map(|h| format!("{:02}:00", h + 1)).collect()
}

pub fn time_series(_: &mut State, ui: &mut Ui) {
    section(
        ui,
        "Thresholds with their figures, a target with its label, steps and a fixed scale",
    );
    DashboardGrid::new("story-time-series").show(ui, |grid| {
        grid.cell(PanelSpan::Half, |ui| {
            TimeSeriesPanel::new("Run duration", hours())
                .subtitle("seconds, today")
                .series(Series::new("nightly-export", EXPORT))
                .series(Series::new("sync-inventory", SYNC))
                .unit(" s")
                .thresholds(&DURATION)
                .target(ChartTarget::new(280.0).label("Target").color("info"))
                .label_every(3)
                .show(ui);
        });
        grid.cell(PanelSpan::Half, |ui| {
            TimeSeriesPanel::new("Queued runs", hours())
                .subtitle("every hour, held until the next reading")
                .series(Series::new("queued", QUEUED))
                .step(true)
                .min(0.0)
                .max(16.0)
                .label_every(3)
                .show(ui);
        });
        grid.cell(PanelSpan::Half, |ui| {
            TimeSeriesPanel::new("Run duration", hours())
                .subtitle("seconds, still reading")
                .series(Series::new("nightly-export", EXPORT))
                .unit(" s")
                .loading(true)
                .label_every(3)
                .show(ui);
        });
    });
}

pub fn time_series_frame(_: &mut State, ui: &mut Ui) {
    section(
        ui,
        "A headline figure, a stale mark, a failed read with Retry, the data view and a legend as a table",
    );
    DashboardGrid::new("story-time-series-frame").show(ui, |grid| {
        grid.cell(PanelSpan::Third, |ui| {
            TimeSeriesPanel::new("Run duration", hours())
                .figure(
                    PanelFigure::new("204")
                        .unit("s")
                        .change("-7%", Some(true))
                        .direction(ChangeDirection::Down)
                        .compared("vs. last hour"),
                )
                .series(Series::new("nightly-export", EXPORT))
                .unit(" s")
                .label_every(3)
                .show(ui);
        });
        grid.cell(PanelSpan::Third, |ui| {
            TimeSeriesPanel::new("Queued runs", hours())
                .stale_since("Updated 12 min ago")
                .series(Series::new("queued", QUEUED))
                .step(true)
                .min(0.0)
                .label_every(3)
                .show(ui);
        });
        grid.cell(PanelSpan::Third, |ui| {
            TimeSeriesPanel::new("Run duration", hours())
                .subtitle("seconds, today")
                .series(Series::new("nightly-export", EXPORT))
                .error("The run history could not be read.")
                .technical("GET https://api.example.org/runs/history: 503 Service Unavailable")
                .retry(true)
                .show(ui);
        });
        grid.cell(PanelSpan::Third, |ui| {
            TimeSeriesPanel::new("Queued runs", hours())
                .subtitle("the rows in the chart's place")
                .series(Series::new("queued", QUEUED))
                .default_data(true)
                .show(ui);
        });
        grid.cell(PanelSpan::TwoThirds, |ui| {
            TimeSeriesPanel::new("Run duration", hours())
                .subtitle("seconds, today")
                .series(Series::new("nightly-export", EXPORT))
                .series(Series::new("sync-inventory", SYNC))
                .unit(" s")
                .legend_table(&[LegendStat::Min, LegendStat::Max, LegendStat::Avg, LegendStat::Current])
                .label_every(3)
                .show(ui);
        });
    });
}

pub fn threshold_legend(_: &mut State, ui: &mut Ui) {
    section(ui, "As a list: each band's swatch, its name and the range it covers");
    ThresholdLegend::new(&DURATION)
        .labels(["On time", "Slow", "Late"])
        .title("Run duration")
        .unit(" s")
        .show(ui);
    ui.add_space(16.0);
    ThresholdLegend::new(&SUCCEEDED).unit("%").no_data(true).show(ui);
    section(
        ui,
        "As a bar: the bands end to end, the values where they meet under the joins",
    );
    ui.set_max_width(420.0);
    ThresholdLegend::new(&SUCCEEDED)
        .labels(["Failing", "Behind", "Healthy"])
        .title("Runs that succeeded")
        .layout(ThresholdLayout::Bar)
        .unit("%")
        .no_data(true)
        .show(ui);
}
