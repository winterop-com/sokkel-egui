//! A segmented control chooses on a press and on Enter or Space; an off option takes the focus but
//! is never chosen, and a disabled control changes nothing and leaves the tab order.

use egui::Key;
use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{Appearance, Segmented, install};

struct Choice {
    chosen: usize,
    enabled: bool,
}

fn segmented(enabled: bool) -> Harness<'static, Choice> {
    let mut harness = Harness::builder().with_size([480.0, 120.0]).build_ui_state(
        |ui, choice: &mut Choice| {
            install(ui.ctx(), &Appearance::default());
            ui.add(
                Segmented::new(&mut choice.chosen, ["harbor", "juniper", "larkspur"])
                    .disabled([None, None, Some("larkspur is archived".to_owned())])
                    .enabled(choice.enabled)
                    .label("Project"),
            );
        },
        Choice { chosen: 0, enabled },
    );
    harness.run_steps(2);
    harness
}

#[test]
fn a_press_and_enter_choose_and_an_off_option_is_focused_but_not_chosen() {
    let mut harness = segmented(true);
    harness.get_by_label("juniper").click();
    harness.run_steps(2);
    assert_eq!(harness.state().chosen, 1);
    harness.get_by_label("larkspur").click();
    harness.run_steps(2);
    assert_eq!(harness.state().chosen, 1, "an off option is never chosen");
    harness.get_by_label("harbor").focus();
    harness.run_steps(1);
    harness.key_press(Key::Enter);
    harness.run_steps(2);
    assert_eq!(harness.state().chosen, 0);
    // the off option stays in the tab order, so its hint can say why
    harness.key_press(Key::Tab);
    harness.key_press(Key::Tab);
    harness.run_steps(2);
    assert!(harness.get_by_label("larkspur").is_focused());
    harness.key_press(Key::Space);
    harness.run_steps(2);
    assert_eq!(harness.state().chosen, 0);
}

#[test]
fn a_disabled_control_changes_nothing() {
    let mut harness = segmented(false);
    harness.get_by_label("juniper").click();
    harness.run_steps(2);
    assert_eq!(harness.state().chosen, 0);
    harness.key_press(Key::Tab);
    harness.run_steps(2);
    assert!(!harness.get_by_label("harbor").is_focused());
    assert!(!harness.get_by_label("juniper").is_focused());
}
