//! The message composer, as the web's `MessageComposer`: a toolbar press wraps the selection in
//! markdown, the code block menu fences it, Enter sends and Shift+Enter does not, and a person
//! suggested at an `@` goes in as `@handle`.

use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::mentions::MentionPerson;
use sokkel_egui::{MessageComposer, MessageComposerResponse, install};

struct Held {
    text: String,
    sent: bool,
    people: Vec<MentionPerson>,
}

fn composer(text: &str, mentions: bool) -> Harness<'static, Held> {
    let mut harness = Harness::builder().with_size([640.0, 480.0]).build_ui_state(
        move |ui, held: &mut Held| {
            install(ui.ctx(), &Default::default());
            ui.add_space(200.0);
            let people = held.people.clone();
            let mut composer = MessageComposer::new("composer", &mut held.text);
            if mentions {
                composer = composer.mentions(&people);
            }
            let out: MessageComposerResponse = composer.show(ui);
            if out.send {
                held.sent = true;
            }
        },
        Held {
            text: text.into(),
            sent: false,
            people: vec![
                MentionPerson::new("ada", "Ada Berg"),
                MentionPerson::new("linus", "Linus Dahl"),
            ],
        },
    );
    harness.run_steps(3);
    harness
}

#[test]
fn bold_wraps_the_text_when_nothing_is_selected_at_the_end() {
    let mut harness = composer("rerun it", false);
    harness.get_by_label("Message").click();
    harness.run_steps(2);
    harness.get_by_label("Bold").click();
    harness.run_steps(3);
    assert_eq!(harness.state().text, "rerun it****");
}

#[test]
fn enter_sends_and_shift_enter_breaks_the_line() {
    let mut harness = composer("rerun it", false);
    harness.get_by_label("Message").click();
    harness.run_steps(2);
    harness.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::Enter);
    harness.run_steps(2);
    assert!(!harness.state().sent);
    harness.key_press(egui::Key::Enter);
    harness.run_steps(2);
    assert!(harness.state().sent);
}

#[test]
fn an_empty_draft_does_not_send() {
    let mut harness = composer("", false);
    harness.get_by_label("Message").click();
    harness.run_steps(2);
    harness.key_press(egui::Key::Enter);
    harness.run_steps(2);
    assert!(!harness.state().sent);
}

#[test]
fn a_person_typed_after_an_at_goes_in_as_a_handle() {
    let mut harness = composer("Thanks ", true);
    harness.get_by_label("Message").click();
    harness.run_steps(2);
    harness.get_by_label("Message").type_text("@li");
    harness.run_steps(3);
    harness.get_by_label("Linus Dahl").click();
    harness.run_steps(3);
    assert_eq!(harness.state().text, "Thanks @linus ");
    // Enter picked no one now, so it sends
    harness.key_press(egui::Key::Enter);
    harness.run_steps(2);
    assert!(harness.state().sent);
}

#[test]
fn the_code_block_menu_fences_the_text_in_the_language_chosen() {
    let mut harness = composer("rows", false);
    harness.get_by_label("Message").click();
    harness.run_steps(2);
    harness.get_by_label("Code block").click();
    harness.run_steps(3);
    harness.get_by_label("JSON").click();
    harness.run_steps(3);
    assert_eq!(harness.state().text, "rows\n```json\n\n```");
}

#[test]
fn the_assistant_composer_breaks_the_line_on_shift_enter_too() {
    let mut harness = Harness::builder().with_size([640.0, 320.0]).build_ui_state(
        |ui, held: &mut (String, bool)| {
            install(ui.ctx(), &Default::default());
            let out = sokkel_egui::Composer::new("assistant", &mut held.0).show(ui, |_| {});
            if out.send {
                held.1 = true;
            }
        },
        ("Why did it fail".to_owned(), false),
    );
    harness.run_steps(3);
    harness.get_by_label("Ask anything").click();
    harness.run_steps(2);
    harness.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::Enter);
    harness.run_steps(2);
    assert!(!harness.state().1);
    harness.key_press(egui::Key::Enter);
    harness.run_steps(2);
    assert!(harness.state().1);
}
