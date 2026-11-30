//! The watch's screens at 1440 by 900 on the parity moment, a second after it opened as the
//! backend's first answers come: the wall with the gate taken large, narrowed to harbor, and the
//! tour's steps; then the bell's inbox open, a notice pressed marked read, and an address the port
//! does not know yet leading nowhere.

use cameras::CamerasApp;
use cameras::app::DEMO_START;
use egui_kittest::kittest::Queryable;
use egui_kittest::{Harness, SnapshotResults};
use sokkel_egui::Appearance;

pub fn render(path: &str, wait: i64) -> Harness<'static, CamerasApp> {
    let mut app = CamerasApp::at(DEMO_START, Appearance::default());
    app.go(path);
    app.wait(wait);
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

#[test]
fn the_wall() {
    let mut results = SnapshotResults::new();
    let mut harness = render("wall", 1_000);
    results.add(harness.try_snapshot("cameras_wall"));
    harness.get_by_label("Harbor").click();
    harness.run_steps(3);
    results.add(harness.try_snapshot("cameras_wall_harbor"));
}

#[test]
fn the_inbox_marks_what_is_opened_read() {
    let mut harness = render("wall", 1_000);
    harness.get_by_label_contains("Notifications").click();
    harness.run_steps(3);
    harness.snapshot("cameras_inbox");
    let unread = |harness: &Harness<'static, CamerasApp>| {
        harness
            .state()
            .watch
            .alerts
            .seen()
            .iter()
            .filter(|alert| !alert.read)
            .count()
    };
    let before = unread(&harness);
    harness
        .get_all_by_label_contains("Vessel in Harbor mouth")
        .next()
        .expect("a notice")
        .click();
    harness.run_steps(2);
    // the backend tells the change a moment later
    harness.state_mut().wait(200);
    harness.run_steps(2);
    assert_eq!(unread(&harness), before - 1);
}

#[test]
fn an_address_not_known_leads_nowhere() {
    let harness = render("cameras/harbor-quay", 1_000);
    assert!(harness.query_by_label("Not found").is_some());
}

#[test]
fn the_tour() {
    let mut harness = render("wall", 1_000);
    harness.state_mut().touring = true;
    harness.run_steps(3);
    harness.snapshot("cameras_tour");
    for _ in 0..2 {
        harness.get_by_label("Next").click();
        harness.run_steps(3);
    }
    harness.snapshot("cameras_tour_last");
}
