//! The chart kinds drawn round a middle, each in a chart panel: radars and roses of Tidevann's
//! runs, gauges in each dial and rings of figures.

use eframe::egui::Ui;
use sokkel_egui::{MenuItem, PanelMenu};
use sokkel_egui_charts::data::{Aggregate, Cell, Row};
use sokkel_egui_charts::{ChartKind, ChartPanel, ChartSpec, ChartStep, Fill, GaugeDial};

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
const DAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

/// Tidevann's runs in a week: a row per project, job, weekday and state, with how many and how
/// long they took.
fn runs() -> Vec<Row> {
    let mut rows = Vec::new();
    for (p, project) in PROJECTS.iter().enumerate() {
        for (j, job) in JOBS.iter().enumerate() {
            for (d, day) in DAYS.iter().enumerate() {
                for (s, state) in STATES.iter().enumerate() {
                    let base = [30.0, 3.0, 1.0][s];
                    let weekend = if d >= 5 { 0.5 } else { 1.0 };
                    let shape = 1.0 + 0.45 * ((j as f64 * 1.7 + p as f64 * 2.3).sin());
                    let count = (base * shape * weekend + ((p * 7 + j * 3 + d * 5 + s) % 4) as f64).round();
                    rows.push(Row::of([
                        ("project", Cell::from(*project)),
                        ("job", Cell::from(*job)),
                        ("weekday", Cell::from(*day)),
                        ("state", Cell::from(*state)),
                        ("runs", Cell::Number(count)),
                        (
                            "duration",
                            Cell::Number((60.0 + 35.0 * j as f64 + 20.0 * p as f64 + 9.0 * d as f64).round()),
                        ),
                    ]));
                }
            }
        }
    }
    rows
}

/// A panel of a kind, with a menu and expand in its head as a board's panels have them.
fn panel(ui: &mut Ui, title: &str, subtitle: &str, kind: ChartKind, spec: &ChartSpec) {
    PanelMenu::new(vec![MenuItem::action("Edit"), MenuItem::action("Remove")])
        .expandable(true)
        .show(ui, |ui| ChartPanel::new(title, kind, spec).subtitle(subtitle).show(ui));
}

/// One panel of a row, drawn in its column.
type Panel<'a> = Box<dyn FnOnce(&mut Ui) + 'a>;

/// Panels side by side, as many as `cells`.
fn row(ui: &mut Ui, cells: Vec<Panel<'_>>) {
    let count = cells.len();
    ui.columns(count, |columns| {
        for (i, (column, cell)) in columns.iter_mut().zip(cells).enumerate() {
            column.push_id(i, cell);
        }
    });
}

fn figures() -> impl Fn(f64) -> String + Send + Sync + 'static {
    |v| sokkel_egui::format_value(v, None)
}

pub fn radar(_: &mut State, ui: &mut Ui) {
    let rows = runs();
    section(ui, "A radar: a spoke per category, a polygon per series");
    let radar = ChartSpec::new(rows.clone())
        .x("job")
        .y("runs")
        .series("project")
        .format(figures());
    // a target drawn dashed beside the week's runs, on circles in five rings
    let mut targets = rows.clone();
    for job in JOBS {
        targets.push(Row::of([
            ("job", Cell::from(job)),
            ("project", Cell::from("target")),
            ("runs", Cell::Number(160.0)),
        ]));
    }
    let round = ChartSpec::new(targets)
        .x("job")
        .y("runs")
        .series("project")
        .series_order(["harbor", "target"])
        .color("target", "muted-foreground")
        .dashed(["target"])
        .hidden(["juniper", "larkspur"])
        .round(true)
        .levels(5)
        .max(250.0)
        .fill(Fill::None)
        .format(figures());
    row(
        ui,
        vec![
            Box::new(|ui| panel(ui, "Runs by job", "By project", ChartKind::Radar, &radar)),
            Box::new(|ui| {
                panel(
                    ui,
                    "Harbor against its target",
                    "Round, outlines alone",
                    ChartKind::Radar,
                    &round,
                )
            }),
        ],
    );
}

