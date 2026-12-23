//! Readings a dashboard or a table shows at a glance: the progress cell, the refresh control, the
//! bar gauge, the gauge panel and the heatmap panel, after sokkel-ui's stories of each.

use eframe::egui::Ui;
use sokkel_egui::{
    Cell, Column, DashboardGrid, DataTable, PanelSpan, ProgressCell, ProgressCellTone, RefreshControl, TableState,
    Threshold, progress_count_chars,
};
use sokkel_egui_charts::{BarGauge, BarGaugeMode, FirstRow, GaugePanel, HeatmapPanel};

use super::{State, section};

/// A run of a job with its steps counted: id, job, state, steps done, steps.
const RUNS: [(&str, &str, &str, f64, f64); 12] = [
    ("run_8f3a00", "nightly-export", "running", 3.0, 5.0),
    ("run_8f3a01", "sync-inventory", "succeeded", 1.0, 1.0),
    ("run_8f3a02", "rebuild-index", "queued", 0.0, 5.0),
    ("run_8f3a03", "send-digest", "running", 1.0, 2.0),
    ("run_8f3a04", "import-orders", "cancelled", 2.0, 3.0),
    ("run_8f3a05", "nightly-export", "succeeded", 5.0, 5.0),
    ("run_8f3a06", "sync-inventory", "failed", 2.0, 4.0),
    ("run_8f3a07", "rebuild-index", "skipped", 2.0, 8.0),
    ("run_8f3a08", "send-digest", "running", 7.0, 12.0),
    ("run_8f3a09", "import-orders", "succeeded", 3.0, 3.0),
    ("run_8f3a0a", "nightly-export", "cancelled", 4.0, 5.0),
    ("run_8f3a0b", "sync-inventory", "running", 1.0, 4.0),
];

/// A term and its cell, as a description list's row.
fn term(ui: &mut Ui, label: &str, cell: ProgressCell) {
    let t = sokkel_egui::tokens(ui.ctx());
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(eframe::egui::vec2(120.0, 20.0), eframe::egui::Sense::hover());
        ui.painter().text(
            rect.left_center(),
            eframe::egui::Align2::LEFT_CENTER,
            label,
            sokkel_egui::TextRole::Body.font(&t),
            t.color("muted-foreground"),
        );
        ui.add_sized([200.0, 20.0], cell);
    });
}

pub fn progress_cell(_: &mut State, ui: &mut Ui) {
    section(ui, "States");
    term(ui, "Partial", ProgressCell::new(2.0, 3.0));
    term(ui, "Done", ProgressCell::new(5.0, 5.0));
    term(ui, "Nothing done", ProgressCell::new(0.0, 5.0));
    term(ui, "Failed", ProgressCell::new(2.0, 4.0).failed(true));
    term(ui, "Quiet", ProgressCell::new(2.0, 3.0).quiet(true));
    term(ui, "Quiet and done", ProgressCell::new(1.0, 1.0).quiet(true));
    term(ui, "No steps", ProgressCell::new(0.0, 0.0));
    section(ui, "Good tone");
    term(ui, "Primary", ProgressCell::new(3.0, 5.0));
    term(ui, "Good", ProgressCell::new(3.0, 5.0).tone(ProgressCellTone::Good));
    term(
        ui,
        "Good, quiet",
        ProgressCell::new(3.0, 5.0).tone(ProgressCellTone::Good).quiet(true),
    );
    // the column's widest count, so every bar starts and ends in line
    let chars = RUNS.iter().map(|run| progress_count_chars(run.4)).max().unwrap_or(3);
    let rows: Vec<Vec<Cell>> = RUNS
        .iter()
        .map(|(id, job, state, done, steps)| {
            vec![
                Cell::Mono((*id).into()),
                Cell::Mono((*job).into()),
                Cell::Text((*state).into()),
                Cell::Progress {
                    value: *done,
                    max: *steps,
                    tone: ProgressCellTone::Primary,
                    failed: *state == "failed",
                    quiet: matches!(*state, "cancelled" | "skipped"),
                    count_chars: Some(chars),
                },
            ]
        })
        .collect();
    let columns = [
        Column::new("Run", 128.0),
        Column::new("Job", 144.0).fill(),
        Column::new("State", 120.0),
        Column::new("Progress", 192.0),
    ];
    section(ui, "Quiet rows, sorted by progress, most done first");
    let mut sorted = TableState::sorted(3, false);
    DataTable::new("story-progress-cells", &columns, &rows, &mut sorted)
        .height(420.0)
        .show(ui);
}

