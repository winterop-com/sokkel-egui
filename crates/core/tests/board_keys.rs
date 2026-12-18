//! A board's cards and columns carried from the keyboard: a card's grip picks it up with Space,
//! the arrows carry it between cards and columns, Space lets it go and Escape puts it back; a
//! column's grip carries it beside the next, past no locked column; a lane folds by its button.

use egui::Key;
use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use sokkel_egui::{Board, BoardCard, BoardColumn, BoardLane, BoardMove, BoardZone, install};

#[derive(Default)]
struct Answers {
    moved: Vec<BoardMove>,
    columns: Vec<(usize, usize)>,
    opened: Vec<String>,
    folded: Option<bool>,
}

const COLUMNS: [(&str, &[&str]); 3] = [("todo", &["a", "b"]), ("doing", &["c"]), ("done", &[])];

fn harness(locked: Option<&'static str>) -> Harness<'static, Answers> {
    let mut harness = Harness::builder().with_size([1000.0, 480.0]).build_ui_state(
        move |ui, answers: &mut Answers| {
            install(ui.ctx(), &Default::default());
            let mut opened = Vec::new();
            let answer = Board::new("keys").column_moves(true).show(ui, |ui| {
                for (id, cards) in COLUMNS {
                    BoardColumn::new(id, cards.len())
                        .id(id)
                        .locked(locked == Some(id))
                        .show(ui, 400.0, |ui| {
                            for card in cards {
                                if BoardCard::new(*card).show(ui).opened {
                                    opened.push((*card).to_owned());
                                }
                            }
                        });
                }
            });
            answers.opened.extend(opened);
            answers.moved.extend(answer.moved);
            answers.columns.extend(answer.column_moved);
        },
        Answers::default(),
    );
    harness.run_steps(3);
    harness
}

fn focus(harness: &mut Harness<'_, Answers>, label: &str) {
    for _ in 0..12 {
        if harness.get_by_label(label).is_focused() {
            return;
        }
        harness.key_press(Key::Tab);
        harness.run_steps(2);
    }
    panic!("Tab never reached {label}");
}

#[test]
fn a_card_carried_to_the_next_column_lands_before_its_first_card() {
    let mut harness = harness(None);
    focus(&mut harness, "Move a");
    harness.key_press(Key::Space);
    harness.run_steps(2);
    harness.key_press(Key::ArrowRight);
    harness.run_steps(2);
    harness.key_press(Key::Space);
    harness.run_steps(2);
    assert_eq!(
        harness.state().moved,
        vec![BoardMove {
            card: "a".into(),
            from: "todo".into(),
            to: "doing".into(),
            before: Some("c".into()),
            index: 0,
        }]
    );
}

#[test]
fn down_past_the_last_card_lands_at_the_zone_end_and_escape_puts_it_back() {
    let mut harness = harness(None);
    focus(&mut harness, "Move a");
    harness.key_press(Key::Space);
    harness.run_steps(2);
    harness.key_press(Key::ArrowDown);
    harness.run_steps(2);
    harness.key_press(Key::Escape);
    harness.run_steps(2);
    assert!(harness.state().moved.is_empty(), "Escape puts it back");
    harness.key_press(Key::Space);
    harness.run_steps(2);
    harness.key_press(Key::ArrowDown);
    harness.run_steps(2);
    harness.key_press(Key::Enter);
    harness.run_steps(2);
    assert_eq!(
        harness.state().moved,
        vec![BoardMove {
            card: "a".into(),
            from: "todo".into(),
            to: "todo".into(),
            before: None,
            index: 1,
        }]
    );
}

#[test]
fn a_locked_column_takes_no_card_and_its_cards_draw_no_grip() {
    let mut harness = harness(Some("doing"));
    assert!(
        harness.query_by_label("Move c").is_none(),
        "a locked column's card has no grip"
    );
    focus(&mut harness, "Move a");
    harness.key_press(Key::Space);
    harness.run_steps(2);
    harness.key_press(Key::ArrowRight);
    harness.run_steps(2);
    harness.key_press(Key::Space);
    harness.run_steps(2);
    assert_eq!(harness.state().moved[0].to, "done", "the locked column is passed by");
}

#[test]
fn a_card_opens_on_enter() {
    let mut harness = harness(None);
    focus(&mut harness, "b");
    harness.key_press(Key::Enter);
    harness.run_steps(2);
    assert_eq!(harness.state().opened, vec!["b".to_owned()]);
}

#[test]
fn a_column_carried_right_moves_one_place_past_no_locked_column() {
    let mut harness = harness(None);
    focus(&mut harness, "Move todo");
    harness.key_press(Key::Space);
    harness.run_steps(2);
    harness.key_press(Key::ArrowRight);
    harness.run_steps(2);
    harness.key_press(Key::Space);
    harness.run_steps(2);
    assert_eq!(harness.state().columns, vec![(0, 1)]);

    let mut harness = harness_locked_doing();
    focus(&mut harness, "Move todo");
    harness.key_press(Key::Space);
    harness.run_steps(2);
    harness.key_press(Key::ArrowRight);
    harness.run_steps(2);
    harness.key_press(Key::Space);
    harness.run_steps(2);
    assert!(harness.state().columns.is_empty(), "no column crosses a locked one");
}

fn harness_locked_doing() -> Harness<'static, Answers> {
    harness(Some("doing"))
}

