//! sokkel-ui's `TransformTools` and `TransformSpace`: the tool bar of a 3D viewport and the switch
//! between world and local axes, on the core's toggle look.

use egui::{Color32, CornerRadius, Id, Rect, Response, Sense, Ui, vec2};
use sokkel_egui::{Catalog, Icon, Tokens, icons, tokens, tooltip_aside, tooltip_keys};

use crate::context::{OverlayContext, SceneContext};
use crate::handles::TransformSpaceValue;

/// What a press in a viewport does: pick, move, rotate or scale the picked object, or draw a box.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SceneTool {
    Select,
    #[default]
    Move,
    Rotate,
    Scale,
    Rect,
}

impl SceneTool {
    pub const ALL: [SceneTool; 5] = [
        SceneTool::Select,
        SceneTool::Move,
        SceneTool::Rotate,
        SceneTool::Scale,
        SceneTool::Rect,
    ];

    /// The tool's name as the web writes it (`select`, `move`, ...).
    pub fn name(self) -> &'static str {
        match self {
            Self::Select => "select",
            Self::Move => "move",
            Self::Rotate => "rotate",
            Self::Scale => "scale",
            Self::Rect => "rect",
        }
    }

    /// The key that picks it while a viewport has focus, as editors share them; the box tool has
    /// none.
    pub fn key(self) -> Option<&'static str> {
        match self {
            Self::Select => Some("Q"),
            Self::Move => Some("W"),
            Self::Rotate => Some("E"),
            Self::Scale => Some("R"),
            Self::Rect => None,
        }
    }

    /// The tool a key picks: the letter alone, in either case.
    pub fn of_key(key: &str) -> Option<SceneTool> {
        let upper = key.to_uppercase();
        Self::ALL.into_iter().find(|tool| tool.key() == Some(upper.as_str()))
    }

    fn icon(self) -> Icon {
        match self {
            Self::Select => Icon::MousePointer2,
            Self::Move => Icon::Move,
            Self::Rotate => Icon::Rotate3d,
            Self::Scale => Icon::Scaling,
            Self::Rect => Icon::SquareDashed,
        }
    }
}

/// A bar's step: a small control's height, the default in a viewport's bar, or a control's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToolSize {
    #[default]
    Sm,
    Md,
}

impl ToolSize {
    fn height(self, ctx: &egui::Context, t: &Tokens) -> f32 {
        let height = t.density(match self {
            Self::Sm => "control-sm",
            Self::Md => "control",
        });
        if sokkel_egui::is_phone(ctx) {
            height.max(t.length("spacing-finger"))
        } else {
            height
        }
    }

    fn icon(self) -> f32 {
        match self {
            Self::Sm => 14.0,
            Self::Md => 16.0,
        }
    }

    /// The toggle's corners: the control's, at most 12 at sm.
    fn radius(self, t: &Tokens) -> CornerRadius {
        let radius = t.radius("control");
        match self {
            Self::Sm => CornerRadius::same(radius.nw.min(12)),
            Self::Md => radius,
        }
    }
}

/// The words of the tool bar (`transformTools.*`).
#[derive(Clone, Debug, PartialEq)]
pub struct TransformToolsWords {
    pub label: String,
    pub select: String,
    pub move_tool: String,
    pub rotate: String,
    pub scale: String,
    pub rect: String,
}

impl Default for TransformToolsWords {
    fn default() -> Self {
        Self {
            label: "Tools".into(),
            select: "Select".into(),
            move_tool: "Move".into(),
            rotate: "Rotate".into(),
            scale: "Scale".into(),
            rect: "Rect".into(),
        }
    }
}

impl TransformToolsWords {
    pub fn from_catalog(catalog: &Catalog) -> Self {
        let english = Self::default();
        Self {
            label: catalog.word("transformTools.label", &english.label),
            select: catalog.word("transformTools.select", &english.select),
            move_tool: catalog.word("transformTools.move", &english.move_tool),
            rotate: catalog.word("transformTools.rotate", &english.rotate),
            scale: catalog.word("transformTools.scale", &english.scale),
            rect: catalog.word("transformTools.rect", &english.rect),
        }
    }