pub fn refresh_control(state: &mut State, ui: &mut Ui) {
    const INTERVALS: [u32; 5] = [0, 10, 30, 60, 300];
    section(ui, "Off, with when it last refreshed");
    let (mut off, mut held) = (0, false);
    RefreshControl::new(&mut off, &mut held, &INTERVALS)
        .updated("updated 09:00:05")
        .show(ui);
    section(ui, "Every 5 minutes, with its pause");
    RefreshControl::new(&mut state.refresh_every, &mut state.refresh_paused, &INTERVALS)
        .updated("updated 09:00:05")
        .show(ui);
    section(ui, "Paused: the play button, the interval muted");
    let (mut every, mut paused) = (30, true);
    RefreshControl::new(&mut every, &mut paused, &INTERVALS)
        .updated("paused")
        .show(ui);
    section(ui, "Refreshing: the arrow turns while it does");
    let (mut every, mut paused) = (10, false);
    RefreshControl::new(&mut every, &mut paused, &INTERVALS)
        .refreshing(true)
        .show(ui);
}

/// Load where a low reading is good: green, then amber from 60, red from 85.
const LOW_IS_GOOD: [Threshold; 3] = [
    Threshold::base("good"),
    Threshold::from(60.0, "warning"),
    Threshold::from(85.0, "critical"),
];

fn workers() -> Vec<(String, Option<f64>)> {
    [
        ("worker-1", Some(34.0)),
        ("worker-2", Some(58.0)),
        ("worker-3", Some(72.0)),
        ("worker-4", Some(91.0)),
    ]
    .into_iter()
    .map(|(name, value)| (name.to_owned(), value))
    .collect()
}

pub fn bar_gauge(_: &mut State, ui: &mut Ui) {
    DashboardGrid::new("story-bar-gauges").show(ui, |grid| {
        grid.cell(PanelSpan::Half, |ui| {
            BarGauge::new("Worker load", workers())
                .unit("%")
                .thresholds(&LOW_IS_GOOD)
                .subtitle("gradient")
                .show(ui);
        });
        grid.cell(PanelSpan::Half, |ui| {
            BarGauge::new("Worker load", workers())
                .unit("%")
                .thresholds(&LOW_IS_GOOD)
                .mode(BarGaugeMode::Basic)
                .subtitle("basic")
                .show(ui);
        });
        grid.cell(PanelSpan::Half, |ui| {
            let jobs = [
                ("nightly-export", Some(1_840.0)),
                ("sync-inventory", None),
                ("a-job-whose-name-runs-long", Some(420.0)),
                ("send-digest", Some(3_600.0)),
            ]
            .into_iter()
            .map(|(name, value)| (name.to_owned(), value));
            BarGauge::new("Mean duration", jobs)
                .range(0.0, 3_600.0)
                .format(|seconds| format!("{:.0} min", seconds / 60.0))
                .info("The mean run of each job today; sync-inventory has not run.")
                .show(ui);
        });
        grid.cell(PanelSpan::Half, |ui| {
            BarGauge::new("Queue depth", workers())
                .color("chart-4")
                .decimals(1)
                .stale_since("Updated 12 min ago")
                .show(ui);
        });
        grid.cell(PanelSpan::Half, |ui| {
            BarGauge::new("Worker load", workers())
                .error("The metrics store did not answer.")
                .technical("GET /api/metrics/load: 503 Service Unavailable")
                .retry(true)
                .show(ui);
        });
        grid.cell(PanelSpan::Half, |ui| {
            BarGauge::new("Worker load", Vec::new()).empty(true).show(ui);
        });
    });
}

/// CPU where a high reading is bad: green, amber from 70, red from 90.
const CPU: [Threshold; 3] = [
    Threshold::base("good"),
    Threshold::from(70.0, "warning"),
    Threshold::from(90.0, "critical"),
];

