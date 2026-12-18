//! Zones over a harbor gate's picture: a region and two tripwires in their tones with their names,
//! a press that picks one and a second that lets it go, the picked one's corners moved with the
//! arrow keys, and a new region drawn point by point and finished with Enter.

use egui::accesskit::Role;
use egui::{Rect, pos2, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use sokkel_egui::{Appearance, PicturePoint, PictureZone, PictureZones, ZoneKind, ZoneTone, install, tokens};

fn zones() -> Vec<PictureZone> {
    vec![
        PictureZone::new(
            "quay",
            "Quay edge",
            ZoneKind::Region,
            vec![[0.08, 0.62], [0.42, 0.55], [0.5, 0.9], [0.26, 0.78], [0.1, 0.92]],
        )
        .tone(ZoneTone::Warning),
        PictureZone::new("gate", "Gate line", ZoneKind::Line, vec![[0.58, 0.3], [0.62, 0.85]]).tone(ZoneTone::Critical),
        PictureZone::new(
            "road",
            "Road",
            ZoneKind::Line,
            vec![[0.7, 0.5], [0.8, 0.45], [0.94, 0.6]],
        ),
    ]
}

#[derive(Default)]
struct Watch {
    zones: Vec<PictureZone>,
    selected: Option<String>,
    drawing: bool,
    drawn: Vec<Vec<PicturePoint>>,
}

const PICTURE: Rect = Rect {
    min: pos2(24.0, 24.0),
    max: pos2(504.0, 294.0),
};

fn watch(selected: Option<&str>, drawing: bool) -> Harness<'static, Watch> {
    let appearance = Appearance::default();
    let mut harness = Harness::builder().with_size([528.0, 318.0]).build_ui_state(
        move |ui, watch: &mut Watch| {
            install(ui.ctx(), &appearance);
            let t = tokens(ui.ctx());
            ui.painter()
                .rect_filled(ui.ctx().content_rect(), 0.0, t.color("background"));
            ui.painter().rect_filled(PICTURE, 0.0, t.color("terminal-faint"));
            let shown = PictureZones::new("zones", &watch.zones)
                .selected(watch.selected.as_deref())
                .selectable(true)
                .editable(true)
                .draw(watch.drawing.then_some(ZoneKind::Region))
                .show(ui, PICTURE);
            if let Some(select) = shown.select {
                watch.selected = select;
            }
            if let Some(changed) = shown.zones_change {
                watch.zones = changed;
            }
            if let Some(points) = shown.drawn {
                watch.drawn.push(points);
                watch.drawing = false;
            }
        },
        Watch {
            zones: zones(),
            selected: selected.map(str::to_owned),
            drawing,
            ..Watch::default()
        },
    );
    harness.run_steps(2);
    harness
}

/// A press and a release of the primary button at `at`.
fn click_at(harness: &mut Harness<'static, Watch>, at: egui::Pos2) {
    harness.event(egui::Event::PointerMoved(at));
    for pressed in [true, false] {
        harness.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        });
        harness.step();
    }
}

fn at(x: f32, y: f32) -> egui::Pos2 {
    PICTURE.min + vec2(x * PICTURE.width(), y * PICTURE.height())
}

#[test]
fn zones_in_their_tones_with_their_names() {
    let mut harness = watch(None, false);
    assert!(harness.query_by_role_and_label(Role::Group, "Zones").is_some());
    harness.snapshot("picture_zones");
}

#[test]
fn a_press_picks_a_zone_and_a_second_lets_it_go() {
    let mut harness = watch(None, false);
    click_at(&mut harness, at(0.3, 0.7));
    harness.run_steps(2);
    assert_eq!(harness.state().selected.as_deref(), Some("quay"));
    harness.snapshot("picture_zones_picked");
    click_at(&mut harness, at(0.3, 0.7));
    harness.run_steps(2);
    assert_eq!(harness.state().selected, None);
}

#[test]
fn the_picked_zones_corners_move_with_the_arrow_keys() {
    let mut harness = watch(Some("gate"), false);
    harness
        .get_by_role_and_label(Role::Button, "Point 1 of Gate line")
        .focus();
    harness.run_steps(1);
    harness.key_press(egui::Key::ArrowRight);
    harness.run_steps(2);
    let moved = harness.state().zones[1].points[0];
    assert!((moved[0] - 0.59).abs() < 1e-4, "{moved:?}");
    harness.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowDown);
    harness.run_steps(2);
    let moved = harness.state().zones[1].points[0];
    assert!((moved[1] - 0.35).abs() < 1e-4, "{moved:?}");
}

