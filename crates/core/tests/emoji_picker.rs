//! The emoji picker: the groups with their tabs and a recent row, a search that finds and picks
//! with Enter, the arrows across the grid, a tab that shows its group, and Escape that clears a
//! query before it asks to close.

use egui::accesskit::Role;
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use sokkel_egui::{Appearance, EmojiPicker, EmojiPickerPopover, install, tokens};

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
                        if let Some((emoji, _)) = asked.select {
                            pick.picked.push(emoji);
                        }
                        pick.closed |= asked.open_change == Some(false);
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
fn tab_reaches_one_cell_and_one_tab_and_the_arrows_walk_the_tabs() {
    let mut harness = picker();
    let focused = |harness: &Harness<'static, Pick>| {
        harness
            .query_all_by(|node| node.is_focused())
            .next()
            .and_then(|node| node.accesskit_node().label())
            .unwrap_or_default()
    };
    // the search, then the grid's one stop, then the tabs' one stop: the current tab
    harness.key_press(egui::Key::Tab);
    harness.run_steps(2);
    let cell = focused(&harness);
    assert_eq!(cell, "thumbs up", "the grid's stop is its first cell");
    harness.key_press(egui::Key::Tab);
    harness.run_steps(2);
    assert_eq!(
        focused(&harness),
        "Recent",
        "Tab passes the other cells by, to the current tab"
    );
    harness.key_press(egui::Key::ArrowRight);
    harness.run_steps(2);
    assert_eq!(focused(&harness), "Smileys and emotion");
    harness.key_press(egui::Key::ArrowLeft);
    harness.run_steps(2);
    harness.key_press(egui::Key::ArrowLeft);
    harness.run_steps(2);
    assert_eq!(focused(&harness), "Recent", "the arrows stop at the first tab");
    // back into the grid, Shift+Tab lands on the cell last reached
    harness.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::Tab);
    harness.run_steps(2);
    assert_eq!(focused(&harness), cell);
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

#[derive(Default)]
struct Popover {
    picked: Vec<String>,
    open: bool,
    keep_open: bool,
}

fn popover(keep_open: bool) -> Harness<'static, Popover> {
    let appearance = Appearance::default();
    let mut harness = Harness::builder().with_size([480.0, 520.0]).build_ui_state(
        move |ui, state: &mut Popover| {
            install(ui.ctx(), &appearance);
            egui::Frame::NONE.inner_margin(24).show(ui, |ui| {
                ui.add_space(440.0);
                let trigger = ui.button("Add emoji");
                let asked = EmojiPickerPopover::new("popover")
                    .close_on_pick(!state.keep_open)
                    .show(ui, &trigger);
                if let Some((emoji, _)) = asked.select {
                    state.picked.push(emoji);
                }
                state.open = asked.open;
            });
        },
        Popover {
            keep_open,
            ..Popover::default()
        },
    );
    harness.run_steps(3);
    harness
}

fn open_from_keyboard(harness: &mut Harness<'static, Popover>) {
    harness.get_by_label("Add emoji").focus();
    harness.run_steps(2);
    harness.key_press(egui::Key::Enter);
    harness.run_steps(3);
}

#[test]
fn the_popover_opens_over_its_trigger_with_the_search_focused() {
    let mut harness = popover(false);
    assert!(harness.query_by_role(Role::TextInput).is_none());
    open_from_keyboard(&mut harness);
    assert!(harness.state().open);
    let search = harness.get_by_role(Role::TextInput);
    assert!(search.is_focused());
    let trigger = harness.get_by_label("Add emoji").rect();
    let dialog = harness.get_by_role(Role::Dialog).rect();
    assert!(
        dialog.bottom() <= trigger.top(),
        "above its trigger, the side by default"
    );
    assert!((dialog.left() - trigger.left()).abs() < 1.0, "lined up at its start");
    harness.snapshot("emoji_picker_popover");
}

#[test]
fn escape_clears_then_closes_and_gives_the_focus_back() {
    let mut harness = popover(false);
    open_from_keyboard(&mut harness);
    harness.get_by_role(Role::TextInput).type_text("cat");
    harness.run_steps(2);
    harness.key_press(egui::Key::Escape);
    harness.run_steps(2);
    assert!(harness.state().open, "the first Escape clears the search");
    harness.key_press(egui::Key::Escape);
    harness.run_steps(3);
    assert!(!harness.state().open);
    assert!(harness.get_by_label("Add emoji").is_focused());
}

#[test]
fn a_pick_closes_it_unless_it_is_kept_open() {
    for keep_open in [false, true] {
        let mut harness = popover(keep_open);
        open_from_keyboard(&mut harness);
        harness.get_by_role(Role::TextInput).type_text("rocket");
        harness.run_steps(2);
        harness.key_press(egui::Key::Enter);
        harness.run_steps(3);
        assert_eq!(harness.state().picked, ["\u{1f680}"]);
        assert_eq!(harness.state().open, keep_open);
        if !keep_open {
            assert!(
                harness.get_by_label("Add emoji").is_focused(),
                "picked from the keyboard"
            );
        }
    }
}

#[test]
fn a_press_outside_closes_it() {
    let mut harness = popover(false);
    harness.get_by_label("Add emoji").click();
    harness.run_steps(3);
    assert!(harness.state().open);
    let away = egui::pos2(460.0, 20.0);
    harness.hover_at(away);
    for pressed in [true, false] {
        harness.event(egui::Event::PointerButton {
            pos: away,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    harness.run_steps(3);
    assert!(!harness.state().open);
}
