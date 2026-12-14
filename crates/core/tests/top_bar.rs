//! The top bar's palette button wears the frame's focus outline from the keyboard alone, never
//! after a press; below 768 the search field at the bar's start gives way to the palette's button,
//! a magnifier on a finger square.

use egui::accesskit::Role;
use egui::{Rect, UiBuilder, pos2, vec2};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use sokkel_egui::{Appearance, SearchField, TopBar, install, tokens};

const WORD: &str = "Search or run a command";

#[derive(Default)]
struct Bar {
    query: String,
    field: bool,
    searched: usize,
}

fn bar(width: f32, field: bool) -> Harness<'static, Bar> {
    let appearance = Appearance::default();
    let mut harness = Harness::builder().with_size(vec2(width, 56.0)).build_ui_state(
        move |ui, bar: &mut Bar| {
            install(ui.ctx(), &appearance);
            let trail = ["Tidevann", "Jobs", "nightly-export"];
            let Bar { query, field, .. } = bar;
            let mut top = TopBar::new(&trail).search(WORD, "\u{2318}K");
            if *field {
                top = top.start(|ui| {
                    SearchField::new("top-search", query)
                        .placeholder("Search")
                        .keys("/")
                        .width(224.0)
                        .show(ui);
                });
            }
            // the bar at the window's top, as tall as the shell draws it
            let tall = tokens(ui.ctx()).length("spacing-shell-top");
            let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(width, tall));
            let out = ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| top.show(ui, |_| {}));
            if out.inner.search {
                bar.searched += 1;
            }
        },
        Bar {
            field,
            ..Default::default()
        },
    );
    harness.run_steps(3);
    harness
}

fn palette_focused(harness: &Harness<'_, Bar>) -> bool {
    harness
        .get_by_role_and_label(Role::Button, WORD)
        .accesskit_node()
        .is_focused()
}

fn text_inputs(harness: &Harness<'_, Bar>) -> usize {
    harness.query_all_by_role(Role::TextInput).count()
}

fn pressed(field: bool, name: &str) {
    let mut harness = bar(1024.0, field);
    harness.get_by_role_and_label(Role::Button, WORD).click();
    harness.run_steps(2);
    assert_eq!(harness.state().searched, 1);
    assert!(!palette_focused(&harness), "a press focused the palette's button");
    harness.remove_cursor();
    harness.run_steps(2);
    harness.snapshot(name);
}

#[test]
fn a_press_opens_the_palette_without_its_focus_outline() {
    pressed(false, "top_bar_pressed");
}

#[test]
fn a_press_beside_a_field_opens_the_palette_without_its_focus_outline() {
    pressed(true, "top_bar_pressed_beside_field");
}

#[test]
fn tab_gives_the_palette_button_the_frames_focus_outline() {
    let mut harness = bar(1024.0, false);
    harness.key_press(egui::Key::Tab);
    harness.run_steps(2);
    assert!(palette_focused(&harness));
    harness.snapshot("top_bar_keyboard_focus");
}

#[test]
fn beside_a_field_tab_reaches_the_field_then_the_palette_keys() {
    let mut harness = bar(1024.0, true);
    harness.key_press(egui::Key::Tab);
    harness.run_steps(2);
    assert!(!palette_focused(&harness));
    harness.key_press(egui::Key::Tab);
    harness.run_steps(2);
    assert!(palette_focused(&harness));
    harness.snapshot("top_bar_keyboard_focus_beside_field");
}

#[test]
fn below_768_the_search_field_gives_way_to_the_palette_button() {
    let wide = bar(768.0, true);
    assert_eq!(text_inputs(&wide), 1);

    let mut harness = bar(767.0, true);
    assert_eq!(text_inputs(&harness), 0, "the search field is drawn below 768");
    harness.get_by_role_and_label(Role::Button, WORD).click();
    harness.run_steps(2);
    assert_eq!(harness.state().searched, 1);
    harness.remove_cursor();
    harness.run_steps(2);
    harness.snapshot("top_bar_phone_field");
}

/// A trail ending at the place above: below 768 its last crumb alone, after a chevron pointing
/// back, is the way back.
fn ancestor_bar(width: f32) -> Harness<'static, Option<usize>> {
    let appearance = Appearance::default();
    let mut harness = Harness::builder().with_size(vec2(width, 56.0)).build_ui_state(
        move |ui, pressed: &mut Option<usize>| {
            install(ui.ctx(), &appearance);
            let trail = ["Tidevann", "Jobs", "nightly-export"];
            let tall = tokens(ui.ctx()).length("spacing-shell-top");
            let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(width, tall));
            let out = ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
                TopBar::new(&trail).linked(true).ancestor(true).show(ui, |_| {})
            });
            if let Some(crumb) = out.inner.crumb {
                *pressed = Some(crumb);
            }
        },
        None,
    );
    harness.run_steps(3);
    harness
}

#[test]
fn an_ancestor_trail_links_every_crumb_and_ends_on_a_chevron() {
    let mut harness = ancestor_bar(1024.0);
    assert_eq!(harness.query_all_by_role(Role::Link).count(), 3);
    harness.get_by_role_and_label(Role::Link, "nightly-export").click();
    harness.run_steps(2);
    assert_eq!(*harness.state(), Some(2));
    harness.remove_cursor();
    harness.run_steps(2);
    harness.snapshot("top_bar_ancestor");
}

#[test]
fn below_768_an_ancestor_trail_is_the_way_back() {
    let mut harness = ancestor_bar(400.0);
    assert_eq!(harness.query_all_by_role(Role::Link).count(), 1);
    harness.get_by_role_and_label(Role::Link, "nightly-export").click();
    harness.run_steps(2);
    assert_eq!(*harness.state(), Some(2));
    harness.remove_cursor();
    harness.run_steps(2);
    harness.snapshot("top_bar_phone_ancestor");
}
