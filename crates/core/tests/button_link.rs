//! A button with an `href`: a link drawn as the button, which a screen reader names a link, Enter and
//! a press follow in this tab, a middle click or the command key in a new one, and Space does not
//! follow; with a reason or busy it is the shut button.

use egui::accesskit::Role;
use egui::{Key, Modifiers, OutputCommand, PointerButton};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use sokkel_egui::{Button, ButtonVariant, install};

const HREF: &str = "https://docs.example.org/runs";

/// What the test app holds: the addresses opened and whether each frame's button said it was clicked.
#[derive(Default)]
struct App {
    opened: Vec<(String, bool)>,
    clicks: usize,
}

fn link(make: fn() -> Button) -> Harness<'static, App> {
    let mut harness = Harness::builder().with_size([400.0, 120.0]).build_ui_state(
        move |ui, app: &mut App| {
            install(ui.ctx(), &Default::default());
            if ui.add(make()).clicked() {
                app.clicks += 1;
            }
            ui.ctx().output(|o| {
                for command in &o.commands {
                    if let OutputCommand::OpenUrl(url) = command {
                        app.opened.push((url.url.clone(), url.new_tab));
                    }
                }
            });
        },
        App::default(),
    );
    harness.run_steps(2);
    harness
}

fn docs() -> Button {
    Button::new("Read the docs").variant(ButtonVariant::Outline).href(HREF)
}

#[test]
fn a_screen_reader_names_a_link() {
    let harness = link(docs);
    assert!(harness.query_by_role_and_label(Role::Link, "Read the docs").is_some());
    assert!(harness.query_by_role_and_label(Role::Button, "Read the docs").is_none());
}

#[test]
fn enter_follows_it_and_space_does_not() {
    let mut harness = link(docs);
    harness.key_press(Key::Tab);
    harness.run_steps(1);
    assert!(
        harness
            .get_by_role_and_label(Role::Link, "Read the docs")
            .accesskit_node()
            .is_focused()
    );
    harness.key_press(Key::Space);
    harness.run_steps(1);
    assert!(harness.state().opened.is_empty(), "Space does not follow a link");
    assert_eq!(harness.state().clicks, 0, "nor says it was clicked");
    harness.key_press(Key::Enter);
    harness.run_steps(1);
    assert_eq!(harness.state().opened, vec![(HREF.to_owned(), false)]);
    assert_eq!(harness.state().clicks, 1);
}

#[test]
fn a_press_follows_it_here_and_a_middle_click_or_the_command_key_in_a_new_tab() {
    let mut harness = link(docs);
    harness.get_by_role_and_label(Role::Link, "Read the docs").click();
    harness.run_steps(1);
    harness
        .get_by_role_and_label(Role::Link, "Read the docs")
        .click_button(PointerButton::Middle);
    harness.run_steps(1);
    harness
        .get_by_role_and_label(Role::Link, "Read the docs")
        .click_modifiers(Modifiers::COMMAND);
    harness.run_steps(1);
    assert_eq!(
        harness.state().opened,
        vec![
            (HREF.to_owned(), false),
            (HREF.to_owned(), true),
            (HREF.to_owned(), true)
        ]
    );
}

#[test]
fn with_a_reason_or_busy_it_is_the_shut_button() {
    for make in [|| docs().reason("The docs are being rebuilt"), || docs().busy(true)] {
        let mut harness = link(make);
        assert!(harness.query_by_role_and_label(Role::Link, "Read the docs").is_none());
        let button = harness.get_by_role_and_label(Role::Button, "Read the docs");
        button.click();
        harness.run_steps(1);
        harness.key_press(Key::Tab);
        harness.run_steps(1);
        harness.key_press(Key::Enter);
        harness.run_steps(1);
        assert!(harness.state().opened.is_empty(), "a shut button goes nowhere");
    }
}