pub fn rose(_: &mut State, ui: &mut Ui) {
    let rows = runs();
    section(ui, "A rose: a wedge per category, as long as its figure");
    let weekdays = ChartSpec::new(rows.clone())
        .x("weekday")
        .y("runs")
        .order(DAYS)
        .color("Sat", "kind-teal")
        .color("Sun", "kind-teal")
        .format(figures());
    let stacked = ChartSpec::new(rows)
        .x("weekday")
        .y("runs")
        .series("state")
        .order(DAYS)
        .color("succeeded", "good")
        .color("failed", "critical")
        .color("cancelled", "muted-foreground")
        .format(figures());
    row(
        ui,
        vec![
            Box::new(|ui| {
                panel(
                    ui,
                    "Runs by weekday",
                    "The weekend in its own color",
                    ChartKind::Rose,
                    &weekdays,
                )
            }),
            Box::new(|ui| {
                panel(
                    ui,
                    "Runs by weekday and state",
                    "Stacked outward",
                    ChartKind::Rose,
                    &stacked,
                )
            }),
        ],
    );
}

/// A success rate's three steps: under 90 critical, under 97 warning, then success.
fn rate_steps() -> Vec<ChartStep> {
    vec![
        ChartStep {
            value: None,
            color: Some("critical".into()),
            label: Some("Failing".into()),
        },
        ChartStep {
            value: Some(90.0),
            color: Some("warning".into()),
            label: Some("Slipping".into()),
        },
        ChartStep {
            value: Some(97.0),
            color: Some("good".into()),
            label: Some("Healthy".into()),
        },
    ]
}

/// A figure per project: its success rate this week.
fn rates() -> Vec<Row> {
    [("harbor", 98.4), ("juniper", 93.1), ("larkspur", 86.5)]
        .into_iter()
        .map(|(project, rate)| Row::of([("project", Cell::from(project)), ("rate", Cell::Number(rate))]))
        .collect()
}

pub fn gauge(_: &mut State, ui: &mut Ui) {
    let rates = rates();
    let rate = |project: &str, dial: GaugeDial| {
        ChartSpec::new(
            rates
                .iter()
                .filter(|row| row.get("project").and_then(Cell::as_text) == Some(project))
                .cloned()
                .collect(),
        )
        .y("rate")
        .unit("%")
        .steps(rate_steps())
        .dial(dial)
    };
    section(ui, "A gauge: one figure on a dial, colored by its step");
    let arc = rate("harbor", GaugeDial::Arc).total("Success rate");
    let ring = rate("juniper", GaugeDial::Ring).total("Success rate");
    let half = rate("larkspur", GaugeDial::Half).total("Success rate");
    row(
        ui,
        vec![
            Box::new(|ui| panel(ui, "Harbor", "Arc", ChartKind::Gauge, &arc)),
            Box::new(|ui| panel(ui, "Juniper", "Ring", ChartKind::Gauge, &ring)),
            Box::new(|ui| panel(ui, "Larkspur", "Half", ChartKind::Gauge, &half)),
        ],
    );
    ui.add_space(16.0);
    let bands = rate("juniper", GaugeDial::Bands).total("Success rate").min(80.0);
    // the longest run of nightly-export, in seconds, on a needle from 0 to 600
    let longest = ChartSpec::new(runs())
        .y("duration")
        .aggregate(Aggregate::Max)
        .max(600.0)
        .unit(" s")
        .steps(vec![
            ChartStep {
                value: None,
                color: Some("good".into()),
                label: None,
            },
            ChartStep {
                value: Some(300.0),
                color: Some("warning".into()),
                label: None,
            },
            ChartStep {
                value: Some(480.0),
                color: Some("critical".into()),
                label: None,
            },
        ])
        .dial(GaugeDial::Needle)
        .total("Longest run");
    let small = rate("harbor", GaugeDial::Arc).small(true);
    row(
        ui,
        vec![
            Box::new(|ui| panel(ui, "Juniper", "Bands, from 80", ChartKind::Gauge, &bands)),
            Box::new(|ui| panel(ui, "Longest run", "Needle", ChartKind::Gauge, &longest)),
            Box::new(|ui| panel(ui, "Harbor", "Small, no label", ChartKind::Gauge, &small)),
        ],
    );
}

pub fn rings(_: &mut State, ui: &mut Ui) {
    let rates = rates();
    section(ui, "Rings: a ring per figure, filling toward its share");
    let projects = ChartSpec::new(rates.clone())
        .y("rate")
        .series("project")
        .min(80.0)
        .unit("%");
    let one = ChartSpec::new(rates.into_iter().take(1).collect()).y("rate").unit("%");
    row(
        ui,
        vec![
            Box::new(|ui| panel(ui, "Success rate", "By project, from 80", ChartKind::Rings, &projects)),
            Box::new(|ui| panel(ui, "Harbor", "One ring", ChartKind::Rings, &one)),
        ],
    );
}
