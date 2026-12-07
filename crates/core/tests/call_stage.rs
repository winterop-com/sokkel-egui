//! A call stage lays its tiles in two columns for up to four people, three for up to nine and four
//! past that, fewer as the room narrows, keeps the bar's height under the last row, and filled, it
//! takes the focus to scroll.

use egui::accesskit::Role;
use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{CallBar, CallStage, CallTile, call_stage_columns, install};

fn tiles(count: usize) -> Vec<CallTile<'static>> {
    (0..count).map(|at| CallTile::new(format!("Person {at}"))).collect()
}

/// The widths of the tiles drawn, by their names.
fn tile_widths(harness: &Harness<'_>, count: usize) -> Vec<f32> {
    (0..count)
        .map(|at| {
            harness
                .get_by_role_and_label(Role::Label, &format!("Person {at}"))
                .rect()
                .width() as f32
        })
        .collect()
}

#[test]
fn the_columns_follow_the_people() {
    assert_eq!(call_stage_columns(1), 2);
    assert_eq!(call_stage_columns(4), 2);
    assert_eq!(call_stage_columns(5), 3);
    assert_eq!(call_stage_columns(9), 3);
    assert_eq!(call_stage_columns(10), 4);
}

#[test]
fn tiles_stand_in_equal_columns_and_fewer_in_a_narrow_room() {
    for (people, width, columns) in [
        (4, 824.0, 2),
        (5, 824.0, 3),
        (10, 824.0, 4),
        (10, 400.0, 2),
        (3, 200.0, 1),
    ] {
        let harness = Harness::builder().with_size([width, 1600.0]).build_ui(move |ui| {
            install(ui.ctx(), &Default::default());
            CallStage::new("stage", tiles(people)).show(ui);
        });
        // the window less the harness's own margin
        let room = width - 16.0;
        let expect = (room - 24.0 - 8.0 * (columns - 1) as f32) / columns as f32;
        for drawn in tile_widths(&harness, people) {
            assert!(
                (drawn - expect).abs() < 1.5,
                "{people} people in {width}: {drawn} wide, {expect} expected"
            );
        }
    }
}

#[test]
fn the_bar_keeps_its_height_under_the_last_row() {
    let mut harness = Harness::builder().with_size([824.0, 900.0]).build_ui(|ui| {
        install(ui.ctx(), &Default::default());
        CallStage::new("stage", tiles(4)).show_with_bar(ui, |ui| {
            CallBar::new("bar").microphone(false).leave(true).show(ui);
        });
    });
    harness.run_steps(3);
    let last = harness.get_by_role_and_label(Role::Label, "Person 3").rect();
    let bar = harness.get_by_role_and_label(Role::Toolbar, "Call controls").rect();
    assert!(
        bar.min.y >= last.max.y + 11.5,
        "the bar {bar:?} covers the last row {last:?}"
    );
    assert!(harness.query_by_label("Mute").is_some());
}

#[test]
fn a_filled_stage_takes_the_focus_to_scroll() {
    let mut harness = Harness::builder().with_size([500.0, 400.0]).build_ui(|ui| {
        install(ui.ctx(), &Default::default());
        CallStage::new("stage", tiles(10)).fill(true).show_with_bar(ui, |ui| {
            CallBar::new("bar").microphone(false).leave(true).show(ui);
        });
    });
    harness.run_steps(3);
    let first_top = harness.get_by_role_and_label(Role::Label, "Person 0").rect().min.y;
    harness.key_press(egui::Key::Tab);
    harness.run();
    let stage = harness.get_by_label("People on the call");
    assert!(stage.is_focused(), "Tab reaches the stage first");
    harness.key_press(egui::Key::End);
    harness.run_steps(3);
    let scrolled = harness.get_by_role_and_label(Role::Label, "Person 0").rect().min.y;
    assert!(
        scrolled < first_top - 100.0,
        "End scrolls to the last row: {first_top} to {scrolled}"
    );
    harness.key_press(egui::Key::Home);
    harness.run_steps(3);
    let back = harness.get_by_role_and_label(Role::Label, "Person 0").rect().min.y;
    assert!((back - first_top).abs() < 1.0, "Home scrolls back: {back}");
}
