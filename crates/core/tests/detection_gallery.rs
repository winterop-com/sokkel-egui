//! A gallery of sightings: each tile cropped from its frame around what was found, its confidence,
//! what it is, where and when; an alert ringed; a sighting picked by a press and drawn as chosen.

use egui::accesskit::Role;
use egui::{Rect, pos2, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::detections::DetectionBox;
use sokkel_egui::{Appearance, DetectionGallery, Sighting, SightingFrame, TrackAffiliation, install, tokens};

fn found(x: f32, y: f32, w: f32, h: f32) -> DetectionBox {
    DetectionBox {
        x,
        y,
        w,
        h,
        confidence: None,
    }
}

fn sightings() -> Vec<Sighting> {
    vec![
        Sighting::new("p-17@2", "14:02:02")
            .label("person")
            .place("Harbor gate")
            .found(found(0.19, 0.42, 0.04, 0.24))
            .confidence(0.88),
        Sighting::new("p-23@2", "14:02:02")
            .label("person")
            .affiliation(Some(TrackAffiliation::Unknown))
            .place("Harbor gate")
            .found(found(0.78, 0.48, 0.04, 0.22))
            .confidence(0.86)
            .alert(true),
        Sighting::new("v-4@4", "14:02:04")
            .label("vehicle")
            .affiliation(Some(TrackAffiliation::Neutral))
            .place("Juniper yard")
            .found(found(0.39, 0.63, 0.17, 0.16))
            .confidence(0.91),
        // no box: the whole frame
        Sighting::new("f-1", "14:02:09").place("Juniper yard"),
    ]
}

/// A frame: a wall, a road, and a figure where each sighting was found.
fn frame(drawn: SightingFrame<'_>, sighting: &Sighting) {
    let t = tokens(drawn.painter.ctx());
    let whole = drawn.frame;
    drawn.painter.rect_filled(whole, 0.0, t.color("terminal"));
    drawn.painter.rect_filled(
        Rect::from_min_max(
            pos2(whole.left(), whole.top() + whole.height() * 0.6),
            pos2(whole.right(), whole.top() + whole.height() * 0.85),
        ),
        0.0,
        t.color("terminal-faint"),
    );
    if let Some(found) = sighting.found {
        let at = whole.min + vec2(found.x * whole.width(), found.y * whole.height());
        drawn.painter.rect_filled(
            Rect::from_min_size(at, vec2(found.w * whole.width(), found.h * whole.height())),
            4.0,
            t.color("terminal-muted"),
        );
    }
}

#[derive(Default)]
struct Pick {
    selected: Option<String>,
}

fn gallery(selectable: bool, selected: Option<&str>) -> Harness<'static, Pick> {
    let appearance = Appearance::default();
    let sightings = sightings();
    let mut harness = Harness::builder().with_size([600.0, 400.0]).build_ui_state(
        move |ui, pick: &mut Pick| {
            install(ui.ctx(), &appearance);
            egui::Frame::NONE.inner_margin(24).show(ui, |ui| {
                if let Some(id) = DetectionGallery::new("gallery", &sightings)
                    .selectable(selectable)
                    .selected(pick.selected.as_deref())
                    .show(ui, frame)
                {
                    pick.selected = Some(id);
                }
            });
        },
        Pick {
            selected: selected.map(str::to_owned),
        },
    );
    harness.run_steps(2);
    harness.fit_contents();
    harness
}

#[test]
fn each_sighting_cropped_around_what_was_found() {
    let mut harness = gallery(false, None);
    harness.snapshot("detection_gallery");
}

#[test]
fn a_press_picks_a_sighting() {
    let mut harness = gallery(true, Some("p-23@2"));
    harness
        .get_by_role_and_label(Role::Button, "Go to vehicle at 14:02:04")
        .click();
    harness.run_steps(2);
    assert_eq!(harness.state().selected.as_deref(), Some("v-4@4"));
    harness.snapshot("detection_gallery_picked");
}
