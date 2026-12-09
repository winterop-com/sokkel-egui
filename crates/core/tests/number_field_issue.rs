//! A number field tells the app what it finds wrong itself, as the web's `onIssueChange`: at once
//! while the number is typed, drawn bare or labeled, and `None` once it is put right.

use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{IssueTone, NumberField, NumberFieldIssue, install};

type State = (f64, Option<NumberFieldIssue>);

fn harness(bare: bool) -> Harness<'static, State> {
    Harness::builder().with_size([420.0, 300.0]).build_ui_state(
        move |ui, (reach, issue): &mut State| {
            install(ui.ctx(), &Default::default());
            ui.add(
                NumberField::new("reach", "Beam reach", reach)
                    .min(0.0)
                    .max(500.0)
                    .bare(bare)
                    .own_issue(issue),
            );
        },
        (140.0, None),
    )
}

fn retype(harness: &mut Harness<'static, State>, text: &str) {
    let input = || egui::accesskit::Role::TextInput;
    harness.get_by_role_and_label(input(), "Beam reach").click();
    harness.run_steps(2);
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    harness.get_by_role_and_label(input(), "Beam reach").type_text(text);
    harness.run_steps(2);
}

fn over() -> Option<NumberFieldIssue> {
    Some(NumberFieldIssue {
        tone: IssueTone::Critical,
        text: "Enter 500 or less".into(),
        bound: Some(500.0),
    })
}

#[test]
fn a_bare_field_past_its_bound_tells_the_app_and_says_nothing_itself() {
    let mut harness = harness(true);
    harness.run_steps(3);
    assert_eq!(harness.state().1, None, "nothing is wrong at the start");
    retype(&mut harness, "640");
    assert_eq!(harness.state().1, over(), "told at once, while it is typed");
    harness.key_press(egui::Key::Tab);
    harness.run_steps(2);
    assert_eq!(harness.state().0, 140.0, "the number past the bound is not taken");
    assert_eq!(harness.state().1, over(), "still told once the field is left");
    assert!(
        harness.query_by_label("Error: Enter 500 or less").is_none(),
        "a bare field has no issue mark of its own"
    );
    retype(&mut harness, "320");
    assert_eq!(harness.state(), &(320.0, None), "put right, the issue is gone");
}

#[test]
fn a_labeled_field_tells_the_app_what_its_mark_says() {
    let mut harness = harness(false);
    harness.run_steps(3);
    retype(&mut harness, "-4");
    let under = Some(NumberFieldIssue {
        tone: IssueTone::Critical,
        text: "Enter 0 or more".into(),
        bound: Some(0.0),
    });
    assert_eq!(harness.state().1, under);
    harness.key_press(egui::Key::Tab);
    harness.run_steps(2);
    harness.get_by_label("Error: Enter 0 or more").click();
    harness.run_steps(3);
    harness.get_by_label("Use 0").click();
    harness.run_steps(3);
    assert_eq!(harness.state(), &(0.0, None), "the bound put in, the issue is gone");
}

#[test]
fn text_that_is_not_a_number_is_told_at_once() {
    let mut harness = harness(true);
    harness.run_steps(3);
    retype(&mut harness, "far");
    let unreadable = Some(NumberFieldIssue {
        tone: IssueTone::Critical,
        text: "Enter a number".into(),
        bound: None,
    });
    assert_eq!(harness.state().1, unreadable, "told before the field is left");
    assert_eq!(harness.state().0, 140.0);
}
