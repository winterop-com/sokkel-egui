//! A repeated group's grip, as the web's group inside a `RepeatedDrag`: Space or Enter picks a row
//! up to carry with the arrows and puts it down, Escape putting it back; a finger holds the grip a
//! moment before the row lifts, so a swipe across it moves nothing.

use egui::{Event, Key, Modifiers, PointerButton, Pos2, TouchDeviceId, TouchId, TouchPhase};
use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{Appearance, RepeatedGroup, install};

fn group() -> Harness<'static, Vec<&'static str>> {
    let mut harness = Harness::builder()
        .with_size([480.0, 520.0])
        .with_step_dt(0.1)
        .build_ui_state(
            |ui, rows: &mut Vec<&'static str>| {
                install(ui.ctx(), &Appearance::default());
                let out = RepeatedGroup::new("Steps", rows.len())
                    .moves(true)
                    .grip(true)
                    .show(ui, |ui, index| {
                        ui.label(rows[index]);
                    });
                if let Some((from, to)) = out.moved {
                    let row = rows.remove(from);
                    rows.insert(to, row);
                }
            },
            vec!["export", "sync", "rebuild"],
        );
    harness.run_steps(2);
    harness
}

#[test]
fn space_picks_a_row_up_the_arrows_carry_it_and_escape_puts_it_back() {
    let mut harness = group();
    harness.get_by_label("Move Item 1").focus();
    harness.run_steps(2);
    harness.key_press(Key::Space);
    harness.run_steps(2);
    harness.key_press(Key::ArrowDown);
    harness.run_steps(2);
    harness.key_press(Key::ArrowDown);
    harness.run_steps(2);
    assert_eq!(
        harness.state(),
        &["sync", "rebuild", "export"],
        "carried down two places"
    );
    harness.key_press(Key::Escape);
    harness.run_steps(2);
    assert_eq!(harness.state(), &["export", "sync", "rebuild"], "Escape puts it back");
    // picked up again and put down a place on
    harness.get_by_label("Move Item 1").focus();
    harness.run_steps(2);
    harness.key_press(Key::Enter);
    harness.run_steps(2);
    harness.key_press(Key::ArrowDown);
    harness.run_steps(2);
    harness.key_press(Key::Enter);
    harness.run_steps(2);
    harness.key_press(Key::Escape);
    harness.run_steps(2);
    assert_eq!(
        harness.state(),
        &["sync", "export", "rebuild"],
        "put down where it was carried"
    );
}

fn touch(harness: &mut Harness<'static, Vec<&'static str>>, phase: TouchPhase, pos: Pos2) {
    harness.event(Event::Touch {
        device_id: TouchDeviceId(1),
        id: TouchId(1),
        phase,
        pos,
        force: None,
    });
    harness.event(Event::PointerMoved(pos));
    match phase {
        TouchPhase::Start | TouchPhase::End => harness.event(Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed: phase == TouchPhase::Start,
            modifiers: Modifiers::NONE,
        }),
        _ => {}
    }
}

#[test]
fn a_finger_holds_the_grip_before_the_row_lifts() {
    let mut harness = group();
    let grip = harness.get_by_label("Move Item 1").rect().center();
    let last = harness.get_by_label("rebuild").rect().center();
    let to = Pos2::new(grip.x, last.y);
    // a swipe: the finger moves at once, and nothing lifts
    touch(&mut harness, TouchPhase::Start, grip);
    harness.run_steps(1);
    touch(&mut harness, TouchPhase::Move, to);
    harness.run_steps(4);
    touch(&mut harness, TouchPhase::End, to);
    harness.run_steps(2);
    assert_eq!(harness.state(), &["export", "sync", "rebuild"], "a swipe moves nothing");
    // a hold: still for a moment, then carried to the last row
    touch(&mut harness, TouchPhase::Start, grip);
    harness.run_steps(4);
    touch(&mut harness, TouchPhase::Move, to);
    harness.run_steps(3);
    touch(&mut harness, TouchPhase::End, to);
    harness.run_steps(2);
    assert_eq!(
        harness.state(),
        &["sync", "rebuild", "export"],
        "held, the row lifts and lands"
    );
}
