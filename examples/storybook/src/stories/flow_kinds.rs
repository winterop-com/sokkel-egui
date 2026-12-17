//! The chart kinds that nest, flow, fill a calendar or cross axes, each in a chart panel:
//! treemaps and sunbursts of Tidevann's runs, a sankey through their stages, a calendar of a
//! month and of a season, and parallel coordinates of the runs.

use eframe::egui::Ui;
use sokkel_egui::{MenuItem, PanelMenu};
use sokkel_egui_charts::data::{Cell, Row};
use sokkel_egui_charts::{ChartKind, ChartPanel, ChartSpec};

use super::{State, section};

const JOBS: [&str; 5] = [
    "nightly-export",
    "sync-inventory",
    "rebuild-index",
    "send-digest",
    "import-orders",
];
const PROJECTS: [&str; 3] = ["harbor", "juniper", "larkspur"];
const STATES: [&str; 3] = ["succeeded", "failed", "cancelled"];
const PEOPLE: [&str; 4] = ["ada", "grace", "linus", "margaret"];

/// A figure that wanders but always reads the same, from a few whole numbers.
fn wander(a: usize, b: usize, spread: usize) -> f64 {
    ((a * 37 + b * 101 + a * b * 13) % spread) as f64
}

/// Tidevann's runs: a row per project, job and state, with how many, who started them and how long
/// they took.
fn runs() -> Vec<Row> {
    let mut rows = Vec::new();
    for (p, project) in PROJECTS.iter().enumerate() {
        for (j, job) in JOBS.iter().enumerate() {
            // not every project runs every job
            if (p + j) % 4 == 3 {
                continue;
            }
            for (s, state) in STATES.iter().enumerate() {
                let base = [60.0, 6.0, 2.0][s];
                let count = (base * (1.0 + 0.5 * ((j as f64 * 1.3 + p as f64).sin())) + wander(p, j + s, 5)).round();
                rows.push(Row::of([
                    ("project", Cell::from(*project)),
                    ("job", Cell::from(*job)),
                    ("state", Cell::from(*state)),
                    ("person", Cell::from(PEOPLE[(p + j + s) % 4])),
                    ("runs", Cell::Number(count)),
                    (
                        "duration",
                        Cell::Number(60.0 + 30.0 * j as f64 + 15.0 * p as f64 + wander(p, j, 25)),
                    ),
                    (
                        "rows",
                        Cell::Number(800.0 + 450.0 * j as f64 + wander(p, j + s, 300) * 3.0),
                    ),
                ]));
            }
        }
    }
    rows
}

/// A run a day from `from` for `days`, its count wandering, the weekends quieter.
fn daily(from: (i32, u32), days: u32) -> Vec<Row> {
    let (year, month) = from;
    let lengths = |m: u32| match m {
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    let (mut m, mut d) = (month, 1);
    (0..days)
        .map(|i| {
            let row = Row::of([
                ("day", Cell::from(format!("{year:04}-{m:02}-{d:02}"))),
                (
                    "runs",
                    Cell::Number(
                        (40.0 + 18.0 * ((i as f64) * 0.45).sin() + wander(i as usize, 3, 15)
                            - if (i + 6) % 7 >= 5 { 25.0 } else { 0.0 })
                        .max(2.0),
                    ),
                ),
            ]);
            d += 1;
            if d > lengths(m) {
                d = 1;
                m += 1;
            }
            row
        })
        .collect()
}

/// A panel of a kind, with a menu and expand in its head as a board's panels have them.
fn panel(ui: &mut Ui, title: &str, subtitle: &str, kind: ChartKind, spec: &ChartSpec) {
    PanelMenu::new(vec![MenuItem::action("Edit"), MenuItem::action("Remove")])
        .expandable(true)
        .show(ui, |ui| ChartPanel::new(title, kind, spec).subtitle(subtitle).show(ui));
}

/// Two panels side by side.
fn pair(ui: &mut Ui, left: impl FnOnce(&mut Ui), right: impl FnOnce(&mut Ui)) {
    ui.columns(2, |columns| {
        columns[0].push_id("left", left);
        columns[1].push_id("right", right);
    });
}

fn figures() -> impl Fn(f64) -> String + Send + Sync + 'static {
    |v| sokkel_egui::format_value(v, None)
}

