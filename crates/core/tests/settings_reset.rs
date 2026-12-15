//! Settings' Reset to defaults asks once more, a ConfirmDialog over the dialog, before it resets;
//! a search narrows the column to the sections with a match; on a phone the dialog can open on the
//! shown section.

use egui::accesskit::Role;
use egui::vec2;
use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{
    Appearance, Icon, PhoneStart, ResetScope, SettingsDialog, SettingsSection, Switch, install, setting_row,
};

#[derive(Default)]
struct Settings {
    notify: bool,
    paused: bool,
    resets: usize,
    search: String,
}

fn sections() -> Vec<SettingsSection> {
    vec![
        SettingsSection::new("notifications", "Notifications", Icon::Bell),
        SettingsSection::new("runs", "Runs", Icon::Play),
    ]
}

fn settings(size: [f32; 2], start: PhoneStart, scope: ResetScope, search: &str) -> Harness<'static, Settings> {
    let appearance = Appearance::default();
    let mut harness = Harness::builder().with_size(vec2(size[0], size[1])).build_ui_state(
        move |ui, state: &mut Settings| {
            install(ui.ctx(), &appearance);
            let sections = sections();
            let mut active = String::from("notifications");
            let Settings {
                notify, paused, search, ..
            } = state;
            let outcome = SettingsDialog::new("settings", &sections, &mut active)
                .phone_start(start)
                .reset_scope(scope)
                .search(search)
                .show(ui.ctx(), |section, ui| match section {
                    "notifications" => setting_row(ui, "Failed runs", "Tell ada when a run fails.", |ui| {
                        ui.add(Switch::new(notify, "Failed runs"));
                    }),
                    _ => setting_row(ui, "Pause every schedule", "No job starts on its own.", |ui| {
                        ui.add(Switch::new(paused, "Pause every schedule"));
                    }),
                });
            if outcome.reset {
                state.resets += 1;
            }
        },
        Settings {
            search: search.into(),
            ..Default::default()
        },
    );
    harness.run_steps(3);
    harness
}

#[test]
fn reset_to_defaults_asks_before_it_resets() {
    let mut harness = settings([1040.0, 800.0], PhoneStart::List, ResetScope::Section, "");
    harness.get_by_role_and_label(Role::Button, "Reset to defaults").click();
    harness.run_steps(3);
    assert_eq!(harness.state().resets, 0, "the press asks first");
    harness.get_by_label("Reset Notifications to its defaults?");
    harness.snapshot("settings_reset_question");
    harness.get_by_role_and_label(Role::Button, "Reset").click();
    harness.run_steps(3);
    assert_eq!(harness.state().resets, 1, "Reset answers the question");
    assert!(harness.query_by_label("Reset Notifications to its defaults?").is_none());
}

#[test]
fn reset_with_scope_all_asks_about_every_setting() {
    let mut harness = settings([1040.0, 800.0], PhoneStart::List, ResetScope::All, "");
    harness.get_by_role_and_label(Role::Button, "Reset to defaults").click();
    harness.run_steps(3);
    harness.get_by_label("Reset every setting to its default?");
    harness.get_by_role_and_label(Role::Button, "Cancel").click();
    harness.run_steps(3);
    assert_eq!(harness.state().resets, 0, "Cancel leaves every setting");
    assert!(harness.query_by_label("Reset every setting to its default?").is_none());
}

#[test]
fn a_search_keeps_the_sections_with_a_match() {
    let harness = settings([1040.0, 800.0], PhoneStart::List, ResetScope::Section, "pause");
    assert!(harness.query_by_label("Notifications").is_none(), "no match, no entry");
    assert!(
        harness.query_all_by_label("Runs").next().is_some(),
        "the match's section stays"
    );
    assert!(harness.query_all_by_label("Pause every schedule").next().is_some());
}

#[test]
fn on_a_phone_it_can_open_on_the_shown_section() {
    let mut harness = settings([390.0, 844.0], PhoneStart::Section, ResetScope::Section, "");
    harness.get_by_role_and_label(Role::Button, "Back");
    assert!(
        harness.query_all_by_label("Failed runs").next().is_some(),
        "the section's rows"
    );
    harness.snapshot("settings_phone_section");
}
