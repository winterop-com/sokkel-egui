//! A dialog shell's verbs: more than one action, answered by their place, and a busy confirm that
//! holds the dialog until its wait runs out, when Cancel says Stop waiting.

use egui::vec2;
use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{Appearance, DialogShell, ShellAnswer, install};

#[derive(Default)]
struct Asked {
    busy: bool,
    answers: Vec<ShellAnswer>,
}

fn shell(busy: bool) -> Harness<'static, Asked> {
    let appearance = Appearance::default();
    let mut harness = Harness::builder().with_size(vec2(800.0, 600.0)).build_ui_state(
        move |ui, state: &mut Asked| {
            install(ui.ctx(), &appearance);
            let busy = state.busy.then(|| "Publishing".to_owned());
            if let Some(answer) = DialogShell::new("publish", "Publish nightly-export", "Publish")
                .action("Save as draft")
                .action("Save and run")
                .busy(busy)
                .busy_release(3000.0)
                .answer(ui.ctx(), |_| {})
            {
                state.answers.push(answer);
            }
        },
        Asked {
            busy,
            ..Default::default()
        },
    );
    harness.run_steps(3);
    harness
}

#[test]
fn each_action_is_answered_by_its_place() {
    let mut harness = shell(false);
    harness.get_by_label("Save and run").click();
    harness.run_steps(2);
    harness.get_by_label("Save as draft").click();
    harness.run_steps(2);
    assert_eq!(
        harness.state().answers,
        vec![ShellAnswer::Action(1), ShellAnswer::Action(0)]
    );
}

#[test]
fn a_busy_confirm_holds_the_dialog_until_its_wait_runs_out() {
    let mut harness = shell(true);
    harness.get_by_label("Publishing");
    harness.key_press(egui::Key::Escape);
    harness.run_steps(2);
    assert!(harness.state().answers.is_empty(), "held while busy");
    // past the wait (a step is a quarter second), Cancel says Stop waiting and lets it go
    assert!(harness.query_by_label("Stop waiting").is_none());
    for _ in 0..10 {
        harness.step();
    }
    harness.get_by_label("Stop waiting").click();
    harness.run_steps(2);
    assert_eq!(harness.state().answers, vec![ShellAnswer::StopWaiting]);
}
