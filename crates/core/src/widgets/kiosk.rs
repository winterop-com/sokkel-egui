//! The frame of a wall or kiosk view, after sokkel-ui's `Kiosk`: a head with the mark, the title,
//! quiet actions and a large clock, a row of counters, the stage with an aside beside it, and a
//! strip along the bottom.

use std::sync::Arc;

use egui::{
    Align, Color32, Galley, Key, Layout, Modifiers, Rect, Sense, TextWrapMode, Ui, UiBuilder, WidgetText, pos2, vec2,
};

use crate::{AsideWidth, Stat, StatTiles, TextRole, Weight, tokens};

/// The room's width from which the aside stands beside the stage and the frame's padding and gaps
/// are 16 rather than 12 (the web's `@3xl`, measured on the frame, not the window).
pub const KIOSK_WIDE: f32 = 768.0;
/// The least height of the stage, however little room the rest leaves.
pub const KIOSK_STAGE_MIN: f32 = 288.0;
/// The least width of a counter: as many equal columns as fit at it.
pub const KIOSK_FIGURE_MIN: f32 = 144.0;

/// The frame's padding and the room between its pieces in a room `width` wide: 16 from
/// [`KIOSK_WIDE`], 12 below it.
pub fn kiosk_gap(width: f32) -> f32 {
    if width >= KIOSK_WIDE { 16.0 } else { 12.0 }
}

/// The aside's width beside the stage: 256, 320 or 384.
pub fn kiosk_aside_width(width: AsideWidth) -> f32 {
    match width {
        AsideWidth::Sm => 256.0,
        AsideWidth::Md => 320.0,
        AsideWidth::Lg => 384.0,
    }
}

/// How a kiosk sizes the page's type, as sokkel-ui's `scale`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KioskScale {
    /// The type as the page has it.
    #[default]
    Page,
    /// Every size and space grown with the screen while the kiosk is shown, for a wall read from
    /// across a room ([`kiosk_room_scale`]).
    Room,
}

/// How much a kiosk with [`KioskScale::Room`] grows everything on a window `width` by `height`
/// points at the page's own zoom, as sokkel-ui sets the root type to the smaller of the width's
/// 96th and the height's 54th, never under the normal 16: 1.25 at 1920 by 1080 (a root of 20),
/// 2.5 at 3840 by 2160 (40), and 1 on any screen smaller than 1536 by 864.
pub fn kiosk_room_scale(width: f32, height: f32) -> f32 {
    (width / 96.0).min(height / 54.0).max(16.0) / 16.0
}

/// The zoom a room-scaled kiosk set: the page's own zoom under it, the zoom it set, and the pass
/// it last did so in.
#[derive(Clone, Copy, Debug)]
struct RoomScale {
    base: f32,
    applied: f32,
    pass: u64,
}

fn room_scale_id() -> egui::Id {
    egui::Id::unique("sokkel-kiosk-room-scale")
}

/// Gives the page its own zoom back at the first pass no room-scaled kiosk was drawn in.
struct RoomScaleRestore;

impl egui::plugin::Plugin for RoomScaleRestore {
    fn debug_name(&self) -> &'static str {
        "sokkel-kiosk-room-scale"
    }

    fn on_begin_pass(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let Some(held) = ctx.data(|d| d.get_temp::<RoomScale>(room_scale_id())) else {
            return;
        };
        if held.pass + 1 < ctx.cumulative_pass_nr() {
            ctx.data_mut(|d| d.remove::<RoomScale>(room_scale_id()));
            // a step the reader zoomed by meanwhile stays
            ctx.set_zoom_factor(held.base * ctx.zoom_factor() / held.applied);
            ctx.request_repaint();
        }
    }
}

