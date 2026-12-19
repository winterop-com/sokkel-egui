//! A dropdown menu by the keys: ArrowDown on the trigger opens it on its first row, the arrows stop
//! at the ends, End and typing move the focus, Escape gives it back to the trigger; a check row
//! turns over and leaves the menu open; on a phone a small trigger takes a finger's hit area.

use egui::Key;
use egui::accesskit::Role;
use egui::{Event, Modifiers, PointerButton, Rect, Sense, pos2, vec2};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use sokkel_egui::{Appearance, Button, DropdownMenu, MenuItem, finger_hit, install};

#[derive(Default)]
struct Menu {
    duration: bool,
    pressed: Vec<usize>,
}

fn menu() -> Harness<'static, Menu> {
    let appearance = Appearance::default();
    let mut harness = Harness::builder().with_size(vec2(480.0, 360.0)).build_ui_state(
        move |ui, state: &mut Menu| {
            install(ui.ctx(), &appearance);
            let items = [
                MenuItem::action("Duration").check(state.duration),
                MenuItem::Separator,
                MenuItem::action("Run now"),
                MenuItem::action("Rename"),
                MenuItem::action("Export").disabled(true),
                MenuItem::action("Settings"),
            ];
            let trigger = ui.add(Button::new("Actions"));
            if let Some(index) = DropdownMenu::new(&items).show(&trigger) {
                state.pressed.push(index);
                if index == 0 {
                    state.duration = !state.duration;
                }
            }
        },
        Menu::default(),
    );
    harness.run_steps(3);
    harness
}

fn focused(harness: &Harness<'static, Menu>, label: &str) -> bool {
    harness.get_by_label(label).accesskit_node().is_focused()
}

#[test]
fn the_keys_move_through_the_menu_and_stop_at_its_ends() {
    let mut harness = menu();
    harness.key_press(Key::Tab);
    harness.run_steps(2);
    assert!(focused(&harness, "Actions"));
    harness.key_press(Key::ArrowDown);
    harness.run_steps(3);
    assert!(focused(&harness, "Duration"), "the first row takes the focus");
    harness.key_press(Key::ArrowUp);
    harness.run_steps(3);
    assert!(focused(&harness, "Duration"), "the arrows stop at the first row");
    harness.key_press(Key::End);
    harness.run_steps(3);
    assert!(focused(&harness, "Settings"));
    harness.key_press(Key::ArrowDown);
    harness.run_steps(3);
    assert!(focused(&harness, "Settings"), "the arrows stop at the last row");
    harness.key_press(Key::ArrowUp);
    harness.run_steps(3);
    assert!(focused(&harness, "Rename"), "a row that is off is passed by");
    harness.key_press(Key::Home);
    harness.run_steps(3);
    assert!(focused(&harness, "Duration"));
    harness.event(egui::Event::Text("r".into()));
    harness.run_steps(3);
    assert!(focused(&harness, "Run now"), "typing moves to the next row it starts");
    harness.key_press(Key::Escape);
    harness.run_steps(3);
    assert!(harness.query_by_label("Run now").is_none(), "Escape closes the menu");
    assert!(focused(&harness, "Actions"), "the focus goes back to the trigger");
}

#[test]
fn a_check_row_turns_over_and_the_menu_stays_open() {
    let mut harness = menu();
    harness.get_by_label("Actions").click();
    harness.run_steps(3);
    let row = harness.get_by_role_and_label(Role::MenuItemCheckBox, "Duration");
    row.click();
    harness.run_steps(3);
    assert_eq!(harness.state().pressed, vec![0]);
    assert!(harness.state().duration);
    // still open, the row now on
    harness.get_by_role_and_label(Role::MenuItemCheckBox, "Duration");
    harness.get_by_label("Rename").click();
    harness.run_steps(3);
    assert_eq!(harness.state().pressed, vec![0, 3]);
    assert!(harness.query_by_label("Rename").is_none(), "an action closes the menu");
}

/// A 20 square ellipsis trigger drawn by hand at (100, 100), in a window `width` wide.
fn small_trigger(width: f32) -> Harness<'static, ()> {
    let appearance = Appearance::default();
    let mut harness = Harness::builder().with_size(vec2(width, 360.0)).build_ui(move |ui| {
        install(ui.ctx(), &appearance);
        let items = [MenuItem::action("Run now"), MenuItem::action("Rename")];
        let rect = Rect::from_min_size(pos2(100.0, 100.0), vec2(20.0, 20.0));
        let trigger = finger_hit(ui, rect, ui.scope_id().with("more"), Sense::click());
        assert_eq!(trigger.rect, rect, "the trigger keeps its drawn size");
        DropdownMenu::new(&items).show(&trigger);
    });
    harness.run_steps(3);
    harness
}

fn tap(harness: &mut Harness<'static, ()>, at: egui::Pos2) {
    harness.event(Event::PointerMoved(at));
    for pressed in [true, false] {
        harness.event(Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
        harness.run_steps(1);
    }
    harness.run_steps(3);
}

#[test]
fn a_small_trigger_takes_a_finger_on_a_phone() {
    // 8 past the trigger's end: inside the finger square centered on it, outside the trigger
    let beside = pos2(128.0, 110.0);
    let mut phone = small_trigger(390.0);
    tap(&mut phone, beside);
    assert!(
        phone.query_by_label("Run now").is_some(),
        "a tap beside it opens the menu on a phone"
    );
    let mut desktop = small_trigger(1024.0);
    tap(&mut desktop, beside);
    assert!(
        desktop.query_by_label("Run now").is_none(),
        "the trigger alone is hit on a wide window"
    );
}
