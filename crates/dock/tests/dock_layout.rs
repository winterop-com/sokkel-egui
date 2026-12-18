//! A dock layout under the pointer and the keyboard: what reaches its layout.

use egui::{Key, Pos2, Ui};
use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{Icon, PaneAction};
use sokkel_egui_dock::{
    DockBottomSpan, DockLayout, DockLayoutInput, DockLayoutValue, DockPaneInput, DockPanel, DockSide, DockViewer,
    dock_layout, dock_layout_storage_id,
};

struct Nothing;

impl DockViewer for Nothing {
    fn documents(&mut self, _ui: &mut Ui) {}
    fn panel(&mut self, _panel: &str, _ui: &mut Ui) {}
}

fn panels() -> Vec<DockPanel> {
    vec![
        DockPanel::new("hierarchy", "Hierarchy")
            .icon(Icon::ListTree)
            .actions(vec![PaneAction::new("collapse", "Collapse all", Icon::ChevronsDownUp)]),
        DockPanel::new("tweaks", "Tweaks").icon(Icon::SlidersHorizontal),
        DockPanel::new("scene", "Scene").icon(Icon::Sun),
        DockPanel::new("console", "Console").icon(Icon::ScrollText),
    ]
}

/// The layout held, and the last action pressed.
struct Held {
    value: DockLayoutValue,
    action: Option<(String, String)>,
    span: DockBottomSpan,
}

fn harness(given: DockLayoutInput) -> Harness<'static, Held> {
    let ids = ["hierarchy", "tweaks", "scene", "console"];
    let held = Held {
        value: dock_layout(Some(&given), &ids),
        action: None,
        span: DockBottomSpan::Documents,
    };
    let mut harness = Harness::builder()
        .with_size([1000.0, 640.0])
        .with_step_dt(1.0 / 60.0)
        .build_ui_state(
            |ui, held: &mut Held| {
                let panels = panels();
                let out = DockLayout::new("dock", &panels, &mut held.value)
                    .bottom_span(held.span)
                    .show(ui, &mut Nothing);
                if out.action.is_some() {
                    held.action = out.action;
                }
            },
            held,
        );
    harness.run_steps(3);
    harness
}

fn closed() -> DockLayoutInput {
    DockLayoutInput {
        left: Some(DockPaneInput::with(["hierarchy", "tweaks"])),
        closed: vec!["scene".into(), "console".into()],
        ..Default::default()
    }
}

fn simple() -> DockLayoutInput {
    DockLayoutInput {
        left: Some(DockPaneInput::with(["hierarchy", "tweaks"])),
        right: Some(DockPaneInput::with(["scene"])),
        bottom: Some(DockPaneInput::with(["console"])),
        ..Default::default()
    }
}

#[test]
fn the_keyboard_carries_a_tab_to_an_empty_panes_edge() {
    let mut harness = harness(closed());
    harness.get_by_label("Hierarchy").focus();
    harness.run_steps(2);
    harness.key_press(Key::Space);
    harness.run_steps(2);
    // the empty panes' drop edges stand while it is carried
    for _ in 0..4 {
        harness.key_press(Key::ArrowRight);
        harness.run_steps(2);
    }
    harness.key_press(Key::Enter);
    harness.run_steps(3);
    let value = &harness.state().value;
    assert_eq!(value.right.panels, ["hierarchy"], "{value:?}");
    assert_eq!(value.left.panels, ["tweaks"]);
}

#[test]
fn the_keyboard_moves_a_tab_within_its_pane_and_escape_puts_it_back() {
    let mut harness = harness(closed());
    harness.get_by_label("Hierarchy").focus();
    harness.run_steps(2);
    harness.key_press(Key::Enter);
    harness.run_steps(2);
    harness.key_press(Key::ArrowRight);
    harness.run_steps(2);
    harness.key_press(Key::Escape);
    harness.run_steps(2);
    assert_eq!(harness.state().value.left.panels, ["hierarchy", "tweaks"]);
    // picked up again, carried past Tweaks to the pane's end and let go
    harness.key_press(Key::Space);
    harness.run_steps(2);
    harness.key_press(Key::ArrowRight);
    harness.run_steps(2);
    harness.key_press(Key::ArrowRight);
    harness.run_steps(2);
    harness.key_press(Key::Space);
    harness.run_steps(3);
    assert_eq!(harness.state().value.left.panels, ["tweaks", "hierarchy"]);
}

