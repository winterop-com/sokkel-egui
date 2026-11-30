//! A reaction bar: the quick reactions with one given drawn pressed, a press that reacts, Left and
//! Right between the buttons, the small size unframed, and the more button opening the full list,
//! where a pick is a reaction too.

use egui::accesskit::Role;
use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{Appearance, ReactionBar, ReactionBarSize, install};

#[derive(Default)]
struct React {
    given: Vec<String>,
}

fn bar() -> Harness<'static, React> {
    let appearance = Appearance::default();
    let selected = vec!["\u{1F389}".to_owned()];
    let mut harness = Harness::builder().with_size([800.0, 520.0]).build_ui_state(
        move |ui, react: &mut React| {
            install(ui.ctx(), &appearance);
            egui::Frame::NONE.inner_margin(24).show(ui, |ui| {
                ui.add_space(400.0);
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 24.0;
                    if let Some((emoji, _)) = ReactionBar::new("bar").selected(&selected).show(ui) {
                        react.given.push(emoji);
                    }
                    let _ = ReactionBar::new("small")
                        .size(ReactionBarSize::Sm)
                        .framed(false)
                        .more(false)
                        .show(ui);
                });
            });
        },
        React::default(),
    );
    harness.run_steps(2);
    harness
}

#[test]
fn the_quick_reactions_one_given() {
    let mut harness = bar();
    harness.snapshot("reaction_bar");
}

#[test]
fn a_press_reacts() {
    let mut harness = bar();
    harness
        .get_all_by_role_and_label(Role::Button, "thumbs up")
        .next()
        .unwrap()
        .click();
    harness.run_steps(2);
    assert_eq!(harness.state().given, ["\u{1F44D}"]);
}

#[test]
fn left_and_right_move_between_the_buttons() {
    let mut harness = bar();
    harness
        .get_all_by_role_and_label(Role::Button, "folded hands")
        .next()
        .unwrap()
        .focus();
    harness.run_steps(2);
    harness.key_press(egui::Key::ArrowRight);
    harness.run_steps(2);
    assert!(harness.get_by_label("More reactions").is_focused());
    // the last stops the row
    harness.key_press(egui::Key::ArrowRight);
    harness.run_steps(2);
    assert!(harness.get_by_label("More reactions").is_focused());
    harness.key_press(egui::Key::ArrowLeft);
    harness.run_steps(2);
    assert!(
        harness
            .get_all_by_role_and_label(Role::Button, "folded hands")
            .next()
            .unwrap()
            .is_focused()
    );
}

#[test]
fn more_opens_the_full_list_and_a_pick_reacts() {
    let mut harness = bar();
    harness.get_by_label("More reactions").click();
    harness.run_steps(3);
    harness.snapshot("reaction_bar_more");
    harness.get_by_role(Role::TextInput).type_text("rocket");
    harness.run_steps(2);
    harness.get_by_role_and_label(Role::Button, "rocket").click();
    harness.run_steps(2);
    assert_eq!(harness.state().given, ["\u{1F680}"]);
    assert!(harness.query_by_role(Role::TextInput).is_none(), "the list closes");
}
