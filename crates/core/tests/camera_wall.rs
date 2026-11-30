//! A camera wall of six cameras in every state: as many columns as fit, the focused one first and
//! two by two on a wide wall, tiles as buttons that take a camera large and put it back, and a feed
//! with its own presses carrying a small button instead.

use egui::Rect;
use egui::accesskit::Role;
use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{Appearance, Camera, CameraState, CameraWall, install, tokens};

fn cameras() -> Vec<Camera> {
    vec![
        Camera::new("harbor-gate", "Harbor gate", CameraState::Recording)
            .detections(3)
            .alert(true),
        Camera::new("harbor-quay", "Harbor quay", CameraState::Live),
        Camera::new("juniper-yard", "Juniper yard", CameraState::Live).detections(1),
        Camera::new("juniper-dock", "Juniper dock", CameraState::Connecting),
        Camera::new("larkspur-road", "Larkspur road", CameraState::Offline),
        Camera::new("larkspur-lot", "Larkspur lot", CameraState::Recording).detections(12_480),
    ]
}

/// A feed: a horizon and a post, placed by the camera's name so each tile differs.
fn feed(ui: &mut egui::Ui, camera: &Camera, rect: Rect) {
    let t = tokens(ui.ctx());
    let painter = ui.painter();
    painter.rect_filled(rect, 0.0, t.color("terminal-faint"));
    let horizon = rect.top() + rect.height() * 0.55;
    painter.rect_filled(
        Rect::from_min_max(egui::pos2(rect.left(), horizon), rect.max),
        0.0,
        t.color("terminal-muted"),
    );
    let at = (camera.name.len() as f32 * 37.0) % rect.width();
    painter.rect_filled(
        Rect::from_min_size(egui::pos2(rect.left() + at, horizon - 30.0), egui::vec2(6.0, 30.0)),
        0.0,
        t.color("terminal"),
    );
}

#[derive(Default)]
struct Wall {
    cameras: Vec<Camera>,
    focused: Option<String>,
}

fn wall(width: f32, focused: Option<&str>) -> Harness<'static, Wall> {
    let appearance = Appearance::default();
    let mut harness = Harness::builder().with_size([width, 600.0]).build_ui_state(
        move |ui, wall: &mut Wall| {
            install(ui.ctx(), &appearance);
            egui::Frame::NONE.inner_margin(24).show(ui, |ui| {
                let shown = CameraWall::new("wall", &wall.cameras)
                    .focused(wall.focused.as_deref())
                    .focusable(true)
                    .show(ui, feed);
                if let Some(focus) = shown.focus {
                    wall.focused = focus;
                }
            });
        },
        Wall {
            cameras: cameras(),
            focused: focused.map(str::to_owned),
        },
    );
    harness.run_steps(3);
    harness.fit_contents();
    harness
}

#[test]
fn every_state_side_by_side() {
    let mut harness = wall(760.0, None);
    harness.snapshot("camera_wall");
}

#[test]
fn the_focused_one_comes_first_two_by_two() {
    let mut harness = wall(760.0, Some("juniper-yard"));
    harness.snapshot("camera_wall_focused");
}

#[test]
fn a_narrow_wall_takes_columns_away_and_keeps_tiles_single() {
    let mut harness = wall(400.0, Some("juniper-yard"));
    harness.snapshot("camera_wall_narrow");
}

#[test]
fn a_tile_takes_its_camera_large_and_puts_it_back() {
    let mut harness = wall(760.0, None);
    harness
        .get_by_role_and_label(Role::Button, "Show Harbor quay large")
        .click();
    harness.run_steps(3);
    assert_eq!(harness.state().focused.as_deref(), Some("harbor-quay"));
    harness
        .get_by_role_and_label(Role::Button, "Show Harbor quay large")
        .click();
    harness.run_steps(3);
    assert_eq!(harness.state().focused, None);
}

#[test]
fn a_feed_with_its_own_presses_carries_a_button() {
    let mut harness = wall(760.0, Some("harbor-gate"));
    harness.state_mut().cameras[0].own_presses = true;
    harness.run_steps(3);
    harness
        .get_by_role_and_label(Role::Button, "Show Harbor gate large")
        .click();
    harness.run_steps(3);
    assert_eq!(harness.state().focused, None);
    harness.snapshot("camera_wall_own_presses");
}
