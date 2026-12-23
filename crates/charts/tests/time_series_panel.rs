//! A time series panel's frame and its table legend: a headline figure and a stale mark in the
//! head, a failed read with Retry in the chart's place, the chart one image named by the title,
//! and each name in the table a button that hides its series.

use std::sync::{Arc, Mutex};

use egui::accesskit::{Role, Toggled};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use sokkel_egui::{PanelFigure, install};
use sokkel_egui_charts::{ChartPanelResponse, LegendStat, Series, TimeSeriesPanel};

fn hours() -> Vec<String> {
    (0..6).map(|h| format!("{:02}:00", h + 1)).collect()
}

fn panel() -> TimeSeriesPanel {
    TimeSeriesPanel::new("Run duration", hours())
        .series(Series::new(
            "nightly-export",
            [182.0, 176.0, 191.0, 214.0, 238.0, 226.0],
        ))
        .series(Series::new(
            "sync-inventory",
            [121.0, 118.0, 133.0, 140.0, 152.0, 149.0],
        ))
        .unit(" s")
}

fn harness(make: impl Fn() -> TimeSeriesPanel + 'static) -> (Harness<'static>, Arc<Mutex<ChartPanelResponse>>) {
    let answer = Arc::new(Mutex::new(ChartPanelResponse::default()));
    let kept = answer.clone();
    let harness = Harness::builder().with_size([520.0, 420.0]).build_ui(move |ui| {
        install(ui.ctx(), &Default::default());
        let said = make().show_response(ui, None::<fn(&mut egui::Ui)>);
        if said.retry {
            *kept.lock().unwrap() = said;
        }
    });
    (harness, answer)
}

#[test]
fn the_chart_is_one_image_named_by_the_title() {
    let (mut harness, _) = harness(panel);
    harness.run();
    harness.get_by_role_and_label(Role::Image, "Run duration");
}

#[test]
fn the_head_says_its_figure_and_how_stale_it_is() {
    let (mut harness, _) = harness(|| {
        panel()
            .figure(PanelFigure::new("204").unit("s").change("-7%", Some(true)))
            .stale_since("Updated 12 min ago")
    });
    harness.run();
    harness.get_by_label("204 s -7%");
    harness.get_by_label("Updated 12 min ago");
}

#[test]
fn a_failed_read_takes_the_charts_place_and_offers_retry() {
    let (mut harness, answer) = harness(|| {
        panel()
            .error("The run history could not be read.")
            .technical("503 Service Unavailable")
            .stale(true)
            .retry(true)
    });
    harness.run();
    harness.get_by_role_and_label(Role::Alert, "The run history could not be read.");
    assert!(
        harness.query_by_role_and_label(Role::Image, "Run duration").is_none(),
        "no chart in the failure's place"
    );
    assert!(
        harness.query_by_label("Not up to date").is_none(),
        "a failed panel is not marked stale"
    );
    harness.get_by_label("Retry").click();
    harness.run();
    assert!(answer.lock().unwrap().retry, "Retry is answered");
}

#[test]
fn a_name_in_the_legend_table_hides_its_series() {
    let (mut harness, _) = harness(|| panel().legend_table(&[LegendStat::Min, LegendStat::Max]));
    harness.run();
    let name = harness.get_by_role_and_label(Role::Button, "sync-inventory");
    assert_eq!(name.accesskit_node().toggled(), Some(Toggled::True));
    name.click();
    harness.run();
    let name = harness.get_by_role_and_label(Role::Button, "sync-inventory");
    assert_eq!(name.accesskit_node().toggled(), Some(Toggled::False));
    harness.get_by_role_and_label(Role::Button, "sync-inventory").click();
    harness.run();
    let name = harness.get_by_role_and_label(Role::Button, "sync-inventory");
    assert_eq!(name.accesskit_node().toggled(), Some(Toggled::True));
}

#[test]
fn data_shows_the_rows_in_the_charts_place() {
    let (mut harness, _) = harness(panel);
    harness.run();
    harness.get_by_role_and_label(Role::Button, "Data").click();
    harness.run();
    assert!(
        harness.query_by_role_and_label(Role::Image, "Run duration").is_none(),
        "the rows stand in the chart's place"
    );
    harness.get_by_role_and_label(Role::Button, "Chart").click();
    harness.run();
    harness.get_by_role_and_label(Role::Image, "Run duration");
}

#[test]
fn a_view_the_app_holds_is_asked_for_and_kept() {
    let asked = Arc::new(Mutex::new(None));
    let kept = asked.clone();
    let mut harness = Harness::builder().with_size([520.0, 420.0]).build_ui(move |ui| {
        install(ui.ctx(), &Default::default());
        let said = panel().view(false).show_response(ui, None::<fn(&mut egui::Ui)>);
        if said.view.is_some() {
            *kept.lock().unwrap() = said.view;
        }
    });
    harness.run();
    harness.get_by_role_and_label(Role::Button, "Data").click();
    harness.run();
    assert_eq!(*asked.lock().unwrap(), Some(true), "Data asks for the rows");
    harness.get_by_role_and_label(Role::Image, "Run duration");
}

/// How many dots 5 across the chart paints.
fn dots(harness: &Harness<'_>) -> usize {
    let is_dot = |shape: &egui::Shape| matches!(shape, egui::Shape::Circle(c) if c.radius == 2.5);
    harness
        .output()
        .shapes
        .iter()
        .filter(|clipped| is_dot(&clipped.shape))
        .count()
}

#[test]
fn a_figure_with_none_beside_it_is_a_dot() {
    let (mut harness, _) = harness(|| {
        TimeSeriesPanel::new("Runs", hours()).series(Series::gappy(
            "nightly-export",
            [Some(31.0), Some(34.0), None, Some(28.0), None, Some(36.0)],
        ))
    });
    harness.run();
    assert_eq!(dots(&harness), 2, "the fourth and the last stand alone");
}

#[test]
fn a_whole_line_has_no_dots() {
    let (mut harness, _) = self::harness(panel);
    harness.run();
    assert_eq!(dots(&harness), 0);
}
