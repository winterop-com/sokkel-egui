//! The shell's keys: `?` opens the shortcuts dialog, a sequence such as G then R runs within a
//! second, and the keys stay quiet in a field. Below 768 the panel's tabs stand in a strip at the
//! foot, a tab raising the sheet on it.

use egui::{Event, Key, Rect, pos2, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{
    Appearance, Icon, KeyBinding, Shell, ShellPart, Shortcut, ShortcutGroup, SidePanel, StatusLine, TextField,
    TextRole, TopBar, install, tokens,
};

#[derive(Default)]
struct Held {
    shortcuts: bool,
    ran: Vec<String>,
    heard: Vec<String>,
    field: String,
    panel: bool,
    tab: usize,
}

fn shell(width: f32, strip: bool) -> Harness<'static, Held> {
    let appearance = Appearance::default();
    let mut harness = Harness::builder().with_size(vec2(width, 600.0)).build_ui_state(
        move |ui, held: &mut Held| {
            install(ui.ctx(), &appearance);
            let t = tokens(ui.ctx());
            let bindings = [
                KeyBinding::new("go-runs", "g")
                    .then("r")
                    .label("Go to runs")
                    .group("Navigation"),
                KeyBinding::new("new-run", "n").label("Start a run"),
            ];
            let groups = [ShortcutGroup::new("Runs", [Shortcut::new("next", "Next run", &["J"])])];
            let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(width, 600.0));
            let Held {
                shortcuts,
                ran,
                heard,
                field,
                panel,
                tab,
            } = held;
            Shell::new()
                .rail(false)
                .panel_strip(strip)
                .panel(panel, move |ui| {
                    SidePanel::new("run-panel", &["Details", "Log"], tab)
                        .icons(&[Icon::Info, Icon::ScrollText])
                        .show(ui, |tab, ui| {
                            let words = if tab == 0 {
                                "nightly-export ran at 02:00 UTC"
                            } else {
                                "exported 1,204 rows"
                            };
                            ui.label(TextRole::Body.rich(&t, words).color(t.color("foreground")));
                        });
                })
                .keys(&bindings, ran)
                .shortcuts(shortcuts, &groups)
                .show(ui, rect, |part, ui| match part {
                    ShellPart::Top => {
                        TopBar::new(&["Tidevann", "Runs"]).show(ui, |_| {});
                    }
                    ShellPart::Page => {
                        ui.add(TextField::new("Filter", field).width(240.0));
                    }
                    ShellPart::Foot => {
                        ui.add(StatusLine::new("All changes saved"));
                    }
                    _ => {}
                });
            heard.extend(ran.iter().cloned());
        },
        Held::default(),
    );
    harness.run_steps(4);
    harness
}

#[test]
fn question_mark_opens_the_shortcuts_dialog() {
    let mut harness = shell(1200.0, false);
    harness.event(Event::Text("?".into()));
    harness.run_steps(4);
    assert!(harness.state().shortcuts, "? opens the dialog");
    harness.get_by_label("Keyboard shortcuts");
    harness.get_by_label_contains("Go to runs");
    harness.get_by_label_contains("Show the keyboard shortcuts");
    harness.get_by_label_contains("Next run");
    harness.snapshot("shell_shortcuts");
    harness.key_press(Key::Escape);
    harness.run_steps(4);
    assert!(!harness.state().shortcuts, "Escape closes it");
}

#[test]
fn g_then_r_runs_the_sequence() {
    let mut harness = shell(1200.0, false);
    harness.key_press(Key::G);
    harness.run_steps(2);
    assert!(harness.state().heard.is_empty(), "the first key waits for the second");
    harness.key_press(Key::R);
    harness.run_steps(2);
    assert_eq!(harness.state().heard, ["go-runs"]);
    harness.key_press(Key::N);
    harness.run_steps(2);
    assert_eq!(harness.state().heard, ["go-runs", "new-run"]);
}

#[test]
fn keys_are_quiet_in_a_field() {
    let mut harness = shell(1200.0, false);
    harness.get_by_label("Filter").click();
    harness.run_steps(3);
    harness.key_press(Key::N);
    harness.event(Event::Text("?".into()));
    harness.run_steps(3);
    assert!(harness.state().heard.is_empty(), "nothing heard while typing");
    assert!(!harness.state().shortcuts, "? types in the field");
}

#[test]
fn below_768_the_panel_tabs_stand_in_a_strip() {
    let mut harness = shell(390.0, true);
    harness.run_steps(4);
    assert!(
        harness.query_by_label("Show the panel").is_none(),
        "the strip stands in place of the toggle"
    );
    harness.snapshot("shell_panel_strip");
    harness.get_by_label("Log").click();
    harness.run_steps(6);
    assert!(harness.state().panel, "a tab raises the sheet");
    assert_eq!(harness.state().tab, 1, "on that tab");
    harness.get_by_label("exported 1,204 rows");
    harness.snapshot("shell_panel_strip_open");
    harness.get_by_label("Log").click();
    harness.run_steps(6);
    assert!(!harness.state().panel, "the open tab lowers it");
}
