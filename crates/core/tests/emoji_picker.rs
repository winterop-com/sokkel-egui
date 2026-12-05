//! The emoji picker: the groups with their tabs and a recent row, a search that finds and picks
//! with Enter, the arrows across the grid, a tab that shows its group, and Escape that clears a
//! query before it asks to close.

use egui::accesskit::Role;
use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{Appearance, EmojiPicker, install, tokens};

#[derive(Default)]
struct Pick {
    picked: Vec<String>,
    closed: bool,
}

fn picker() -> Harness<'static, Pick> {
    let appearance = Appearance::default();
    let recent = vec!["\u{1f44d}".to_owned(), "\u{1f389}".to_owned(), "\u{2705}".to_owned()];
    let mut harness = Harness::builder().with_size([368.0, 420.0]).build_ui_state(
        move |ui, pick: &mut Pick| {
            install(ui.ctx(), &appearance);
            let t = tokens(ui.ctx());
            egui::Frame::NONE.inner_margin(24).show(ui, |ui| {
                egui::Frame::NONE
                    .fill(t.color("popover"))
                    .stroke(egui::Stroke::new(1.0, t.color("border")))
                    .corner_radius(t.radius("surface"))
                    .show(ui, |ui| {
                        let asked = EmojiPicker::new("picker").recent(&recent).show(ui);
                        if let Some((emoji, _)) = asked.picked {
                            pick.picked.push(emoji);
                        }
                        pick.closed |= asked.close;
                    });
            });
        },
        Pick::default(),
    );
    harness.run_steps(3);
    harness
}

#[test]
fn the_groups_under_their_tabs() {
    let mut harness = picker();
    assert!(harness.query_by_role_and_label(Role::Tab, "Recent").is_some());
    assert!(
        harness
            .query_by_role_and_label(Role::Tab, "Animals and nature")
            .is_some()
    );
    harness.snapshot("emoji_picker");
}

#[test]
fn a_search_finds_and_enter_picks_the_first() {
    let mut harness = picker();
    harness.get_by_role(Role::TextInput).type_text("rocket");
    harness.run_steps(2);
    assert!(harness.query_by_label("Search results").is_some());
    harness.snapshot("emoji_picker_search");
    harness.key_press(egui::Key::Enter);
    harness.run_steps(2);
    assert_eq!(harness.state().picked, ["\u{1f680}"]);
}

#[test]
fn the_arrows_move_across_the_grid_and_enter_picks() {
    let mut harness = picker();
    harness.key_press(egui::Key::ArrowDown);
    harness.run_steps(3);
    harness.key_press(egui::Key::ArrowRight);
    harness.run_steps(3);
    harness.key_press(egui::Key::Enter);
    harness.run_steps(2);
    assert_eq!(harness.state().picked, ["\u{1f389}"], "the second recent one");
}

#[test]
fn escape_clears_the_query_then_asks_to_close() {
    let mut harness = picker();
    harness.get_by_role(Role::TextInput).type_text("cat");
    harness.run_steps(2);
    harness.key_press(egui::Key::Escape);
    harness.run_steps(2);
    assert!(!harness.state().closed);
    assert!(harness.query_by_label("Search results").is_none());
    harness.key_press(egui::Key::Escape);
    harness.run_steps(2);
    assert!(harness.state().closed);
}

/// Scrolls the grid by `by` points, the pointer at `over`.
fn scroll(harness: &mut Harness<'static, Pick>, over: egui::Pos2, by: f32) {
    harness.hover_at(over);
    harness.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, -by),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        modifiers: egui::Modifiers::NONE,
    });
    harness.run();
}

#[test]
fn a_heading_sticks_while_its_section_scrolls_and_the_next_pushes_it_up() {
    let mut harness = picker();
    let grid_top = harness.get_by_role_and_label(Role::Label, "Recent").rect().top();
    let over = harness.get_by_label("grinning face").rect().center();
    // into the smileys: their heading stays at the grid's top over the cells scrolling under it
    scroll(&mut harness, over, 400.0);
    harness.snapshot("emoji_picker_sticky");
    // the people's heading reaching the top pushes the smileys' up and out
    let people = harness
        .get_by_role_and_label(Role::Label, "People and body")
        .rect()
        .top();
    scroll(&mut harness, over, people - grid_top - 10.0);
    harness.snapshot("emoji_picker_sticky_pushed");
}
