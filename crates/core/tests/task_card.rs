//! The task card: an article under its title, the head's pieces 8 apart with the elapsed time at
//! its end, the line read from one end to the other, Tab reaching each action and Enter running
//! it, a confirm that asks first and keeps the task on Keep, an action with a reason that does not
//! run, the clock's format, the words, and track glyphs at the line's ends as decoration.

use egui::Key;
use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use sokkel_egui::{
    DescriptionList, Icon, TaskAction, TaskActionConfirm, TaskCard, TaskCardWords, TaskEnd, TaskState,
    TrackAffiliation, TrackGlyph, TrackKind, format_elapsed, install,
};

const NOW: i64 = 1_795_185_000_000;
const MINUTE: i64 = 60_000;

/// What the harness holds: every action run, by its index.
type Ran = Vec<usize>;

fn harness(words: TaskCardWords, reason: Option<&'static str>) -> Harness<'static, Ran> {
    let mut harness = Harness::builder().with_size([480.0, 600.0]).build_ui_state(
        move |ui, ran: &mut Ran| {
            install(ui.ctx(), &Default::default());
            let mut edit = TaskAction::new("Edit").icon(Icon::Pencil);
            if let Some(reason) = reason {
                edit = edit.reason(reason);
            }
            let shown = TaskCard::new("task", "Follow", TaskState::Executing)
                .code("task-41")
                .started_at(NOW - 18 * MINUTE)
                .now(NOW)
                .from(TaskEnd::new("Patrol 7").glyph(Icon::Ship, None))
                .to(TaskEnd::new("Contact 14").glyph(Icon::Ship, None))
                .facts(DescriptionList::new().text("Priority", "High").text("Set by", "ada"))
                .actions([
                    edit,
                    TaskAction::new("Complete").icon(Icon::Check).primary(true),
                    TaskAction::new("Cancel").icon(Icon::X).destructive(true).confirm(
                        TaskActionConfirm::new("Cancel Follow task-41?").detail("The task stops and is marked failed."),
                    ),
                ])
                .words(words.clone())
                .show(ui);
            if let Some(i) = shown.chosen {
                ran.push(i);
            }
        },
        Vec::new(),
    );
    harness.run_steps(3);
    harness
}

fn tab_to(harness: &mut Harness<'static, Ran>, times: usize) {
    for _ in 0..times {
        harness.key_press(Key::Tab);
        harness.run_steps(1);
    }
}

#[test]
fn the_card_is_an_article_with_its_head_on_one_line() {
    let harness = harness(TaskCardWords::default(), None);
    let card = harness.get_by_role_and_label(Role::Article, "Follow").rect();
    let title = harness.get_by_role_and_label(Role::Heading, "Follow").rect();
    let code = harness.get_by_role_and_label(Role::Label, "task-41").rect();
    let chip = harness.get_by_label("executing").rect();
    let elapsed = harness.get_by_role_and_label(Role::Label, "Elapsed 18:00").rect();
    assert!(
        (title.left() - card.left() - 13.0).abs() < 0.5,
        "padded 12 inside the edge"
    );
    assert!(
        (code.left() - title.right() - 8.0).abs() < 0.5,
        "the id 8 after the title"
    );
    assert!(
        (chip.left() - code.right() - 8.0).abs() < 0.5,
        "the chip 8 after the id"
    );
    assert!(
        (card.right() - 13.0 - elapsed.right()).abs() < 0.5,
        "the elapsed time at the head's end"
    );
    for piece in [code, chip, elapsed] {
        assert!((piece.center().y - title.center().y).abs() < 1.0, "one line");
    }
    let line = harness
        .get_by_role_and_label(Role::Label, "Patrol 7 to Contact 14")
        .rect();
    assert!(
        (line.top() - title.bottom().max(chip.bottom()) - 8.0).abs() < 1.0,
        "the line 8 under the head"
    );
    let edit = harness.get_by_role_and_label(Role::Button, "Edit").rect();
    let complete = harness.get_by_role_and_label(Role::Button, "Complete").rect();
    assert!((complete.left() - edit.right() - 8.0).abs() < 0.5, "actions 8 apart");
    // the facts' row between the line and the actions: 8 under the line, then 8 and 4 more
    assert!(edit.top() - line.bottom() > 8.0 + 12.0 + 4.0, "the facts between them");
    assert!(
        (card.bottom() - 13.0 - edit.bottom()).abs() < 0.5,
        "the actions at the foot"
    );
}

#[test]
fn tab_reaches_each_action_and_enter_runs_it() {
    let mut harness = harness(TaskCardWords::default(), None);
    tab_to(&mut harness, 1);
    assert!(
        harness
            .get_by_role_and_label(Role::Button, "Edit")
            .accesskit_node()
            .is_focused()
    );
    harness.key_press(Key::Enter);
    harness.run_steps(2);
    assert_eq!(harness.state(), &vec![0]);
    tab_to(&mut harness, 1);
    assert!(
        harness
            .get_by_role_and_label(Role::Button, "Complete")
            .accesskit_node()
            .is_focused()
    );
    harness.key_press(Key::Space);
    harness.run_steps(2);
    assert_eq!(harness.state(), &vec![0, 1]);
}

#[test]
fn a_destructive_action_asks_first_and_keep_keeps_the_task() {
    let mut harness = harness(TaskCardWords::default(), None);
    harness.get_by_role_and_label(Role::Button, "Cancel").click();
    harness.run_steps(3);
    assert!(harness.state().is_empty(), "it asks before it runs");
    assert!(harness.query_by_label("Cancel Follow task-41?").is_some());
    assert!(harness.query_by_label("The task stops and is marked failed.").is_some());
    harness.get_by_role_and_label(Role::Button, "Keep").click();
    harness.run_steps(3);
    assert!(harness.state().is_empty(), "Keep runs nothing");
    assert!(
        harness.query_by_label("Cancel Follow task-41?").is_none(),
        "and closes the question"
    );

    harness.get_by_role_and_label(Role::Button, "Cancel").click();
    harness.run_steps(3);
    // the card's Cancel and the dialog's answer, which says the action's label
    harness
        .get_all_by_role_and_label(Role::Button, "Cancel")
        .last()
        .expect("the answer")
        .click();
    harness.run_steps(3);
    assert_eq!(harness.state(), &vec![2], "the answer runs it");
}

#[test]
fn an_action_with_a_reason_stays_and_does_not_run() {
    let mut harness = harness(TaskCardWords::default(), Some("Only the one who set it can edit it"));
    let edit = harness.get_by_role_and_label(Role::Button, "Edit");
    assert!(edit.accesskit_node().is_disabled());
    edit.click();
    harness.run_steps(2);
    assert!(harness.state().is_empty());
}

#[test]
fn the_elapsed_time_reads_as_a_clock() {
    assert_eq!(format_elapsed(4 * MINUTE + 7_000), "4:07");
    assert_eq!(format_elapsed(64 * MINUTE + 7_000), "1:04:07");
    assert_eq!(format_elapsed(-5_000), "0:00");
}

#[test]
fn the_words_are_the_apps_to_give() {
    let norsk = TaskCardWords {
        executing: "pågår".into(),
        elapsed: "Tid brukt".into(),
        to: "mot".into(),
        keep: "Behold".into(),
        ..Default::default()
    };
    let mut harness = harness(norsk, None);
    assert!(harness.query_by_label("pågår").is_some());
    assert!(harness.query_by_label("Tid brukt 18:00").is_some());
    assert!(harness.query_by_label("Patrol 7 mot Contact 14").is_some());
    harness.get_by_role_and_label(Role::Button, "Cancel").click();
    harness.run_steps(3);
    assert!(harness.query_by_role_and_label(Role::Button, "Behold").is_some());
    let words = TaskCardWords::default();
    assert_eq!(
        TaskState::ALL.map(|state| words.state(state).to_owned()),
        ["pending", "executing", "paused", "done", "failed"]
    );
}

#[test]
fn track_glyphs_at_the_ends_are_decoration_beside_the_names() {
    let mut harness = Harness::builder().with_size([480.0, 200.0]).build_ui(|ui| {
        install(ui.ctx(), &Default::default());
        TaskCard::new("task", "Follow", TaskState::Pending)
            .from(
                TaskEnd::new("Patrol 7").track(
                    TrackGlyph::new(TrackKind::Vessel)
                        .affiliation(TrackAffiliation::Friend)
                        .heading(20.0)
                        .named(),
                ),
            )
            .to(TaskEnd::new("Contact 14").track(
                TrackGlyph::new(TrackKind::Vessel)
                    .affiliation(TrackAffiliation::Hostile)
                    .heading(110.0),
            ))
            .show(ui);
    });
    harness.run_steps(3);
    assert!(
        harness
            .query_by_role_and_label(Role::Label, "Patrol 7 to Contact 14")
            .is_some()
    );
    assert!(
        harness.query_all_by_role(Role::Image).next().is_none(),
        "the line's names say what the glyphs show"
    );
}

#[test]
fn a_screen_reader_reaches_the_facts_as_a_description_list() {
    let harness = harness(TaskCardWords::default(), None);
    let list = harness.get_by_role(Role::DescriptionList);
    let said: Vec<(Role, String)> = list
        .children()
        .map(|node| {
            (
                node.accesskit_node().role(),
                node.accesskit_node().label().unwrap_or_default(),
            )
        })
        .collect();
    assert_eq!(
        said,
        [
            (Role::Term, "Priority".to_owned()),
            (Role::Definition, "High".to_owned()),
            (Role::Term, "Set by".to_owned()),
            (Role::Definition, "ada".to_owned()),
        ]
    );
}
