//! sokkel-ui's scene add-on drawn with egui: a 3D viewport of the app's objects (`SceneCanvas`), the
//! bars over it (`ViewportOverlay` with `TransformTools`, `TransformSpace` and `AxisGizmo`), and
//! the handles that move, turn and size the selected object.
//!
//! The scene is drawn on wgpu, the GPU stack egui itself draws with, through egui's paint
//! callbacks: no engine of its own. Call [`install`] once with egui's render state (eframe's
//! `cc.wgpu_render_state`) before the first canvas is drawn.

mod canvas;
mod context;
mod geometry;
mod gizmo;
mod gpu;
mod handles;
mod overlay;
mod scene;
mod tools;
mod view;
mod world;

pub use canvas::{CLICK_SLOP, SceneCanvas, SceneCanvasResponse, SceneCanvasWords, SceneStatus};
pub use context::{OverlayContext, SceneContext};
pub use gizmo::{AxisGizmo, AxisGizmoResponse, AxisGizmoWords, GizmoSize};
pub use handles::{SceneSnap, TransformSpaceValue};
pub use overlay::{OVERLAY_INSET, ViewportOverlay, ViewportPlacement};
pub use scene::{SceneMesh, SceneObject, SceneShape, SceneTransform, ShapeKind};
pub use tools::{
    SceneTool, ToolSize, TransformSpace, TransformSpaceResponse, TransformSpaceWords, TransformTools,
    TransformToolsResponse, TransformToolsWords,
};
pub use view::{GizmoEnd, Orientation, SceneCamera, SceneView, gizmo_ends, look_orientation, rotate};

/// Makes the scene's pipelines on egui's wgpu device, once, before any `SceneCanvas` is drawn.
///
/// An eframe app calls it from its creator with `cc.wgpu_render_state`; a test makes a render state
/// (`egui_kittest::wgpu::create_render_state`), calls this, and hands the state to its harness with
/// `WgpuTestRenderer::from_render_state`. Without it a canvas says it cannot draw the scene.
pub fn install(render_state: &egui_wgpu::RenderState) {
    gpu::install(render_state);
    canvas::INSTALLED.store(true, std::sync::atomic::Ordering::Relaxed);
}

/// `text` in a text size at a weight on the variable face's `wght` axis, laid out on one line.
pub(crate) fn galley(
    ui: &egui::Ui,
    text: sokkel_egui::TextSpec,
    weight: f32,
    words: &str,
    color: egui::Color32,
) -> std::sync::Arc<egui::Galley> {
    let mut format = egui::TextFormat {
        font_id: egui::FontId::proportional(text.size),
        color,
        line_height: Some(text.line_height),
        ..Default::default()
    };
    format.coords.push("wght", weight);
    let job = egui::text::LayoutJob::single_section(words.to_owned(), format);
    ui.fonts_mut(|f| f.layout_job(job))
}
