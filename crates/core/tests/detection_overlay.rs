//! A detection overlay over a still of a harbor: boxes with their tags in their track colors at the
//! moment shown, brackets and markers, a trail behind, a selected one with the rest stepped back, and
//! marks that are buttons, pressed to select and pressed again to let go.

use egui::accesskit::Role;
use egui::{Rect, pos2, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{
    Appearance, Detection, DetectionLook, DetectionOverlay, DetectionSample, TrackAffiliation, install, tokens,
};

fn detections() -> Vec<Detection> {
    vec![
        Detection::new(
            "t-12",
            vec![
                DetectionSample::new(0.0, 0.08, 0.40, 0.12, 0.40).confidence(0.94),
                DetectionSample::new(1.0, 0.16, 0.42, 0.12, 0.40).confidence(0.91),
                DetectionSample::new(2.0, 0.24, 0.44, 0.12, 0.40).confidence(0.93),
            ],
        )
        .label("person")
        .affiliation(TrackAffiliation::Friend),
        Detection::new(
            "t-7",
            vec![
                DetectionSample::new(0.0, 0.52, 0.0, 0.30, 0.26).confidence(0.71),
                DetectionSample::new(1.0, 0.54, 0.0, 0.30, 0.26).confidence(0.72),
                DetectionSample::new(2.0, 0.56, 0.0, 0.30, 0.26).confidence(0.74),
            ],
        )
        .label("vehicle")
        .affiliation(TrackAffiliation::Unknown),
        Detection::new(
            "t-3",
            vec![
                DetectionSample::new(0.5, 0.62, 0.56, 0.20, 0.30).confidence(0.58),
                DetectionSample::new(1.5, 0.64, 0.58, 0.20, 0.30).confidence(0.62),
            ],
        )
        .label("boat"),
        // seen only at the start: gone by the moment shown
        Detection::new("t-1", vec![DetectionSample::new(0.0, 0.4, 0.4, 0.1, 0.1)]).label("person"),
    ]
}

#[derive(Default)]
struct Still {
    selected: Option<String>,
}

fn still(look: DetectionLook, trail: f64, selectable: bool, selected: Option<&str>) -> Harness<'static, Still> {
    let appearance = Appearance::default();
    let detections = detections();
    let mut harness = Harness::builder().with_size([528.0, 318.0]).build_ui_state(
        move |ui, still: &mut Still| {
            install(ui.ctx(), &appearance);
            let t = tokens(ui.ctx());
            let picture = Rect::from_min_size(pos2(24.0, 24.0), vec2(480.0, 270.0));
            ui.painter()
                .rect_filled(ui.ctx().content_rect(), 0.0, t.color("background"));
            ui.painter()
                .rect_filled(picture, t.radius("surface"), t.color("terminal-faint"));
            let shown = DetectionOverlay::new("overlay", &detections)
                .time(1.25)
                .look(look)
                .trail(trail)
                .selectable(selectable)
                .selected(still.selected.as_deref())
                .show(ui, picture);
            if let Some(select) = shown.select {
                still.selected = select;
            }
        },
        Still {
            selected: selected.map(str::to_owned),
        },
    );
    harness.run_steps(2);
    harness
}

#[test]
fn boxes_and_their_tags_stand_at_the_moment() {
    let mut harness = still(DetectionLook::Box, 0.0, false, None);
    assert!(harness.query_by_label("Detections").is_some());
    harness.snapshot("detection_overlay_boxes");
}

#[test]
fn brackets_with_a_trail_and_one_selected() {
    let mut harness = still(DetectionLook::Brackets, 2.0, false, Some("t-12"));
    harness.snapshot("detection_overlay_brackets_selected");
}

#[test]
fn markers_for_a_crowd() {
    let mut harness = still(DetectionLook::Marker, 0.0, false, None);
    harness.snapshot("detection_overlay_markers");
}

#[test]
fn a_press_selects_and_a_second_lets_go() {
    let mut harness = still(DetectionLook::Box, 0.0, true, None);
    assert!(
        harness.query_by_role_and_label(Role::Button, "person t-1").is_none(),
        "a detection gone by the moment shown is no button"
    );
    harness.get_by_role_and_label(Role::Button, "vehicle t-7").click();
    harness.run_steps(2);
    assert_eq!(harness.state().selected.as_deref(), Some("t-7"));
    harness.get_by_role_and_label(Role::Button, "vehicle t-7").click();
    harness.run_steps(2);
    assert_eq!(harness.state().selected, None);
}
