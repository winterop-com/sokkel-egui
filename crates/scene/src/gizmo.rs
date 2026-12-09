//! sokkel-ui's `AxisGizmo`: the axes of a 3D viewport, turned as its camera is.

use egui::{Align2, Color32, Id, Rect, Response, Sense, Stroke, Ui, pos2, vec2};
use sokkel_egui::{Catalog, Weight, tokens};

use crate::context::SceneContext;
use crate::view::{Orientation, SceneView, gizmo_ends, look_orientation};

/// The face's radius in its own units, and how far out the ends stand.
const FACE: f32 = 35.0;
const REACH: f32 = 26.0;

/// The words of the axis gizmo (`axisGizmo.*`): its name, and each view's.
#[derive(Clone, Debug, PartialEq)]
pub struct AxisGizmoWords {
    pub label: String,
    pub persp: String,
    pub top: String,
    pub bottom: String,
    pub front: String,
    pub back: String,
    pub right: String,
    pub left: String,
}

impl Default for AxisGizmoWords {
    fn default() -> Self {
        Self {
            label: "View axes".into(),
            persp: "Perspective".into(),
            top: "Top".into(),
            bottom: "Bottom".into(),
            front: "Front".into(),
            back: "Back".into(),
            right: "Right".into(),
            left: "Left".into(),
        }
    }
}

impl AxisGizmoWords {
    pub fn from_catalog(catalog: &Catalog) -> Self {
        let english = Self::default();
        let word = |id: &str, english: &str| catalog.word(&format!("axisGizmo.{id}"), english);
        Self {
            label: word("label", &english.label),
            persp: word("persp", &english.persp),
            top: word("top", &english.top),
            bottom: word("bottom", &english.bottom),
            front: word("front", &english.front),
            back: word("back", &english.back),
            right: word("right", &english.right),
            left: word("left", &english.left),
        }
    }

    /// The view's word.
    pub fn of(&self, view: SceneView) -> &str {
        match view {
            SceneView::Persp => &self.persp,
            SceneView::Top => &self.top,
            SceneView::Bottom => &self.bottom,
            SceneView::Front => &self.front,
            SceneView::Back => &self.back,
            SceneView::Right => &self.right,
            SceneView::Left => &self.left,
        }
    }
}

/// The gizmo's width: 56 (sm) or 72 (md).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GizmoSize {
    Sm,
    #[default]
    Md,
}

/// What a gizmo said this frame.
#[derive(Debug)]
pub struct AxisGizmoResponse {
    pub response: Response,
    /// The view an end was pressed for: `onViewChange`.
    pub view_change: Option<SceneView>,
}

/// The axes of a 3D viewport, turned as its camera is, after sokkel-ui's `AxisGizmo`: X, Y and Z in
/// their axis colors with their letters, the opposite ends faint, the nearer drawn over the
/// farther, on a round face (`popover/70` with a `border` edge). Pressing an end, or Enter or Space
/// on it, looks down that axis (Right, Left, Top, Bottom, Front, Back), and the view's name stands
/// under the gizmo, Perspective while the camera is off the axes. Inside a `SceneCanvas`'s overlays
/// it follows the canvas's camera and turns it; elsewhere it holds the view itself from
/// `default_view` (persp), or follows `view`.
#[must_use = "draw it with `show`"]
pub struct AxisGizmo {
    id: Id,
    view: Option<SceneView>,
    default_view: SceneView,
    orientation: Option<Orientation>,
    hide_label: bool,
    size: GizmoSize,
    words: Option<AxisGizmoWords>,
}

impl AxisGizmo {
    pub fn new(id: impl egui::AsIdSalt) -> Self {
        Self {
            id: Id::unique(("sokkel-axis-gizmo", id)),
            view: None,
            default_view: SceneView::Persp,
            orientation: None,
            hide_label: false,
            size: GizmoSize::Md,
            words: None,
        }
    }

    /// The view named under it, held by the app, which hears `view_change`.
    pub fn view(mut self, view: SceneView) -> Self {
        self.view = Some(view);
        self
    }

    pub fn default_view(mut self, view: SceneView) -> Self {
        self.default_view = view;
        self
    }

