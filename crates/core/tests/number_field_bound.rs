//! A number field's own issue for a number past a bound carries an action that puts the bound in,
//! and its prefix stands before the number.

use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{NumberField, install};

fn harness() -> Harness<'static, f64> {
    Harness::builder().with_size([420.0, 300.0]).build_ui_state(
        |ui, reach: &mut f64| {
            install(ui.ctx(), &Default::default());
            ui.add(
                NumberField::new("reach", "Beam reach", reach)
                    .min(0.0)
                    .max(500.0)
                    .suffix("m"),
            );
        },
        140.0,
    )
}

#[test]
fn the_issue_marks_action_puts_in_the_bound() {
    let mut harness = harness();
    harness.run_steps(3);
    harness
        .get_by_role_and_label(egui::accesskit::Role::TextInput, "Beam reach")
        .click();
    harness.run_steps(2);
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    harness
        .get_by_role_and_label(egui::accesskit::Role::TextInput, "Beam reach")
        .type_text("640");
    harness.run_steps(2);
    harness.key_press(egui::Key::Tab);
    harness.run_steps(2);
    assert_eq!(*harness.state(), 140.0, "a number past the bound is kept, not taken");
    harness.get_by_label("Error: Enter 500 or less").click();
    harness.run_steps(3);
    harness.get_by_label("Use 500").click();
    harness.run_steps(3);
    assert_eq!(*harness.state(), 500.0);
    assert!(
        harness.query_by_label("Error: Enter 500 or less").is_none(),
        "the issue is gone once the bound is in"
    );
}
