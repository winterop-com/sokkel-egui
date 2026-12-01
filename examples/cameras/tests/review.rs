//! A camera's review on the parity moment: the quay's half hour at its moment, with the
//! timeline and the sightings below it in a taller window; played on at its speed and stopped at
//! the end, stepped back and on, a sighting and the timeline gone to; Review on the camera's page
//! and Live back; a camera that does not record saying so; and leaving the review stopping it.

use cameras::CamerasApp;
use cameras::app::DEMO_START;
use cameras::review::{SPEEDS, stretch};
use egui_kittest::kittest::Queryable;
use egui_kittest::{Harness, SnapshotResults};
use sokkel_egui::Appearance;

fn render(path: &str, size: [f32; 2]) -> Harness<'static, CamerasApp> {
    let mut app = CamerasApp::at(DEMO_START, Appearance::default());
    app.go(path);
    app.wait(1_000);
    let mut harness = Harness::builder().with_size(size).build_ui_state(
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

fn at(harness: &Harness<'static, CamerasApp>) -> f64 {
    let app = harness.state();
    let (from, to) = stretch(&app.watch, "harbor-quay").expect("the quay records");
    app.reviewing.shown("harbor-quay", from, to)
}

#[test]
fn the_quays_review() {
    let mut results = SnapshotResults::new();
    let mut harness = render("cameras/harbor-quay/review", [1440.0, 900.0]);
    results.add(harness.try_snapshot("cameras_review"));
    let mut harness = render("cameras/harbor-quay/review", [1440.0, 1600.0]);
    results.add(harness.try_snapshot("cameras_review_whole"));
}

#[test]
fn played_stepped_and_gone_to() {
    let mut harness = render("cameras/harbor-quay/review", [1440.0, 1600.0]);
    let (from, to) = stretch(&harness.state().watch, "harbor-quay").expect("the quay records");
    // five minutes before the end, with nothing set
    assert_eq!(at(&harness), to - 300.0);

    harness.get_by_label("Back 10 seconds").click();
    harness.run_steps(2);
    assert_eq!(at(&harness), to - 310.0);
    harness.get_by_label("On 10 seconds").click();
    harness.run_steps(2);
    assert_eq!(at(&harness), to - 300.0);

    // played at four times for a second of the app's clock
    assert_eq!(SPEEDS[harness.state().reviewing.speed], 4.0);
    harness.get_by_label("Play").click();
    harness.run_steps(2);
    assert!(harness.state().reviewing.playing);
    let before = at(&harness);
    harness.state_mut().wait(1_000);
    harness.run_steps(1);
    assert!(
        (at(&harness) - before - 4.0).abs() < 1e-9,
        "{} after {before}",
        at(&harness)
    );
    harness.get_by_label("Pause").click();
    harness.run_steps(2);
    assert!(!harness.state().reviewing.playing);

    // played on past the end, it stops there
    harness
        .state_mut()
        .reviewing
        .at
        .insert("harbor-quay".to_owned(), to - 2.0);
    harness.get_by_label("Play").click();
    harness.run_steps(2);
    harness.state_mut().wait(1_000);
    harness.run_steps(2);
    assert_eq!(at(&harness), to);
    assert!(!harness.state().reviewing.playing);

    // a sighting goes to where it starts
    let tile = harness
        .query_all_by_label_contains("Go to ")
        .next()
        .expect("a sighting");
    tile.click();
    harness.run_steps(2);
    let shown = at(&harness);
    assert!(shown >= from && shown < to);
    assert_ne!(shown, to);
}

#[test]
fn review_from_the_camera_and_live_back() {
    let mut harness = render("cameras/harbor-quay", [1440.0, 900.0]);
    harness.get_by_label("Review").click();
    harness.run_steps(3);
    assert_eq!(harness.state().path, ["cameras", "harbor-quay", "review"]);
    assert!(harness.query_by_label("Back 10 seconds").is_some());
    harness.get_by_label("Live").click();
    harness.run_steps(3);
    assert_eq!(harness.state().path, ["cameras", "harbor-quay"]);
}

#[test]
fn a_camera_not_recording() {
    // the yard is live without recording: no Review on its page, and its review says so
    let harness = render("cameras/juniper-yard", [1440.0, 900.0]);
    assert!(harness.query_by_label("Review").is_none());
    let harness = render("cameras/juniper-yard/review", [1440.0, 900.0]);
    assert!(harness.query_by_label("Not recording").is_some());
}

#[test]
fn leaving_stops_it() {
    let mut harness = render("cameras/harbor-quay/review", [1440.0, 900.0]);
    harness.get_by_label("Play").click();
    harness.run_steps(2);
    assert!(harness.state().reviewing.playing);
    harness.state_mut().go("cameras/harbor-quay");
    harness.run_steps(2);
    assert!(!harness.state().reviewing.playing);
}
