//! The search palette, as the web's: from the top bar's search, its groups in their order with
//! nothing typed, a camera's review gone to, every open alert taken, a place gone to, and the demo's
//! data put back after the question.

use cameras::CamerasApp;
use cameras::app::DEMO_START;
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

fn open_palette(harness: &mut Harness<'static, CamerasApp>, query: &str) {
    harness.state_mut().palette = Some((query.to_owned(), 0));
    harness.run_steps(3);
}

#[test]
fn the_palette() {
    let mut results = SnapshotResults::new();
    let mut harness = render("wall");
    harness.get_by_label_contains("Search").click();
    harness.run_steps(3);
    assert!(harness.state().palette.is_some());
    results.add(harness.try_snapshot("cameras_palette"));
    open_palette(&mut harness, "harbor");
    results.add(harness.try_snapshot("cameras_palette_harbor"));
}

#[test]
fn a_review_from_the_palette() {
    let mut harness = render("wall");
    open_palette(&mut harness, "review harbor quay");
    harness.get_by_label("Review Harbor quay").click();
    harness.run_steps(3);
    let app = harness.state();
    assert_eq!(app.path, ["cameras", "harbor-quay", "review"]);
    assert!(app.palette.is_none());
}

#[test]
fn every_open_alert_taken() {
    let mut harness = render("wall");
    open_palette(&mut harness, "take every");
    harness.get_by_label("Take every open alert").click();
    heard(&mut harness);
    let alerts = harness.state().watch.alerts.seen();
    assert!(alerts.iter().all(|alert| alert.acknowledged_by.is_some()));
}

#[test]
fn a_place_and_a_camera_from_the_palette() {
    let mut harness = render("wall");
    open_palette(&mut harness, "zones");
    harness.get_all_by_label("Zones").last().expect("the command").click();
    harness.run_steps(3);
    assert_eq!(harness.state().path, ["zones"]);
    open_palette(&mut harness, "larkspur road");
    harness
        .get_all_by_label("Larkspur road")
        .last()
        .expect("the command")
        .click();
    harness.run_steps(3);
    assert_eq!(harness.state().path, ["cameras", "larkspur-road"]);
}

#[test]
fn the_demo_data_put_back() {
    let mut harness = render("wall");
    harness.state_mut().watch.settings.ids = true;
    open_palette(&mut harness, "reset demo");
    harness.get_by_label("Reset demo data").click();
    harness.run_steps(3);
    assert!(harness.state().resetting);
    harness.get_by_label("Reset").click();
    harness.run_steps(3);
    let app = harness.state();
    assert!(!app.resetting);
    assert!(!app.watch.settings.ids);
    assert!(app.touring);
}
