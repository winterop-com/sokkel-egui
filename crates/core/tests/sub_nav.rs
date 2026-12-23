//! A sub nav's edge from the keyboard and the pointer, as the web's `SubNav` with `ResizeHandle`:
//! the arrows step its width 16 between 192 and 400, Home and End go to the ends and Enter puts back
//! 240; with `open` a fresh ArrowLeft at the narrowest folds it and the closed edge opens it again,
//! each said aloud; a drag well past the narrowest folds it on release at the width it started at;
//! and below its `from` it is not drawn.

use egui::{Rect, UiBuilder, pos2, vec2};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use sokkel_egui::{Appearance, SubNav, SubNavFrom, install};

struct Held {
    width: f32,
    open: bool,
    from: SubNavFrom,
    shown: bool,
}

fn column(window: f32, from: SubNavFrom) -> Harness<'static, Held> {
    let appearance = Appearance::default();
    let mut harness = Harness::builder().with_size(vec2(window, 400.0)).build_ui_state(
        move |ui, held: &mut Held| {
            install(ui.ctx(), &appearance);
            let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(window, 400.0));
            ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
                let out = SubNav::new("column", &mut held.width)
                    .title("Projects")
                    .open(&mut held.open)
                    .from(held.from)
                    .show_content(ui, |ui| {
                        ui.label("harbor");
                    });
                held.shown = out.shown;
            });
        },
        Held {
            width: 240.0,
            open: true,
            from,
            shown: false,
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
fn the_keys_step_the_width_and_fold_and_open_it() {
    let mut harness = column(1280.0, SubNavFrom::Lg);
    assert!(harness.state().shown);
    // the column named by its title, and the title a heading
    assert_eq!(harness.query_all_by_label("Projects").count(), 2);
    harness.get_by_label("Resize the column").focus();
    harness.run_steps(2);
    press(&mut harness, egui::Key::ArrowRight);
    assert_eq!(harness.state().width, 256.0);
    press(&mut harness, egui::Key::End);
    assert_eq!(harness.state().width, 400.0);
    press(&mut harness, egui::Key::Enter);
    assert_eq!(harness.state().width, 240.0);
    press(&mut harness, egui::Key::Home);
    assert_eq!(harness.state().width, 192.0);
    // a step past the narrowest folds it, keeping its width
    press(&mut harness, egui::Key::ArrowLeft);
    assert!(!harness.state().open);
    assert_eq!(harness.state().width, 192.0);
    assert!(harness.query_by_label("Column hidden").is_some());
    // the closed edge keeps the focus and opens it again
    let closed = harness.get_by_label("Show the column");
    assert!(closed.accesskit_node().is_focused());
    press(&mut harness, egui::Key::ArrowRight);
    assert!(harness.state().open);
    assert!(harness.query_by_label("Column shown").is_some());
}

#[test]
fn a_drag_well_past_the_narrowest_folds_it_at_the_width_it_had() {
    let mut harness = column(1280.0, SubNavFrom::Lg);
    let edge = harness.get_by_label("Resize the column").rect().center();
    harness.drag_at(edge);
    harness.run_steps(2);
    harness.hover_at(pos2(60.0, edge.y));
    harness.run_steps(3);
    assert_eq!(harness.state().width, 192.0);
    assert!(harness.state().open);
    harness.drop_at(pos2(60.0, edge.y));
    harness.run_steps(3);
    assert!(!harness.state().open);
    assert_eq!(harness.state().width, 240.0);
}

#[test]
fn below_its_breakpoint_it_is_not_drawn() {
    let harness = column(900.0, SubNavFrom::Lg);
    assert!(!harness.state().shown);
    assert!(harness.query_by_label("Resize the column").is_none());
    let harness = column(900.0, SubNavFrom::Md);
    assert!(harness.state().shown);
}
