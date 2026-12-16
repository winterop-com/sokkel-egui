//! The kinds drawn round a middle: the figures a gauge and rings show, what their legends list,
//! and the figures a rose says under the pointer.

use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::install;
use sokkel_egui_charts::data::{Aggregate, Cell, Row};
use sokkel_egui_charts::{
    Chart, ChartKind, ChartSpec, RingFigure, chart_legend, dial_splits, gauge_figure, ring_figures,
};

fn rates() -> Vec<Row> {
    [
        ("harbor", 98.0, 40.0),
        ("juniper", 93.0, 25.0),
        ("larkspur", 86.0, 10.0),
    ]
    .into_iter()
    .map(|(project, rate, runs)| {
        Row::of([
            ("project", Cell::from(project)),
            ("rate", Cell::Number(rate)),
            ("runs", Cell::Number(runs)),
        ])
    })
    .collect()
}

#[test]
fn a_gauge_shows_its_rows_combined_or_counted() {
    assert_eq!(gauge_figure(&ChartSpec::new(rates()).y("runs")), Some(75.0));
    assert_eq!(
        gauge_figure(&ChartSpec::new(rates()).y("rate").aggregate(Aggregate::Max)),
        Some(98.0)
    );
    assert_eq!(gauge_figure(&ChartSpec::new(rates())), Some(3.0));
}

#[test]
fn rings_go_by_series_then_by_field() {
    let by_project = ring_figures(&ChartSpec::new(rates()).y("rate").series("project"));
    assert_eq!(
        by_project,
        vec![
            RingFigure {
                name: "harbor".into(),
                value: Some(98.0)
            },
            RingFigure {
                name: "juniper".into(),
                value: Some(93.0)
            },
            RingFigure {
                name: "larkspur".into(),
                value: Some(86.0)
            },
        ]
    );
    let mut each = ChartSpec::new(rates()).y("runs").y("rate");
    each.aggregate = vec![Aggregate::Sum, Aggregate::Avg];
    let by_field = ring_figures(&each);
    assert_eq!(by_field[0].value, Some(75.0));
    assert_eq!(by_field[1].name, "rate");
    assert_eq!(by_field[1].value, Some(277.0 / 3.0));
    assert_eq!(ring_figures(&ChartSpec::new(rates()))[0].value, Some(3.0));
}

#[test]
fn a_needle_splits_its_scale_on_round_figures() {
    assert_eq!(dial_splits(0.0, 100.0), 5);
    assert_eq!(dial_splits(0.0, 600.0), 6);
    assert_eq!(dial_splits(80.0, 100.0), 4);
}

#[test]
fn legends_list_what_each_kind_draws() {
    let t = sokkel_egui::Tokens::resolve(&sokkel_egui::Appearance::default(), false);
    let radar = ChartSpec::new(rates()).x("project").y("rate");
    assert_eq!(chart_legend(&t, ChartKind::Radar, &radar).len(), 1);
    // a rose of one series colors its categories and lists none; of several, its series
    assert!(chart_legend(&t, ChartKind::Rose, &radar).is_empty());
    let several = ChartSpec::new(rates()).x("project").y("rate").y("runs");
    let names: Vec<String> = chart_legend(&t, ChartKind::Rose, &several)
        .into_iter()
        .map(|item| item.key)
        .collect();
    assert_eq!(names, ["rate", "runs"]);
    let rings = chart_legend(
        &t,
        ChartKind::Rings,
        &ChartSpec::new(rates()).y("rate").series("project"),
    );
    assert_eq!(rings.len(), 3);
    assert_eq!(rings[2].values, vec![Some(86.0)]);
    assert!(chart_legend(&t, ChartKind::Gauge, &radar).is_empty());
}

#[test]
fn a_rose_says_the_wedge_under_the_pointer() {
    let spec = ChartSpec::new(rates()).x("project").y("runs");
    let drawn = std::sync::Arc::new(std::sync::Mutex::new(egui::Rect::NOTHING));
    let at = drawn.clone();
    let mut harness = Harness::builder().with_size([400.0, 240.0]).build_ui(move |ui| {
        install(ui.ctx(), &Default::default());
        let response = ui.add(Chart::new(ChartKind::Rose, &spec).height(200.0));
        *at.lock().unwrap() = response.rect;
    });
    harness.run();
    let rect = *drawn.lock().unwrap();
    // harbor's wedge stands at the top, the largest, its middle 52% down
    harness.hover_at(egui::pos2(rect.center().x, rect.top() + rect.height() * 0.52 - 40.0));
    harness.run();
    assert!(
        harness.query_by_label_contains("harbor").is_some(),
        "the wedge's category heads the tooltip"
    );
    assert!(
        harness.query_by_label_contains("40").is_some(),
        "and its figure is said"
    );
}
