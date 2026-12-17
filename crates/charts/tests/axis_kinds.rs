//! The chart kinds drawn along categories: what each one's legend lists, each one drawn from rows
//! under the pointer without a fault, and their words read from the catalog where the app left
//! them in English.

use egui::pos2;
use egui_kittest::Harness;
use sokkel_egui::{Appearance, Catalog, install, tokens};
use sokkel_egui_charts::data::{Cell, Row};
use sokkel_egui_charts::{Chart, ChartBand, ChartKind, ChartSpec, ChartStep, ChartWords, HistogramBins, chart_legend};

fn runs() -> Vec<Row> {
    let mut rows = Vec::new();
    for (j, job) in ["nightly-export", "sync-inventory", "rebuild-index"].iter().enumerate() {
        for day in 1..=6 {
            for run in 0..3 {
                rows.push(Row::of([
                    ("job", Cell::from(*job)),
                    ("project", Cell::from(["harbor", "juniper"][(day + run) % 2])),
                    ("day", Cell::from(format!("2026-10-{day:02}"))),
                    (
                        "duration",
                        Cell::Number(40.0 + 20.0 * j as f64 + (day * 7 + run * 3) as f64 % 30.0),
                    ),
                    ("target", Cell::Number(70.0)),
                    ("q10", Cell::Number(30.0)),
                    ("q90", Cell::Number(90.0)),
                ]));
            }
        }
    }
    rows
}

fn labels(kind: ChartKind, spec: &ChartSpec) -> Vec<String> {
    let ctx = egui::Context::default();
    install(&ctx, &Appearance::default());
    chart_legend(&tokens(&ctx), kind, spec)
        .into_iter()
        .map(|item| item.label)
        .collect()
}

#[test]
fn each_kind_lists_what_its_legend_lists() {
    let rows = runs();
    let histogram = ChartSpec::new(rows.clone()).x("duration").series("project");
    assert_eq!(labels(ChartKind::Histogram, &histogram), ["juniper", "harbor"]);
    let counts = ChartSpec::new(rows.clone()).x("duration").bins(HistogramBins::Width {
        width: 10.0,
        start: Some(0.0),
        count: Some(10),
    });
    let ctx = egui::Context::default();
    install(&ctx, &Appearance::default());
    let items = chart_legend(&tokens(&ctx), ChartKind::Histogram, &counts);
    assert_eq!(items[0].label, "Count");
    assert_eq!(items[0].values.len(), 10);
    assert_eq!(items[0].values.iter().flatten().sum::<f64>(), rows.len() as f64);
    assert!(labels(ChartKind::Boxplot, &ChartSpec::new(rows.clone()).x("job").y("duration")).is_empty());
    let steps = ChartSpec::new(rows.clone()).x("job").y("duration");
    assert_eq!(labels(ChartKind::Waterfall, &steps), ["Rise", "Fall", "Total"]);
    assert_eq!(
        labels(ChartKind::Funnel, &steps),
        ["nightly-export", "sync-inventory", "rebuild-index"]
    );
    let bullet = ChartSpec::new(rows.clone())
        .x("job")
        .y("duration")
        .value("target")
        .steps([
            ChartStep::default(),
            ChartStep {
                value: Some(60.0),
                label: Some("Good".into()),
                ..ChartStep::default()
            },
        ]);
    assert_eq!(labels(ChartKind::Bullet, &bullet), ["duration", "Target", "Good"]);
    let range = ChartSpec::new(rows.clone()).x("day").y("duration").series("job");
    assert_eq!(labels(ChartKind::Range, &range).len(), 3);
    let fan = ChartSpec::new(rows.clone())
        .x("day")
        .y("duration")
        .band(ChartBand::new("q10", "q90"))
        .points("target");
    assert_eq!(labels(ChartKind::Fan, &fan), ["Median", "10-90", "Observed"]);
    let dual = ChartSpec::new(rows).x("day").y("duration").y("target");
    assert_eq!(labels(ChartKind::Dual, &dual), ["duration", "target"]);
}

#[test]
fn every_kind_draws_under_the_pointer() {
    let rows = runs();
    let specs = [
        (
            ChartKind::Histogram,
            ChartSpec::new(rows.clone()).x("duration").series("project"),
        ),
        (
            ChartKind::Boxplot,
            ChartSpec::new(rows.clone()).x("job").y("duration").horizontal(true),
        ),
        (
            ChartKind::Waterfall,
            ChartSpec::new(rows.clone()).x("job").y("duration"),
        ),
        (ChartKind::Funnel, ChartSpec::new(rows.clone()).x("job").y("duration")),
        (
            ChartKind::Bullet,
            ChartSpec::new(rows.clone()).x("job").y("duration").value("target"),
        ),
        (
            ChartKind::Step,
            ChartSpec::new(rows.clone()).x("day").y("duration").series("job"),
        ),
        (
            ChartKind::Range,
            ChartSpec::new(rows.clone()).x("day").y("duration").smooth(true),
        ),
        (
            ChartKind::Fan,
            ChartSpec::new(rows.clone())
                .x("day")
                .y("duration")
                .band(ChartBand::new("q10", "q90")),
        ),
        (
            ChartKind::Stream,
            ChartSpec::new(rows.clone()).x("day").series("project"),
        ),
        (
            ChartKind::Dual,
            ChartSpec::new(rows.clone()).x("day").y("duration").y("target"),
        ),
        // nothing to draw: no x
        (ChartKind::Dual, ChartSpec::new(rows)),
    ];
    for (kind, spec) in specs {
        let mut harness = Harness::builder().with_size([480.0, 260.0]).build_ui(|ui| {
            install(ui.ctx(), &Appearance::default());
            ui.add(Chart::new(kind, &spec).height(240.0));
        });
        harness.hover_at(pos2(240.0, 120.0));
        harness.run_steps(3);
        harness.hover_at(pos2(60.0, 200.0));
        harness.run_steps(2);
    }
}

#[test]
fn a_chart_says_its_words_from_the_catalog() {
    let catalog = Catalog::new([("chart.total", "Totalt"), ("chart.median", "Median verdi")]);
    let words = ChartWords::default().resolved(&catalog);
    assert_eq!(words.total, "Totalt");
    assert_eq!(words.median, "Median verdi");
    assert_eq!(words.rise, "Rise");
    let own = ChartWords {
        total: "Sum".into(),
        ..ChartWords::default()
    }
    .resolved(&catalog);
    assert_eq!(own.total, "Sum");
}