/// Zooms the whole window to the room, egui's counterpart of the web's root type: everything
/// drawn in points, text included, grows by [`kiosk_room_scale`] of the window measured at the
/// page's own zoom, and the page's zoom comes back once the kiosk is no longer drawn.
fn scale_to_room(ctx: &egui::Context) {
    ctx.add_plugin(RoomScaleRestore);
    let pass = ctx.cumulative_pass_nr();
    let zoom = ctx.zoom_factor();
    let held = ctx.data(|d| d.get_temp::<RoomScale>(room_scale_id()));
    if held.is_some_and(|h| h.pass == pass) {
        return;
    }
    let base = match held {
        // a step the reader zoomed by since stays under the room's
        Some(h) if (zoom - h.applied).abs() > 1e-4 => zoom * h.base / h.applied,
        Some(h) => h.base,
        None => zoom,
    };
    let window = ctx.content_rect().size() * zoom / base;
    let applied = base * kiosk_room_scale(window.x, window.y);
    ctx.data_mut(|d| d.insert_temp(room_scale_id(), RoomScale { base, applied, pass }));
    if (applied - zoom).abs() > 1e-4 {
        ctx.set_zoom_factor(applied);
        ctx.request_discard("a kiosk scaled to its room");
    }
}

/// What a drawn [`Kiosk`] answers with.
#[derive(Clone, Debug)]
pub struct KioskResponse {
    /// The counter pressed, by its place among the figures, for figures that are controls.
    pub figure: Option<usize>,
    /// Whether the room was narrower than [`KIOSK_WIDE`], everything in one column.
    pub stacked: bool,
    /// Where the stage was drawn, in the frame's scrolled content.
    pub stage: Rect,
    /// Where the aside was drawn, with one.
    pub aside: Option<Rect>,
}

/// The sizes the frame measured as it drew its pieces, kept for the next frame's layout.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Held {
    mark: egui::Vec2,
    actions: egui::Vec2,
    aside: f32,
    foot: f32,
}

type Piece<'a> = Box<dyn FnOnce(&mut Ui) + 'a>;

/// Where a paging key last scrolled the frame and the aside to, for the next pass to draw them at,
/// and the frame it was taken in, so that a pass drawn again takes it once.
#[derive(Clone, Copy, Debug, Default)]
struct Paging {
    frame: Option<f32>,
    aside: Option<f32>,
    taken: Option<u64>,
}

/// A scroller as it was drawn: how far down it was, how tall its content and its room.
#[derive(Clone, Copy, Debug)]
struct Scrolled {
    offset: f32,
    content: f32,
    room: f32,
}

impl Scrolled {
    fn of<R>(shown: &egui::scroll_area::ScrollAreaOutput<R>) -> Self {
        Self {
            offset: shown.state.clamped_offset().y,
            content: shown.content_size.y,
            room: shown.inner_rect.height(),
        }
    }

    fn fits(&self) -> bool {
        self.content <= self.room + 0.5
    }

    /// Where `keys` take it: a page up or down, its top or its end, never past either.
    fn paged(&self, keys: &[Key]) -> f32 {
        let end = (self.content - self.room).max(0.0);
        keys.iter().fold(self.offset, |at, key| match key {
            Key::PageUp => (at - self.room).max(0.0),
            Key::PageDown => (at + self.room).min(end),
            Key::Home => 0.0,
            _ => end,
        })
    }
}

/// Whether the focused widget stands in `inside`, on `ui`'s layer.
fn focus_within(ui: &Ui, inside: Rect) -> bool {
    let Some(id) = ui.ctx().memory(|m| m.focused()) else {
        return false;
    };
    ui.ctx()
        .read_response(id)
        .is_some_and(|r| r.layer_id == ui.layer_id() && inside.contains(r.rect.center()))
}