    /// The camera's turn, `[x, y, z, w]`, which turns the axes. Inside a canvas and without it, the
    /// canvas's camera; elsewhere the turn of the view.
    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = Some(orientation);
        self
    }

    /// Hides the view's name under the face.
    pub fn hide_label(mut self, hide: bool) -> Self {
        self.hide_label = hide;
        self
    }

    pub fn size(mut self, size: GizmoSize) -> Self {
        self.size = size;
        self
    }

    pub fn words(mut self, words: AxisGizmoWords) -> Self {
        self.words = Some(words);
        self
    }

    pub fn show(self, ui: &mut Ui) -> AxisGizmoResponse {
        let ctx = ui.ctx().clone();
        let t = tokens(&ctx);
        let words = self
            .words
            .clone()
            .unwrap_or_else(|| AxisGizmoWords::from_catalog(&Catalog::of(&ctx)));
        let scene = SceneContext::current(&ctx);
        let own_key = self.id.with("own");
        let own = ctx
            .data(|d| d.get_temp::<SceneView>(own_key))
            .unwrap_or(self.default_view);
        let shown = self.view.unwrap_or_else(|| scene.map_or(own, |s| s.view(&ctx)));
        let turn = self
            .orientation
            .or_else(|| scene.and_then(|s| s.orientation(&ctx)))
            .unwrap_or_else(|| look_orientation(shown.direction()));

        let width = match self.size {
            GizmoSize::Sm => 56.0,
            GizmoSize::Md => 72.0,
        };
        // the face is drawn in its own units, 74 across with its margin, at the size's width
        let unit = width / ((FACE + 2.0) * 2.0);
        let tiny = t.text("2xs");
        let label = (!self.hide_label)
            .then(|| crate::galley(ui, tiny, tiny.weight, words.of(shown), t.color("muted-foreground")));
        let label_size = label.as_ref().map(|g| vec2(g.size().x + 12.0 + 2.0, 16.0 + 2.0));
        let total = vec2(
            label_size.map_or(width, |s| s.x.max(width)),
            width + label_size.map_or(0.0, |s| 4.0 + s.y),
        );
        let (rect, mut group) = ui.allocate_exact_size(total, Sense::hover());
        group.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Group, true, &words.label));
        let center = pos2(rect.center().x, rect.top() + width / 2.0);
        let painter = ui.painter();
        painter.circle(
            center,
            FACE * unit,
            t.color_at("popover", 0.70),
            Stroke::new(1.0, t.color("border")),
        );
        let ink = |axis: usize| t.color(["axis-x", "axis-y", "axis-z"][axis]);
        let ends = gizmo_ends(turn, REACH);
        let mut pressed = None;
        let letter = t.weight(Weight::Semibold);
        for end in &ends {
            let at = center + vec2(end.x, end.y) * unit;
            let radius = if end.sign == 1 { 7.5 } else { 5.0 } * unit;
            let id = self.id.with(end.view.name());
            let response = ui.interact(
                Rect::from_center_size(at, vec2(radius, radius) * 2.0),
                id,
                Sense::click(),
            );
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, words.of(end.view)));
            let hot = response.hovered();
            let color = ink(end.axis);
            if end.sign == 1 {
                let line_end = center + vec2(end.x, end.y) * 0.72 * unit;
                painter.line_segment([center, line_end], Stroke::new(2.0 * unit, color));
                let fill = if hot { brighter(color) } else { color };
                painter.circle(at, radius, fill, Stroke::new(unit, t.color("popover")));
                let glyph = crate::galley(ui, tiny, letter, ["X", "Y", "Z"][end.axis], t.color("background"));
                painter.galley(
                    Align2::CENTER_CENTER.anchor_size(at, glyph.size()).min,
                    glyph,
                    t.color("background"),
                );
            } else {
                painter.circle_filled(at, radius, color.gamma_multiply(if hot { 0.7 } else { 0.4 }));
            }
            if response.has_focus() {
                let width = t.length("focus-ring-width");
                painter.circle_stroke(at, radius + width / 2.0, Stroke::new(width, t.color("ring")));
            }
            if response.clicked() {
                pressed = Some(end.view);
            }
        }
        if let (Some(galley), Some(size)) = (label, label_size) {
            let tag = Rect::from_center_size(pos2(center.x, rect.top() + width + 4.0 + size.y / 2.0), size);
            painter.rect(
                tag,
                t.radius("mini"),
                t.color_at("popover", 0.90),
                Stroke::new(1.0, t.color("border")),
                egui::StrokeKind::Inside,
            );
            painter.galley(
                Align2::CENTER_CENTER.anchor_size(tag.center(), galley.size()).min,
                galley,
                t.color("muted-foreground"),
            );
            // the view's name, read out as it changes
            let said = ui.interact(tag, self.id.with("label"), Sense::hover());
            said.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, words.of(shown)));
        }
        if let Some(view) = pressed {
            if self.view.is_none() {
                match scene {
                    Some(scene) => scene.set_view(&ctx, view),
                    None => ctx.data_mut(|d| {
                        d.insert_temp(own_key, view);
                    }),
                }
            }
            ctx.request_repaint();
        }
        if pressed.is_some() {
            group.mark_changed();
        }
        AxisGizmoResponse {
            response: group,
            view_change: pressed,
        }
    }
}

/// A color a tenth brighter, as the web's `brightness(1.1)`.
fn brighter(color: Color32) -> Color32 {
    let up = |c: u8| ((c as f32) * 1.1).round().min(255.0) as u8;
    Color32::from_rgba_premultiplied(up(color.r()), up(color.g()), up(color.b()), color.a())
}
