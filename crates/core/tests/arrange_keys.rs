//! An arranged dashboard from the keyboard, as the web's `DashboardArrange` with dnd-kit's keyboard
//! sensor: the arrows on a grip move its panel a place and say so; Enter or Space picks it up, the
//! arrows aim it, and Enter or Space puts it down there; Escape puts a carried panel back; Space on
//! a widget picks it up to carry onto the grid, and Enter alone adds it at the end.

use egui::vec2;
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use sokkel_egui::{
    Appearance, DashboardArrange, DashboardLayoutItem, DashboardPanel, DashboardWidget, Icon, PanelSpan, install,
};

struct Held {
    layout: Vec<DashboardLayoutItem>,
    added: Option<(String, usize)>,
}

fn arranged() -> Harness<'static, Held> {
    let appearance = Appearance::default();
    let palette = vec![DashboardWidget::new("stat", "Stat").icon(Icon::Plus)];
    let mut harness = Harness::builder().with_size(vec2(960.0, 640.0)).build_ui_state(
        move |ui, held: &mut Held| {
            install(ui.ctx(), &appearance);
            let label = |item: &DashboardLayoutItem| item.id.clone();
            let out = DashboardArrange::new("keys", &mut held.layout, &label)
                .palette(&palette)
                .show(ui, |ui, item| {
                    DashboardPanel::new(&item.id).show(ui, |ui| {
                        ui.label("body");
                    });
                });
            if out.added.is_some() {
                held.added = out.added;
            }
        },
        Held {
            layout: ["Runs", "Queue", "Errors"]
                .into_iter()
                .map(|id| DashboardLayoutItem::new(id, PanelSpan::Third))
                .collect(),
            added: None,
        },
    );
    harness.run_steps(3);
    harness
}

fn order(harness: &Harness<'static, Held>) -> Vec<String> {
    harness.state().layout.iter().map(|item| item.id.clone()).collect()
}

fn press(harness: &mut Harness<'static, Held>, key: egui::Key) {
    harness.key_press(key);
    harness.run_steps(3);
}

#[test]
fn the_arrows_move_a_panel_and_say_where() {
    let mut harness = arranged();
    harness.get_by_label("Move Runs").focus();
    harness.run_steps(2);
    press(&mut harness, egui::Key::ArrowRight);
    assert_eq!(order(&harness), ["Queue", "Runs", "Errors"]);
    assert!(harness.query_by_label("Runs moved to 2 of 3").is_some());
    assert!(harness.get_by_label("Move Runs").accesskit_node().is_focused());
}

#[test]
fn enter_picks_a_panel_up_and_puts_it_down_where_aimed() {
    let mut harness = arranged();
    harness.get_by_label("Move Runs").focus();
    harness.run_steps(2);
    press(&mut harness, egui::Key::Enter);
    press(&mut harness, egui::Key::ArrowRight);
    press(&mut harness, egui::Key::ArrowRight);
    // aimed, not moved yet
    assert_eq!(order(&harness), ["Runs", "Queue", "Errors"]);
    press(&mut harness, egui::Key::Space);
    assert_eq!(order(&harness), ["Queue", "Errors", "Runs"]);
    assert!(harness.query_by_label("Runs moved to 3 of 3").is_some());
}

#[test]
fn escape_puts_a_carried_panel_back() {
    let mut harness = arranged();
    harness.get_by_label("Move Queue").focus();
    harness.run_steps(2);
    press(&mut harness, egui::Key::Space);
    press(&mut harness, egui::Key::ArrowLeft);
    press(&mut harness, egui::Key::Escape);
    // put back: a press of Enter now picks it up again rather than putting it down
    press(&mut harness, egui::Key::Enter);
    press(&mut harness, egui::Key::Enter);
    assert_eq!(order(&harness), ["Runs", "Queue", "Errors"]);
}

#[test]
fn space_carries_a_widget_onto_the_grid_and_enter_adds_it_at_the_end() {
    let mut harness = arranged();
    harness.get_by_label("Add Stat").focus();
    harness.run_steps(2);
    press(&mut harness, egui::Key::Space);
    assert_eq!(harness.state().added, None);
    press(&mut harness, egui::Key::ArrowLeft);
    press(&mut harness, egui::Key::ArrowLeft);
    press(&mut harness, egui::Key::Enter);
    assert_eq!(harness.state().added, Some(("stat".to_owned(), 1)));
    harness.state_mut().added = None;
    press(&mut harness, egui::Key::Enter);
    assert_eq!(harness.state().added, Some(("stat".to_owned(), 3)));
    assert!(harness.query_by_label("Widgets").is_some());
}
