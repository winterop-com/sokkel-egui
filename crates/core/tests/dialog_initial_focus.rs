//! A dialog's initial focus: by default the body's first control takes it, and `initial_focus`
//! gives it to one of the app's own controls instead, in a dialog and in a dialog shell, before
//! the shell's confirm.

use egui::{Id, Rect, Role, Sense, Ui, WidgetInfo, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{Appearance, Button, Dialog, DialogShell, install};

/// The app's own control the dialog is aimed at.
fn aim() -> Id {
    Id::unique("change-the-schedule")
}

/// The body: a button, then the app's own control under its id.
fn body(ui: &mut Ui) {
    ui.add(Button::new("Keep the schedule"));
    let rect = Rect::from_min_size(ui.cursor().min, vec2(160.0, 24.0));
    let hit = ui.interact(rect, aim(), Sense::click());
    hit.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Change the schedule"));
    ui.allocate_rect(rect, Sense::hover());
}

fn dialog(initial: bool) -> Harness<'static> {
    let appearance = Appearance::default();
    let mut harness = Harness::builder().with_size(vec2(800.0, 600.0)).build_ui(move |ui| {
        install(ui.ctx(), &appearance);
        let mut dialog = Dialog::new("schedule", "Schedule nightly-export");
        if initial {
            dialog = dialog.initial_focus(aim());
        }
        dialog.show(ui.ctx(), body, |ui| {
            ui.add(Button::new("Done"));
        });
    });
    harness.run_steps(3);
    harness
}

#[test]
fn the_body_s_first_control_takes_the_focus_by_default() {
    let harness = dialog(false);
    assert!(harness.get_by_label("Keep the schedule").is_focused());
}

#[test]
fn initial_focus_gives_it_to_the_app_s_own_control() {
    let harness = dialog(true);
    assert!(harness.get_by_label("Change the schedule").is_focused());
    assert!(!harness.get_by_label("Keep the schedule").is_focused());
}

#[test]
fn a_shell_s_initial_focus_goes_before_its_confirm() {
    let appearance = Appearance::default();
    let mut harness = Harness::builder().with_size(vec2(800.0, 600.0)).build_ui(move |ui| {
        install(ui.ctx(), &appearance);
        DialogShell::new("schedule-shell", "Schedule nightly-export", "Save")
            .focus_confirm(true)
            .initial_focus(aim())
            .answer(ui.ctx(), body);
    });
    harness.run_steps(3);
    assert!(harness.get_by_label("Change the schedule").is_focused());
    assert!(!harness.get_by_label("Save").is_focused());
}
