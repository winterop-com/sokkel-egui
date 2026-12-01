//! The alerts on the parity moment: the open ones newest first, narrowed to the critical and to
//! all and by what is typed; a row opened taken and gone to its moment; a row's Review marking it
//! read and going there; Take all; and the rail's way there.

use cameras::CamerasApp;
use cameras::app::DEMO_START;
use cameras::data::{AlertTone, ME};
use egui_kittest::kittest::Queryable;
use egui_kittest::{Harness, SnapshotResults};
use sokkel_egui::Appearance;

fn render(path: &str) -> Harness<'static, CamerasApp> {
    let mut app = CamerasApp::at(DEMO_START, Appearance::default());
    app.go(path);
    app.wait(1_000);
    let mut harness = Harness::builder().with_size([1440.0, 900.0]).build_ui_state(
        |ui, app: &mut CamerasApp| {
            eframe::egui::CentralPanel::default()
                .frame(eframe::egui::Frame::NONE)
                .show(ui, |ui| app.show(ui));
        },
        app,
    );
    harness.run_steps(4);
    harness
}

/// The backend tells a change a moment later.
fn heard(harness: &mut Harness<'static, CamerasApp>) {
    harness.run_steps(2);
    harness.state_mut().wait(200);
    harness.run_steps(3);
}

fn open(harness: &Harness<'static, CamerasApp>) -> usize {
    let alerts = harness.state().watch.alerts.seen();
    alerts.iter().filter(|alert| alert.acknowledged_by.is_none()).count()
}

/// The newest alert, as the table lists it first.
fn newest(harness: &Harness<'static, CamerasApp>) -> cameras::data::AlertRow {
    let alerts = harness.state().watch.alerts.seen();
    alerts
        .iter()
        .max_by(|a, b| a.at.total_cmp(&b.at))
        .cloned()
        .expect("an alert")
}

#[test]
fn the_alerts() {
    let mut results = SnapshotResults::new();
    let mut harness = render("alerts");
    results.add(harness.try_snapshot("cameras_alerts"));
    harness.get_by_label("Critical").click();
    harness.run_steps(3);
    assert_eq!(harness.state().listed.shown, 1);
    results.add(harness.try_snapshot("cameras_alerts_critical"));
}

#[test]
fn narrowed_by_what_is_typed() {
    let mut harness = render("alerts");
    let all = open(&harness);
    assert!(all > 0);
    harness.state_mut().listed.search = "yard".to_owned();
    harness.run_steps(3);
    // each row is named by its cells
    assert!(harness.query_all_by_label_contains(", Harbor mouth, ").next().is_none());
    assert!(harness.query_all_by_label_contains(", Yard, ").next().is_some());
}

#[test]
fn a_row_opened_is_taken_and_reviewed() {
    let mut harness = render("alerts");
    let alert = newest(&harness);
    harness.state_mut().listed.table.opened = Some(0);
    heard(&mut harness);
    let app = harness.state();
    assert_eq!(app.path, ["cameras", alert.camera.as_str(), "review"]);
    assert_eq!(app.reviewing.at.get(&alert.camera), Some(&(alert.at - 3.0)));
    let taken = app.watch.alerts.seen_get(&alert.id).expect("the alert");
    assert_eq!(taken.acknowledged_by, Some(ME));
    assert!(taken.read);
}

#[test]
fn a_rows_review_reads_it_and_goes_there() {
    let mut harness = render("alerts");
    let alert = newest(&harness);
    harness
        .get_all_by_label("Review")
        .next()
        .expect("the first row's Review")
        .click();
    heard(&mut harness);
    let app = harness.state();
    assert_eq!(app.path, ["cameras", alert.camera.as_str(), "review"]);
    let read = app.watch.alerts.seen_get(&alert.id).expect("the alert");
    assert!(read.read);
    assert_eq!(read.acknowledged_by, None);
}

#[test]
fn take_all() {
    let mut harness = render("alerts");
    let before = open(&harness);
    assert!(before > 0);
    harness.get_by_label("Take all").click();
    heard(&mut harness);
    assert_eq!(open(&harness), 0);
    assert!(harness.query_by_label("Take all").is_none());
    assert!(harness.query_all_by_label("No open alerts.").next().is_some());
    // what is critical is still listed under Critical
    let critical = harness
        .state()
        .watch
        .alerts
        .seen()
        .iter()
        .filter(|alert| alert.tone == AlertTone::Critical)
        .count();
    harness.state_mut().listed.shown = 1;
    harness.run_steps(3);
    assert_eq!(critical > 0, harness.query_all_by_label("No alerts.").next().is_none());
}

#[test]
fn alerts_from_the_rail() {
    let mut harness = render("wall");
    harness.get_by_label_contains("Alerts").click();
    harness.run_steps(3);
    assert_eq!(harness.state().path, ["alerts"]);
}