#[test]
fn a_tab_dragged_onto_a_folded_strip_joins_its_pane() {
    let mut given = simple();
    given.left = Some(DockPaneInput::with(["hierarchy", "tweaks"]).folded(true));
    let mut harness = harness(given);
    let from = harness.get_by_label("Scene").rect().center();
    let to = Pos2::new(10.0, 300.0);
    harness.drag_at(from);
    harness.run_steps(1);
    for step in 1..=12 {
        let at = from + (to - from) * (step as f32 / 12.0);
        harness.hover_at(at);
        harness.run_steps(1);
    }
    harness.drop_at(to);
    harness.run_steps(3);
    let value = &harness.state().value;
    assert_eq!(value.left.panels, ["hierarchy", "tweaks", "scene"], "{value:?}");
    assert!(!value.left.folded);
    assert!(value.right.panels.is_empty());
}

#[test]
fn an_edge_goes_back_to_its_default_and_to_its_least() {
    let mut given = simple();
    given.left = Some(DockPaneInput::with(["hierarchy", "tweaks"]).size(400.0));
    let mut harness = harness(given);
    let left_edge = harness
        .get_all_by_label("Resize the pane")
        .min_by(|a, b| a.rect().center().x.total_cmp(&b.rect().center().x))
        .expect("an edge");
    left_edge.focus();
    harness.run_steps(2);
    harness.key_press(Key::Enter);
    harness.run_steps(3);
    assert_eq!(harness.state().value.left.size, 280.0);
    harness.key_press(Key::Home);
    harness.run_steps(3);
    assert_eq!(harness.state().value.left.size, 160.0);
}

#[test]
fn a_panels_action_is_pressed_in_its_panes_header() {
    let mut harness = harness(simple());
    harness.get_by_label("Collapse all").click();
    harness.run_steps(2);
    assert_eq!(
        harness.state().action,
        Some(("hierarchy".to_owned(), "collapse".to_owned()))
    );
}

#[test]
fn a_full_width_bottom_pane_spans_under_the_side_panes() {
    let mut harness = harness(simple());
    harness.state_mut().span = DockBottomSpan::Full;
    harness.run_steps(3);
    let console = harness.get_by_label("Console").rect();
    let hierarchy = harness.get_by_label("Hierarchy").rect();
    // the bottom pane's tabs start at the workspace's left, under the left pane
    assert!(console.left() < hierarchy.left() + 8.0, "{console:?} {hierarchy:?}");
    assert!(console.top() > hierarchy.bottom());
}

#[test]
fn a_layout_held_by_the_part_is_remembered_under_its_name() {
    let mut harness = Harness::builder().with_size([1000.0, 640.0]).build_ui(|ui| {
        let panels = panels();
        let _ = DockLayout::own("dock", &panels)
            .default_value(DockLayoutInput {
                right: Some(DockPaneInput::with(["scene"])),
                ..Default::default()
            })
            .remember("scene-editor")
            .show(ui, &mut Nothing);
    });
    harness.run_steps(2);
    let kept = harness
        .ctx
        .data_mut(|d| d.get_persisted::<DockLayoutValue>(dock_layout_storage_id("scene-editor")));
    let kept = kept.expect("remembered");
    assert_eq!(kept.right.panels, ["scene"]);
    // a layout remembered before is the one drawn
    let mut moved = kept.clone();
    moved.right.panels.clear();
    moved.bottom.panels = vec!["scene".into()];
    moved.bottom.active = Some("scene".into());
    harness
        .ctx
        .data_mut(|d| d.insert_persisted(dock_layout_storage_id("scene-editor"), moved));
    harness.run_steps(2);
    let kept = harness
        .ctx
        .data_mut(|d| d.get_persisted::<DockLayoutValue>(dock_layout_storage_id("scene-editor")))
        .expect("remembered");
    assert_eq!(kept.bottom.panels, ["scene"]);
    assert_eq!(kept.maximized, None::<DockSide>);
}

