//! A property row lines its control up after the label column and keeps it within the row; a bare
//! number field with `scrub` in it makes the row's label its handle, a step a pixel.

use egui::{Rect, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{FieldSize, NumberField, PropertyGroup, PropertyRow, install};

struct Seen {
    value: f64,
    field: Rect,
    row: Rect,
}

fn harness(scrub: bool) -> Harness<'static, Seen> {
    Harness::builder().with_size([600.0, 300.0]).build_ui_state(
        move |ui, seen: &mut Seen| {
            install(ui.ctx(), &Default::default());
            ui.allocate_ui(vec2(384.0, 200.0), |ui| {
                PropertyGroup::new().show(ui, |ui| {
                    let top = ui.cursor().top();
                    PropertyRow::new("Range").show(ui, |ui| {
                        ui.add(
                            NumberField::new("range", "Range", &mut seen.value)
                                .bare(true)
                                .scrub(scrub)
                                .size(FieldSize::Sm)
                                .min(0.0)
                                .max(500.0)
                                .suffix("m"),
                        );
                        // the control column as far as its frame reaches
                        seen.field = ui.min_rect();
                    });
                    seen.row = Rect::from_min_max(egui::pos2(ui.min_rect().left(), top), ui.min_rect().max);
                });
            });
        },
        Seen {
            value: 140.0,
            field: Rect::NOTHING,
            row: Rect::NOTHING,
        },
    )
}

#[test]
fn the_control_starts_after_the_label_column_and_stays_in_the_row() {
    let mut harness = harness(true);
    harness.run_steps(3);
    let seen = harness.state();
    assert_eq!(seen.field.left() - seen.row.left(), 96.0 + 8.0);
    assert!(
        seen.field.right() <= seen.row.left() + 384.0 + 0.5,
        "{:?} past {:?}",
        seen.field,
        seen.row
    );
}

#[test]
fn a_drag_on_the_label_scrubs_the_number() {
    let mut harness = harness(true);
    harness.run_steps(3);
    let label = harness
        .get_by_role_and_label(egui::accesskit::Role::Label, "Range")
        .rect();
    let from = label.center();
    harness.hover_at(from);
    harness.run();
    harness.event(egui::Event::PointerButton {
        pos: from,
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: Default::default(),
    });
    harness.run();
    for x in 1..=20 {
        harness.hover_at(from + vec2(x as f32, 0.0));
        harness.run();
    }
    harness.event(egui::Event::PointerButton {
        pos: from + vec2(20.0, 0.0),
        button: egui::PointerButton::Primary,
        pressed: false,
        modifiers: Default::default(),
    });
    harness.run();
    assert_eq!(harness.state().value, 160.0);
}

/// Whether the number field's input, named by the row's label too, holds the focus.
fn input_focused(harness: &Harness<'static, Seen>) -> bool {
    use egui_kittest::kittest::NodeT;
    harness
        .query_all_by_label("Range")
        .any(|node| node.accesskit_node().is_focused())
}

#[test]
fn a_press_on_the_label_focuses_the_control() {
    for scrub in [false, true] {
        let mut harness = harness(scrub);
        harness.run_steps(3);
        assert!(!input_focused(&harness));
        harness
            .get_by_role_and_label(egui::accesskit::Role::Label, "Range")
            .click();
        harness.run_steps(2);
        assert!(input_focused(&harness), "scrub {scrub}");
    }
}

#[test]
fn the_press_that_ends_a_scrub_focuses_nothing() {
    let mut harness = harness(true);
    harness.run_steps(3);
    let from = harness
        .get_by_role_and_label(egui::accesskit::Role::Label, "Range")
        .rect()
        .center();
    harness.hover_at(from);
    harness.run();
    harness.event(egui::Event::PointerButton {
        pos: from,
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: Default::default(),
    });
    harness.run();
    for x in 1..=4 {
        harness.hover_at(from + vec2(x as f32, 0.0));
        harness.run();
    }
    harness.event(egui::Event::PointerButton {
        pos: from + vec2(4.0, 0.0),
        button: egui::PointerButton::Primary,
        pressed: false,
        modifiers: Default::default(),
    });
    harness.run_steps(2);
    assert_eq!(harness.state().value, 144.0);
    assert!(!input_focused(&harness));
}
