//! sokkel-ui's `ViewportOverlay`: floating pieces pinned to a corner or the middle of an edge of
//! the box they stand in.

use egui::{
    Align, Direction, Frame, Id, InnerResponse, Layout, Margin, Rect, Sense, Stroke, Ui, UiBuilder, Vec2, pos2, vec2,
};
use sokkel_egui::tokens;

use crate::context::OverlayContext;

/// How far a bar keeps from the viewport's edges: two steps of the spacing scale.
pub const OVERLAY_INSET: f32 = 8.0;

/// Where a bar stands over a viewport: a corner, or the middle of an edge.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ViewportPlacement {
    #[default]
    TopLeft,
    Top,
    TopRight,
    Right,
    BottomRight,
    Bottom,
    BottomLeft,
    Left,
}

impl ViewportPlacement {
    pub const ALL: [ViewportPlacement; 8] = [
        Self::TopLeft,
        Self::Top,
        Self::TopRight,
        Self::Right,
        Self::BottomRight,
        Self::Bottom,
        Self::BottomLeft,
        Self::Left,
    ];

    /// The placement's name as the web writes it (`top-left`, ...).
    pub fn name(self) -> &'static str {
        match self {
            Self::TopLeft => "top-left",
            Self::Top => "top",
            Self::TopRight => "top-right",
            Self::Right => "right",
            Self::BottomRight => "bottom-right",
            Self::Bottom => "bottom",
            Self::BottomLeft => "bottom-left",
            Self::Left => "left",
        }
    }

    /// Its edge across (top or bottom, `None` on a side's middle) and along (left or right, `None`
    /// on the top's or bottom's middle).
    fn edges(self) -> (Option<Align>, Option<Align>) {
        match self {
            Self::TopLeft => (Some(Align::Min), Some(Align::Min)),
            Self::Top => (Some(Align::Min), None),
            Self::TopRight => (Some(Align::Min), Some(Align::Max)),
            Self::Right => (None, Some(Align::Max)),
            Self::BottomRight => (Some(Align::Max), Some(Align::Max)),
            Self::Bottom => (Some(Align::Max), None),
            Self::BottomLeft => (Some(Align::Max), Some(Align::Min)),
            Self::Left => (None, Some(Align::Min)),
        }
    }

    /// Whether its pieces run down: in a corner or on a side edge; across on the top or bottom.
    pub fn vertical(self) -> bool {
        !matches!(self, Self::Top | Self::Bottom)
    }

    /// The side facing into the viewport, which a tooltip on the bar opens toward: across from a
    /// corner's or a side's bar, away from the top's or bottom's edge.
    pub fn inward(self) -> Direction {
        match self.edges() {
            (_, Some(Align::Min)) => Direction::LeftToRight,
            (_, Some(_)) => Direction::RightToLeft,
            (Some(Align::Max), None) => Direction::BottomUp,
            _ => Direction::TopDown,
        }
    }

    /// Where a bar of `size` at this placement stands in `room`.
    pub fn place(self, room: Rect, size: Vec2) -> Rect {
        let (across, along) = self.edges();
        let x = match along {
            Some(Align::Min) => room.left() + OVERLAY_INSET,
            Some(_) => room.right() - OVERLAY_INSET - size.x,
            None => room.center().x - size.x / 2.0,
        };
        let y = match across {
            Some(Align::Min) => room.top() + OVERLAY_INSET,
            Some(_) => room.bottom() - OVERLAY_INSET - size.y,
            None => room.center().y - size.y / 2.0,
        };
        Rect::from_min_size(pos2(x, y), size)
    }
}

/// Floating pieces pinned to a corner or the middle of an edge of the box they stand in (a
/// `SceneCanvas`'s overlays, or any `Ui`'s room), after sokkel-ui's `ViewportOverlay`: 8 from the
/// edges, never more room than the box less that inset. In a corner or on a side edge the pieces
/// run down it, on the top or bottom edge across, wrapping; they line up with the edge they stand
/// at. With `bar` they are one floating bar: 2 in and 2 between, corners `radius-control`, a 1px
/// `border` edge on `popover/95` with the surface's shadow; without it the pieces stand bare, 6
/// apart. Pieces in it open their tooltips into the viewport and run the way the bar runs.
#[must_use = "draw it with `show`"]
pub struct ViewportOverlay {
    id: Id,
    placement: ViewportPlacement,
    bar: bool,
    vertical: Option<bool>,
    label: Option<String>,
}