/// The frame of a wall or kiosk view, for a screen on a wall with nobody at a keyboard, after
/// sokkel-ui's `Kiosk`: no rail and no top bar, only a head (the mark, the title in
/// `text.page-title`, quiet actions 4 apart and a clock in tabular figures), a row of counters (each
/// a [`Stat`] tile, as many equal columns as fit at 144, 12 apart), the stage with an aside beside
/// it, and a strip along the bottom such as an `AlertTicker`.
///
/// It fills the rect it is given on the `background` ground and the stage takes all the room the
/// rest leaves, never under 288. From a room 768 wide the frame is padded 16 with its pieces 16
/// apart, the clock is `text.statistic`, and the aside stands at the stage's end at its width, as
/// tall as the stage and scrolling by itself; in a narrower room the padding and gaps are 12, the
/// clock is `text.page` at 500, and everything stacks, the aside under the stage at its own
/// height. Whatever does not fit scrolls down; nothing scrolls sideways.
///
/// Nobody points at a wall, so PageUp, PageDown, Home and End scroll it a page up or down or to
/// its top or its end, where the focused widget does not take the key (a widget that takes one
/// consumes it, and a focused text field keeps Home and End): the aside while the focus is in it
/// beside the stage, otherwise the frame, and the aside beside the stage while the frame fits its
/// room. They act while nothing is focused or the focus is in the frame.
///
/// The mark, the actions, the aside and the foot are drawn by the app, each in its own place; the
/// stage is drawn by the closure `show` is given, in a `Ui` as large as the stage, which what is
/// put on it (a map) fills edge to edge.
#[must_use = "draw it with `.show(ui, rect, stage)`"]
pub struct Kiosk<'a> {
    id: egui::Id,
    title: String,
    label: Option<String>,
    clock: Option<String>,
    figures: Vec<Stat>,
    aside_width: AsideWidth,
    framed: bool,
    scale: KioskScale,
    mark: Option<Piece<'a>>,
    actions: Option<Piece<'a>>,
    aside: Option<Piece<'a>>,
    foot: Option<Piece<'a>>,
}

impl<'a> Kiosk<'a> {
    /// A frame whose head says `title`: what the wall shows.
    pub fn new(id: impl egui::AsIdSalt, title: impl Into<String>) -> Self {
        Self {
            id: egui::Id::unique(id),
            title: title.into(),
            label: None,
            clock: None,
            figures: Vec::new(),
            aside_width: AsideWidth::Md,
            framed: false,
            scale: KioskScale::Page,
            mark: None,
            actions: None,
            aside: None,
            foot: None,
        }
    }

    /// Names the region for a screen reader; without it the frame is no named region, as the web's
    /// `section` without a name.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The time, as the app writes it, drawn large at the head's end, never wrapping.
    pub fn clock(mut self, clock: impl Into<String>) -> Self {
        self.clock = Some(clock.into());
        self
    }

    /// The app's mark before the title, at its own size.
    pub fn mark(mut self, mark: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.mark = Some(Box::new(mark));
        self
    }

    /// Quiet buttons at the head's end, before the clock, such as leave the wall or go full screen:
    /// drawn left to right, 4 apart, the text ink `muted-foreground`.
    pub fn actions(mut self, actions: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.actions = Some(Box::new(actions));
        self
    }

    /// A row of counters under the head, each drawn as a tile: as many equal columns as fit with
    /// none narrower than 144, every tile of a row as tall as its tallest.
    pub fn figures(mut self, figures: impl IntoIterator<Item = Stat>) -> Self {
        self.figures = figures.into_iter().collect();
        self
    }

    /// Beside the stage in a wide room, scrolling by itself; under it in a narrow one.
    pub fn aside(mut self, aside: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.aside = Some(Box::new(aside));
        self
    }

    /// The aside's width beside the stage: 256 (`Sm`), 320 (`Md`, the default) or 384 (`Lg`).
    pub fn aside_width(mut self, width: AsideWidth) -> Self {
        self.aside_width = width;
        self
    }

    /// A strip along the bottom, such as an alert ticker, never shrinking. It stays in sight: in a
    /// room too short for the frame it is held at the frame's bottom on the frame's ground, over the
    /// gap before it and the padding under it, while the rest scrolls behind it.
    pub fn foot(mut self, foot: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.foot = Some(Box::new(foot));
        self
    }

    /// [`KioskScale::Room`] sizes everything to the screen while the kiosk is shown: the window
    /// zooms by [`kiosk_room_scale`] (1.25 at 1920 by 1080, 2.5 at 3840 by 2160, never under the
    /// page's own zoom), and the page's zoom comes back at the first pass it is not drawn in.
    pub fn scale(mut self, scale: KioskScale) -> Self {
        self.scale = scale;
        self
    }

    /// An edge around the whole frame, for a frame drawn inside a page (a story) rather than a
    /// window.
    pub fn framed(mut self, framed: bool) -> Self {
        self.framed = framed;
        self
    }

