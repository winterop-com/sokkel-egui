//! Mentions in markdown: a mention that opens is a button answering its person's id; without
//! opening it is no button; an @ naming no one, or one in code, is no mention.

use egui::accesskit::Role;
use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::mentions::MentionPerson;
use sokkel_egui::{Appearance, Markdown, install};

fn text(opens: bool) -> Harness<'static, Option<String>> {
    let appearance = Appearance::default();
    let mut harness = Harness::builder().with_size([480.0, 120.0]).build_ui_state(
        move |ui, opened: &mut Option<String>| {
            install(ui.ctx(), &appearance);
            let people = [
                MentionPerson::new("ada", "Ada Berg"),
                MentionPerson::new("linus", "Linus Dahl"),
            ];
            let shown = Markdown::new("Ask @linus, not `@ada` or @nobody.")
                .mentions(&people, Some("ada"))
                .mention_opens(opens)
                .show(ui);
            if let Some(id) = shown.mention {
                *opened = Some(id);
            }
        },
        None,
    );
    harness.run_steps(3);
    harness
}

#[test]
fn a_mention_that_opens_answers_its_person() {
    let mut harness = text(true);
    harness.get_by_role_and_label(Role::Button, "@linus").click();
    harness.run_steps(2);
    assert_eq!(harness.state().as_deref(), Some("linus"));
    // in code, and naming no one, no mention
    assert!(harness.query_by_label("@ada").is_none());
    assert!(harness.query_by_label("@nobody").is_none());
}

#[test]
fn a_mention_that_does_not_open_is_no_button() {
    let harness = text(false);
    assert!(harness.query_by_role_and_label(Role::Button, "@linus").is_none());
    assert!(harness.query_by_label("@linus").is_some());
}
