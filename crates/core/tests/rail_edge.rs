//! The rail's end edge, as the web's `ResizeHandle`: expanded, its keys move the width 16 a press
//! between 200 and 360 and Enter puts back 240; collapsed, ArrowRight expands the rail.

use egui::{Rect, UiBuilder, pos2, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{Appearance, Icon, Rail, RailEntry, RailGroup, install};

struct Held {
    active: String,
    collapsed: bool,
}

fn rail(collapsed: bool) -> Harness<'static, Held> {
    let appearance = Appearance::default();
    let mut harness = Harness::builder().with_size(vec2(480.0, 320.0)).build_ui_state(
        move |ui, held: &mut Held| {
            install(ui.ctx(), &appearance);
            let groups = vec![RailGroup::new(None, [RailEntry::new("runs", "Runs", Icon::Play)])];
            let width = Rail::width_in(ui.ctx(), held.collapsed);
            let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(width, 320.0));
            ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
                ui.add(Rail::new("Tidevann", &groups, &mut held.active).collapsible(&mut held.collapsed));
            });
        },
        Held {
            active: "runs".into(),
            collapsed,
        },
    );
    harness.run_steps(3);
    harness
}

fn press(harness: &mut Harness<'static, Held>, key: egui::Key) {
    harness.key_press(key);
    harness.run_steps(3);
}

#[test]
fn the_keys_move_the_edge_and_enter_puts_it_back() {
    let mut harness = rail(false);
    harness.get_by_label("Resize the navigation").focus();
    harness.run_steps(2);
    press(&mut harness, egui::Key::ArrowRight);
    assert_eq!(Rail::width_in(&harness.ctx, false), 256.0);
    press(&mut harness, egui::Key::End);
    assert_eq!(Rail::width_in(&harness.ctx, false), 360.0);
    press(&mut harness, egui::Key::Home);
    assert_eq!(Rail::width_in(&harness.ctx, false), 200.0);
    press(&mut harness, egui::Key::Enter);
    assert_eq!(Rail::width_in(&harness.ctx, false), 240.0);
}

#[test]
fn a_collapsed_rails_edge_expands_it() {
    let mut harness = rail(true);
    harness.get_by_label("Resize the navigation").focus();
    harness.run_steps(2);
    press(&mut harness, egui::Key::ArrowRight);
    assert!(!harness.state().collapsed);
}
