//! The editor's screens as the web's are shot (`parity/scene-editor.json`), at 1440 by 900 on the
//! parity day: `bun scripts/parity.ts board scene-editor` puts them beside the web's. The scene, in
//! the dark, a script open, the chat, and the settings.

use egui_kittest::kittest::Queryable;
use egui_kittest::wgpu::{WgpuTestRenderer, create_render_state, default_wgpu_setup};
use egui_kittest::{Harness, SnapshotResults};
use scene_editor::SceneApp;
use scene_editor::app::DEMO_START;
use sokkel_egui::{Appearance, Scheme};

pub fn render(path: &str, scheme: Scheme) -> Harness<'static, SceneApp> {
    let appearance = Appearance {
        scheme,
        ..Appearance::default()
    };
    let mut app = SceneApp::at(DEMO_START, appearance);
    app.go(path);
    // the scene's pipelines on the harness's own GPU, as the app makes them on eframe's
    let render_state = create_render_state(default_wgpu_setup(), egui_wgpu::RendererOptions::PREDICTABLE);
    sokkel_egui_scene::install(&render_state);
    let mut harness = Harness::builder()
        .with_size([1440.0, 900.0])
        .renderer(WgpuTestRenderer::from_render_state(render_state))
        .build_ui_state(
            |ui, app: &mut SceneApp| {
                eframe::egui::CentralPanel::default()
                    .frame(eframe::egui::Frame::NONE)
                    .show(ui, |ui| app.show(ui));
            },
            app,
        );
    harness.run_steps(4);
    harness
}

#[test]
fn every_screen() {
    let mut results = SnapshotResults::new();

    let mut harness = render("", Scheme::Light);
    results.add(harness.try_snapshot("scene_editor"));

    let mut harness = render("", Scheme::Dark);
    results.add(harness.try_snapshot("scene_editor_dark"));

    // the project's tab, and beam.lua opened from it
    let mut harness = render("", Scheme::Light);
    harness.get_by_label("Project").click();
    harness.run_steps(2);
    harness
        .state_mut()
        .editor
        .as_mut()
        .expect("the editor is open")
        .open_script("beam.lua");
    harness.run_steps(4);
    results.add(harness.try_snapshot("scene_editor_script"));

    let mut harness = render("", Scheme::Light);
    harness.get_by_label("Chat").click();
    harness.run_steps(4);
    results.add(harness.try_snapshot("scene_editor_chat"));

    let mut harness = render("settings", Scheme::Light);
    results.add(harness.try_snapshot("scene_editor_settings"));
}
