//! What a `SceneCanvas` shares with the bars drawn over it, as the web's `SceneContext`: while the
//! canvas draws its overlays, a bar left without a value of its own reads the canvas's tool, space,
//! view and camera from here and asks it to change them; the canvas hears the asks once its
//! overlays are drawn and says them in its response. The same for a `ViewportOverlay`: the pieces
//! in it read the side facing into the viewport and the way it runs.

use egui::{Context, Id};

use crate::handles::TransformSpaceValue;
use crate::tools::SceneTool;
use crate::view::{Orientation, SceneView};

/// The canvas a bar stands over, while the canvas draws its overlays.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Shared {
    pub tool: SceneTool,
    pub space: TransformSpaceValue,
    pub view: SceneView,
    pub orientation: Orientation,
    pub asked: Asked,
}

/// What the bars asked of the canvas while it drew them.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Asked {
    pub tool: Option<SceneTool>,
    pub space: Option<TransformSpaceValue>,
    pub view: Option<SceneView>,
    pub frame: bool,
}

fn scenes() -> Id {
    Id::unique("sokkel-egui-scene-current")
}

fn overlays() -> Id {
    Id::unique("sokkel-egui-scene-overlay")
}

/// Runs `add` with the canvas `id` as the one its bars stand over, `shared` what it shares; gives
/// back what they asked.
pub(crate) fn with_scene<R>(ctx: &Context, id: Id, shared: Shared, add: impl FnOnce() -> R) -> (R, Asked) {
    let key = id.with("shared");
    ctx.data_mut(|d| {
        d.insert_temp(key, shared);
        d.get_temp_mut_or_default::<Vec<Id>>(scenes()).push(id);
    });
    let result = add();
    let asked = ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<Vec<Id>>(scenes()).pop();
        d.get_temp::<Shared>(key).map(|s| s.asked).unwrap_or_default()
    });
    (result, asked)
}

/// A handle on the canvas a bar is drawn over, as the web's `useScene`: its tool, space, view and
/// camera, and asks to change them. `None` outside a canvas's overlays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SceneContext {
    id: Id,
}

impl SceneContext {
    /// The canvas whose overlays are being drawn, if any.
    pub fn current(ctx: &Context) -> Option<SceneContext> {
        ctx.data(|d| d.get_temp::<Vec<Id>>(scenes()).and_then(|stack| stack.last().copied()))
            .map(|id| SceneContext { id })
    }

    fn shared(&self, ctx: &Context) -> Option<Shared> {
        ctx.data(|d| d.get_temp::<Shared>(self.id.with("shared")))
    }

    fn ask(&self, ctx: &Context, change: impl FnOnce(&mut Shared)) {
        let key = self.id.with("shared");
        let mut shared = ctx.data(|d| d.get_temp::<Shared>(key));
        if let Some(shared) = shared.as_mut() {
            change(shared);
            let shared = shared.clone();
            ctx.data_mut(|d| d.insert_temp(key, shared));
        }
    }

    /// The canvas's tool.
    pub fn tool(&self, ctx: &Context) -> SceneTool {
        self.shared(ctx).map(|s| s.tool).unwrap_or_default()
    }

    /// Asks the canvas to take `tool`, as a press on a tool bar in it does.
    pub fn set_tool(&self, ctx: &Context, tool: SceneTool) {
        self.ask(ctx, |s| {
            s.tool = tool;
            s.asked.tool = Some(tool);
        });
    }

    pub fn space(&self, ctx: &Context) -> TransformSpaceValue {
        self.shared(ctx).map(|s| s.space).unwrap_or_default()
    }

    pub fn set_space(&self, ctx: &Context, space: TransformSpaceValue) {
        self.ask(ctx, |s| {
            s.space = space;
            s.asked.space = Some(space);
        });
    }

    pub fn view(&self, ctx: &Context) -> SceneView {
        self.shared(ctx).map(|s| s.view).unwrap_or_default()
    }

    /// Asks the canvas to look down `view`, as the axis gizmo in it does.
    pub fn set_view(&self, ctx: &Context, view: SceneView) {
        self.ask(ctx, |s| {
            s.view = view;
            s.asked.view = Some(view);
        });
    }

    /// The canvas's camera's turn.
    pub fn orientation(&self, ctx: &Context) -> Option<Orientation> {
        self.shared(ctx).map(|s| s.orientation)
    }

    /// Asks the canvas to bring the selected object, or the whole scene, into view, as F does.
    pub fn frame(&self, ctx: &Context) {
        self.ask(ctx, |s| s.asked.frame = true);
    }
}

/// The bar a piece stands in: the side facing into the viewport, which its tooltips open toward,
/// and the way it runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OverlayContext {
    pub inward: egui::Direction,
    pub vertical: bool,
}

impl OverlayContext {
    /// The overlay whose pieces are being drawn, if any.
    pub fn current(ctx: &Context) -> Option<OverlayContext> {
        ctx.data(|d| {
            d.get_temp::<Vec<OverlayContext>>(overlays())
                .and_then(|stack| stack.last().copied())
        })
    }

    pub(crate) fn with<R>(self, ctx: &Context, add: impl FnOnce() -> R) -> R {
        ctx.data_mut(|d| d.get_temp_mut_or_default::<Vec<OverlayContext>>(overlays()).push(self));
        let result = add();
        ctx.data_mut(|d| {
            d.get_temp_mut_or_default::<Vec<OverlayContext>>(overlays()).pop();
        });
        result
    }

    /// Where a tooltip on a piece opens: into the viewport.
    pub fn tooltip_align(&self) -> egui::RectAlign {
        match self.inward {
            egui::Direction::LeftToRight => egui::RectAlign::RIGHT,
            egui::Direction::RightToLeft => egui::RectAlign::LEFT,
            egui::Direction::TopDown => egui::RectAlign::BOTTOM,
            egui::Direction::BottomUp => egui::RectAlign::TOP,
        }
    }
}
