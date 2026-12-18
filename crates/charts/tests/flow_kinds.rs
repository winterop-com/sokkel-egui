//! The kinds that nest, flow, fill a calendar or cross axes: the flows a sankey draws, the days a
//! calendar shades, what their legends list, and a day's figure said under the pointer.

use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::install;
use sokkel_egui_charts::data::{Cell, Row};
use sokkel_egui_charts::{Chart, ChartKind, ChartSpec, by_day, chart_legend, flows};

fn runs() -> Vec<Row> {
    [
        ("harbor", "nightly-export", "succeeded", 40.0),
        ("harbor", "sync-inventory", "failed", 3.0),
        ("juniper", "nightly-export", "succeeded", 25.0),
        ("juniper", "rebuild-index", "cancelled", 2.0),
        ("larkspur", "rebuild-index", "succeeded", 12.0),
    ]
    .into_iter()
    .map(|(project, job, state, runs)| {
        Row::of([
            ("project", Cell::from(project)),
            ("job", Cell::from(job)),
            ("state", Cell::from(state)),
            ("runs", Cell::Number(runs)),
        ])
    })
    .collect()
}

#[test]
fn a_flow_joins_each_stage_to_the_next_weighed_by_y() {
    let path = ["project".to_owned(), "job".to_owned(), "state".to_owned()];
    let (nodes, links) = flows(&runs(), &path, Some("runs"), None);
    let names: Vec<&str> = nodes.iter().map(|node| node.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "harbor",
            "juniper",
            "larkspur",
            "nightly-export",
            "sync-inventory",
            "rebuild-index",
            "succeeded",
            "failed",
            "cancelled"
        ]
    );
    let export = nodes.iter().position(|node| node.name == "nightly-export").unwrap();
    assert_eq!(nodes[export].value, 65.0);
    let into_export: f64 = links
        .iter()
        .filter(|link| link.target == export)
        .map(|link| link.value)
        .sum();
    assert_eq!(into_export, 65.0);
    // a project's order puts its labels first, the rest after
    let ordered = ["larkspur".to_owned()];
    let (nodes, _) = flows(&runs(), &path, None, Some(&ordered));
    assert_eq!(nodes[0].name, "larkspur");
    assert_eq!(nodes[0].value, 1.0, "counted without a y");
}

#[test]
fn a_calendar_reads_each_day_from_the_start_of_its_x() {
    let rows: Vec<Row> = [
        ("2026-11-02T08:00:00Z", 3.0),
        ("2026-11-02T17:30:00Z", 4.0),
        ("2026-11-01", 1.0),
        ("not a day", 9.0),
    ]
    .into_iter()
    .map(|(at, runs)| Row::of([("at", Cell::from(at)), ("runs", Cell::Number(runs))]))
    .collect();
    let days = by_day(&ChartSpec::new(rows).x("at").y("runs"));
    assert_eq!(
        days,
        vec![("2026-11-01".to_owned(), 1.0), ("2026-11-02".to_owned(), 7.0)]
    );
}

#[test]
fn legends_list_the_top_branches_the_first_stage_and_the_groups() {
    let t = sokkel_egui::Tokens::resolve(&sokkel_egui::Appearance::default(), false);
    let nested = ChartSpec::new(runs()).path(["project", "job"]).y("runs");
    for kind in [ChartKind::Treemap, ChartKind::Sunburst, ChartKind::Sankey] {
        let legend = chart_legend(&t, kind, &nested);
        let names: Vec<&str> = legend.iter().map(|item| item.key.as_str()).collect();
        assert_eq!(names, ["harbor", "juniper", "larkspur"], "{kind:?}");
        assert_eq!(legend[0].values, vec![Some(43.0)]);
    }
    let parallel = ChartSpec::new(runs()).y("runs").y("job").series("state");
    assert_eq!(chart_legend(&t, ChartKind::Parallel, &parallel).len(), 3);
    assert!(chart_legend(&t, ChartKind::Calendar, &nested).is_empty());
}

#[test]
fn a_calendar_says_the_day_under_the_pointer() {
    let rows: Vec<Row> = (1..=30)
        .map(|day| {
            Row::of([
                ("day", Cell::from(format!("2026-11-{day:02}"))),
                ("runs", Cell::Number(day as f64)),
            ])
        })
        .collect();
    let spec = ChartSpec::new(rows).x("day").y("runs");
    let drawn = std::sync::Arc::new(std::sync::Mutex::new(egui::Rect::NOTHING));
    let at = drawn.clone();
    let mut harness = Harness::builder().with_size([400.0, 280.0]).build_ui(move |ui| {
        install(ui.ctx(), &Default::default());
        let response = ui.add(Chart::new(ChartKind::Calendar, &spec).height(240.0));
        *at.lock().unwrap() = response.rect;
    });
    harness.run();
    let rect = *drawn.lock().unwrap();
    // November 2026 opens on a Sunday: the first week's last cell, in a wall calendar of six weeks
    let room = egui::Rect::from_min_max(
        egui::pos2(rect.left() + 4.0, rect.top() + 20.0),
        egui::pos2(rect.right() - 4.0, rect.bottom() - 4.0),
    );
    let cell = egui::vec2(room.width() / 7.0, room.height() / 6.0);
    harness.hover_at(room.min + egui::vec2(cell.x * 6.5, cell.y * 0.5));
    harness.run();
    assert!(
        harness.query_by_label_contains("2026-11-01").is_some(),
        "the day heads the tooltip"
    );
}

#[test]
fn a_chart_is_one_image_named_by_its_label() {
    let spec = ChartSpec::new(runs())
        .path(["project", "job"])
        .y("runs")
        .label("Runs by project and job");
    let mut harness = Harness::builder().with_size([400.0, 280.0]).build_ui(move |ui| {
        install(ui.ctx(), &Default::default());
        ui.add(Chart::new(ChartKind::Sunburst, &spec).height(240.0));
    });
    harness.run();
    harness.get_by_role_and_label(egui::accesskit::Role::Image, "Runs by project and job");
}