#[test]
fn a_lane_folds_by_its_button() {
    let mut harness = Harness::builder().with_size([800.0, 400.0]).build_ui_state(
        |ui, answers: &mut Answers| {
            install(ui.ctx(), &Default::default());
            let folded = answers.folded.unwrap_or(false);
            let _ = Board::new("lanes").lanes(Vec::new()).show(ui, |ui| {
                let lane = BoardLane::new("harbor").count(1).collapsed(folded).show(ui, |ui| {
                    BoardZone::new("harbor/ready").show(ui, |ui| {
                        BoardCard::new("HRB-146").show(ui);
                    });
                });
                if let Some(collapsed) = lane.collapsed {
                    answers.folded = Some(collapsed);
                }
            });
        },
        Answers::default(),
    );
    harness.run_steps(3);
    assert!(harness.query_by_label("HRB-146").is_some());
    harness.get_by_label("Fold the lane").click();
    harness.run_steps(3);
    assert_eq!(harness.state().folded, Some(true));
    assert!(
        harness.query_by_label("HRB-146").is_none(),
        "a folded lane hides its cells"
    );
    assert!(harness.query_all_by_label("Unfold the lane").next().is_some());
}

const MANY: [&str; 12] = ["c0", "c1", "c2", "c3", "c4", "c5", "c6", "c7", "c8", "c9", "c10", "c11"];

fn tall_column() -> Harness<'static, Answers> {
    let mut harness = Harness::builder().with_size([400.0, 400.0]).build_ui_state(
        |ui, answers: &mut Answers| {
            install(ui.ctx(), &Default::default());
            let answer = Board::new("tall").show(ui, |ui| {
                BoardColumn::new("todo", MANY.len()).id("todo").show(ui, 300.0, |ui| {
                    for card in MANY {
                        BoardCard::new(card).show(ui);
                    }
                });
            });
            answers.moved.extend(answer.moved);
        },
        Answers::default(),
    );
    harness.run_steps(3);
    harness
}

#[test]
fn a_column_holds_its_room_and_its_zone_scrolls_on_its_own() {
    let mut harness = tall_column();
    let first = harness.get_by_label("c0").rect();
    let last = harness.get_by_label("c11").rect();
    assert!(
        last.top() > 300.0,
        "the last card lies past the column's foot: {last:?}"
    );
    harness.hover_at(first.center());
    harness.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, -2000.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
        modifiers: egui::Modifiers::NONE,
    });
    harness.run_steps(30);
    let last = harness.get_by_label("c11").rect();
    assert!(
        last.bottom() <= 300.0,
        "scrolled to the zone's end, within the column: {last:?}"
    );
    assert!(
        harness.get_by_label("c0").rect().top() < first.top(),
        "the first card scrolled away"
    );
}

#[test]
fn a_card_carried_from_the_keyboard_scrolls_its_zone_to_where_it_would_land() {
    let mut harness = tall_column();
    let first = harness.get_by_label("c0").rect();
    focus(&mut harness, "Move c0");
    harness.key_press(Key::Space);
    harness.run_steps(2);
    for _ in 0..11 {
        harness.key_press(Key::ArrowDown);
        harness.run_steps(3);
    }
    harness.run_steps(10);
    assert!(
        harness.get_by_label("c1").rect().top() < first.top(),
        "the zone scrolled down after the place"
    );
    harness.key_press(Key::Space);
    harness.run_steps(2);
    assert_eq!(harness.state().moved.len(), 1);
    assert_eq!(harness.state().moved[0].before, None, "landed at the zone's end");
}

fn said(harness: &Harness<'_, Answers>) -> String {
    harness
        .get_by_role(Role::Status)
        .accesskit_node()
        .label()
        .unwrap_or_default()
}

#[test]
fn each_step_of_a_carry_is_said_to_a_screen_reader() {
    let mut harness = harness(None);
    focus(&mut harness, "Move a");
    harness.key_press(Key::Space);
    harness.run_steps(2);
    assert_eq!(said(&harness), "Picked up a.");
    harness.key_press(Key::ArrowDown);
    harness.run_steps(2);
    assert_eq!(said(&harness), "a is at 2 of 2.");
    harness.key_press(Key::ArrowRight);
    harness.run_steps(2);
    assert_eq!(said(&harness), "a is over doing.");
    harness.key_press(Key::Space);
    harness.run_steps(2);
    assert_eq!(said(&harness), "a was dropped on doing.");

    let mut harness = self::harness(None);
    focus(&mut harness, "Move b");
    harness.key_press(Key::Space);
    harness.run_steps(2);
    harness.key_press(Key::Escape);
    harness.run_steps(2);
    assert_eq!(said(&harness), "Moving b was cancelled; it is back where it was.");

    let mut harness = self::harness(None);
    focus(&mut harness, "Move doing");
    harness.key_press(Key::Space);
    harness.run_steps(2);
    assert_eq!(said(&harness), "Picked up doing.");
    harness.key_press(Key::ArrowRight);
    harness.run_steps(2);
    assert_eq!(said(&harness), "doing is at 3 of 3.");
    harness.key_press(Key::Space);
    harness.run_steps(2);
    assert_eq!(said(&harness), "doing was dropped at 3 of 3.");
}
