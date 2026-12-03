//! A rail group the reader orders, as the web's group `onReorder` inside `RailDrops`: Alt with the
//! up and down arrows moves the focused entry a place, the move lands with the app, the focus stays
//! on the entry, and a screen reader hears where it stands now.

use egui::{Rect, UiBuilder, pos2, vec2};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use sokkel_egui::{Appearance, Icon, Rail, RailEntry, RailGroup, RailReorder, install};

struct Held {
    active: String,
    order: Vec<&'static str>,
    moved: Option<RailReorder>,
}

fn rail() -> Harness<'static, Held> {
    let appearance = Appearance::default();
    let mut harness = Harness::builder().with_size(vec2(320.0, 320.0)).build_ui_state(
        move |ui, held: &mut Held| {
            install(ui.ctx(), &appearance);
            let groups = vec![
                RailGroup::new(None, [RailEntry::new("runs", "Runs", Icon::Play)]),
                RailGroup::new(
                    Some("Projects"),
                    held.order.iter().map(|name| RailEntry::new(*name, *name, Icon::Folder)),
                )
                .reorder(true),
            ];
            let mut moved = None;
            let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(Rail::width(false), 320.0));
            ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
                ui.add(Rail::new("Tidevann", &groups, &mut held.active).reorders(&mut moved));
            });
            if let Some(RailReorder { from, to, .. }) = moved {
                let entry = held.order.remove(from);
                held.order.insert(to, entry);
                held.moved = moved;
            }
        },
        Held {
            active: "runs".into(),
            order: vec!["harbor", "juniper", "larkspur"],
            moved: None,
        },
    );
    harness.run_steps(3);
    harness
}

fn alt(harness: &mut Harness<'static, Held>, key: egui::Key) {
    harness.key_press_modifiers(egui::Modifiers::ALT, key);
    harness.run_steps(3);
}

#[test]
fn alt_and_the_arrows_move_the_focused_entry() {
    let mut harness = rail();
    harness.get_by_label("harbor").focus();
    harness.run_steps(2);
    alt(&mut harness, egui::Key::ArrowDown);
    assert_eq!(harness.state().order, ["juniper", "harbor", "larkspur"]);
    assert_eq!(
        harness.state().moved,
        Some(RailReorder {
            group: 1,
            from: 0,
            to: 1
        })
    );
    // the focus stays on the entry, so it moves on again
    alt(&mut harness, egui::Key::ArrowDown);
    assert_eq!(harness.state().order, ["juniper", "larkspur", "harbor"]);
    // the last place holds it
    alt(&mut harness, egui::Key::ArrowDown);
    assert_eq!(harness.state().order, ["juniper", "larkspur", "harbor"]);
    assert!(harness.query_by_label("harbor was dropped at 3 of 3.").is_some());
    assert!(harness.get_by_label("harbor").accesskit_node().is_focused());
}

#[test]
fn a_row_dragged_below_another_moves_there() {
    let mut harness = rail();
    let from = harness.get_by_label("harbor").rect().center();
    let below = harness.get_by_label("larkspur").rect().bottom() + 4.0;
    let pointer = |harness: &mut Harness<'static, Held>, event: egui::Event| {
        harness.event(event);
        harness.run_steps(1);
    };
    pointer(&mut harness, egui::Event::PointerMoved(from));
    pointer(
        &mut harness,
        egui::Event::PointerButton {
            pos: from,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        },
    );
    for step in 1..=10 {
        let y = from.y + (below - from.y) * step as f32 / 10.0;
        pointer(&mut harness, egui::Event::PointerMoved(pos2(from.x, y)));
    }
    pointer(
        &mut harness,
        egui::Event::PointerButton {
            pos: pos2(from.x, below),
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        },
    );
    harness.run_steps(2);
    assert_eq!(harness.state().order, ["juniper", "larkspur", "harbor"]);
    assert_eq!(harness.state().active, "runs", "a drag chooses no place");
}
