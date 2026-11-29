//! A tags field typed into: Enter and a comma add a tag, Backspace in the empty input takes the
//! last off, a tag in already or past the most is refused with the reason said, the suggestions
//! are marked with the arrows and taken with Enter, and a chip's remove button takes its tag off.

use egui::accesskit::Role;
use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{Appearance, TagsField, install};

const LABELS: &[&str] = &[
    "harbor",
    "juniper",
    "larkspur",
    "nightly",
    "export",
    "inventory",
    "orders",
];

fn field(tags: &[&str], max: Option<usize>) -> Harness<'static, Vec<String>> {
    let appearance = Appearance::default();
    let mut harness = Harness::builder().with_size([420.0, 320.0]).build_ui_state(
        move |ui, tags: &mut Vec<String>| {
            install(ui.ctx(), &appearance);
            egui::Frame::NONE.inner_margin(12).show(ui, |ui| {
                let mut field = TagsField::new("Labels").suggestions(LABELS);
                if let Some(max) = max {
                    field = field.max(max);
                }
                field.show(ui, tags);
            });
        },
        tags.iter().map(|tag| (*tag).to_owned()).collect(),
    );
    harness.run_steps(2);
    harness
}

fn focus(harness: &mut Harness<'_, Vec<String>>) {
    harness
        .ctx
        .memory_mut(|m| m.request_focus(TagsField::input_id("Labels")));
    harness.run_steps(2);
}

fn typed(harness: &mut Harness<'_, Vec<String>>, text: &str) {
    harness.event(egui::Event::Text(text.to_owned()));
    harness.run_steps(2);
}

#[test]
fn enter_and_a_comma_add_and_backspace_takes_off() {
    let mut harness = field(&["harbor"], None);
    focus(&mut harness);
    typed(&mut harness, "urgent");
    harness.key_press(egui::Key::Enter);
    harness.run_steps(2);
    assert_eq!(harness.state(), &["harbor", "urgent"]);
    typed(&mut harness, "  weekly ,next");
    assert_eq!(harness.state(), &["harbor", "urgent", "weekly"]);
    // what came after the comma stays typed; Backspace clears it first, then takes tags off
    for _ in 0..4 {
        harness.key_press(egui::Key::Backspace);
        harness.run_steps(1);
    }
    harness.run_steps(1);
    assert_eq!(harness.state(), &["harbor", "urgent", "weekly"]);
    harness.key_press(egui::Key::Backspace);
    harness.run_steps(2);
    assert_eq!(harness.state(), &["harbor", "urgent"]);
}

#[test]
fn a_tag_in_already_or_past_the_most_is_refused() {
    let mut harness = field(&["harbor", "juniper"], Some(3));
    focus(&mut harness);
    typed(&mut harness, "harbor");
    harness.key_press(egui::Key::Enter);
    harness.run_steps(2);
    assert_eq!(harness.state(), &["harbor", "juniper"]);
    assert!(harness.query_by_label_contains("harbor is in already").is_some());
    typed(&mut harness, "larkspur,orders,");
    assert_eq!(harness.state(), &["harbor", "juniper", "larkspur"]);
    assert!(harness.query_by_label_contains("Up to 3 tags").is_some());
    harness.snapshot("tags_field_refused");
}

#[test]
fn the_arrows_mark_a_suggestion_and_enter_takes_it() {
    let mut harness = field(&["harbor"], None);
    focus(&mut harness);
    // "r" is in harbor (taken already), juniper, larkspur, export, inventory and orders
    typed(&mut harness, "r");
    harness.key_press(egui::Key::ArrowDown);
    harness.run_steps(1);
    harness.key_press(egui::Key::ArrowDown);
    harness.run_steps(2);
    harness.snapshot("tags_field_suggestions");
    harness.key_press(egui::Key::Enter);
    harness.run_steps(2);
    assert_eq!(harness.state(), &["harbor", "larkspur"]);
}

#[test]
fn a_chips_remove_button_takes_its_tag_off() {
    let mut harness = field(&["harbor", "nightly"], None);
    harness.get_by_role_and_label(Role::Button, "Remove harbor").click();
    harness.run_steps(2);
    assert_eq!(harness.state(), &["nightly"]);
}