impl ViewportOverlay {
    pub fn new(id: impl egui::AsIdSalt, placement: ViewportPlacement) -> Self {
        Self {
            id: Id::unique(("sokkel-viewport-overlay", id)),
            placement,
            bar: false,
            vertical: None,
            label: None,
        }
    }

    /// Draws a floating bar around its pieces, as a tool bar is.
    pub fn bar(mut self, bar: bool) -> Self {
        self.bar = bar;
        self
    }

    /// The pieces run down (`true`) or across; down a corner or a side edge and across the top or
    /// bottom edge by default.
    pub fn vertical(mut self, vertical: bool) -> Self {
        self.vertical = Some(vertical);
        self
    }

    /// What the bar is called; a bar with a label is a toolbar.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Draws the pieces over `ui`'s room, at the placement.
    pub fn show<R>(self, ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        let ctx = ui.ctx().clone();
        let t = tokens(&ctx);
        let room = ui.max_rect();
        let vertical = self.vertical.unwrap_or(self.placement.vertical());
        let (_, along) = self.placement.edges();
        let align = match along {
            Some(Align::Min) => Align::Min,
            Some(_) => Align::Max,
            None => Align::Center,
        };
        let (pad, gap) = if self.bar { (2.0, 2.0) } else { (0.0, 6.0) };
        let size_key = self.id.with("size");
        let known = ctx.data(|d| d.get_temp::<Vec2>(size_key));
        let most = (room.size() - Vec2::splat(OVERLAY_INSET * 2.0)).max(Vec2::ZERO);
        // the pieces are measured lined up at the start, then laid in a box of their own size, where
        // lining them up at the middle or the end takes no more room
        let (max_rect, align) = match known {
            Some(size) => (self.placement.place(room, size.min(most)), align),
            None => (
                Rect::from_min_size(room.min + Vec2::splat(OVERLAY_INSET), most),
                Align::Min,
            ),
        };
        let layout = if vertical {
            Layout::top_down(align)
        } else {
            Layout::left_to_right(Align::Min).with_main_wrap(true)
        };
        let mut builder = UiBuilder::new().id_salt(self.id).max_rect(max_rect).layout(layout);
        if known.is_none() {
            // the first frame measures the pieces unseen, and the next places them
            builder = builder.sizing_pass().invisible();
            ctx.request_discard("a viewport overlay measured its pieces");
        }
        let context = OverlayContext {
            inward: self.placement.inward(),
            vertical,
        };
        let mut child = ui.new_child(builder);
        let frame = if self.bar {
            Frame::new()
                .fill(t.color_at("popover", 0.95))
                .stroke(Stroke::new(1.0, t.color("border")))
                .corner_radius(t.radius("control"))
                .inner_margin(Margin::same(pad as i8))
                .shadow(t.shadow("elevation-surface"))
        } else {
            Frame::new()
        };
        let inner = context.with(&ctx, || {
            frame.show(&mut child, |ui| {
                ui.spacing_mut().item_spacing = vec2(gap, gap);
                ui.visuals_mut().override_text_color = Some(t.color("popover-foreground"));
                add(ui)
            })
        });
        let drawn = inner.response.rect.size();
        if known.is_none_or(|k| (k - drawn).length() > 0.5) {
            ctx.data_mut(|d| d.insert_temp(size_key, drawn));
            if known.is_some() {
                ctx.request_discard("a viewport overlay's pieces changed size");
            }
        }
        let response = ui.interact(inner.response.rect, self.id, Sense::hover());
        if let Some(label) = &self.label {
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Toolbar, true, label));
        }
        InnerResponse::new(inner.inner, response)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placements_keep_the_inset() {
        let room = Rect::from_min_size(pos2(0.0, 0.0), vec2(400.0, 300.0));
        let size = vec2(40.0, 20.0);
        assert_eq!(ViewportPlacement::TopLeft.place(room, size).min, pos2(8.0, 8.0));
        assert_eq!(ViewportPlacement::BottomRight.place(room, size).max, pos2(392.0, 292.0));
        assert_eq!(ViewportPlacement::Top.place(room, size).center().x, 200.0);
        assert_eq!(ViewportPlacement::Left.place(room, size).center().y, 150.0);
        assert_eq!(ViewportPlacement::TopLeft.inward(), Direction::LeftToRight);
        assert_eq!(ViewportPlacement::Right.inward(), Direction::RightToLeft);
        assert_eq!(ViewportPlacement::Bottom.inward(), Direction::BottomUp);
        assert_eq!(ViewportPlacement::Top.inward(), Direction::TopDown);
    }
}
