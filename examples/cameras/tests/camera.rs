//! A camera's page at 1440 by 900 on the parity moment: the quay live with its zones and its
//! panel, and its zones tab; a box on the gate pressed and followed; and what the page and
//! the panel ask held against the watch: the camera turned while a direction is held and kept
//! where it ends, a preset gone to, a zone drawn, renamed, toned, narrowed and removed, and the
//! camera taken offline, reconnected, and its recording stopped and started.

use cameras::CamerasApp;
use cameras::app::DEMO_START;
use cameras::camera::{Ask, Looking, apply, turn};
use cameras::sim::world::{HOME, Label, View};
use eframe::egui::accesskit::Role;
use egui_kittest::kittest::Queryable;
use egui_kittest::{Harness, SnapshotResults};
use sokkel_egui::{Appearance, CameraMove, CameraState, ZoneKind, ZoneTone};

fn render(path: &str, wait: i64) -> Harness<'static, CamerasApp> {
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
fn the_quay() {
    let mut results = SnapshotResults::new();
    let mut harness = render("cameras/harbor-quay", 1_000);
    results.add(harness.try_snapshot("cameras_camera"));
    harness.get_by_role_and_label(Role::Tab, "Zones").click();
    harness.run_steps(3);
    results.add(harness.try_snapshot("cameras_camera_zones"));

    // the gate has something going by at this moment
    let mut harness = render("cameras/harbor-gate", 1_000);
    let t = harness.state().watch.now();
    let (boxed, id) = cameras::wall::live_detections("harbor-gate", HOME, t)
        .iter()
        .map(|one| {
            (
                format!("{} {}", one.label.as_deref().unwrap_or(""), one.id),
                one.id.clone(),
            )
        })
        .find(|(said, _)| harness.query_by_label(said).is_some())
        .expect("a box on the quay");
    harness.get_by_label(&boxed).click();
    harness.run_steps(4);
    assert_eq!(harness.state().looking.followed, Some(("harbor-gate".to_owned(), id)));
    harness.state_mut().wait(1_000);
    harness.run_steps(4);
    results.add(harness.try_snapshot("cameras_camera_following"));
}

fn watch_at(path: &str) -> cameras::CamerasApp {
    let mut app = CamerasApp::at(DEMO_START, Appearance::default());
    app.go(path);
    let now = app.now() + 1_000;
    app.watch.advance(now);
    app
}

#[test]
fn turning_while_held() {
    let mut app = watch_at("cameras/harbor-quay");
    let mut looking = Looking::default();
    let start = app.now() + 1_000;
    apply(
        &mut app.watch,
        &mut looking,
        "harbor-quay",
        vec![Ask::Move(Some(CameraMove { pan: 1, tilt: 0 }))],
    );
    turn(&mut app.watch, &mut looking, "harbor-quay", start);
    turn(&mut app.watch, &mut looking, "harbor-quay", start + 400);
    let view = app.watch.view_of("harbor-quay");
    // ten steps of 0.03 across at the panorama's home zoom
    assert!((view.x - (HOME.x + 10.0 * 0.03 / HOME.zoom)).abs() < 1e-9, "{view:?}");
    apply(&mut app.watch, &mut looking, "harbor-quay", vec![Ask::Move(None)]);
    turn(&mut app.watch, &mut looking, "harbor-quay", start + 420);
    assert_eq!(looking.turning.last, None);
    assert_eq!(app.watch.cameras.get("harbor-quay").map(|row| row.view), Some(view));
    // zoomed in while held, about the middle
    apply(&mut app.watch, &mut looking, "harbor-quay", vec![Ask::Zoom(1)]);
    turn(&mut app.watch, &mut looking, "harbor-quay", start + 500);
    turn(&mut app.watch, &mut looking, "harbor-quay", start + 540);
    assert!((app.watch.view_of("harbor-quay").zoom - view.zoom * 1.04).abs() < 1e-9);
    apply(&mut app.watch, &mut looking, "harbor-quay", vec![Ask::Zoom(0)]);
    turn(&mut app.watch, &mut looking, "harbor-quay", start + 560);
    let preset = View {
        x: 0.2,
        y: 0.1,
        zoom: 2.0,
    };
    apply(
        &mut app.watch,
        &mut looking,
        "harbor-quay",
        vec![Ask::GoTo(preset, Some("mouth".to_owned()))],
    );
    let row = app.watch.cameras.get("harbor-quay").expect("the quay");
    assert_eq!(row.preset.as_deref(), Some("mouth"));
    assert_eq!(row.view, app.watch.view_of("harbor-quay"));
}