    fn of(&self, tool: SceneTool) -> &str {
        match tool {
            SceneTool::Select => &self.select,
            SceneTool::Move => &self.move_tool,
            SceneTool::Rotate => &self.rotate,
            SceneTool::Scale => &self.scale,
            SceneTool::Rect => &self.rect,
        }
    }
}

/// What a tool bar said this frame.
#[derive(Debug)]
pub struct TransformToolsResponse {
    pub response: Response,
    /// The tool a press picked: `onValueChange`.
    pub value_change: Option<SceneTool>,
}

/// The tool bar of a 3D viewport, after sokkel-ui's `TransformTools`: select, move, rotate, scale
/// and rect as icon buttons 2 apart, one pressed (`primary/15` with its icon in `primary-ink`),
/// each named in a tooltip with the key that picks it in a `SceneCanvas` (Q, W, E, R), opening into
/// the viewport. Inside a canvas's overlays and without `value` it shows and sets the canvas's own
/// tool, so the keys and the bar agree; elsewhere it holds the tool itself from `default_value`
/// (move), or follows `value`. The arrows move the focus along it, wrapping.
#[must_use = "draw it with `show`"]
pub struct TransformTools {
    id: Id,
    value: Option<SceneTool>,
    default_value: SceneTool,
    tools: Vec<SceneTool>,
    vertical: Option<bool>,
    size: ToolSize,
    words: Option<TransformToolsWords>,
}

impl TransformTools {
    pub fn new(id: impl egui::AsIdSalt) -> Self {
        Self {
            id: Id::unique(("sokkel-transform-tools", id)),
            value: None,
            default_value: SceneTool::Move,
            tools: SceneTool::ALL.to_vec(),
            vertical: None,
            size: ToolSize::Sm,
            words: None,
        }
    }

    /// The tool in use, held by the app, which hears `value_change`.
    pub fn value(mut self, tool: SceneTool) -> Self {
        self.value = Some(tool);
        self
    }

    pub fn default_value(mut self, tool: SceneTool) -> Self {
        self.default_value = tool;
        self
    }

    /// The tools offered, in this order; all five by default.
    pub fn tools(mut self, tools: impl IntoIterator<Item = SceneTool>) -> Self {
        self.tools = tools.into_iter().collect();
        self
    }

    /// The buttons run down (`true`) or across; the bar's way inside a `ViewportOverlay`, else down.
    pub fn vertical(mut self, vertical: bool) -> Self {
        self.vertical = Some(vertical);
        self
    }

    pub fn size(mut self, size: ToolSize) -> Self {
        self.size = size;
        self
    }

    pub fn words(mut self, words: TransformToolsWords) -> Self {
        self.words = Some(words);
        self
    }

