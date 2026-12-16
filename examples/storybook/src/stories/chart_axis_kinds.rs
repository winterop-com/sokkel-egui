//! The chart kinds that draw a spread, a running total, stages, a figure against its bands, and
//! lines and bands along categories, each from rows in a chart panel.

use eframe::egui::Ui;
use sokkel_egui_charts::data::{Aggregate, Cell, Row};
use sokkel_egui_charts::{
    AxisSide, ChartAxis, ChartBand, ChartKind, ChartLayer, ChartPanel, ChartSpec, ChartStep, Fill, HistogramBins,
    LayerMark, Stack,
};

use super::{State, section};

const JOBS: [&str; 4] = ["nightly-export", "sync-inventory", "rebuild-index", "send-digest"];
const PROJECTS: [&str; 3] = ["harbor", "juniper", "larkspur"];

/// A figure that wanders but always reads the same, from a few whole numbers.
fn wander(a: usize, b: usize, spread: usize) -> f64 {
    ((a * 37 + b * 101 + a * b * 13) % spread) as f64
}

/// Tidevann's runs over a fortnight: a row per run with its job, project, day and duration.
fn runs() -> Vec<Row> {
    let mut rows = Vec::new();
    for (j, job) in JOBS.iter().enumerate() {
        for day in 1..=14 {
            for run in 0..4 {
                let base = 60.0 + 35.0 * j as f64;
                let swing = 30.0 * ((day * 3 + run * 7 + j) as f64 * 0.9).sin();
                // now and then a run that hangs
                let slow = if (day * 5 + run * 3 + j) % 23 == 0 { 140.0 } else { 0.0 };
                rows.push(Row::of([
                    ("job", Cell::from(*job)),
                    ("project", Cell::from(PROJECTS[(j + run) % 3])),
                    ("day", Cell::from(format!("Oct {day}"))),
                    ("date", Cell::from(format!("2026-10-{day:02}"))),
                    (
                        "duration",
                        Cell::Number((base + swing + slow + wander(j, day + run, 17)).round()),
                    ),
                ]));
            }
        }
    }
    rows
}

fn panel(ui: &mut Ui, title: &str, subtitle: &str, kind: ChartKind, spec: &ChartSpec) {
    ChartPanel::new(title, kind, spec).subtitle(subtitle).show(ui);
}

/// Two panels side by side.
fn pair(ui: &mut Ui, left: impl FnOnce(&mut Ui), right: impl FnOnce(&mut Ui)) {
    ui.columns(2, |columns| {
        columns[0].push_id("left", left);
        columns[1].push_id("right", right);
    });
}

pub fn histogram(_: &mut State, ui: &mut Ui) {
    let rows = runs();
    section(ui, "How long runs take: one number cut into bins");
    let one = ChartSpec::new(rows.clone()).x("duration").unit(" s");
    let overlaid = ChartSpec::new(rows.clone()).x("duration").series("project").unit(" s");
    pair(
        ui,
        |ui| panel(ui, "Run duration", "Bins on round edges", ChartKind::Histogram, &one),
        |ui| {
            panel(
                ui,
                "Run duration by project",
                "Laid over each other",
                ChartKind::Histogram,
                &overlaid,
            )
        },
    );
    ui.add_space(16.0);
    let stacked = ChartSpec::new(rows.clone())
        .x("duration")
        .series("project")
        .stack(Stack::Stacked)
        .bins(HistogramBins::Width {
            width: 25.0,
            start: None,
            count: None,
        })
        .unit(" s");
    let shares = ChartSpec::new(rows)
        .x("duration")
        .series("project")
        .stack(Stack::Percent)
        .bins(HistogramBins::Count(6))
        .unit(" s");
    pair(
        ui,
        |ui| {
            panel(
                ui,
                "Run duration by project",
                "Stacked, 25 s bins",
                ChartKind::Histogram,
                &stacked,
            )
        },
        |ui| {
            panel(
                ui,
                "Share of each bin",
                "To 100%, about six bins",
                ChartKind::Histogram,
                &shares,
            )
        },
    );
}

