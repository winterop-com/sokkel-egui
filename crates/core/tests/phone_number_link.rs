//! A phone number is a link to its `tel:` address: Enter calls it, and Space does not, as a link
//! drawn as a button holds Space off.

use egui::accesskit::Role;
use egui::{Key, OutputCommand};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use sokkel_egui::{PhoneNumber, install};

#[test]
fn enter_calls_the_number_and_space_does_not() {
    let mut harness = Harness::builder().with_size([400.0, 120.0]).build_ui_state(
        |ui, opened: &mut Vec<String>| {
            install(ui.ctx(), &Default::default());
            ui.add(PhoneNumber::new("+47 22 33 44 55"));
            ui.ctx().output(|o| {
                for command in &o.commands {
                    if let OutputCommand::OpenUrl(url) = command {
                        opened.push(url.url.clone());
                    }
                }
            });
        },
        Vec::new(),
    );
    harness.run_steps(2);
    harness.key_press(Key::Tab);
    harness.run_steps(1);
    assert!(
        harness
            .get_by_role_and_label(Role::Link, "Call +47 22 33 44 55")
            .accesskit_node()
            .is_focused()
    );
    harness.key_press(Key::Space);
    harness.run_steps(1);
    assert!(harness.state().is_empty(), "Space does not call the number");
    harness.key_press(Key::Enter);
    harness.run_steps(1);
    assert_eq!(harness.state(), &vec!["tel:+4722334455".to_owned()]);
}