    /// Fill the whole window with the frame, to its edges, whatever margin the `Ui` it is given
    /// has: a wall's screen.
    pub fn show_window(self, ui: &mut Ui, stage: impl FnOnce(&mut Ui)) -> KioskResponse {
        let window = ui.ctx().content_rect();
        let mut child = ui.new_child(UiBuilder::new().max_rect(window).layout(Layout::top_down(Align::Min)));
        self.show(&mut child, window, stage)
    }

    /// Fill `rect` with the frame, `stage` drawing what stands on the stage.
    pub fn show(mut self, ui: &mut Ui, rect: Rect, stage: impl FnOnce(&mut Ui)) -> KioskResponse {
        if self.scale == KioskScale::Room {
            scale_to_room(ui.ctx());
        }
        let t = tokens(ui.ctx());
        let wide = rect.width() >= KIOSK_WIDE;
        let gap = kiosk_gap(rect.width());
        ui.painter().rect_filled(rect, 0.0, t.color("background"));
        let held_id = self.id.with("held");
        let held: Held = ui.data(|d| d.get_temp(held_id)).unwrap_or_default();
        let mut measured = held;
        let mut frame = ui.new_child(
            UiBuilder::new()
                .id_salt(self.id)
                .max_rect(rect)
                .layout(Layout::top_down(Align::Min)),
        );
        frame.set_clip_rect(rect.intersect(ui.clip_rect()));
        // a region named by label; without one, as the web's unnamed section, a plain group
        let name = self.label.clone();
        frame.ctx().accesskit_node_builder(frame.unique_id(), |node| {
            match name {
                Some(name) => {
                    node.set_role(egui::accesskit::Role::Region);
                    node.set_label(name);
                }
                None => node.set_role(egui::accesskit::Role::GenericContainer),
            }
            node.set_bounds(egui::accesskit::Rect {
                x0: rect.min.x.into(),
                y0: rect.min.y.into(),
                x1: rect.max.x.into(),
                y1: rect.max.y.into(),
            });
        });
        let paging_id = self.id.with("paging");
        let paging: Paging = ui.data(|d| d.get_temp(paging_id)).unwrap_or_default();
        let mut stage = Some(stage);
        let mut scroll = egui::ScrollArea::vertical()
            .id_salt(self.id.with("scroll"))
            .auto_shrink([false, false]);
        if let Some(offset) = paging.frame {
            scroll = scroll.vertical_scroll_offset(offset);
        }
        let shown = scroll.show(&mut frame, |ui| {
            ui.style_mut().always_scroll_the_only_direction = false;
            let top = ui.max_rect().top();
            let left = ui.max_rect().left() + gap;
            let width = (ui.available_width() - 2.0 * gap).max(1.0);
            let bottom = top + rect.height() - gap;
            let mut y = top + gap;

            // the head: the mark, the title taking the room left, the actions and the clock
            y += self.head(ui, pos2(left, y), width, wide, &held, &mut measured) + gap;

            // the counters, as many equal columns as fit at 144, 12 apart
            let mut figure = None;
            if !self.figures.is_empty() {
                let figures = std::mem::take(&mut self.figures);
                let count = figures.len();
                let area = Rect::from_min_size(pos2(left, y), vec2(width, f32::INFINITY));
                let mut row = ui.new_child(
                    UiBuilder::new()
                        .id_salt(self.id.with("figures"))
                        .max_rect(area)
                        .layout(Layout::top_down(Align::Min)),
                );
                row.spacing_mut().item_spacing.y = 0.0;
                figure =
                    StatTiles::new(self.id.with("figure-tiles"), count, KIOSK_FIGURE_MIN, 12.0).show(&mut row, figures);
                y += row.min_rect().height() + gap;
            }

            // the stage takes the room the rest leaves, the foot's and a stacked aside's as
            // they were last drawn
            let foot_room = if self.foot.is_some() { held.foot + gap } else { 0.0 };
            let aside_room = if self.aside.is_some() && !wide {
                held.aside + gap
            } else {
                0.0
            };
            let stage_height = (bottom - y - foot_room - aside_room).max(KIOSK_STAGE_MIN);
            let side = kiosk_aside_width(self.aside_width);
            let stage_width = if self.aside.is_some() && wide {
                (width - side - gap).max(1.0)
            } else {
                width
            };
            let stage_rect = Rect::from_min_size(pos2(left, y), vec2(stage_width, stage_height));
            {
                let mut on = ui.new_child(
                    UiBuilder::new()
                        .id_salt(self.id.with("stage"))
                        .max_rect(stage_rect)
                        .layout(Layout::top_down(Align::Min)),
                );
                on.set_clip_rect(stage_rect.intersect(ui.clip_rect()));
                if let Some(stage) = stage.take() {
                    stage(&mut on);
                }
            }
            let mut aside_rect = None;
            let mut beside = None;
            if let Some(aside) = self.aside.take() {
                if wide {
                    let area = Rect::from_min_size(pos2(stage_rect.right() + gap, y), vec2(side, stage_height));
                    let mut column = ui.new_child(
                        UiBuilder::new()
                            .id_salt(self.id.with("aside"))
                            .max_rect(area)
                            .layout(Layout::top_down(Align::Min)),
                    );
                    column.set_clip_rect(area.intersect(ui.clip_rect()));
                    let mut scroll = egui::ScrollArea::vertical()
                        .id_salt(self.id.with("aside-scroll"))
                        .auto_shrink([false, false]);
                    if let Some(offset) = paging.aside {
                        scroll = scroll.vertical_scroll_offset(offset);
                    }
                    let shown = scroll.show(&mut column, |ui| {
                        ui.set_width(side);
                        aside(ui);
                        focus_within(ui, ui.min_rect())
                    });
                    beside = Some((Scrolled::of(&shown), shown.inner));
                    aside_rect = Some(area);
                    y += stage_height + gap;
                } else {
                    y += stage_height + gap;
                    let area = Rect::from_min_size(pos2(left, y), vec2(width, f32::INFINITY));
                    let mut column = ui.new_child(
                        UiBuilder::new()
                            .id_salt(self.id.with("aside"))
                            .max_rect(area)
                            .layout(Layout::top_down(Align::Min)),
                    );
                    column.set_width(width);
                    aside(&mut column);
                    let height = column.min_rect().height();
                    measured.aside = height;
                    aside_rect = Some(Rect::from_min_size(pos2(left, y), vec2(width, height)));
                    y += height + gap;
                }
            } else {
                y += stage_height + gap;
            }
            if let Some(foot) = self.foot.take() {
                // the foot stays in sight: where it would stand below the room's bottom, it is held
                // there on the frame's ground, over the gap before it and the padding under it, the
                // rest scrolling behind it; where everything fits it stands where it would anyway
                let room_bottom = rect.bottom();
                let held_top = (room_bottom - gap - held.foot).min(y);
                if held_top < y - 0.5 {
                    let ground = Rect::from_min_max(
                        pos2(ui.max_rect().left(), held_top - gap),
                        pos2(ui.max_rect().right(), room_bottom),
                    );
                    ui.painter().rect_filled(ground, 0.0, t.color("background"));
                }
                let area = Rect::from_min_size(pos2(left, held_top), vec2(width, f32::INFINITY));
                let mut strip = ui.new_child(
                    UiBuilder::new()
                        .id_salt(self.id.with("foot"))
                        .max_rect(area)
                        .layout(Layout::top_down(Align::Min)),
                );
                strip.set_width(width);
                strip.spacing_mut().item_spacing.y = 0.0;
                foot(&mut strip);
                let height = strip.min_rect().height();
                measured.foot = height;
                y += height + gap;
            }
            // the column grows to the frame's height and no further than its pieces need
            let content = Rect::from_min_max(
                pos2(ui.max_rect().left(), top),
                pos2(ui.max_rect().right(), y.max(top + rect.height())),
            );
            ui.advance_cursor_after_rect(content);
            // the aside's content reaches past the frame's as it scrolls
            let focused = focus_within(ui, content) || beside.is_some_and(|(_, focused)| focused);
            (figure, stage_rect, aside_rect, beside, focused)
        });
        if self.framed {
            ui.painter().rect_stroke(
                rect,
                0.0,
                egui::Stroke::new(1.0, t.color("border-strong")),
                egui::StrokeKind::Inside,
            );
        }
        if !close(&measured, &held) {
            ui.data_mut(|d| d.insert_temp(held_id, measured));
            ui.ctx().request_discard("the kiosk's pieces changed their size");
        }
        let (figure, stage, aside, beside, focused) = shown.inner;
        let nothing_focused = ui.ctx().memory(|m| m.focused().is_none());
        let mut paging = Paging {
            taken: paging.taken,
            ..Default::default()
        };
        if focused || nothing_focused {
            page(ui, Scrolled::of(&shown), beside, &mut paging);
        }
        ui.data_mut(|d| d.insert_temp(paging_id, paging));
        KioskResponse {
            figure,
            stacked: !wide,
            stage,
            aside,
        }
    }

