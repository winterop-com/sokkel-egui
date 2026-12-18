//! The stage a slide is drawn on, after the `Stage` inside sokkel-ui's `Deck`: a 16:9 box on the
//! terminal ground, always dark as a theme scope of its own, with the slide laid out on a canvas of
//! 64 by 36 rem (1024 by 576) and scaled, centered, to fit it. The slide layouts read the canvas
//! and the step they stand at from a [`SlideView`].

use std::sync::Arc;

use egui::text::LayoutJob;
use egui::{
    Align, Color32, CornerRadius, FontId, Galley, Id, Pos2, Rect, Response, Role, Sense, TextFormat, Ui, UiBuilder,
    WidgetInfo, pos2, vec2,
};
use sokkel_egui::{Tokens, Weight, cut_corners, scope, tabular_job, tokens};

/// The canvas a slide is laid out on, 64 rem wide: every size a slide draws is on it, scaled with it.
pub const CANVAS_WIDTH: f32 = 1024.0;
/// The canvas's height, 36 rem: 16:9 with its width.
pub const CANVAS_HEIGHT: f32 = 576.0;
/// The room a slide keeps clear at its edges, as a broadcast does (`p-12`).
pub const SLIDE_PADDING: f32 = 48.0;

/// Where the canvas stands on the screen: its rect and how much it is scaled from 1024 by 576.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SlideCanvas {
    pub rect: Rect,
    pub scale: f32,
}

impl SlideCanvas {
    /// The largest canvas `room` holds, centered in it, as the web scales it to the smaller of the
    /// width's and the height's share.
    pub fn fit(room: Rect) -> Self {
        let scale = (room.width() / CANVAS_WIDTH)
            .min(room.height() / CANVAS_HEIGHT)
            .max(0.0);
        let rect = Rect::from_center_size(room.center(), vec2(CANVAS_WIDTH, CANVAS_HEIGHT) * scale);
        Self { rect, scale }
    }

    /// A length on the canvas, on the screen.
    pub fn px(&self, length: f32) -> f32 {
        length * self.scale
    }

    /// A point on the canvas, on the screen.
    pub fn point(&self, x: f32, y: f32) -> Pos2 {
        self.rect.min + vec2(x, y) * self.scale
    }

    /// The slide's frame: the canvas less the padding a slide keeps at its edges.
    pub fn frame(&self) -> Rect {
        self.rect.shrink(self.px(SLIDE_PADDING))
    }
}

/// What a slide's content reads where it is drawn, as sokkel-ui's `useSlideStep` and the stage's
/// `--video-bottom-held`: the canvas, the step the slide stands at (none outside a deck, where
/// everything shows), how many steps it has, the room held at the stage's foot for captions, and
/// whether it is a preview (drawn for the eye alone, as the presenter's next slide).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SlideView {
    pub canvas: SlideCanvas,
    pub step: Option<usize>,
    pub steps: usize,
    /// What the stage holds at its foot, on the canvas, which a lower third keeps above.
    pub held: f32,
    pub preview: bool,
}

impl SlideView {
    /// A slide alone on `canvas`: no step, so every step shows.
    pub fn new(canvas: SlideCanvas) -> Self {
        Self {
            canvas,
            step: None,
            steps: 1,
            held: 0.0,
            preview: false,
        }
    }

    /// Whether what a slide of two steps holds back for its second step shows: always outside a
    /// deck and on a slide of one step, else from the second step.
    pub fn second_step_shown(&self) -> bool {
        match self.step {
            None => true,
            Some(step) => self.steps < 2 || step >= 1,
        }
    }
}

/// What a stage answers with: the press on it, and what its content returned.
pub struct StageResponse<R> {
    pub response: Response,
    pub inner: R,
}

