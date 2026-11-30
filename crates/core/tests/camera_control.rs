//! A camera's control: a direction turns the camera while held and stops it once let go, the zoom
//! the same, home and a preset are pressed, the pad's arrow keys turn it while held, and off it
//! takes nothing.

use egui::accesskit::Role;
use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{Appearance, CameraControl, CameraMove, CameraPreset, install};

#[derive(Default)]
struct Camera {
    moving: Option<CameraMove>,
    moves: usize,
    zoom: i8,
    homes: usize,
    preset: Option<String>,
    enabled: bool,
}

fn control(enabled: bool) -> Harness<'static, Camera> {
    let appearance = Appearance::default();
    let presets = vec![
        CameraPreset::new("gate", "Gate"),
        CameraPreset::new("quay", "Quay"),
        CameraPreset::new("yard", "Juniper yard"),
        CameraPreset::new("road", "Larkspur road"),
    ];
    let mut harness = Harness::builder().with_size([800.0, 230.0]).build_ui_state(
        move |ui, camera: &mut Camera| {
            install(ui.ctx(), &appearance);
            egui::Frame::NONE.inner_margin(24).show(ui, |ui| {
                let asked = CameraControl::new("camera")
                    .zoom(true)
                    .home(true)
                    .presets(&presets, camera.preset.as_deref().or(Some("gate")))
                    .enabled(camera.enabled)
                    .show(ui);
                if let Some(moving) = asked.moving {
                    camera.moving = moving;
                    camera.moves += 1;
                }
                if let Some(zoom) = asked.zoom {
                    camera.zoom = zoom;
                }
                camera.homes += usize::from(asked.home);
                if let Some(preset) = asked.preset {
                    camera.preset = Some(preset);
                }
            });
        },
        Camera {
            enabled,
            ..Camera::default()
        },
    );
    harness.run_steps(2);
    harness
}

/// Presses the button named `label`, holds it a few frames, and returns what the camera does
/// while it is held.
fn hold(harness: &mut Harness<'static, Camera>, label: &str) -> (Option<CameraMove>, i8) {
    let at = harness.get_by_role_and_label(Role::Button, label).rect().center();
    harness.event(egui::Event::PointerMoved(at));
    harness.event(egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: Default::default(),
    });
    harness.run_steps(3);
    let held = (harness.state().moving, harness.state().zoom);
    harness.event(egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed: false,
        modifiers: Default::default(),
    });
    harness.run_steps(2);
    held
}

#[test]
fn the_pad_the_zoom_and_the_presets() {
    let mut harness = control(true);
    harness.snapshot("camera_control");
}

#[test]
fn a_direction_turns_while_held_and_stops_when_let_go() {
    let mut harness = control(true);
    let (held, _) = hold(&mut harness, "Up and left");
    assert_eq!(held, Some(CameraMove { pan: -1, tilt: -1 }));
    assert_eq!(harness.state().moving, None);
    assert_eq!(harness.state().moves, 2, "once taken, once let go");
    let (_, zoom) = hold(&mut harness, "Zoom out");
    assert_eq!(zoom, -1);
    assert_eq!(harness.state().zoom, 0);
}

#[test]
fn home_and_a_preset_are_pressed() {
    let mut harness = control(true);
    harness.get_by_role_and_label(Role::Button, "Home").click();
    harness.run_steps(2);
    assert_eq!(harness.state().homes, 1);
    harness.get_by_role_and_label(Role::Button, "Juniper yard").click();
    harness.run_steps(2);
    assert_eq!(harness.state().preset.as_deref(), Some("yard"));
}

#[test]
fn the_pads_arrow_keys_turn_while_held() {
    let mut harness = control(true);
    harness.get_by_label("Pan and tilt").focus();
    // egui keeps the arrows for a widget from its second frame with the focus
    harness.run_steps(2);
    assert!(
        harness.get_by_label("Pan and tilt").is_focused(),
        "the pad takes the focus"
    );
    harness.event(egui::Event::Key {
        key: egui::Key::ArrowRight,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Default::default(),
    });
    harness.run_steps(2);
    assert_eq!(harness.state().moving, Some(CameraMove { pan: 1, tilt: 0 }));
    harness.event(egui::Event::Key {
        key: egui::Key::ArrowRight,
        physical_key: None,
        pressed: false,
        repeat: false,
        modifiers: Default::default(),
    });
    harness.run_steps(2);
    assert_eq!(harness.state().moving, None);
}

#[test]
fn off_it_takes_nothing() {
    let mut harness = control(false);
    let (held, _) = hold(&mut harness, "Tilt up");
    assert_eq!(held, None);
    harness.snapshot("camera_control_off");
}
