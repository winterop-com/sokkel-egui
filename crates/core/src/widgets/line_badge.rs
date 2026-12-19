//! A transit line's code in its color, after sokkel-ui's `LineBadge` and sokkel-design's
//! `line-badge`.

use std::sync::Arc;

use egui::{Color32, Galley, Pos2, Rect, Response, Sense, TextWrapMode, Ui, Vec2, Widget, WidgetText, vec2};

use super::ChipHue;
use crate::{TextRole, tokens};

/// How big a line badge is: small in a dense list, medium in a page, large on a board read across
/// a hall.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LineBadgeSize {
    Sm,
    #[default]
    Md,
    Lg,
}

/// A transit line's code in its color: a small solid block, as a departure board, a timetable or a
/// notice names a line. In a theme's hue (or the foreground, without one) the code is drawn in the
/// page's own ground, which stands out on the color in either scheme; a line's own color keeps its
/// operator's look in both, its code in `on-fill` or the ink the app gives.
#[must_use = "add it with `ui.add(...)`"]
pub struct LineBadge {
    code: String,
    hue: Option<ChipHue>,
    color: Option<Color32>,
    ink: Option<Color32>,
    name: Option<String>,
    size: LineBadgeSize,
}

impl LineBadge {
    pub fn new(code: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            hue: None,
            color: None,
            ink: None,
            name: None,
            size: LineBadgeSize::Md,
        }
    }

    /// The line's color from the theme: one of the chart palette's five, or a kind color.
    pub fn hue(mut self, hue: ChipHue) -> Self {
        self.hue = Some(hue);
        self
    }

    /// The line's own color, such as the one its operator gives it: it takes the place of the hue
    /// and stays the same in either scheme.
    pub fn color(mut self, color: Color32) -> Self {
        self.color = Some(color);
        self
    }

    /// The code's color on the line's own color; `on-fill` by default.
    pub fn ink(mut self, ink: Color32) -> Self {
        self.ink = Some(ink);
        self
    }

    /// What the line is called, such as where it runs: said to a screen reader after the code, and
    /// shown on hover.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    pub fn size(mut self, size: LineBadgeSize) -> Self {
        self.size = size;
        self
    }
}

impl LineBadge {
    /// The code laid out and the badge's size: the spec's height, least width and side padding.
    fn layout(&self, ui: &Ui) -> (Arc<Galley>, Vec2) {
        let t = tokens(ui.ctx());
        // height, least width, side padding and text size, as the spec's sizes
        let (height, least, pad, text) = match self.size {
            LineBadgeSize::Sm => (16.0, 28.0, 4.0, "2xs"),
            LineBadgeSize::Md => (20.0, 36.0, 6.0, "badge"),
            LineBadgeSize::Lg => (32.0, 56.0, 8.0, "base"),
        };
        let spec = t.text(text);
        let rich = egui::RichText::new(&self.code)
            .size(spec.size)
            .line_height(Some(spec.line_height))
            .variation("wght", t.weight(crate::Weight::Semibold))
            .extra_letter_spacing(-0.025 * spec.size);
        let galley =
            WidgetText::from(rich).into_galley(ui, Some(TextWrapMode::Extend), f32::INFINITY, TextRole::Badge.font(&t));
        let width = (galley.size().x + 2.0 * pad).max(least);
        (galley, vec2(width, height))
    }

    /// How big the badge draws, for a part that lays it out in a column of its own.
    pub(crate) fn size_in(&self, ui: &Ui) -> Vec2 {
        self.layout(ui).1
    }

    /// What a screen reader says of it: the code, then the line's name.
    pub(crate) fn said(&self) -> String {
        match &self.name {
            Some(name) => format!("{} {name}", self.code),
            None => self.code.clone(),
        }
    }

    /// Paint it with its top-left at `at`, without a widget of its own: for a part that says the
    /// badge in its own words, such as a departure board's row.
    pub(crate) fn paint_at(&self, ui: &Ui, at: Pos2) -> Rect {
        let t = tokens(ui.ctx());
        let (galley, size) = self.layout(ui);
        let rect = Rect::from_min_size(at, size);
        let (ground, ink) = match (self.color, self.hue) {
            (Some(color), _) => (color, self.ink.unwrap_or(t.color("on-fill"))),
            (None, Some(hue)) => (
                t.color(&match hue {
                    ChipHue::Chart1 | ChipHue::Chart2 | ChipHue::Chart3 | ChipHue::Chart4 | ChipHue::Chart5 => {
                        format!("chart-{}-badge", hue.key())
                    }
                    _ => format!("kind-{}-ink", hue.key()),
                }),
                t.color("background"),
            ),
            (None, None) => (t.color("foreground"), t.color("background")),
        };
        ui.painter().rect_filled(rect, t.radius("mini"), ground);
        ui.painter().galley(rect.center() - galley.size() / 2.0, galley, ink);
        rect
    }
}

impl Widget for LineBadge {
    fn ui(self, ui: &mut Ui) -> Response {
        let size = self.size_in(ui);
        let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
        let said = self.said();
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &said));
        self.paint_at(ui, rect.min);
        match self.name {
            Some(name) => response.on_hover_text(name),
            None => response,
        }
    }
}
