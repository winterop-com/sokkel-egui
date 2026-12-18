//! The options every field takes from sokkel-ui's `Field`: a shut field is one stop named by its
//! label, a read-only text field is focused and never changed, an issue's action is answered, a
//! secret field's stops come input, reveal, Cancel, and a select is used from the keyboard.

use egui::Key;
use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use sokkel_egui::{FieldIssue, SecretField, Select, TextField, TextLink, install};

#[test]
fn a_shut_field_is_one_stop_named_by_its_label() {
    let mut harness = Harness::new_ui_state(
        |ui, value: &mut String| {
            install(ui.ctx(), &Default::default());
            ui.add(TextField::new("Project", value).reason(Some("Only an admin may move a job.")));
        },
        "juniper".to_owned(),
    );
    harness.run_steps(2);
    harness.key_press(Key::Tab);
    harness.run_steps(1);
    let stop = harness.get_by_role_and_label(Role::Group, "Project");
    assert!(
        stop.accesskit_node().is_focused(),
        "the shut field takes the focus as one stop"
    );
    harness.get_by_role_and_label(Role::Group, "Project").type_text("x");
    harness.run();
    assert_eq!(harness.state(), "juniper", "nothing is typed into a shut field");
}

#[test]
fn a_read_only_text_field_is_focused_and_never_changed() {
    let mut harness = Harness::new_ui_state(
        |ui, value: &mut String| {
            install(ui.ctx(), &Default::default());
            ui.add(TextField::new("Export path", value).read_only(true));
        },
        "s3://tidevann/exports".to_owned(),
    );
    harness.run_steps(2);
    harness.key_press(Key::Tab);
    harness.run_steps(1);
    assert!(harness.get_by_role(Role::TextInput).accesskit_node().is_focused());
    harness.get_by_role(Role::TextInput).type_text("x");
    harness.run();
    assert_eq!(harness.state(), "s3://tidevann/exports");
}

#[test]
fn an_issues_action_is_answered() {
    let mut harness = Harness::new_ui_state(
        |ui, pressed: &mut Option<(usize, usize)>| {
            install(ui.ctx(), &Default::default());
            let mut owner = "ada lovelace".to_owned();
            let said = TextField::new("Owner", &mut owner)
                .issues([FieldIssue::warning("No person goes by that handle.").action("Use ada")])
                .issues_below(true)
                .show(ui);
            if said.action.is_some() {
                *pressed = said.action;
            }
        },
        None,
    );
    harness.run_steps(2);
    harness.get_by_role_and_label(Role::Button, "Use ada").click();
    harness.run();
    assert_eq!(*harness.state(), Some((0, 0)));
}

#[test]
fn a_secret_fields_stops_come_input_reveal_cancel() {
    let mut harness = Harness::new_ui_state(
        |ui, value: &mut String| {
            install(ui.ctx(), &Default::default());
            ui.add(
                SecretField::new("signing", "Signing key", value)
                    .sealed(true)
                    .default_replacing(true),
            );
        },
        String::new(),
    );
    harness.run_steps(2);
    harness.key_press(Key::Tab);
    harness.run_steps(1);
    assert!(harness.get_by_role(Role::PasswordInput).accesskit_node().is_focused());
    harness.key_press(Key::Tab);
    harness.run_steps(1);
    assert!(
        harness
            .get_by_role_and_label(Role::Button, "Show")
            .accesskit_node()
            .is_focused()
    );
    harness.key_press(Key::Tab);
    harness.run_steps(1);
    assert!(
        harness
            .get_by_role_and_label(Role::Button, "Cancel")
            .accesskit_node()
            .is_focused()
    );
}

#[test]
fn a_select_is_used_from_the_keyboard() {
    let mut harness = Harness::new_ui_state(
        |ui, chosen: &mut usize| {
            install(ui.ctx(), &Default::default());
            ui.add(
                Select::new(chosen, ["harbor-1", "harbor-2", "juniper-1", "larkspur-1"], "Runner")
                    .disabled_options([false, true, false, false]),
            );
        },
        0_usize,
    );
    harness.run_steps(2);
    harness.key_press(Key::Tab);
    harness.run_steps(1);
    // a character on the closed trigger chooses the next option it starts
    harness.get_by_role(Role::ComboBox).type_text("l");
    harness.run_steps(2);
    assert_eq!(*harness.state(), 3);
    // ArrowDown opens the list on the chosen row; ArrowUp passes the option that cannot be chosen
    harness.key_press(Key::ArrowDown);
    harness.run_steps(2);
    harness.key_press(Key::ArrowUp);
    harness.run_steps(1);
    harness.key_press(Key::ArrowUp);
    harness.run_steps(1);
    harness.key_press(Key::Enter);
    harness.run_steps(2);
    assert_eq!(
        *harness.state(),
        0,
        "harbor-2 cannot be chosen, so the highlight goes past it"
    );
    // Escape closes the list without choosing
    harness.key_press(Key::Space);
    harness.run_steps(2);
    harness.key_press(Key::End);
    harness.run_steps(1);
    harness.key_press(Key::Escape);
    harness.run_steps(2);
    assert_eq!(*harness.state(), 0);
}

#[test]
fn a_list_a_pointer_opens_is_laid_over_the_trigger() {
    let mut harness = Harness::builder().with_size([480.0, 480.0]).build_ui_state(
        |ui, chosen: &mut usize| {
            install(ui.ctx(), &Default::default());
            ui.add_space(200.0);
            ui.add(Select::new(
                chosen,
                ["harbor-1", "harbor-2", "juniper-1", "larkspur-1"],
                "Runner",
            ));
        },
        3_usize,
    );
    harness.run_steps(2);
    let trigger = harness.get_by_role(Role::ComboBox).rect();
    harness.get_by_role(Role::ComboBox).click();
    harness.run_steps(3);
    let row = harness.get_by_role_and_label(Role::Button, "larkspur-1").rect();
    assert!(
        (row.center().y - trigger.center().y).abs() < 1.0,
        "the chosen row is level with the value: {row:?} over {trigger:?}"
    );
}

#[test]
fn a_part_stands_beside_the_label_after_the_note() {
    let harness = Harness::new_ui_state(
        |ui, value: &mut String| {
            install(ui.ctx(), &Default::default());
            ui.add(
                TextField::new("Schedule", value)
                    .hint("jobs.schedule")
                    .note("cron")
                    .note_ui(|ui| {
                        ui.add(TextLink::new("Cron syntax"));
                    }),
            );
        },
        "0 2 * * *".to_owned(),
    );
    let label = harness
        .query_all_by(|node| {
            node.role() == Role::Label
                && node
                    .label()
                    .or_else(|| node.value())
                    .is_some_and(|text| text.starts_with("Schedule"))
        })
        .next()
        .expect("the label line")
        .rect();
    let link = harness.get_by_role_and_label(Role::Link, "Cron syntax").rect();
    assert!(
        link.left() >= label.right() + 7.5,
        "the link stands 8 after the label's line"
    );
    assert!(link.top() < label.bottom(), "on the label's row");
}