pub fn boxplot(_: &mut State, ui: &mut Ui) {
    let rows = runs();
    section(ui, "Each job's spread of durations");
    let upright = ChartSpec::new(rows.clone()).x("job").y("duration").unit(" s");
    let lying = ChartSpec::new(rows)
        .x("project")
        .y("duration")
        .horizontal(true)
        .color("duration", "kind-teal")
        .unit(" s");
    pair(
        ui,
        |ui| {
            panel(
                ui,
                "Duration by job",
                "Quartiles, whiskers and outliers",
                ChartKind::Boxplot,
                &upright,
            )
        },
        |ui| {
            panel(
                ui,
                "Duration by project",
                "Lying down, in a color of its own",
                ChartKind::Boxplot,
                &lying,
            )
        },
    );
}

/// Rows of a step and its change.
fn changes(steps: &[(&str, f64)]) -> Vec<Row> {
    steps
        .iter()
        .map(|(step, change)| Row::of([("step", Cell::from(*step)), ("change", Cell::Number(*change))]))
        .collect()
}

pub fn waterfall(_: &mut State, ui: &mut Ui) {
    section(ui, "A running total: each change from where the last one ended");
    let queue = ChartSpec::new(changes(&[
        ("Mon", 120.0),
        ("Tue", 34.0),
        ("Wed", -52.0),
        ("Thu", 18.0),
        ("Fri", -71.0),
        ("Sat", 9.0),
        ("Sun", -12.0),
    ]))
    .x("step")
    .y("change");
    let hours = ChartSpec::new(changes(&[
        ("Budget", 400.0),
        ("nightly-export", -120.0),
        ("sync-inventory", -95.0),
        ("Credits", 60.0),
        ("rebuild-index", -140.0),
    ]))
    .x("step")
    .y("change")
    .unit(" h")
    .color("Rise", "kind-teal")
    .color("Fall", "kind-pink")
    .color("Total", "chart-4");
    pair(
        ui,
        |ui| panel(ui, "Runs waiting", "Over the week", ChartKind::Waterfall, &queue),
        |ui| {
            panel(
                ui,
                "Compute hours",
                "In colors of its own",
                ChartKind::Waterfall,
                &hours,
            )
        },
    );
}

pub fn funnel(_: &mut State, ui: &mut Ui) {
    section(ui, "Stages narrowing by their figure, each with its share of the first");
    let rows: Vec<Row> = [
        ("Queued", 1240.0),
        ("Started", 1180.0),
        ("Finished", 1032.0),
        ("Succeeded", 912.0),
        ("Exported", 64.0),
    ]
    .into_iter()
    .map(|(stage, runs)| Row::of([("stage", Cell::from(stage)), ("runs", Cell::Number(runs))]))
    .collect();
    let plain = ChartSpec::new(rows.clone()).x("stage").y("runs");
    let toned = ChartSpec::new(rows)
        .x("stage")
        .y("runs")
        .color("Exported", "status-succeeded");
    pair(
        ui,
        |ui| panel(ui, "Runs through the pipeline", "This week", ChartKind::Funnel, &plain),
        |ui| {
            panel(
                ui,
                "Runs through the pipeline",
                "The last stage in a color of its own",
                ChartKind::Funnel,
                &toned,
            )
        },
    );
}