#[test]
fn a_region_is_drawn_point_by_point() {
    let mut harness = watch(None, true);
    for (x, y) in [(0.2, 0.2), (0.4, 0.15), (0.45, 0.4)] {
        click_at(&mut harness, at(x, y));
        harness.run_steps(2);
    }
    harness.snapshot("picture_zones_drawing");
    harness.key_press(egui::Key::Enter);
    harness.run_steps(2);
    assert_eq!(harness.state().drawn.len(), 1);
    assert_eq!(harness.state().drawn[0].len(), 3);
}

/// What the drawing's live region says now.
fn said(harness: &Harness<'static, Watch>) -> String {
    harness
        .get_all_by_role(Role::Label)
        .find(|node| node.accesskit_node().live() == egui::accesskit::Live::Polite)
        .and_then(|node| node.accesskit_node().value())
        .unwrap_or_default()
}

#[test]
fn the_names_are_a_list_of_one_tab_stop() {
    let mut harness = watch(None, false);
    assert!(harness.query_by_role_and_label(Role::ListBox, "Zones").is_some());
    harness.key_press(egui::Key::Tab);
    harness.run_steps(2);
    let focused = |harness: &Harness<'static, Watch>, name: &str| {
        harness
            .get_by_role_and_label(Role::ListBoxOption, name)
            .accesskit_node()
            .is_focused()
    };
    assert!(focused(&harness, "Quay edge"), "Tab reaches the first zone's name");
    harness.key_press(egui::Key::ArrowDown);
    harness.run_steps(2);
    assert!(focused(&harness, "Gate line"));
    harness.key_press(egui::Key::End);
    harness.run_steps(2);
    assert!(focused(&harness, "Road"));
    // the last stays the last
    harness.key_press(egui::Key::ArrowRight);
    harness.run_steps(2);
    assert!(focused(&harness, "Road"));
    harness.key_press(egui::Key::Enter);
    harness.run_steps(2);
    assert_eq!(harness.state().selected.as_deref(), Some("road"));
    assert_eq!(
        harness
            .get_by_role_and_label(Role::ListBoxOption, "Road")
            .accesskit_node()
            .is_selected(),
        Some(true)
    );
    harness.key_press(egui::Key::Home);
    harness.run_steps(2);
    harness.key_press(egui::Key::Space);
    harness.run_steps(2);
    assert_eq!(harness.state().selected.as_deref(), Some("quay"));
    // Tab leaves the list for the picked zone's first handle
    harness.key_press(egui::Key::Tab);
    harness.run_steps(2);
    assert!(
        harness
            .get_by_role_and_label(Role::Button, "Point 1 of Quay edge")
            .accesskit_node()
            .is_focused()
    );
}

#[test]
fn a_region_is_drawn_from_the_keyboard() {
    let mut harness = watch(None, false);
    harness.state_mut().drawing = true;
    harness.run_steps(2);
    harness
        .get_by_role_and_label(
            Role::Application,
            "Click or press Enter to add points; Enter on the last point finishes",
        )
        .focus();
    harness.run_steps(2);
    harness.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowRight);
    harness.run_steps(2);
    harness.key_press(egui::Key::ArrowUp);
    harness.run_steps(2);
    assert_eq!(said(&harness), "Cursor at 55% across, 49% down");
    harness.key_press(egui::Key::Enter);
    harness.run_steps(2);
    assert_eq!(said(&harness), "Point 1 placed");
    for _ in 0..3 {
        harness.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowDown);
        harness.run_steps(1);
    }
    harness.key_press(egui::Key::Enter);
    harness.run_steps(2);
    assert_eq!(said(&harness), "Point 2 placed");
    for _ in 0..3 {
        harness.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::ArrowLeft);
        harness.run_steps(1);
    }
    harness.key_press(egui::Key::Enter);
    harness.run_steps(2);
    harness.snapshot("picture_zones_drawing_keys");
    // Enter where the last point stands finishes
    harness.key_press(egui::Key::Enter);
    harness.run_steps(2);
    assert_eq!(harness.state().drawn.len(), 1);
    let drawn = &harness.state().drawn[0];
    assert_eq!(drawn.len(), 3);
    assert!(
        (drawn[0][0] - 0.55).abs() < 1e-4 && (drawn[0][1] - 0.49).abs() < 1e-4,
        "{drawn:?}"
    );
    assert!(
        (drawn[2][0] - 0.4).abs() < 1e-4 && (drawn[2][1] - 0.64).abs() < 1e-4,
        "{drawn:?}"
    );
}