#[test]
fn a_zone_drawn_changed_and_removed() {
    let mut app = watch_at("cameras/harbor-quay");
    let mut looking = Looking::default();
    let had = app
        .watch
        .zones
        .seen()
        .iter()
        .filter(|z| z.camera == "harbor-quay")
        .count();
    apply(
        &mut app.watch,
        &mut looking,
        "harbor-quay",
        vec![
            Ask::Draw(Some(ZoneKind::Line)),
            Ask::Drawn(vec![[0.1, 0.5], [0.4, 0.6]]),
        ],
    );
    assert_eq!(looking.drawing, None);
    let id = looking.chosen.clone().expect("the new zone chosen");
    assert!(id.starts_with("zones-"), "{id}");
    let zone = app.watch.zones.get(&id).expect("kept").clone();
    assert_eq!(zone.name, format!("Line {}", had + 1));
    assert_eq!(zone.kind, ZoneKind::Line);
    assert_eq!(zone.tone, ZoneTone::Warning);
    assert_eq!(zone.labels, Label::ALL.to_vec());
    apply(
        &mut app.watch,
        &mut looking,
        "harbor-quay",
        vec![
            Ask::Rename(id.clone(), "Mouth line".to_owned()),
            Ask::Tone(id.clone(), ZoneTone::Critical),
            Ask::FlipLabel(id.clone(), Label::Person),
        ],
    );
    let zone = app.watch.zones.get(&id).expect("kept");
    assert_eq!(zone.name, "Mouth line");
    assert_eq!(zone.tone, ZoneTone::Critical);
    assert_eq!(zone.labels, vec![Label::Vessel, Label::Vehicle]);
    apply(
        &mut app.watch,
        &mut looking,
        "harbor-quay",
        vec![Ask::Remove(id.clone())],
    );
    assert!(app.watch.zones.get(&id).is_none());
    assert_eq!(looking.chosen, None);
}

#[test]
fn offline_reconnected_and_recording() {
    let mut app = watch_at("cameras/harbor-quay");
    let mut looking = Looking::default();
    let state = |app: &CamerasApp| app.watch.cameras.get("harbor-quay").map(|row| row.state);
    apply(&mut app.watch, &mut looking, "harbor-quay", vec![Ask::Record(false)]);
    assert_eq!(state(&app), Some(CameraState::Live));
    apply(&mut app.watch, &mut looking, "harbor-quay", vec![Ask::TakeOffline]);
    assert_eq!(state(&app), Some(CameraState::Offline));
    apply(&mut app.watch, &mut looking, "harbor-quay", vec![Ask::Reconnect]);
    assert_eq!(state(&app), Some(CameraState::Connecting));
    let later = app.now() + 1_000 + 3_200;
    app.watch.advance(later);
    assert_eq!(state(&app), Some(CameraState::Recording));
}

#[test]
fn the_buttons_its_state_allows() {
    let mut harness = render("cameras/harbor-quay", 1_000);
    harness.get_by_label("Take offline").click();
    harness.run_steps(2);
    harness.state_mut().wait(200);
    harness.run_steps(3);
    assert!(harness.query_by_label("Reconnect").is_some());
    assert!(harness.query_by_label("No picture").is_some());
    harness.get_by_label("Reconnect").click();
    harness.run_steps(2);
    harness.state_mut().wait(200);
    harness.run_steps(3);
    assert!(harness.query_all_by_label("Connecting").next().is_some());
    assert!(harness.query_by_label("Take offline").is_none());
}
