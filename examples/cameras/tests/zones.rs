//! The zones on the parity moment: every zone on every camera with what it does and what it raised;
//! a row opened, or its Edit, going to its camera with the zone chosen; Remove in its menu; and the
//! rail's way there.

use cameras::CamerasApp;
use cameras::app::DEMO_START;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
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

/// The first zone, as the table lists it first.
fn first(harness: &Harness<'static, CamerasApp>) -> cameras::data::ZoneRow {
    harness.state().watch.zones.seen().first().cloned().expect("a zone")
}

#[test]
fn the_zones() {
    let mut harness = render("zones");
    assert!(!harness.state().watch.zones.seen().is_empty());
    harness.snapshot("cameras_zones");
}

#[test]
fn a_row_opened_is_edited_on_its_camera() {
    let mut harness = render("zones");
    let zone = first(&harness);
    harness.state_mut().zoned.opened = Some(0);
    harness.run_steps(3);
    let app = harness.state();
    assert_eq!(app.path, ["cameras", zone.camera.as_str()]);
    assert_eq!(app.looking.chosen.as_deref(), Some(zone.id.as_str()));
}

#[test]
fn a_rows_edit_goes_to_its_camera() {
    let mut harness = render("zones");
    let zone = first(&harness);
    harness
        .get_all_by_label("Edit on its camera")
        .next()
        .expect("the first row's Edit")
        .click();
    harness.run_steps(3);
    let app = harness.state();
    assert_eq!(app.path, ["cameras", zone.camera.as_str()]);
    assert_eq!(app.looking.chosen.as_deref(), Some(zone.id.as_str()));
}

#[test]
fn a_zone_removed() {
    let mut harness = render("zones");
    let zone = first(&harness);
    let before = harness.state().watch.zones.seen().len();
    harness
        .get_all_by_label("Actions")
        .next()
        .expect("the first row's menu")
        .click();
    harness.run_steps(3);
    harness.get_by_label("Remove").click();
    heard(&mut harness);
    let zones = harness.state().watch.zones.seen();
    assert_eq!(zones.len(), before - 1);
    assert!(zones.iter().all(|one| one.id != zone.id));
}

#[test]
fn zones_from_the_rail() {
    let mut harness = render("wall");
    harness.get_by_label_contains("Zones").click();
    harness.run_steps(3);
    assert_eq!(harness.state().path, ["zones"]);
    assert!(harness.query_all_by_label("Not found").next().is_none());
    let harness = render("zones/harbor-quay");
    assert!(harness.query_all_by_label("Not found").next().is_some());
}