/// Drags from `from` to `to` in steps, as a hand does.
/// Two clicks a step apart, within egui's double click's time.
fn double_click(harness: &mut Harness<'static, Held>, at: Pos2) {
    harness.hover_at(at);
    harness.run_steps(1);
    for _ in 0..2 {
        for pressed in [true, false] {
            harness.event(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
        }
        harness.run_steps(1);
    }
    harness.run_steps(2);
}

fn drag(harness: &mut Harness<'static, Held>, from: Pos2, to: Pos2) {
    harness.drag_at(from);
    harness.run_steps(1);
    for step in 1..=12 {
        harness.hover_at(from + (to - from) * (step as f32 / 12.0));
        harness.run_steps(1);
    }
    harness.drop_at(to);
    harness.run_steps(3);
}

#[test]
fn a_tab_dragged_onto_an_empty_panes_edge_starts_the_pane() {
    let mut harness = harness(DockLayoutInput {
        left: Some(DockPaneInput::with(["hierarchy", "tweaks"])),
        bottom: Some(DockPaneInput::with(["console"])),
        closed: vec!["scene".into()],
        ..Default::default()
    });
    let from = harness.get_by_label("Tweaks").rect().center();
    drag(&mut harness, from, Pos2::new(990.0, 200.0));
    let value = &harness.state().value;
    assert_eq!(value.right.panels, ["tweaks"], "{value:?}");
    assert_eq!(value.left.panels, ["hierarchy"]);
}

#[test]
fn a_strips_button_drags_its_panel_into_a_pane() {
    let mut given = simple();
    given.left = Some(DockPaneInput::with(["hierarchy", "tweaks"]).folded(true));
    let mut harness = harness(given);
    let from = harness.get_by_label("Tweaks").rect().center();
    drag(&mut harness, from, Pos2::new(900.0, 200.0));
    let value = &harness.state().value;
    assert_eq!(value.right.panels, ["scene", "tweaks"], "{value:?}");
    assert_eq!(value.left.panels, ["hierarchy"]);
}

#[test]
fn a_double_click_on_an_edge_puts_the_pane_back_to_its_default() {
    let mut given = simple();
    given.right = Some(DockPaneInput::with(["scene"]).size(240.0));
    let mut harness = harness(given);
    let edge = harness
        .get_all_by_label("Resize the pane")
        .max_by(|a, b| a.rect().center().x.total_cmp(&b.rect().center().x))
        .expect("an edge")
        .rect()
        .center();
    double_click(&mut harness, edge);
    assert_eq!(harness.state().value.right.size, 300.0);
}

#[test]
fn a_tab_is_named_in_its_titles_own_case() {
    let harness = harness(simple());
    // drawn in capitals, said as the title is written, as the web's tab under `uppercase`
    harness.get_by_role_and_label(egui::accesskit::Role::Tab, "Console");
    assert!(
        harness.query_by_label("CONSOLE").is_none(),
        "no capitals in the tab's name"
    );
}

#[test]
fn a_tab_dropped_on_the_documents_goes_back() {
    let mut harness = harness(simple());
    let from = harness.get_by_label("Tweaks").rect().center();
    drag(&mut harness, from, Pos2::new(500.0, 200.0));
    let value = &harness.state().value;
    assert_eq!(value.left.panels, ["hierarchy", "tweaks"], "{value:?}");
    assert_eq!(value.right.panels, ["scene"]);
}

#[test]
fn a_tab_dragged_onto_another_tab_lands_before_it() {
    let mut harness = harness(simple());
    let from = harness.get_by_label("Console").rect().center();
    let to = harness.get_by_label("Tweaks").rect().center();
    drag(&mut harness, from, to);
    let value = &harness.state().value;
    assert_eq!(value.left.panels, ["hierarchy", "console", "tweaks"], "{value:?}");
    assert!(value.bottom.panels.is_empty());
}

/// A finger on the screen at `at`, as a platform says it: a touch, and the pointer it moves.
fn finger(harness: &mut Harness<'static, Held>, phase: egui::TouchPhase, at: Pos2) {
    harness.event(egui::Event::Touch {
        device_id: egui::TouchDeviceId(0),
        id: egui::TouchId(0),
        phase,
        pos: at,
        force: None,
    });
    harness.event(egui::Event::PointerMoved(at));
    match phase {
        egui::TouchPhase::Start | egui::TouchPhase::End => harness.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed: phase == egui::TouchPhase::Start,
            modifiers: egui::Modifiers::NONE,
        }),
        _ => {}
    }
}

