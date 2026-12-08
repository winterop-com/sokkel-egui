//! The board item panel: its head and only the sections given; the checklist's heading counts the
//! steps done, its bar is named and says its share; a press on a step's row ticks it with no focus
//! ring after, Tab reaches each box and Space or Enter ticks it; without on_checklist_change the
//! steps are read only and out of the keyboard's reach.

use egui::Key;
use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use sokkel_egui::{
    BoardChecklist, BoardChecklistWords, BoardItemPanel, ChecklistStep, DescriptionList, Icon, TimelineEvent, install,
};

struct Book {
    steps: Vec<ChecklistStep>,
    editable: bool,
    full: bool,
}

fn steps() -> Vec<ChecklistStep> {
    vec![
        ChecklistStep::new("Reproduce with the November 1 feed", true),
        ChecklistStep::new("Guard transform against an empty feed", true),
        ChecklistStep::new("Add a validate rule for zero rows", false),
        ChecklistStep::new("Run nightly-export by hand", false),
    ]
}

fn harness(editable: bool, full: bool) -> Harness<'static, Book> {
    let mut harness = Harness::builder().with_size([384.0, 900.0]).build_ui_state(
        |ui, book: &mut Book| {
            install(ui.ctx(), &sokkel_egui::Appearance::default());
            let mut panel = BoardItemPanel::new("nightly-export fails when the orders feed is empty")
                .code("HRB-142")
                .state("In progress", Some(Icon::CircleDot))
                .checklist(book.steps.clone())
                .on_checklist_change(book.editable);
            if book.full {
                panel = panel
                    .description("With no orders in a day's feed, transform divides by zero.")
                    .fields(DescriptionList::new().code("Project", "harbor").text("Assignee", "ada"))
                    .activity([TimelineEvent {
                        title: "margaret opened it".into(),
                        at: "Oct 28".into(),
                        ..Default::default()
                    }]);
            }
            if let Some(change) = panel.show(ui).checklist_change {
                book.steps[change.index].done = change.done;
            }
        },
        Book {
            steps: steps(),
            editable,
            full,
        },
    );
    harness.run_steps(3);
    harness
}

#[test]
fn only_the_sections_given_are_drawn() {
    let harness = harness(true, false);
    harness.get_by_label("HRB-142");
    harness.get_by_label("nightly-export fails when the orders feed is empty");
    harness.get_by_label("In progress");
    harness.get_by_label("CHECKLIST 2/4");
    for heading in ["DESCRIPTION", "FIELDS", "ACTIVITY"] {
        assert!(harness.query_by_label(heading).is_none(), "{heading} is not given");
    }
    let harness = self::harness(true, true);
    for heading in ["DESCRIPTION", "FIELDS", "CHECKLIST 2/4", "ACTIVITY"] {
        harness.get_by_label(heading);
    }
}

#[test]
fn the_bar_is_named_and_says_its_share() {
    let harness = harness(true, false);
    let bar = harness.get_by_label("Checklist done");
    assert_eq!(bar.accesskit_node().role(), Role::ProgressIndicator);
    assert_eq!(bar.accesskit_node().numeric_value(), Some(50.0));
    assert_eq!(bar.accesskit_node().value().as_deref(), Some("50%"));
}

#[test]
fn a_press_on_a_step_ticks_it_without_a_focus_ring() {
    let mut harness = harness(true, false);
    let step = harness.get_by_label("Add a validate rule for zero rows");
    assert_eq!(step.accesskit_node().role(), Role::CheckBox);
    step.click();
    harness.run();
    assert!(harness.state().steps[2].done);
    harness.get_by_label("CHECKLIST 3/4");
    assert!(harness.ctx.memory(|m| m.focused()).is_none(), "a press gives no focus");
    // pressed again it unticks
    harness.get_by_label("Add a validate rule for zero rows").click();
    harness.run();
    assert!(!harness.state().steps[2].done);
}

#[test]
fn tab_reaches_each_box_and_space_or_enter_ticks_it() {
    let mut harness = harness(true, false);
    harness.key_press(Key::Tab);
    harness.run();
    assert!(harness.get_by_label("Reproduce with the November 1 feed").is_focused());
    harness.key_press(Key::Tab);
    harness.key_press(Key::Tab);
    harness.run();
    assert!(harness.get_by_label("Add a validate rule for zero rows").is_focused());
    harness.key_press(Key::Space);
    harness.run();
    assert!(harness.state().steps[2].done);
    harness.snapshot("board_item_panel_focus");
    harness.key_press(Key::Enter);
    harness.run();
    assert!(!harness.state().steps[2].done);
}

#[test]
fn without_on_checklist_change_the_steps_are_read_only() {
    let mut harness = harness(false, false);
    harness.get_by_label("Add a validate rule for zero rows").click();
    harness.run();
    assert!(!harness.state().steps[2].done);
    harness.key_press(Key::Tab);
    harness.run();
    assert!(harness.ctx.memory(|m| m.focused()).is_none(), "no key reaches a step");
}

#[test]
fn the_checklist_alone_says_its_own_words() {
    let mut harness = Harness::builder().with_size([320.0, 300.0]).build_ui(|ui| {
        install(ui.ctx(), &sokkel_egui::Appearance::default());
        let words = BoardChecklistWords {
            title: std::sync::Arc::new(|done, total| format!("Steps {done} of {total}")),
            progress: "Steps done".into(),
        };
        let many = (0..1200).map(|at| ChecklistStep::new(format!("Step {at}"), true));
        BoardChecklist::new(many.take(2)).words(words).show(ui);
        BoardChecklist::new((0..1200).map(|at| ChecklistStep::new(format!("Row {at}"), true))).show(ui);
    });
    harness.run_steps(3);
    harness.get_by_label("STEPS 2 OF 2");
    harness.get_by_label("Steps done");
    harness.get_by_label("CHECKLIST 1,200/1,200");
}