/// A slide on a 16:9 stage, as sokkel-ui's `Deck` draws one: the box on the terminal ground,
/// rounded by `radius-surface`, dark in either scheme as a theme scope of its own, and the canvas
/// scaled to fit it, the slide's content drawn on it through a [`SlideView`]. Given a height it
/// fills that rather than keeping 16:9 at its width, the slide letterboxed on the ground.
#[must_use = "show it with `.show(ui, ...)`"]
pub struct Stage {
    id: Id,
    height: Option<f32>,
    rounded: bool,
    step: Option<usize>,
    steps: usize,
    held: f32,
    preview: bool,
    label: Option<String>,
}

impl Stage {
    pub fn new(id_salt: impl std::hash::Hash + std::fmt::Debug) -> Self {
        Self {
            id: Id::unique(id_salt),
            height: None,
            rounded: true,
            step: None,
            steps: 1,
            held: 0.0,
            preview: false,
            label: None,
        }
    }

    /// The stage's height, filled rather than 16:9 at the width: the slide letterboxed in it.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    /// Rounded by `radius-surface` (by default), or square, as in full screen.
    pub fn rounded(mut self, rounded: bool) -> Self {
        self.rounded = rounded;
        self
    }

    /// The step the slide stands at, from 0, of how many it has, as a deck hands it.
    pub fn step(mut self, step: usize, steps: usize) -> Self {
        self.step = Some(step);
        self.steps = steps.max(1);
        self
    }

    /// The room held at the stage's foot, on the canvas, which a lower third keeps above.
    pub fn held(mut self, held: f32) -> Self {
        self.held = held;
        self
    }

    /// Drawn for the eye alone: a preview, out of the reading order.
    pub fn preview(mut self, preview: bool) -> Self {
        self.preview = preview;
        self
    }

    /// What a screen reader hears for the stage, such as "Slide 3 of 8: The plan".
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn show<R>(self, ui: &mut Ui, content: impl FnOnce(&mut Ui, &SlideView) -> R) -> StageResponse<R> {
        let width = ui.available_width();
        let height = self.height.unwrap_or(width * CANVAS_HEIGHT / CANVAS_WIDTH);
        let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
        self.show_at(ui, rect, response, content)
    }

    /// The stage in `rect`, already allocated as `response`.
    pub fn show_at<R>(
        self,
        ui: &mut Ui,
        rect: Rect,
        response: Response,
        content: impl FnOnce(&mut Ui, &SlideView) -> R,
    ) -> StageResponse<R> {
        let page = tokens(ui.ctx());
        if self.preview {
            // drawn for the eye alone: the stage and whatever the app draws on it are hidden
            ui.ctx().accesskit_node_builder(response.id, |node| node.set_hidden());
        } else if let Some(label) = &self.label {
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Group, true, label));
        }
        let canvas = SlideCanvas::fit(rect);
        let view = SlideView {
            canvas,
            step: self.step,
            steps: self.steps,
            held: self.held,
            preview: self.preview,
        };
        let theme = page.theme.clone();
        let inner = scope(ui, &theme, Some(true), |ui| {
            let t = tokens(ui.ctx());
            let radius = if self.rounded {
                t.radius("surface")
            } else {
                CornerRadius::ZERO
            };
            ui.painter()
                .rect_filled(rect, radius, ink(&t, "deck.base.rest.stage", Piece::Ground, "terminal"));
            // the slide's words are read as the stage's, in its group
            let mut child = ui.new_child(
                UiBuilder::new()
                    .id_salt(self.id.with("canvas"))
                    .max_rect(canvas.rect)
                    .accessibility_parent(response.id),
            );
            child.set_clip_rect(rect.intersect(ui.clip_rect()));
            content(&mut child, &view)
        });
        if self.rounded {
            cut_corners(
                &ui.painter_at(rect),
                rect,
                page.radius("surface"),
                page.color("background"),
            );
        }
        StageResponse { response, inner }
    }
}