/// A finger laid on `from`, held still for `hold` frames, moved to `to` in steps and lifted.
fn finger_drag(harness: &mut Harness<'static, Held>, from: Pos2, to: Pos2, hold: usize) {
    finger(harness, egui::TouchPhase::Start, from);
    harness.run_steps(1);
    harness.run_steps(hold);
    for step in 1..=12 {
        finger(
            harness,
            egui::TouchPhase::Move,
            from + (to - from) * (step as f32 / 12.0),
        );
        harness.run_steps(1);
    }
    finger(harness, egui::TouchPhase::End, to);
    harness.run_steps(3);
}

#[test]
fn a_finger_swiping_over_a_tab_drags_nothing() {
    let mut harness = harness(DockLayoutInput {
        left: Some(DockPaneInput::with(["hierarchy", "tweaks"])),
        closed: vec!["scene".into(), "console".into()],
        ..Default::default()
    });
    let from = harness.get_by_label("Tweaks").rect().center();
    finger_drag(&mut harness, from, Pos2::new(990.0, 200.0), 0);
    let value = &harness.state().value;
    assert_eq!(value.left.panels, ["hierarchy", "tweaks"], "{value:?}");
    assert!(value.right.panels.is_empty());
}

#[test]
fn a_finger_held_still_on_a_tab_picks_it_up() {
    let mut harness = harness(DockLayoutInput {
        left: Some(DockPaneInput::with(["hierarchy", "tweaks"])),
        closed: vec!["scene".into(), "console".into()],
        ..Default::default()
    });
    let from = harness.get_by_label("Tweaks").rect().center();
    // 400 ms still, past the 300 ms hold
    finger_drag(&mut harness, from, Pos2::new(990.0, 200.0), 24);
    let value = &harness.state().value;
    assert_eq!(value.right.panels, ["tweaks"], "{value:?}");
    assert_eq!(value.left.panels, ["hierarchy"]);
}

#[test]
fn a_finger_held_still_on_a_strips_button_picks_it_up() {
    let mut given = simple();
    given.left = Some(DockPaneInput::with(["hierarchy", "tweaks"]).folded(true));
    let mut harness = harness(given);
    let from = harness.get_by_label("Tweaks").rect().center();
    finger_drag(&mut harness, from, Pos2::new(900.0, 200.0), 0);
    assert_eq!(harness.state().value.left.panels, ["hierarchy", "tweaks"], "a swipe");
    finger_drag(&mut harness, from, Pos2::new(900.0, 200.0), 24);
    let value = &harness.state().value;
    assert_eq!(value.right.panels, ["scene", "tweaks"], "{value:?}");
    assert_eq!(value.left.panels, ["hierarchy"]);
}

#[test]
fn a_narrow_panes_tabs_stand_as_their_icons() {
    let mut given = simple();
    given.left = Some(DockPaneInput::with(["hierarchy", "tweaks"]).size(160.0));
    let harness = harness(given);
    for name in ["Hierarchy", "Tweaks"] {
        let tab = harness.get_by_role_and_label(egui::accesskit::Role::Tab, name).rect();
        assert!((tab.width() - 32.0).abs() < 0.5, "{name}: {tab:?}");
    }
    // a wide pane keeps its titles
    let console = harness
        .get_by_role_and_label(egui::accesskit::Role::Tab, "Console")
        .rect();
    assert!(console.width() > 40.0, "{console:?}");
}

#[test]
fn a_remembered_layout_follows_another_window_drawing_it() {
    let mut harness = Harness::builder().with_size([1000.0, 1280.0]).build_ui(|ui| {
        let panels = panels();
        for (id, top) in [("first", 0.0), ("second", 640.0)] {
            let rect = egui::Rect::from_min_size(egui::pos2(0.0, top), egui::vec2(1000.0, 640.0));
            let mut room = ui.new_child(egui::UiBuilder::new().max_rect(rect));
            let _ = DockLayout::own(id, &panels)
                .default_value(simple())
                .remember("shared")
                .show(&mut room, &mut Nothing);
        }
    });
    harness.run_steps(2);
    // the first window's left pane folded from its fold button
    harness
        .get_all_by_label("Fold")
        .min_by(|a, b| {
            let (a, b) = (a.rect().center(), b.rect().center());
            (a.y, a.x).partial_cmp(&(b.y, b.x)).expect("ordered")
        })
        .expect("a fold button")
        .click();
    harness.run_steps(3);
    // both windows draw the left pane as its strip now: its open button, twice
    assert_eq!(harness.get_all_by_label("Open the left pane").count(), 2);
}
