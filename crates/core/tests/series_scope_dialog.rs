//! The series scope dialog: its title naming the event, the scopes offered with the first chosen,
//! the arrows choosing, Save or Delete answering with the scope, Enter confirming a change but never
//! a delete, Cancel and Escape making no change, every opening starting over, and a box on a phone.

use egui::Key;
use egui::accesskit::{Role, Toggled};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use sokkel_egui::{SeriesAction, SeriesScope, SeriesScopeAnswer, SeriesScopeDialog, install};

struct Ask {
    open: bool,
    action: SeriesAction,
    scopes: Vec<SeriesScope>,
    default_scope: Option<SeriesScope>,
    answers: Vec<SeriesScopeAnswer>,
}

fn ask(action: SeriesAction) -> Ask {
    Ask {
        open: true,
        action,
        scopes: SeriesScope::ALL.to_vec(),
        default_scope: None,
        answers: Vec::new(),
    }
}

fn harness_sized(state: Ask, size: [f32; 2]) -> Harness<'static, Ask> {
    let mut harness = Harness::builder().with_size(size).build_ui_state(
        |ui, ask: &mut Ask| {
            install(ui.ctx(), &sokkel_egui::Appearance::default());
            if !ask.open {
                return;
            }
            let mut dialog = SeriesScopeDialog::new("series", ask.action, "Planning").scopes(ask.scopes.clone());
            if let Some(scope) = ask.default_scope {
                dialog = dialog.default_scope(scope);
            }
            if let Some(answer) = dialog.show(ui.ctx()) {
                ask.answers.push(answer);
                ask.open = false;
            }
        },
        state,
    );
    harness.run_steps(3);
    harness
}

fn harness(state: Ask) -> Harness<'static, Ask> {
    harness_sized(state, [800.0, 600.0])
}

fn checked(harness: &Harness<'_, Ask>) -> Vec<String> {
    harness
        .query_all_by_role(Role::RadioButton)
        .filter(|radio| radio.accesskit_node().toggled() == Some(Toggled::True))
        .map(|radio| radio.accesskit_node().label().unwrap_or_default())
        .collect()
}

fn radios(harness: &Harness<'_, Ask>) -> Vec<String> {
    harness
        .query_all_by_role(Role::RadioButton)
        .map(|radio| radio.accesskit_node().label().unwrap_or_default())
        .collect()
}

#[test]
fn it_names_the_event_and_chooses_the_first_scope() {
    let harness = harness(ask(SeriesAction::Change));
    harness.get_by_label("Change Planning?");
    // said under the title, and the choices' name
    assert_eq!(
        harness.query_all_by_label("It repeats. Which of its events?").count(),
        2
    );
    assert_eq!(
        radios(&harness),
        ["This event", "This and the following events", "All events"]
    );
    assert_eq!(checked(&harness), ["This event"]);
    harness.get_by_label("Save");
    harness.get_by_label("Cancel");
}

#[test]
fn save_answers_with_the_scope_the_arrows_chose() {
    let mut harness = harness(ask(SeriesAction::Change));
    harness.key_press(Key::ArrowDown);
    harness.run();
    assert_eq!(checked(&harness), ["This and the following events"]);
    harness.key_press(Key::ArrowDown);
    harness.run();
    harness.key_press(Key::ArrowUp);
    harness.run();
    harness.get_by_label("Save").click();
    harness.run();
    assert_eq!(
        harness.state().answers,
        [SeriesScopeAnswer::Choose(SeriesScope::Following)]
    );
}

#[test]
fn a_press_on_a_choice_chooses_it() {
    let mut harness = harness(ask(SeriesAction::Change));
    harness.get_by_label("All events").click();
    harness.run();
    assert_eq!(checked(&harness), ["All events"]);
    assert!(harness.state().answers.is_empty());
}

#[test]
fn enter_on_a_choice_confirms_a_change() {
    let mut state = ask(SeriesAction::Change);
    state.default_scope = Some(SeriesScope::All);
    let mut harness = harness(state);
    assert_eq!(checked(&harness), ["All events"]);
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(harness.state().answers, [SeriesScopeAnswer::Choose(SeriesScope::All)]);
}

#[test]
fn a_delete_takes_a_press_on_delete_never_enter() {
    let mut state = ask(SeriesAction::Delete);
    state.default_scope = Some(SeriesScope::All);
    let mut harness = harness(state);
    harness.get_by_label("Delete Planning?");
    assert!(harness.query_by_label("Save").is_none());
    harness.key_press(Key::Enter);
    harness.run();
    assert!(harness.state().answers.is_empty());
    assert!(harness.state().open);
    harness.get_by_label("Delete").click();
    harness.run();
    assert_eq!(harness.state().answers, [SeriesScopeAnswer::Choose(SeriesScope::All)]);
}

#[test]
fn cancel_and_escape_make_no_change() {
    let mut harness = harness(ask(SeriesAction::Change));
    harness.get_by_label("Cancel").click();
    harness.run();
    assert_eq!(harness.state().answers, [SeriesScopeAnswer::Cancel]);

    let mut harness = harness_sized(ask(SeriesAction::Delete), [800.0, 600.0]);
    harness.key_press(Key::Escape);
    harness.run();
    assert_eq!(harness.state().answers, [SeriesScopeAnswer::Cancel]);
}

#[test]
fn only_the_scopes_offered_and_the_first_when_the_default_is_not() {
    let mut state = ask(SeriesAction::Change);
    state.scopes = vec![SeriesScope::This, SeriesScope::All];
    state.default_scope = Some(SeriesScope::Following);
    let harness = harness(state);
    assert_eq!(radios(&harness), ["This event", "All events"]);
    assert_eq!(checked(&harness), ["This event"]);
}

#[test]
fn every_opening_starts_over() {
    let mut harness = harness(ask(SeriesAction::Change));
    harness.get_by_label("All events").click();
    harness.run();
    harness.get_by_label("Cancel").click();
    harness.run();
    harness.state_mut().open = true;
    harness.run();
    assert_eq!(checked(&harness), ["This event"]);
}

#[test]
fn on_a_phone_it_stays_a_box() {
    let harness = harness_sized(ask(SeriesAction::Change), [390.0, 844.0]);
    let save = harness.get_by_label("Save").rect();
    // a sheet would hold its footer at the window's foot
    assert!(save.bottom() < 600.0, "the footer at {}", save.bottom());
    let title = harness.get_by_label("Change Planning?").rect();
    assert!(title.top() > 100.0, "the title at {}", title.top());
}