    pub fn show(self, ui: &mut Ui) -> TransformToolsResponse {
        let ctx = ui.ctx().clone();
        let t = tokens(&ctx);
        let words = self
            .words
            .clone()
            .unwrap_or_else(|| TransformToolsWords::from_catalog(&Catalog::of(&ctx)));
        let scene = SceneContext::current(&ctx);
        let bar = OverlayContext::current(&ctx);
        let own_key = self.id.with("own");
        let own = ctx
            .data(|d| d.get_temp::<SceneTool>(own_key))
            .unwrap_or(self.default_value);
        let shown = self.value.or_else(|| scene.map(|s| s.tool(&ctx))).unwrap_or(own);
        let vertical = self.vertical.or(bar.map(|b| b.vertical)).unwrap_or(true);
        let align = bar.map_or(
            if vertical {
                egui::RectAlign::RIGHT
            } else {
                egui::RectAlign::BOTTOM
            },
            |b| b.tooltip_align(),
        );
        let height = self.size.height(&ctx, &t);
        let radius = self.size.radius(&t);
        let gap = 2.0;
        let count = self.tools.len() as f32;
        let total = if vertical {
            vec2(height, height * count + gap * (count - 1.0).max(0.0))
        } else {
            vec2(height * count + gap * (count - 1.0).max(0.0), height)
        };
        let (rect, group) = ui.allocate_exact_size(total, Sense::hover());
        group.widget_info(|| egui::WidgetInfo::labeled(egui::Role::RadioGroup, true, &words.label));
        let mut picked = None;
        let mut focused = None;
        let ids: Vec<Id> = self.tools.iter().map(|tool| self.id.with(tool.name())).collect();
        // one Tab stop, as the web's toggle group's roving focus: the tool with the focus, else the
        // pressed one (the first when the pressed one is not offered); Tab from it leaves the bar
        let has_focus = |id: &Id| ctx.memory(|m| m.has_focus(*id));
        let stop = ids
            .iter()
            .position(has_focus)
            .or_else(|| self.tools.iter().position(|&tool| tool == shown))
            .unwrap_or(0);
        for (at, &tool) in self.tools.iter().enumerate() {
            let offset = at as f32 * (height + gap);
            let cell = Rect::from_min_size(
                rect.min + if vertical { vec2(0.0, offset) } else { vec2(offset, 0.0) },
                vec2(height, height),
            );
            let pressed = tool == shown;
            let sense = if at == stop { Sense::click() } else { Sense::CLICK };
            let response = ui.interact(cell, ids[at], sense);
            response.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, pressed, words.of(tool)));
            paint_toggle(ui, &t, cell, radius, &response, pressed, true);
            let ink = if pressed {
                t.color("primary-ink")
            } else {
                t.color("foreground")
            };
            icons::paint(ui.painter(), cell.center(), tool.icon(), self.size.icon(), ink);
            if response.clicked() && !pressed {
                picked = Some(tool);
            }
            if response.has_focus() {
                focused = Some(at);
            }
            let name = words.of(tool).to_owned();
            match tool.key() {
                Some(key) => tooltip_keys(response, name, key, align),
                None => tooltip_aside(response, name, align),
            };
        }
        // the arrows move the focus along the bar, wrapping
        if let Some(at) = focused {
            let n = ids.len();
            let (next, back) = ctx.input_mut(|i| {
                let next = i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown)
                    | i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowRight);
                let back = i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp)
                    | i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowLeft);
                (next, back)
            });
            if next {
                ctx.memory_mut(|m| m.request_focus(ids[(at + 1) % n]));
            } else if back {
                ctx.memory_mut(|m| m.request_focus(ids[(at + n - 1) % n]));
            }
        }
        if let Some(tool) = picked {
            if self.value.is_none() {
                match scene {
                    Some(scene) => scene.set_tool(&ctx, tool),
                    None => ctx.data_mut(|d| {
                        d.insert_temp(own_key, tool);
                    }),
                }
            }
            ctx.request_repaint();
        }
        TransformToolsResponse {
            response: group,
            value_change: picked,
        }
    }
}

/// The toggle's ground and focus outline, as the core's toggle draws them: `hover` under the
/// pointer, and pressed `primary/15` (a tool) or `muted` (a toggle).
fn paint_toggle(ui: &Ui, t: &Tokens, rect: Rect, radius: CornerRadius, response: &Response, pressed: bool, tool: bool) {
    let ground = if pressed {
        if tool {
            t.color_at("primary", 0.15)
        } else {
            t.color("muted")
        }
    } else if response.hovered() {
        t.color("hover")
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, radius, ground);
    if response.has_focus() {
        let width = t.length("focus-ring-width");
        let offset = t.length("focus-ring-offset");
        ui.painter().rect_stroke(
            rect.expand(offset + width / 2.0),
            CornerRadius::from(radius.nw.saturating_add((offset + width) as u8)),
            egui::Stroke::new(width, t.color("ring")),
            egui::StrokeKind::Middle,
        );
    }
}

/// The words of the space switch (`transformSpace.*`).
#[derive(Clone, Debug, PartialEq)]
pub struct TransformSpaceWords {
    pub label: String,
    pub world: String,
    pub local: String,
}

impl Default for TransformSpaceWords {
    fn default() -> Self {
        Self {
            label: "Space".into(),
            world: "World".into(),
            local: "Local".into(),
        }
    }
}

impl TransformSpaceWords {
    pub fn from_catalog(catalog: &Catalog) -> Self {
        let english = Self::default();
        Self {
            label: catalog.word("transformSpace.label", &english.label),
            world: catalog.word("transformSpace.world", &english.world),
            local: catalog.word("transformSpace.local", &english.local),
        }
    }
}

/// What a space switch said this frame.
#[derive(Debug)]
pub struct TransformSpaceResponse {
    pub response: Response,
    /// The space a press switched to: `onValueChange`.
    pub value_change: Option<TransformSpaceValue>,
}

