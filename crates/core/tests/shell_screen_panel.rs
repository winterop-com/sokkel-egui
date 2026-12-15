//! A screen hands the shell its side panel with `ShellPanel`: drawn in place of the app's own
//! panel while the screen shows it, its toggle named by the screen's words, open as the screen
//! holds it; a column from 1024 and a sheet below it that Escape closes. Outside a shell it draws
//! nothing.

use egui::{Rect, pos2, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{Shell, ShellPanel, ShellPanelWords, ShellPart, TextRole, install, tokens};

struct Held {
    /// Whether the screen hands over its panel.
    screen: bool,
    /// Whether the screen holds its panel open; `None` leaves it to the shell.
    open: Option<bool>,
    app_open: bool,
    changes: usize,
}

fn shell(width: f32, open: Option<bool>) -> Harness<'static, Held> {
    let mut harness = Harness::builder().with_size(vec2(width, 480.0)).build_ui_state(
        move |ui, held: &mut Held| {
            install(ui.ctx(), &Default::default());
            let t = tokens(ui.ctx());
            let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(width, 480.0));
            let Held {
                screen,
                open,
                app_open,
                changes,
            } = held;
            let words = |ui: &mut egui::Ui, text: &str| {
                ui.label(TextRole::Body.rich(&t, text).color(t.color("foreground")));
            };
            Shell::new()
                .panel(app_open, move |ui| words(ui, "the app's own panel"))
                .show(ui, rect, |part, ui| {
                    if part != ShellPart::Page || !*screen {
                        return;
                    }
                    let panel = ShellPanel::new("run-panel").words(ShellPanelWords {
                        show: "Show the run".into(),
                        hide: "Hide the run".into(),
                    });
                    let panel = match open {
                        Some(open) => panel.open(open),
                        None => panel,
                    };
                    let said = panel.show(ui, |ui| words(ui, "run_4820 failed"));
                    if said.changed {
                        *changes += 1;
                    }
                });
        },
        Held {
            screen: true,
            open,
            app_open: true,
            changes: 0,
        },
    );
    harness.run_steps(4);
    harness
}

#[test]
fn a_screen_panel_stands_in_place_of_the_apps_and_answers_its_toggle() {
    let mut harness = shell(1200.0, Some(true));
    harness.get_by_label("run_4820 failed");
    assert!(harness.query_by_label("the app's own panel").is_none());
    harness.get_by_label("Hide the run").click();
    harness.run_steps(3);
    assert_eq!(
        harness.state().open,
        Some(false),
        "the toggle closes the screen's panel"
    );
    assert!(harness.state().app_open, "the app's own panel is left as it was");
    assert!(harness.query_by_label("run_4820 failed").is_none());
    harness.get_by_label("Show the run").click();
    harness.run_steps(3);
    assert_eq!(harness.state().open, Some(true));
    harness.get_by_label("run_4820 failed");
    assert!(harness.state().changes >= 2, "the screen heard both presses");
}

#[test]
fn the_apps_panel_is_back_once_no_screen_hands_one_over() {
    let mut harness = shell(1200.0, Some(true));
    harness.state_mut().screen = false;
    harness.run_steps(3);
    harness.get_by_label("the app's own panel");
    assert!(harness.query_by_label("run_4820 failed").is_none());
    assert!(harness.query_by_label("Hide the panel").is_some());
}

#[test]
fn below_1024_it_is_a_sheet_that_escape_closes() {
    let mut harness = shell(900.0, Some(true));
    harness.get_by_label("run_4820 failed");
    harness.key_press(egui::Key::Escape);
    harness.run_steps(3);
    assert_eq!(harness.state().open, Some(false), "Escape closes the sheet");
}

#[test]
fn the_shell_holds_it_open_from_1024_when_the_screen_does_not() {
    let harness = shell(1200.0, None);
    harness.get_by_label("run_4820 failed");
    let harness = shell(900.0, None);
    assert!(
        harness.query_by_label("run_4820 failed").is_none(),
        "closed on a narrow window"
    );
    harness.get_by_label("Show the run");
}

#[test]
fn outside_a_shell_it_draws_nothing() {
    let harness = Harness::new_ui(|ui| {
        install(ui.ctx(), &Default::default());
        let said = ShellPanel::new("loose").default_open(true).show(ui, |ui| {
            ui.label("loose panel");
        });
        assert!(!said.shown);
    });
    assert!(harness.query_by_label("loose panel").is_none());
}
