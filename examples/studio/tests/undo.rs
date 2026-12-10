//! One undo for the text and the graph: the editor's own undo and redo keys go to the text's
//! history, which the graph's edits are kept in too, as the web's shared document.

use eframe::egui::{self, Event, Key, Modifiers};
use egui_kittest::Harness;
use sokkel_egui::Appearance;
use studio::StudioApp;
use studio::app::DEMO_START;

const FILE: &str = "harbor-nightly-export";

fn harness() -> Harness<'static, StudioApp> {
    let mut app = StudioApp::at(DEMO_START, Appearance::default());
    app.go(&format!("file/{FILE}"));
    let mut harness = Harness::builder().with_size([1440.0, 900.0]).build_ui_state(
        |ui, app: &mut StudioApp| {
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(ui, |ui| app.show(ui));
        },
        app,
    );
    harness.run_steps(4);
    harness
}

fn text(harness: &mut Harness<'static, StudioApp>) -> String {
    harness.state_mut().backend.doc_for(FILE).unwrap_or_default().to_owned()
}

#[test]
fn the_editors_undo_is_the_texts_history() {
    let mut harness = harness();
    let before = text(&mut harness);
    let editor = egui::Id::unique(("pipeline", FILE, false)).with("text");
    harness.ctx.memory_mut(|m| m.request_focus(editor));
    harness.run_steps(2);
    harness.event(Event::Text("x".into()));
    harness.run_steps(2);
    let typed = text(&mut harness);
    assert_ne!(typed, before, "the editor took the typing");
    // a change the graph makes, kept in the same history
    let graph = typed.replacen("max_rejected: 10", "max_rejected: 12", 1);
    assert_ne!(graph, typed);
    {
        let app = harness.state_mut();
        let history = app
            .canvases
            .get_mut(FILE)
            .and_then(|c| c.history.as_mut())
            .expect("the text's history");
        history.set(graph.clone(), None);
        app.backend.edit(FILE, &graph);
    }
    harness.run_steps(2);
    harness.ctx.memory_mut(|m| m.request_focus(editor));
    harness.run_steps(2);
    // the editor's Mod-Z takes back the graph's change, then the typing
    harness.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    harness.run_steps(2);
    assert_eq!(text(&mut harness), typed);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    harness.run_steps(2);
    assert_eq!(text(&mut harness), before);
    // and Mod-Shift-Z brings them back in order
    harness.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z);
    harness.run_steps(2);
    assert_eq!(text(&mut harness), typed);
}

/// The value tried against a schema shows as typed and is kept once typing has stopped for half a
/// second, as the web's.
#[test]
fn the_tried_value_is_kept_after_typing_stops() {
    const SCHEMA: &str = "harbor-order-schema";
    let mut app = StudioApp::at(DEMO_START, Appearance::default());
    app.go(&format!("file/{SCHEMA}"));
    let mut harness = Harness::builder()
        .with_size([1440.0, 900.0])
        .with_step_dt(0.1)
        .build_ui_state(
            |ui, app: &mut StudioApp| {
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE)
                    .show(ui, |ui| app.show(ui));
            },
            app,
        );
    harness.run_steps(4);
    let kept =
        |harness: &mut Harness<'static, StudioApp>| harness.state_mut().backend.sample(SCHEMA).map(str::to_owned);
    let before = kept(&mut harness);
    let editor = egui::Id::unique(("schema-value", SCHEMA)).with("text");
    harness.ctx.memory_mut(|m| m.request_focus(editor));
    harness.run_steps(1);
    harness.event(Event::Text("x".into()));
    harness.run_steps(2);
    let typed = harness.state_mut().views.get(SCHEMA).and_then(|v| v.tried.clone());
    assert!(
        typed.as_deref().is_some_and(|t| t.contains('x')),
        "the value shows as typed"
    );
    assert_eq!(kept(&mut harness), before, "not kept while typing goes on");
    harness.run_steps(5);
    assert_eq!(kept(&mut harness), typed, "kept half a second after typing stopped");
}