pub fn bullet(_: &mut State, ui: &mut Ui) {
    section(ui, "A figure against its target and the bands it falls in");
    let rows: Vec<Row> = [
        ("nightly-export", 96.5, 98.0),
        ("sync-inventory", 88.0, 95.0),
        ("rebuild-index", 99.2, 97.0),
        ("send-digest", 72.0, 90.0),
    ]
    .into_iter()
    .map(|(job, rate, target)| {
        Row::of([
            ("job", Cell::from(job)),
            ("success", Cell::Number(rate)),
            ("target", Cell::Number(target)),
        ])
    })
    .collect();
    let bands = [
        ChartStep {
            value: None,
            color: None,
            label: Some("Poor".into()),
        },
        ChartStep {
            value: Some(80.0),
            color: None,
            label: Some("Fair".into()),
        },
        ChartStep {
            value: Some(95.0),
            color: None,
            label: Some("Good".into()),
        },
    ];
    let lying = ChartSpec::new(rows.clone())
        .x("job")
        .y("success")
        .value("target")
        .steps(bands.clone())
        .max(100.0)
        .unit("%");
    let standing = ChartSpec::new(rows)
        .x("job")
        .y("success")
        .value("target")
        .steps([
            ChartStep {
                value: None,
                color: Some("critical".into()),
                label: Some("Below".into()),
            },
            ChartStep {
                value: Some(90.0),
                color: Some("good".into()),
                label: Some("Met".into()),
            },
        ])
        .horizontal(false)
        .max(100.0)
        .unit("%");
    pair(
        ui,
        |ui| {
            panel(
                ui,
                "Success rate",
                "Against each job's target",
                ChartKind::Bullet,
                &lying,
            )
        },
        |ui| {
            panel(
                ui,
                "Success rate",
                "Standing, bands in tones",
                ChartKind::Bullet,
                &standing,
            )
        },
    );
}

/// The workers a pool holds through a day, hour by hour.
fn workers() -> Vec<Row> {
    let pools = [
        ("harbor", [2, 2, 2, 4, 6, 6, 8, 8, 6, 4, 4, 2]),
        ("juniper", [1, 1, 3, 3, 3, 5, 5, 5, 3, 3, 1, 1]),
    ];
    let mut rows = Vec::new();
    for (pool, counts) in pools {
        for (hour, count) in counts.iter().enumerate() {
            rows.push(Row::of([
                ("hour", Cell::from(format!("{:02}:00", hour * 2))),
                ("pool", Cell::from(pool)),
                ("workers", Cell::Number(f64::from(*count))),
            ]));
        }
    }
    rows
}

pub fn step(_: &mut State, ui: &mut Ui) {
    section(ui, "A level that changes at moments: held flat, then a step");
    let lines = ChartSpec::new(workers()).x("hour").y("workers").series("pool");
    let filled = ChartSpec::new(workers())
        .x("hour")
        .y("workers")
        .series("pool")
        .stack(Stack::Stacked)
        .fill(Fill::Gradient);
    pair(
        ui,
        |ui| panel(ui, "Workers per pool", "Stepped lines", ChartKind::Step, &lines),
        |ui| {
            panel(
                ui,
                "Workers in all",
                "Stacked, fading under the steps",
                ChartKind::Step,
                &filled,
            )
        },
    );
}

pub fn range(_: &mut State, ui: &mut Ui) {
    let rows = runs();
    section(ui, "A band from low to high with a line through its middle");
    let one = ChartSpec::new(rows.clone()).x("day").y("duration").unit(" s");
    let several = ChartSpec::new(rows.into_iter().filter(|row| {
        matches!(row.get("job"), Some(Cell::Text(job)) if job == "nightly-export" || job == "send-digest")
    }).collect())
    .x("day")
    .y("duration")
    .series("job")
    .smooth(true)
    .unit(" s");
    pair(
        ui,
        |ui| {
            panel(
                ui,
                "Run duration",
                "10th to 90th percentile, the median through it",
                ChartKind::Range,
                &one,
            )
        },
        |ui| {
            panel(
                ui,
                "Run duration by job",
                "Smooth, a band each",
                ChartKind::Range,
                &several,
            )
        },
    );
}