pub fn nested(_: &mut State, ui: &mut Ui) {
    let rows = runs();
    section(ui, "A treemap and a sunburst: the rows grouped field by field");
    let tree = ChartSpec::new(rows.clone())
        .path(["project", "job"])
        .y("runs")
        .format(figures());
    let burst = ChartSpec::new(rows.clone())
        .path(["project", "job", "state"])
        .y("runs")
        .color("failed", "critical")
        .format(figures());
    pair(
        ui,
        |ui| panel(ui, "Runs by project and job", "A treemap", ChartKind::Treemap, &tree),
        |ui| {
            panel(
                ui,
                "Runs by project, job and state",
                "A sunburst",
                ChartKind::Sunburst,
                &burst,
            )
        },
    );
    ui.add_space(16.0);
    let counted = ChartSpec::new(rows.clone()).path(["person", "project"]);
    let hidden = ChartSpec::new(rows)
        .path(["project", "job"])
        .y("runs")
        .hidden(["juniper"])
        .format(figures());
    pair(
        ui,
        |ui| {
            panel(
                ui,
                "Runs started by each person",
                "Rows counted",
                ChartKind::Sunburst,
                &counted,
            )
        },
        |ui| {
            panel(
                ui,
                "Runs by project and job",
                "Juniper hidden",
                ChartKind::Treemap,
                &hidden,
            )
        },
    );
}

pub fn flows(_: &mut State, ui: &mut Ui) {
    let rows = runs();
    section(ui, "A sankey: the rows flowing from stage to stage");
    let three = ChartSpec::new(rows.clone())
        .path(["project", "job", "state"])
        .y("runs")
        .color("succeeded", "good")
        .color("failed", "critical")
        .color("cancelled", "muted-foreground")
        .format(figures());
    panel(
        ui,
        "Runs from project to job to state",
        "Weighed by runs",
        ChartKind::Sankey,
        &three,
    );
    ui.add_space(16.0);
    let two = ChartSpec::new(rows).path(["person", "project"]);
    panel(
        ui,
        "Who starts each project's runs",
        "Rows counted",
        ChartKind::Sankey,
        &two,
    );
}

pub fn calendar(_: &mut State, ui: &mut Ui) {
    section(ui, "A calendar: each day shaded by its figure");
    let month = ChartSpec::new(daily((2026, 11), 30))
        .x("day")
        .y("runs")
        .field_name("runs", "Runs")
        .format(figures());
    let season = ChartSpec::new(daily((2026, 9), 91))
        .x("day")
        .y("runs")
        .field_name("runs", "Runs")
        .color("value", "kind-teal")
        .format(figures());
    pair(
        ui,
        |ui| {
            panel(
                ui,
                "Runs in November",
                "One month, a wall calendar",
                ChartKind::Calendar,
                &month,
            )
        },
        |ui| {
            panel(
                ui,
                "Runs this autumn",
                "Three months, weeks across",
                ChartKind::Calendar,
                &season,
            )
        },
    );
}

pub fn parallel(_: &mut State, ui: &mut Ui) {
    let rows = runs();
    section(ui, "Parallel coordinates: an axis per field, a line per row");
    let plain = ChartSpec::new(rows.clone())
        .y("runs")
        .y("duration")
        .y("rows")
        .field_name("runs", "Runs")
        .field_name("duration", "Duration")
        .field_name("rows", "Rows moved");
    let grouped = ChartSpec::new(rows)
        .y("runs")
        .y("job")
        .y("duration")
        .y("state")
        .series("project")
        .field_name("job", "Job")
        .field_name("runs", "Runs")
        .field_name("duration", "Duration")
        .field_name("state", "State")
        .smooth(true);
    pair(
        ui,
        |ui| {
            panel(
                ui,
                "Runs, duration and rows moved",
                "A line per row",
                ChartKind::Parallel,
                &plain,
            )
        },
        |ui| {
            panel(
                ui,
                "By project",
                "Labels on their own axes",
                ChartKind::Parallel,
                &grouped,
            )
        },
    );
}