pub fn gauge_panel(_: &mut State, ui: &mut Ui) {
    DashboardGrid::new("story-gauge-panels").show(ui, |grid| {
        grid.gauge(PanelSpan::Third, |ui| {
            GaugePanel::new("Worker CPU", Some(74.0))
                .unit("%")
                .thresholds(&CPU)
                .show(ui);
        });
        grid.gauge(PanelSpan::Third, |ui| {
            GaugePanel::new("Queue depth", Some(23.0))
                .range(0.0, 60.0)
                .color("chart-4")
                .label("mean")
                .info("The mean queue over the range; one band in the dial's color, as it has no thresholds.")
                .show(ui);
        });
        grid.gauge(PanelSpan::Third, |ui| {
            GaugePanel::new("p95 latency", Some(312.0))
                .range(0.0, 500.0)
                .format(|ms| format!("{:.2} s", ms / 1000.0))
                .show(ui);
        });
        grid.gauge(PanelSpan::Third, |ui| {
            GaugePanel::new("Disk", None).unit("%").thresholds(&CPU).show(ui);
        });
        grid.gauge(PanelSpan::Third, |ui| {
            GaugePanel::new("Worker CPU", Some(41.0))
                .unit("%")
                .thresholds(&CPU)
                .stale_since("Updated 12 min ago")
                .show(ui);
        });
        grid.gauge(PanelSpan::Third, |ui| {
            GaugePanel::new("Worker CPU", Some(41.0))
                .unit("%")
                .error("The metrics store did not answer.")
                .retry(true)
                .show(ui);
        });
    });
}

/// A heatmap's hours, its days and its cells as (hour, day, runs).
type Week = (Vec<String>, Vec<String>, Vec<(usize, usize, f64)>);

/// Runs by hour and weekday: Monday first.
fn week() -> Week {
    let hours: Vec<String> = (0..24).map(|h| format!("{h:02}:00")).collect();
    let days: Vec<String> = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    let mut cells = Vec::new();
    for day in 0..7 {
        for hour in 0..24 {
            // busy in the working day, quiet at the weekend, a nightly export at 02:00
            let working = (8..18).contains(&hour) && day < 5;
            let base = if working { 30.0 } else { 6.0 } + ((hour * 7 + day * 3) % 9) as f64;
            let nightly = if hour == 2 { 24.0 } else { 0.0 };
            cells.push((hour, day, base + nightly));
        }
    }
    (hours, days, cells)
}

pub fn heatmap_panel(_: &mut State, ui: &mut Ui) {
    let (hours, days, cells) = week();
    DashboardGrid::new("story-heatmap-panels").show(ui, |grid| {
        let (x, y, c) = (hours.clone(), days.clone(), cells.clone());
        grid.cell(PanelSpan::Half, move |ui| {
            HeatmapPanel::new("Runs by hour", x, y, c)
                .subtitle("Monday at the bottom")
                .label_every(6)
                .show(ui);
        });
        let (x, y, c) = (hours.clone(), days.clone(), cells.clone());
        grid.cell(PanelSpan::Half, move |ui| {
            HeatmapPanel::new("Runs by hour", x, y, c)
                .subtitle("Monday at the top, stepped")
                .first_row(FirstRow::Top)
                .scale(["good", "warning", "critical"])
                .label_every(4)
                .show(ui);
        });
        // two figures for one pair are summed: 12 and 18 runs at Monday 02:00 write 30
        let mut twice = cells.clone();
        twice.push((2, 0, 18.0));
        let (x, y) = (hours.clone(), days.clone());
        grid.cell(PanelSpan::Half, move |ui| {
            HeatmapPanel::new("Run minutes", x, y, twice)
                .scale(["chart-3"])
                .format(|minutes| format!("{minutes:.0} min"))
                .show_scale(false)
                .show(ui);
        });
        let (x, y, c) = (hours.clone(), days.clone(), cells.clone());
        grid.cell(PanelSpan::Half, move |ui| {
            HeatmapPanel::new("Runs by hour", x, y, c)
                .subtitle("as rows")
                .default_data(true)
                .show(ui);
        });
        let (x, y, c) = (hours.clone(), days.clone(), cells.clone());
        grid.cell(PanelSpan::Half, move |ui| {
            HeatmapPanel::new("Runs by hour", x, y, c)
                .error("The metrics store did not answer.")
                .technical("GET /api/metrics/runs: 503 Service Unavailable")
                .retry(true)
                .show(ui);
        });
        grid.cell(PanelSpan::Half, |ui| {
            HeatmapPanel::new("Runs by hour", Vec::<String>::new(), Vec::<String>::new(), Vec::new())
                .empty(true)
                .show(ui);
        });
    });
}
