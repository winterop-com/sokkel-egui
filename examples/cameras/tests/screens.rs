//! The watch's screens at 1440 by 900 on the parity moment, a second after it opened as the
//! backend's first answers come: the wall with the gate taken large, narrowed to harbor, and the
//! tour's steps; the bell's inbox open and a notice pressed marked read and its review opened at
//! its moment; an address the port does
//! not know leading nowhere; and a camera's page with its panel, a box followed and its zones.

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
    harness.get_by_label("Open Harbor gate").click();
    harness.run_steps(3);
    assert_eq!(harness.state().path, ["cameras", "harbor-gate"]);
}

#[test]
fn the_inbox_marks_what_is_opened_read_and_goes_to_its_moment() {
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
    let alert = harness
        .state()
        .watch
        .alerts
        .seen()
        .iter()
        .filter(|alert| alert.zone_name == "Harbor mouth")
        .max_by(|a, b| a.at.total_cmp(&b.at))
        .cloned()
        .expect("an alert in the harbor mouth");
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
    // the review of its camera, three seconds before it was raised
    let app = harness.state();
    assert_eq!(app.path, ["cameras", alert.camera.as_str(), "review"]);
    assert_eq!(app.reviewing.at.get(&alert.camera), Some(&(alert.at - 3.0)));
}

#[test]
fn an_address_not_known_leads_nowhere() {
    for path in [
        "harbor",
        "cameras",
        "cameras/harbor-pond",
        "cameras/harbor-quay/zones",
        "wall/harbor-quay",
        "sightings/harbor-quay",
        "alerts/harbor-quay",
    ] {
        let harness = render(path, 1_000);
        assert!(harness.query_all_by_label("Not found").next().is_some(), "{path}");
    }
    for path in [
        "sightings",
        "alerts",
        "cameras/harbor-quay",
        "cameras/harbor-quay/review",
    ] {
        let harness = render(path, 1_000);
        assert!(harness.query_all_by_label("Not found").next().is_none(), "{path}");
    }
}

#[test]
fn a_camera_from_the_rail() {
    let mut harness = render("wall", 1_000);
    // the rail's entry, drawn before the wall's tile of the same name
    harness
        .get_all_by_label("Larkspur road")
        .next()
        .expect("the rail's entry")
        .click();
    harness.run_steps(3);
    assert_eq!(harness.state().path, ["cameras", "larkspur-road"]);
}

#[test]
fn the_tour() {
    let mut harness = render("wall", 1_000);
    harness.state_mut().touring = true;
    harness.run_steps(3);
    harness.snapshot("cameras_tour");
    for _ in 0..3 {
        harness.get_by_label("Next").click();
        harness.run_steps(3);
    }
    harness.snapshot("cameras_tour_last");
}

#[test]
fn a_battery_camera_woken_rests_again() {
    use sokkel_egui::CameraState;
    let state = |harness: &Harness<'static, CamerasApp>| {
        harness
            .state()
            .watch
            .cameras
            .seen_get("juniper-yard")
            .map(|row| row.state)
    };
    // the yard rests its battery, its last picture under a button that wakes it
    let mut harness = render("wall", 1_000);
    assert_eq!(state(&harness), Some(CameraState::Asleep));
    harness.get_by_label("View Juniper yard live").click();
    harness.run_steps(2);
    harness.state_mut().wait(200);
    harness.run_steps(2);
    assert_eq!(state(&harness), Some(CameraState::Connecting));
    harness.state_mut().wait(2_000);
    harness.run_steps(2);
    harness.state_mut().wait(200);
    harness.run_steps(2);
    assert_eq!(state(&harness), Some(CameraState::Live));
    // two minutes later, not recording, it rests again
    harness.state_mut().wait(120_000);
    harness.run_steps(2);
    harness.state_mut().wait(200);
    harness.run_steps(2);
    assert_eq!(state(&harness), Some(CameraState::Asleep));

    // its own page says so, and wakes it too
    let mut harness = render("cameras/juniper-yard", 1_000);
    assert!(harness.query_all_by_label("Asleep").next().is_some());
    harness.get_by_label("Wake").click();
    harness.run_steps(2);
    harness.state_mut().wait(200);
    harness.run_steps(2);
    assert_eq!(state(&harness), Some(CameraState::Connecting));
}
