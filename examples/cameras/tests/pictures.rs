//! Each camera's picture as the web paints it: the six scenes at noon at home, then three at night,
//! a camera at a preset zoomed in, and the far end of a panorama, at 320 by 180 each.

use cameras::sim::picture::paint_picture;
use cameras::sim::world::{CAMERAS, HOME, View, camera_of};
use eframe::egui::{Rect, Sense, vec2};
use egui_kittest::Harness;

/// Noon on the parity day, in scene seconds (UTC).
const NOON: f64 = 1_796_040_000.0 + 45.0;
const MIDNIGHT: f64 = NOON + 12.0 * 3600.0;

#[test]
fn every_scene_by_day_and_by_night() {
    let mut shots: Vec<(&str, View, f64)> = CAMERAS.iter().map(|camera| (camera.id, HOME, NOON)).collect();
    shots.extend([
        ("harbor-quay", HOME, MIDNIGHT),
        ("harbor-gate", HOME, MIDNIGHT),
        ("larkspur-road", HOME, MIDNIGHT + 30.0),
        (
            "harbor-gate",
            camera_of("harbor-gate").expect("gate").presets[0].view,
            NOON,
        ),
        (
            "harbor-quay",
            camera_of("harbor-quay").expect("quay").presets[1].view,
            NOON,
        ),
        (
            "larkspur-road",
            View {
                x: 1.0,
                y: 0.0,
                zoom: 1.0,
            },
            NOON + 20.0,
        ),
    ]);
    let mut harness = Harness::builder()
        .with_size([3.0 * 328.0 + 8.0, 4.0 * 188.0 + 8.0])
        .build_ui(move |ui| {
            let (all, _) = ui.allocate_exact_size(ui.available_size(), Sense::hover());
            for (index, (id, view, t)) in shots.iter().enumerate() {
                let at = all.min + vec2((index % 3) as f32 * 328.0, (index / 3) as f32 * 188.0);
                let rect = Rect::from_min_size(at, vec2(320.0, 180.0));
                paint_picture(ui.painter(), rect, camera_of(id).expect("a camera"), *view, *t);
            }
        });
    harness.run();
    harness.snapshot("cameras_pictures");
}
