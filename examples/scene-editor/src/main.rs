//! Run: `cargo run -p scene-editor`

fn main() -> eframe::Result {
    // the console's stamps in the local time, as the web's `Date` writes them
    if let Ok(offset) = time::UtcOffset::current_local_offset() {
        scene_editor::console::set_local_offset(i64::from(offset.whole_seconds()) * 1000);
    }
    let options = eframe::NativeOptions {
        viewport: sokkel_egui::desktop_viewport(
            eframe::egui::ViewportBuilder::default().with_inner_size([1440.0, 900.0]),
        ),
        ..Default::default()
    };
    eframe::run_native(
        "Scene editor",
        options,
        Box::new(|cc| {
            // the scene's canvas draws on the GPU: its pipelines are made once, here
            if let Some(render_state) = &cc.wgpu_render_state {
                sokkel_egui_scene::install(render_state);
            }
            Ok(Box::new(scene_editor::SceneApp::new(cc)))
        }),
    )
}