    /// Draws the head at `at`, `width` wide, and answers with its height: the mark, the title
    /// taking the room left, then the actions and the clock at its end, one row centered and 12
    /// apart, its pieces at the end going onto a line of their own 4 below where they do not fit.
    fn head(&mut self, ui: &mut Ui, at: egui::Pos2, width: f32, wide: bool, held: &Held, measured: &mut Held) -> f32 {
        let t = tokens(ui.ctx());
        let gap = 12.0;
        let ink = t.color("foreground");
        let clock = self.clock.as_ref().map(|clock| clock_galley(ui, clock, wide, ink));
        let title_line = TextRole::PageTitle.line_height(&t);
        let mark = self.mark.is_some().then_some(held.mark);
        let actions = self.actions.is_some().then_some(held.actions);
        // the pieces after the title, each its width and height, kept on the title's line while
        // they fit there with the title given no room at all, as `flex-1` gives it
        let mut ends: Vec<(egui::Vec2, bool)> = Vec::new();
        let mut used = mark.map_or(0.0, |m| m.x + gap);
        if let Some(size) = actions {
            ends.push((size, false));
        }
        if let Some(g) = &clock {
            ends.push((g.size(), false));
        }
        let mut wrapped = false;
        for end in &mut ends {
            if !wrapped && used + gap + end.0.x <= width + 0.5 {
                used += gap + end.0.x;
            } else {
                wrapped = true;
                end.1 = true;
            }
        }
        let first_height = ends
            .iter()
            .filter(|(_, below)| !below)
            .map(|(size, _)| size.y)
            .chain(mark.map(|m| m.y))
            .fold(title_line, f32::max);
        let second_height = ends
            .iter()
            .filter(|(_, below)| *below)
            .map(|(size, _)| size.y)
            .fold(0.0, f32::max);
        let middle = |line_top: f32, line: f32, height: f32| line_top + (line - height) / 2.0;
        let second_top = at.y + first_height + 4.0;

        // the mark, at its own size
        let mut x = at.x;
        if let Some(mark) = self.mark.take() {
            let size = held.mark;
            let area = Rect::from_min_size(
                pos2(x, middle(at.y, first_height, size.y)),
                vec2(width, first_height.max(size.y)),
            );
            let mut cell = ui.new_child(
                UiBuilder::new()
                    .id_salt(self.id.with("mark"))
                    .max_rect(area)
                    .layout(Layout::left_to_right(Align::Min)),
            );
            mark(&mut cell);
            measured.mark = cell.min_rect().size();
            x += size.x + gap;
        }

        // the ends: from the end of the first line the clock and the actions before it, and from
        // the start of the second those that went down, the actions first
        let actions_end = actions.map(|size| (size, ends[0].1));
        let clock_end = clock.as_ref().map(|g| (g.size(), ends[ends.len() - 1].1));
        let mut end = at.x + width;
        let mut actions_min = None;
        let mut clock_min = None;
        if let Some((size, false)) = clock_end {
            end -= size.x;
            clock_min = Some(pos2(end, middle(at.y, first_height, size.y)));
            end -= gap;
        }
        if let Some((size, false)) = actions_end {
            end -= size.x;
            actions_min = Some(pos2(end, middle(at.y, first_height, size.y)));
            end -= gap;
        }
        let mut start = at.x;
        if let Some((size, true)) = actions_end {
            actions_min = Some(pos2(start, middle(second_top, second_height, size.y)));
            start += size.x + gap;
        }
        if let Some((size, true)) = clock_end {
            clock_min = Some(pos2(start, middle(second_top, second_height, size.y)));
        }

        // the title takes the room left on its line, cut to one line
        let title_room = (end - x).max(0.0);
        let title = WidgetText::from(TextRole::PageTitle.rich(&t, &self.title).color(ink)).into_galley(
            ui,
            Some(TextWrapMode::Truncate),
            title_room,
            TextRole::PageTitle.font(&t),
        );
        let title_at = pos2(x, middle(at.y, first_height, title.size().y));
        let said = ui.interact(
            Rect::from_min_size(title_at, title.size()),
            self.id.with("title"),
            Sense::hover(),
        );
        said.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Heading, true, &self.title));
        ui.painter().galley(title_at, title, ink);

        if let (Some(actions), Some(min)) = (self.actions.take(), actions_min) {
            let area = Rect::from_min_size(min, vec2(width, f32::INFINITY));
            let mut row = ui.new_child(
                UiBuilder::new()
                    .id_salt(self.id.with("actions"))
                    .max_rect(area)
                    .layout(Layout::left_to_right(Align::Min)),
            );
            row.spacing_mut().item_spacing.x = 4.0;
            row.visuals_mut().override_text_color = Some(t.color("muted-foreground"));
            actions(&mut row);
            measured.actions = row.min_rect().size();
        }
        if let (Some(g), Some(min)) = (clock, clock_min) {
            let said = ui.interact(
                Rect::from_min_size(min, g.size()),
                self.id.with("clock"),
                Sense::hover(),
            );
            let text = self.clock.clone().unwrap_or_default();
            said.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &text));
            ui.painter().galley(min, g, ink);
        }
        if wrapped {
            first_height + 4.0 + second_height
        } else {
            first_height
        }
    }
}