/// Runs a day: what came before, then a forecast's median and bands, and what came after.
fn forecast() -> Vec<Row> {
    let mut rows = Vec::new();
    for day in 1..=21 {
        let level = 180.0 + 40.0 * (day as f64 * 0.45).sin() + day as f64 * 2.0;
        let mut row = vec![("day", Cell::from(format!("Oct {day}")))];
        if day <= 12 {
            row.push(("runs", Cell::Number(level.round())));
        } else {
            let ahead = (day - 12) as f64;
            row.push(("median", Cell::Number(level.round())));
            row.push(("q10", Cell::Number((level - 12.0 - 6.0 * ahead).round())));
            row.push(("q90", Cell::Number((level + 12.0 + 6.0 * ahead).round())));
            row.push(("q25", Cell::Number((level - 6.0 - 3.0 * ahead).round())));
            row.push(("q75", Cell::Number((level + 6.0 + 3.0 * ahead).round())));
            if day <= 16 {
                row.push(("observed", Cell::Number((level + 9.0 * (day as f64).cos()).round())));
            }
        }
        rows.push(Row::of(row));
    }
    rows
}

pub fn fan(_: &mut State, ui: &mut Ui) {
    section(ui, "A forecast against the truth");
    let fan = ChartSpec::new(forecast())
        .x("day")
        .y("median")
        .band(ChartBand::new("q10", "q90"))
        .band(ChartBand::new("q25", "q75"))
        .history("runs")
        .points("observed");
    let alone = ChartSpec::new(forecast())
        .x("day")
        .y("median")
        .band(ChartBand::new("q10", "q90").label("Likely"))
        .points("observed")
        .bridge(false)
        .palette(["kind-teal"]);
    pair(
        ui,
        |ui| {
            panel(
                ui,
                "Runs a day",
                "History, the forecast's bands and the truth",
                ChartKind::Fan,
                &fan,
            )
        },
        |ui| panel(ui, "Runs a day", "One band, named", ChartKind::Fan, &alone),
    );
}

pub fn stream(_: &mut State, ui: &mut Ui) {
    let rows = runs();
    section(ui, "Each project a band flowing through the fortnight");
    let by_date = ChartSpec::new(rows.clone())
        .x("date")
        .y("duration")
        .series("project")
        .unit(" s");
    let by_job = ChartSpec::new(rows)
        .x("day")
        .y("duration")
        .series("job")
        .aggregate(Aggregate::Avg)
        .unit(" s");
    pair(
        ui,
        |ui| {
            panel(
                ui,
                "Time spent by project",
                "Summed, by date",
                ChartKind::Stream,
                &by_date,
            )
        },
        |ui| {
            panel(
                ui,
                "Average duration by job",
                "Along the days",
                ChartKind::Stream,
                &by_job,
            )
        },
    );
}

/// Runs a day and the share that failed.
fn failures() -> Vec<Row> {
    (1..=10)
        .map(|day| {
            let runs = 140.0 + 30.0 * (day as f64 * 0.7).sin() + wander(day, 3, 20);
            let failed = 2.0 + 3.0 * (day as f64 * 1.3).cos().abs() + wander(day, 1, 3);
            Row::of([
                ("day", Cell::from(format!("Oct {day}"))),
                ("runs", Cell::Number(runs.round())),
                ("failed", Cell::Number((failed * 10.0).round() / 10.0)),
                ("goal", Cell::Number(4.0)),
            ])
        })
        .collect()
}

pub fn dual(_: &mut State, ui: &mut Ui) {
    section(ui, "Bars and a line on a value axis each side");
    let plain = ChartSpec::new(failures()).x("day").y("runs").y("failed");
    let named = ChartSpec::new(failures())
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
        .left_axis(ChartAxis::named("Runs"))
        .right_axis(ChartAxis::named("Failed").unit("%").range(Some(0.0), Some(10.0)));
    pair(
        ui,
        |ui| {
            panel(
                ui,
                "Runs and failures",
                "Bars on the left, a line on the right",
                ChartKind::Dual,
                &plain,
            )
        },
        |ui| {
            panel(
                ui,
                "Runs and failures",
                "Axes named, a dashed goal",
                ChartKind::Dual,
                &named,
            )
        },
    );
}