/// The switch between world and local axes for a viewport's handles, after sokkel-ui's
/// `TransformSpace`: one toggle that says which is in use, World with a globe or Local with a box,
/// 4 apart and 10 in at its sides, and switches to the other when pressed; pressed (`muted`) while
/// local. Inside a canvas's overlays and without `value` it shows and sets the canvas's space;
/// elsewhere it holds the space itself from `default_value` (world), or follows `value`.
#[must_use = "draw it with `show`"]
pub struct TransformSpace {
    id: Id,
    value: Option<TransformSpaceValue>,
    default_value: TransformSpaceValue,
    size: ToolSize,
    words: Option<TransformSpaceWords>,
}

impl TransformSpace {
    pub fn new(id: impl egui::AsIdSalt) -> Self {
        Self {
            id: Id::unique(("sokkel-transform-space", id)),
            value: None,
            default_value: TransformSpaceValue::World,
            size: ToolSize::Sm,
            words: None,
        }
    }

    pub fn value(mut self, space: TransformSpaceValue) -> Self {
        self.value = Some(space);
        self
    }

    pub fn default_value(mut self, space: TransformSpaceValue) -> Self {
        self.default_value = space;
        self
    }

    pub fn size(mut self, size: ToolSize) -> Self {
        self.size = size;
        self
    }

    pub fn words(mut self, words: TransformSpaceWords) -> Self {
        self.words = Some(words);
        self
    }

    pub fn show(self, ui: &mut Ui) -> TransformSpaceResponse {
        let ctx = ui.ctx().clone();
        let t = tokens(&ctx);
        let words = self
            .words
            .clone()
            .unwrap_or_else(|| TransformSpaceWords::from_catalog(&Catalog::of(&ctx)));
        let scene = SceneContext::current(&ctx);
        let bar = OverlayContext::current(&ctx);
        let own_key = self.id.with("own");
        let own = ctx
            .data(|d| d.get_temp::<TransformSpaceValue>(own_key))
            .unwrap_or(self.default_value);
        let shown = self.value.or_else(|| scene.map(|s| s.space(&ctx))).unwrap_or(own);
        let local = shown == TransformSpaceValue::Local;
        let (icon, word) = if local {
            (Icon::Box, &words.local)
        } else {
            (Icon::Globe, &words.world)
        };
        let text = t.text(match self.size {
            ToolSize::Sm => "xs",
            ToolSize::Md => "sm",
        });
        let medium = t.weight(sokkel_egui::Weight::Medium);
        let galley = crate::galley(ui, text, medium, word, t.color("foreground"));
        let height = self.size.height(&ctx, &t);
        let icon_size = self.size.icon();
        let width = 10.0 + icon_size + 4.0 + galley.size().x + 10.0;
        let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
        response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, local, word));
        paint_toggle(ui, &t, rect, self.size.radius(&t), &response, local, false);
        let ink = t.color("foreground");
        icons::paint(
            ui.painter(),
            egui::pos2(rect.left() + 10.0 + icon_size / 2.0, rect.center().y),
            icon,
            icon_size,
            ink,
        );
        ui.painter().galley(
            egui::pos2(
                rect.left() + 10.0 + icon_size + 4.0,
                rect.center().y - galley.size().y / 2.0,
            ),
            galley,
            ink,
        );
        let changed = response.clicked();
        let next = if local {
            TransformSpaceValue::World
        } else {
            TransformSpaceValue::Local
        };
        if changed {
            if self.value.is_none() {
                match scene {
                    Some(scene) => scene.set_space(&ctx, next),
                    None => ctx.data_mut(|d| {
                        d.insert_temp(own_key, next);
                    }),
                }
            }
            ctx.request_repaint();
        }
        let align = bar.map_or(egui::RectAlign::BOTTOM, |b| b.tooltip_align());
        let response = tooltip_aside(response, words.label.clone(), align);
        TransformSpaceResponse {
            response,
            value_change: changed.then_some(next),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_pick_tools() {
        assert_eq!(SceneTool::of_key("w"), Some(SceneTool::Move));
        assert_eq!(SceneTool::of_key("R"), Some(SceneTool::Scale));
        assert_eq!(SceneTool::of_key("T"), None);
    }
}
