//! A camera wall of six cameras in every state: as many columns as fit, the focused one first and
//! two by two on a wide wall, tiles as buttons that take a camera large and put it back, and a feed
//! with its own presses carrying a small button instead.

use egui::Rect;
use egui::accesskit::Role;
use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{
    Appearance, Camera, CameraFact, CameraState, CameraWall, CameraWallMin, Icon, VideoPlayer, install, tokens,
};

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

/// A wall of a sleeping camera that wakes, one with facts, and one whose feed is a player.
struct Health {
    asleep: bool,
    woke: Option<String>,
}

fn health() -> Harness<'static, Health> {
    let appearance = Appearance::default();
    let mut harness = Harness::builder().with_size([960.0, 400.0]).build_ui_state(
        move |ui, health: &mut Health| {
            install(ui.ctx(), &appearance);
            let cameras = vec![
                Camera::new("harbor-gate", "Harbor gate", CameraState::Live)
                    .own_presses(true)
                    .facts([
                        CameraFact::new("battery", "Battery", "84%").icon(Icon::BatteryMedium),
                        CameraFact::new("lag", "Behind live", "1.2 s"),
                    ]),
                Camera::new(
                    "juniper-yard",
                    "Juniper yard",
                    if health.asleep {
                        CameraState::Asleep
                    } else {
                        CameraState::Connecting
                    },
                ),
            ];
            egui::Frame::NONE.inner_margin(24).show(ui, |ui| {
                let shown = CameraWall::new("health", &cameras)
                    .min(CameraWallMin::Lg)
                    .focusable(true)
                    .wakeable(true)
                    .show(ui, |ui, camera, rect| {
                        if camera.own_presses {
                            ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
                                let _ = VideoPlayer::new("gate")
                                    .picture(|_, _| {})
                                    .title("Gate")
                                    .live(true)
                                    .started(true)
                                    .playing(true)
                                    .height(rect.height())
                                    .show(ui);
                            });
                        } else {
                            feed(ui, camera, rect);
                        }
                    });
                if let Some(id) = shown.wake {
                    health.woke = Some(id.clone());
                    health.asleep = false;
                }
            });
        },
        Health {
            asleep: true,
            woke: None,
        },
    );
    harness.run_steps(3);
    harness
}

#[test]
fn an_asleep_camera_wakes_from_its_button() {
    let mut harness = health();
    // asleep with a way to wake it, the tile is no button of its own
    assert!(harness.query_by_label("Show Juniper yard large").is_none());
    harness.get_by_label("View Juniper yard live").click();
    harness.run_steps(3);
    assert_eq!(harness.state().woke.as_deref(), Some("juniper-yard"));
    assert!(harness.query_by_label("View Juniper yard live").is_none());
    assert!(harness.query_by_label("Show Juniper yard large").is_some());
}

#[test]
fn facts_say_their_labels_and_a_player_in_a_tile_leaves_out_its_controls() {
    let harness = health();
    assert!(harness.query_by_label("Battery 84%").is_some());
    assert!(harness.query_by_label("Behind live 1.2 s").is_some());
    // the live player's bar, its Live mark and its fullscreen button, stays out of the tile
    assert!(harness.query_by_label("Fullscreen").is_none());
    assert!(harness.query_by_label("Live").is_none());
}

#[test]
fn the_health_wall() {
    let mut harness = health();
    harness.snapshot("camera_wall_health");
}