/// The clock in tabular figures, on one line: `text.statistic` in a wide room, `text.page` at
/// 500 in a narrow one.
fn clock_galley(ui: &Ui, clock: &str, wide: bool, ink: Color32) -> Arc<Galley> {
    let t = tokens(ui.ctx());
    let (size, line_height, tracking, weight) = if wide {
        let spec = t.text(TextRole::Statistic.key());
        (spec.size, spec.line_height, spec.tracking, spec.weight)
    } else {
        let spec = t.text("page");
        (spec.size, spec.line_height, 0.0, t.weight(Weight::Medium))
    };
    let mut format = egui::TextFormat {
        font_id: egui::FontId::proportional(size),
        color: ink,
        line_height: Some(line_height),
        extra_letter_spacing: tracking * size,
        ..Default::default()
    };
    format.coords.push("wght", weight);
    let job = crate::tabular_job(ui.ctx(), clock, format);
    ui.fonts_mut(|f| f.layout_job(job))
}

/// Takes PageUp, PageDown, Home and End where the focused widget left them: for the aside beside
/// the stage while the focus is in it or while the frame fits, otherwise for the frame. A focused
/// text field keeps Home and End. A key nothing can scroll by is left where it is.
fn page(ui: &Ui, frame: Scrolled, beside: Option<(Scrolled, bool)>, paging: &mut Paging) {
    let (target, aside) = match beside {
        Some((aside, focused)) if focused || frame.fits() => (aside, true),
        _ => (frame, false),
    };
    if target.fits() {
        return;
    }
    let typing = ui.ctx().text_edit_focused();
    let keys: Vec<Key> = ui.input_mut(|i| {
        [Key::PageUp, Key::PageDown, Key::Home, Key::End]
            .into_iter()
            .filter(|key| !(typing && matches!(key, Key::Home | Key::End)))
            .filter(|key| i.consume_key(Modifiers::NONE, *key))
            .collect()
    });
    if keys.is_empty() {
        return;
    }
    // a pass drawn again sees the same keys: they were taken once already
    let now = ui.ctx().cumulative_frame_nr();
    if paging.taken == Some(now) {
        return;
    }
    paging.taken = Some(now);
    let offset = target.paged(&keys);
    if aside {
        paging.aside = Some(offset);
    } else {
        paging.frame = Some(offset);
    }
    ui.ctx().request_repaint();
}

fn close(a: &Held, b: &Held) -> bool {
    (a.mark - b.mark).length() < 0.5
        && (a.actions - b.actions).length() < 0.5
        && (a.aside - b.aside).abs() < 0.5
        && (a.foot - b.foot).abs() < 0.5
}