/// Words painted on the stage, given to AccessKit where they are drawn, so a screen reader reads a
/// slide in order as the web's markup reads it: `role` (a heading, a line of text, a list) and the
/// words it says, as `id`. A preview, drawn for the eye alone, gives nothing. Answers the node's
/// id, for what it holds (see [`reading_in`]).
pub(crate) fn read(ui: &Ui, view: &SlideView, id: Id, rect: Rect, role: Role, words: &str) -> Option<Id> {
    if view.preview {
        return None;
    }
    let response = ui.interact(rect, id, Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(role, true, words));
    Some(id)
}

/// A heading painted on the stage, at `level` as the web's `h2` and `h3`.
pub(crate) fn read_heading(ui: &Ui, view: &SlideView, id: Id, rect: Rect, words: &str, level: usize) {
    if let Some(id) = read(ui, view, id, rect, Role::Heading, words) {
        ui.ctx().accesskit_node_builder(id, |node| node.set_level(level));
    }
}

/// A `Ui` over `ui`'s room whose nodes [`read`] gives are read inside `parent` (a list's items, a
/// figure's quote), or where `ui`'s are without one. It draws nothing of its own.
pub(crate) fn reading_in(ui: &mut Ui, parent: Option<Id>, salt: &str) -> Ui {
    let mut builder = UiBuilder::new().id_salt(salt).max_rect(ui.max_rect());
    if let Some(parent) = parent {
        builder = builder.accessibility_parent(parent);
    }
    let clip = ui.clip_rect();
    let mut child = ui.new_child(builder);
    child.set_clip_rect(clip);
    child
}

/// Where a galley painted at `pos` stands on the screen.
pub(crate) fn galley_rect(galley: &Galley, pos: Pos2) -> Rect {
    galley.rect.translate(pos.to_vec2())
}

/// Which of a paint's colors a piece reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Piece {
    Ground,
    Ink,
    Mark,
}

/// A paint's color as sokkel-design resolves it for a part, or the token `or` where a theme lacks it.
pub(crate) fn ink(t: &Tokens, key: &str, piece: Piece, or: &str) -> Color32 {
    t.paint(key)
        .and_then(|paint| match piece {
            Piece::Ground => paint.ground,
            Piece::Ink => paint.ink,
            Piece::Mark => paint.mark,
        })
        .unwrap_or_else(|| t.color(or))
}

/// A corner radius token at `scale`.
pub(crate) fn radius_at(t: &Tokens, role: &str, scale: f32) -> CornerRadius {
    let radius = f32::from(t.radius(role).nw) * scale;
    CornerRadius::same(radius.round().clamp(0.0, 255.0) as u8)
}

/// How a run of a slide's words is set: a size from the type scale (or a share of one), its line
/// height, its weight, its ink, its tracking, and whether it is in capitals, tabular figures,
/// balanced over its lines or centered.
#[derive(Clone, Debug)]
pub(crate) struct Words {
    pub size: f32,
    pub line: f32,
    pub weight: f32,
    pub ink: Color32,
    /// Letter-spacing, as a share of the size.
    pub tracking: f32,
    pub upper: bool,
    pub tabular: bool,
    pub balance: bool,
    pub center: bool,
    pub rows: usize,
}

impl Words {
    /// A step of the type scale (`base`, `page`, `stat`, `display`) at its own line height, at 400.
    pub fn scale(t: &Tokens, key: &str, ink: Color32) -> Self {
        let spec = t.text(key);
        Self {
            size: spec.size,
            line: spec.line_height,
            weight: 400.0,
            ink,
            tracking: 0.0,
            upper: false,
            tabular: false,
            balance: false,
            center: false,
            rows: usize::MAX,
        }
    }

    /// The kicker's setting: `text.base` at 600, in capitals, letter-spaced as the eyebrow role is.
    pub fn kicker(t: &Tokens, ink: Color32) -> Self {
        Self::scale(t, "base", ink)
            .weight(t.weight(Weight::Semibold))
            .tracking(t.text("eyebrow").tracking)
            .upper()
    }

