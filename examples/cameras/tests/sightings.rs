//! The sightings on the parity moment: every recording camera's half hour newest first, and one
//! picked with what is known of it; narrowed to one kind; a tag put on one kept on the backend;
//! its Review going to its moment, Close shutting it; and the rail's way there.

use cameras::CamerasApp;
use cameras::app::DEMO_START;
use eframe::egui::{Event, Key};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::{Harness, SnapshotResults};
use sokkel_egui::{Appearance, TagsField};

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

fn first_tile(harness: &Harness<'static, CamerasApp>) -> String {
    harness
        .query_all_by_label_contains("Go to ")
        .next()
        .expect("a sighting")
        .accesskit_node()
        .label()
        .unwrap_or_default()
}

#[test]
fn the_sightings() {
    let mut results = SnapshotResults::new();
    let mut harness = render("sightings");
    results.add(harness.try_snapshot("cameras_sightings"));
    let tile = first_tile(&harness);
    harness.get_by_label(&tile).click();
    harness.run_steps(3);
    assert!(harness.state().looked.picked.is_some());
    results.add(harness.try_snapshot("cameras_sightings_picked"));
}

#[test]
fn narrowed_to_vessels() {
    let mut harness = render("sightings");
    let app = harness.state_mut();
    let all = app.looked.seen(&app.watch).len();
    assert!(all > 0);
    harness.get_by_label_contains("Vessels").click();
    harness.run_steps(3);
    assert_eq!(harness.state().looked.shown, 1);
    assert!(harness.query_all_by_label_contains("Go to person").next().is_none());
    assert!(harness.query_all_by_label_contains("Go to vessel").next().is_some());
}

#[test]
fn tagged_reviewed_and_closed() {
    let mut harness = render("sightings");
    let tile = first_tile(&harness);
    harness.get_by_label(&tile).click();
    harness.run_steps(3);
    let picked = harness.state().looked.picked.clone().expect("a sighting picked");

    harness.ctx.memory_mut(|m| m.request_focus(TagsField::input_id("Tags")));
    harness.run_steps(2);
    harness.event(Event::Text(" Checked".to_owned()));
    harness.run_steps(2);
    harness.key_press(Key::Enter);
    harness.run_steps(2);
    // the backend tells the change a moment later
    harness.state_mut().wait(200);
    harness.run_steps(3);
    let tags = harness
        .state()
        .watch
        .marks
        .seen_get(&picked)
        .map(|mark| mark.tags.clone());
    assert_eq!(tags, Some(vec!["checked".to_owned()]));

    harness.get_by_label("Close").click();
    harness.run_steps(3);
    assert!(harness.state().looked.picked.is_none());

    harness.get_by_label(&tile).click();
    harness.run_steps(3);
    harness.get_by_label("Review").click();
    harness.run_steps(3);
    let (camera, _) = picked.split_once('/').expect("a camera and a detection");
    let app = harness.state();
    assert_eq!(app.path, ["cameras", camera, "review"]);
    assert!(app.reviewing.at.contains_key(camera));
}

#[test]
fn sightings_from_the_rail() {
    let mut harness = render("wall");
    harness.get_by_label("Sightings").click();
    harness.run_steps(3);
    assert_eq!(harness.state().path, ["sightings"]);
}
