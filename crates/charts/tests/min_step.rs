//! A value axis never ticks closer than its least step: counts from 0 to 1 tick at 0 and 1, never
//! at 0.2 and 0.4, on bars and lines, upright and lying down, on each axis of a two-axis chart, on
//! linked panels sharing one scale, and on a time series panel whose `decimals` set it.

use egui_kittest::Harness;
use sokkel_egui::{Appearance, install};
use sokkel_egui_charts::data::{Cell, Row};
use sokkel_egui_charts::{
    AxisSide, Chart, ChartAxis, ChartKind, ChartLayer, ChartSpec, LayerMark, Scales, Series, TimeSeriesPanel,
    min_step_of,
};

const DAYS: [&str; 5] = ["Mon", "Tue", "Wed", "Thu", "Fri"];

/// Failed runs a day, none or one, and retries a day: counts.
fn failed() -> Vec<Row> {
    let failed = [0.0, 1.0, 0.0, 1.0, 1.0];
    let retried = [1.0, 0.0, 2.0, 1.0, 0.0];
    DAYS.iter()
        .enumerate()
        .map(|(i, day)| {
            Row::of([
                ("day", Cell::from(*day)),
                ("failed", Cell::Number(failed[i])),
                ("retried", Cell::Number(retried[i])),
            ])
        })
        .collect()
}

/// Every text the harness painted.
fn texts(harness: &Harness<'static>) -> Vec<String> {
    fn walk(shape: &egui::Shape, out: &mut Vec<String>) {
        match shape {
            egui::Shape::Text(text) => out.push(text.galley.text().to_owned()),
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| walk(shape, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &harness.output().shapes {
        walk(&clipped.shape, &mut out);
    }
    out
}

/// The figures the value axis is labeled with: every painted text that reads as a number.
fn figures(harness: &Harness<'static>) -> Vec<f64> {
    texts(harness)
        .iter()
        .filter_map(|text| text.trim().parse().ok())
        .collect()
}

fn chart(kind: ChartKind, spec: ChartSpec) -> Harness<'static> {
    let mut harness = Harness::builder().with_size([420.0, 240.0]).build_ui(move |ui| {
        install(ui.ctx(), &Appearance::default());
        ui.add(Chart::new(kind, &spec).height(220.0));
    });
    harness.run();
    harness
}

fn panel(make: impl Fn() -> TimeSeriesPanel + 'static) -> Harness<'static> {
    let mut harness = Harness::builder().with_size([520.0, 360.0]).build_ui(move |ui| {
        install(ui.ctx(), &Appearance::default());
        make().show(ui);
    });
    harness.run();
    harness
}

fn whole(figures: &[f64]) -> bool {
    !figures.is_empty() && figures.iter().all(|figure| figure.fract() == 0.0)
}

#[test]
fn counts_tick_at_fractions_where_nothing_says_they_are_whole() {
    let spec = ChartSpec::new(failed()).x("day").y("failed");
    assert!(figures(&chart(ChartKind::Bar, spec)).contains(&0.2));
}

#[test]
fn a_least_step_of_one_ticks_counts_at_whole_figures() {
    let spec = ChartSpec::new(failed()).x("day").y("failed").min_step(1.0);
    for kind in [ChartKind::Bar, ChartKind::Line, ChartKind::Area, ChartKind::Step] {
        let drawn = figures(&chart(kind, spec.clone()));
        assert_eq!(drawn, [0.0, 1.0], "{kind:?} ticks at 0 and 1");
    }
    let lying = figures(&chart(ChartKind::Bar, spec.clone().horizontal(true)));
    assert_eq!(lying, [0.0, 1.0], "bars lying down tick at 0 and 1");
    // a scatter's y axis, its x axis over minutes at whole round steps of its own
    let minutes: Vec<Row> = failed()
        .into_iter()
        .enumerate()
        .map(|(i, row)| {
            let failed = row.get("failed").cloned().unwrap_or(Cell::Number(0.0));
            Row::of([("minute", Cell::Number(10.0 * i as f64)), ("failed", failed)])
        })
        .collect();
    let scatter = ChartSpec::new(minutes).x("minute").y("failed").min_step(1.0);
    let drawn = figures(&chart(ChartKind::Scatter, scatter));
    assert!(whole(&drawn), "a scatter's y axis at whole figures: {drawn:?}");
}

#[test]
fn each_axis_of_a_two_axis_chart_keeps_its_own_least_step() {
    let spec = ChartSpec::new(failed())
        .x("day")
        .y("failed")
        .y("retried")
        .layer(
            "retried",
            ChartLayer {
                mark: Some(LayerMark::Line),
                axis: Some(AxisSide::Right),
            },
        )
        .left_axis(ChartAxis::default().min_step(1.0))
        .right_axis(ChartAxis::default().min_step(1.0));
    let drawn = figures(&chart(ChartKind::Dual, spec.clone()));
    assert!(whole(&drawn), "both axes at whole figures: {drawn:?}");
    let bare = ChartSpec {
        left_axis: None,
        right_axis: None,
        ..spec
    };
    assert!(
        !whole(&figures(&chart(ChartKind::Dual, bare.clone()))),
        "fractions without one"
    );
    // the spec's least step where the axes set none
    let spec = bare.min_step(1.0);
    let drawn = figures(&chart(ChartKind::Dual, spec));
    assert!(whole(&drawn), "the spec's least step on both axes: {drawn:?}");
}

#[test]
fn linked_panels_sharing_one_scale_keep_the_least_step() {
    let spec = ChartSpec::new(failed())
        .x("day")
        .y("failed")
        .y("retried")
        .scales(Scales::Shared);
    assert!(
        !whole(&figures(&chart(ChartKind::Linked, spec.clone()))),
        "fractions without one"
    );
    let spec = spec.min_step(1.0);
    let drawn = figures(&chart(ChartKind::Linked, spec));
    assert!(whole(&drawn), "shared panels at whole figures: {drawn:?}");
}

#[test]
fn a_panels_decimals_set_its_least_step() {
    assert_eq!(min_step_of(0), 1.0);
    assert_eq!(min_step_of(1), 0.1);
    assert_eq!(min_step_of(2), 0.01);
    let counts = || TimeSeriesPanel::new("Failed runs", DAYS).series(Series::new("Failed", [0.0, 1.0, 0.0, 1.0, 1.0]));
    assert!(figures(&panel(counts)).contains(&0.2), "fractions without decimals");
    assert_eq!(figures(&panel(move || counts().decimals(0))), [0.0, 1.0]);
    // with a format of its own too
    let formatted = move || counts().decimals(0).format(|value: f64| format!("{value}"));
    assert_eq!(figures(&panel(formatted)), [0.0, 1.0]);
    let tenths = || {
        TimeSeriesPanel::new("Load", DAYS)
            .series(Series::new("Load", [0.0, 0.01, 0.02, 0.01, 0.03]))
            .decimals(1)
    };
    let drawn = figures(&panel(tenths));
    assert!(
        drawn
            .iter()
            .all(|figure| (figure * 10.0 - (figure * 10.0).round()).abs() < 1e-9),
        "tenths at the finest: {drawn:?}"
    );
}