    pub fn weight(mut self, weight: f32) -> Self {
        self.weight = weight;
        self
    }

    pub fn tracking(mut self, tracking: f32) -> Self {
        self.tracking = tracking;
        self
    }

    pub fn upper(mut self) -> Self {
        self.upper = true;
        self
    }

    pub fn tabular(mut self) -> Self {
        self.tabular = true;
        self
    }

    pub fn balance(mut self) -> Self {
        self.balance = true;
        self
    }

    pub fn center(mut self) -> Self {
        self.center = true;
        self
    }

    /// The size and line height as shares of the size: `leading` 1 for `leading-none`.
    pub fn sized(mut self, size: f32, leading: f32) -> Self {
        self.size = size;
        self.line = size * leading;
        self
    }

    pub fn one_row(mut self) -> Self {
        self.rows = 1;
        self
    }

    fn job(&self, ui: &Ui, text: &str, scale: f32, width: f32) -> LayoutJob {
        let mut format = TextFormat {
            font_id: FontId::proportional(self.size * scale),
            line_height: Some(self.line * scale),
            extra_letter_spacing: self.tracking * self.size * scale,
            color: self.ink,
            ..Default::default()
        };
        format.coords.push("wght", self.weight);
        let text = if self.upper {
            text.to_uppercase()
        } else {
            text.to_owned()
        };
        let mut job = if self.tabular {
            tabular_job(ui.ctx(), &text, format)
        } else {
            LayoutJob::single_section(text, format)
        };
        job.wrap.max_width = width.max(1.0);
        job.wrap.max_rows = self.rows;
        if self.rows == 1 {
            job.wrap.break_anywhere = true;
            job.wrap.overflow_character = Some('\u{2026}');
        }
        job.halign = if self.center { Align::Center } else { Align::Min };
        job
    }

    /// The words laid out at `scale` within `width` on the screen; balanced, the narrowest width
    /// that keeps as many lines, as CSS's `text-wrap: balance` sets them.
    pub fn lay(&self, ui: &Ui, text: &str, scale: f32, width: f32) -> Arc<Galley> {
        let lay = |width: f32| {
            let job = self.job(ui, text, scale, width);
            ui.fonts_mut(|f| f.layout_job(job))
        };
        let galley = lay(width);
        let rows = galley.rows.len();
        if !self.balance || rows < 2 {
            return galley;
        }
        let (mut low, mut high) = (width / rows as f32, width);
        let mut best = galley;
        for _ in 0..10 {
            let middle = (low + high) / 2.0;
            let tried = lay(middle);
            if tried.rows.len() <= rows {
                high = middle;
                best = tried;
            } else {
                low = middle;
            }
        }
        best
    }
}

/// Where a galley laid out by [`Words`] goes so it starts at `left` (or centers on `left + width /
/// 2` when centered), its top at `top`.
pub(crate) fn place(galley: &Galley, left: f32, top: f32, width: f32) -> Pos2 {
    if galley.job.halign == Align::Center {
        pos2(left + width / 2.0, top)
    } else {
        pos2(left, top)
    }
}

/// How long a reveal takes, `motion-base` in seconds, or none under reduced motion.
pub(crate) fn reveal_time(ui: &Ui, t: &Tokens) -> f32 {
    if ui.style().animation_time > 0.0 {
        t.duration("motion-base").unwrap_or(200.0) / 1000.0
    } else {
        0.0
    }
}

/// How far a reveal stands toward `on`, from 0 to 1, eased out over `seconds` as the web's
/// `transition` eases it.
pub(crate) fn eased(ui: &Ui, id: Id, on: bool, seconds: f32) -> f32 {
    ui.ctx()
        .animate_bool_with_time_and_easing(id, on, seconds, egui::emath::easing::cubic_out)
}
