//! A one-time code field takes what its places take from one input: a character it does not take
//! is not typed, a paste is taken whole or not at all, Backspace takes the last one away, and the
//! code is complete once every place is filled. A phone number, a code readout and a countdown say
//! what the web's say to a screen reader.

use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use sokkel_egui::{CodeReadout, Countdown, OneTimeCodeField, PhoneNumber, RequiredMark, install};

struct Held {
    code: String,
    completed: usize,
}

fn field() -> Harness<'static, Held> {
    let mut harness = Harness::new_ui_state(
        |ui, held: &mut Held| {
            install(ui.ctx(), &Default::default());
            let said = OneTimeCodeField::new("sign-in", "Sign-in code", &mut held.code)
                .groups([3, 3])
                .show(ui);
            if said.complete {
                held.completed += 1;
            }
        },
        Held {
            code: String::new(),
            completed: 0,
        },
    );
    harness.run_steps(2);
    harness
}

#[test]
fn typing_fills_the_places_a_character_it_takes_at_a_time() {
    let mut harness = field();
    harness.get_by_role(Role::TextInput).click();
    harness.run();
    harness.get_by_role(Role::TextInput).type_text("48a1");
    harness.run();
    assert_eq!(harness.state().code, "481", "a letter is not typed into a digits code");
    harness.key_press(egui::Key::Backspace);
    harness.run();
    assert_eq!(harness.state().code, "48");
    harness.get_by_role(Role::TextInput).type_text("1226");
    harness.run();
    assert_eq!(harness.state().code, "481226");
    assert_eq!(harness.state().completed, 1, "complete once, as every place fills");
    harness.get_by_role(Role::TextInput).type_text("9");
    harness.run();
    assert_eq!(harness.state().code, "481226", "no place is left for more");
    assert_eq!(harness.state().completed, 1);
}

#[test]
fn a_paste_is_taken_whole_when_each_character_is() {
    let mut harness = field();
    harness.get_by_role(Role::TextInput).click();
    harness.run();
    harness.event(egui::Event::Paste("48 12x6".into()));
    harness.run();
    assert_eq!(harness.state().code, "", "a paste with a letter in it is refused");
    harness.event(egui::Event::Paste("481 226".into()));
    harness.run();
    assert_eq!(harness.state().code, "481226", "spaces are left out");
    assert_eq!(harness.state().completed, 1);
}

#[test]
fn a_paste_leaves_out_the_hyphen_the_dashes_and_the_minus_sign() {
    for pasted in [
        "481-226",
        "481\u{2013}226",
        "481\u{2014}226",
        "481\u{2212}226",
        " 481 - 226\n",
    ] {
        let mut harness = field();
        harness.get_by_role(Role::TextInput).click();
        harness.run();
        harness.event(egui::Event::Paste(pasted.into()));
        harness.run();
        assert_eq!(harness.state().code, "481226", "{pasted:?} fills the places");
    }
    let mut harness = field();
    harness.get_by_role(Role::TextInput).click();
    harness.run();
    harness.event(egui::Event::Paste("481_226".into()));
    harness.run();
    assert_eq!(
        harness.state().code,
        "",
        "any other separator is refused with the paste"
    );
}

#[test]
fn a_required_code_can_say_the_word() {
    let harness = Harness::new_ui(|ui| {
        install(ui.ctx(), &Default::default());
        let mut code = String::new();
        let _ = OneTimeCodeField::new("sign-in", "Sign-in code", &mut code)
            .required(true)
            .required_mark(RequiredMark::Word)
            .show(ui);
    });
    harness.get_by_label_contains("required");
    assert!(
        harness.query_by_label("Sign-in code required").is_none(),
        "the word is drawn after the label, not said by a star"
    );
}

#[test]
fn the_parts_say_what_a_screen_reader_hears() {
    let harness = Harness::new_ui(|ui| {
        install(ui.ctx(), &Default::default());
        ui.add(PhoneNumber::new("+47 22 33 44 55"));
        ui.add(PhoneNumber::new("+47 915 55 012").plain(true));
        ui.add(CodeReadout::new("481226", "Pairing code").group(3));
        let _ = Countdown::new("offer", 0.0, 120_000.0)
            .label("Offer ends")
            .now(78_000.0)
            .show(ui);
    });
    let call = harness.get_by_label("Call +47 22 33 44 55");
    assert_eq!(call.accesskit_node().role(), Role::Link);
    harness.get_by_label("+47 915 55 012");
    harness.get_by_label("4 8 1 2 2 6");
    harness.get_by_label("Copy");
    let bar = harness.get_by_label("Offer ends");
    assert_eq!(bar.accesskit_node().role(), Role::ProgressIndicator);
    assert_eq!(bar.accesskit_node().value().as_deref(), Some("0:42 left"));
    assert_eq!(bar.accesskit_node().numeric_value(), Some(35.0));
}

#[test]
fn a_countdown_is_told_its_end_once() {
    let mut harness = Harness::new_ui_state(
        |ui, told: &mut (f64, usize)| {
            install(ui.ctx(), &Default::default());
            let said = Countdown::new("offer", 0.0, 10_000.0).now(told.0).show(ui);
            if said.expired {
                told.1 += 1;
            }
        },
        (9_000.0, 0),
    );
    harness.run_steps(2);
    assert_eq!(harness.state().1, 0);
    harness.state_mut().0 = 10_500.0;
    harness.run_steps(3);
    assert_eq!(harness.state().1, 1, "told once as the time runs out");
    let bar = harness.get_by_role(Role::ProgressIndicator);
    assert_eq!(bar.accesskit_node().value().as_deref(), Some("Time is up"));
}

#[test]
fn an_expired_code_has_no_copy_button() {
    let harness = Harness::new_ui(|ui| {
        install(ui.ctx(), &Default::default());
        ui.add(CodeReadout::new("481226", "Pairing code").expired(true));
    });
    assert!(harness.query_by_label("Copy").is_none());
    harness.get_by_label("Pairing code Expired");
}
