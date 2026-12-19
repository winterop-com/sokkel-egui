//! A wall of data sources for a screen across a room, after sokkel-ui's `StatusWall` and
//! `StatusTile`.

use std::sync::Arc;

use egui::{
    Color32, CornerRadius, Galley, Id, Key, Mesh, Pos2, Rect, Response, Sense, Stroke, StrokeKind, TextWrapMode, Ui,
    UiBuilder, Widget, WidgetText, pos2, vec2,
};

use super::freshness::live_pulse;
use crate::{Chip, ChipTone, Freshness, Icon, Tokens, icons, tokens};

/// How a source on the wall is doing: answering, answering badly, not answering, or not known yet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WallStatus {
    Up,
    Degraded,
    Down,
    #[default]
    Unknown,
}

/// The four statuses in the spec's order.
pub const WALL_STATUSES: [WallStatus; 4] = [
    WallStatus::Up,
    WallStatus::Degraded,
    WallStatus::Down,
    WallStatus::Unknown,
];

impl WallStatus {
    /// The status's state in the contract's paints (`status-wall.base.<key>.tile`).
    pub fn key(self) -> &'static str {
        match self {
            Self::Up => "up",
            Self::Degraded => "degraded",
            Self::Down => "down",
            Self::Unknown => "unknown",
        }
    }

    fn known(self) -> bool {
        self != Self::Unknown
    }
}

/// The words a status tile says, each with an English default: each status's word.
#[derive(Clone, Debug)]
pub struct StatusWallWords {
    pub up: String,
    pub degraded: String,
    pub down: String,
    pub unknown: String,
}

impl Default for StatusWallWords {
    fn default() -> Self {
        Self {
            up: "Up".into(),
            degraded: "Degraded".into(),
            down: "Down".into(),
            unknown: "Unknown".into(),
        }
    }
}

impl StatusWallWords {
    /// The word for a status.
    pub fn of(&self, status: WallStatus) -> &str {
        match status {
            WallStatus::Up => &self.up,
            WallStatus::Degraded => &self.degraded,
            WallStatus::Down => &self.down,
            WallStatus::Unknown => &self.unknown,
        }
    }
}

/// The narrowest a tile on the wall gets: 160, 224 (the default) or 288.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WallTile {
    Sm,
    #[default]
    Md,
    Lg,
}

impl WallTile {
    pub fn width(self) -> f32 {
        match self {
            Self::Sm => 160.0,
            Self::Md => 224.0,
            Self::Lg => 288.0,
        }
    }
}

/// The tiles' gap on the wall.
const WALL_GAP: f32 = 12.0;
/// A tile's padding and the gap between its pieces.
const PAD: f32 = 12.0;
const GAP: f32 = 8.0;
/// The series along a tile's foot, and the glow under its top.
const SERIES_HEIGHT: f32 = 32.0;
const GLOW_HEIGHT: f32 = 64.0;

/// How many columns a wall this wide holds: as many as fit with none narrower than `tile` and 12
/// between them, and one where the room is narrower than a tile.
pub fn wall_columns(width: f32, tile: f32) -> usize {
    (((width + WALL_GAP) / (tile + WALL_GAP)).floor() as usize).max(1)
}

/// How many columns a wall `width` wide lays `count` tiles in, as sokkel-ui's `statusWallColumns`
/// sets its grid: as many as fit at the narrowest `tile` ([`wall_columns`]); with `columns`, at
/// most that many, each then at least its share of the row less the gaps; with `fill`, no more
/// than the tiles given, so they share the row rather than leave empty places at its end (the
/// web's `auto-fit` against `auto-fill`).
pub fn status_wall_columns(width: f32, tile: f32, fill: bool, columns: Option<usize>, count: usize) -> usize {
    let narrowest = tile.min(width);
    let narrowest = match columns.filter(|&c| c >= 1) {
        // each at least its share of the row: the 0.01 keeps a share that fits exactly from
        // rounding down to one fewer
        Some(c) => narrowest.max((width - WALL_GAP * (c as f32 - 1.0)) / c as f32 - 0.01),
        None => narrowest,
    };
    let fit = wall_columns(width, narrowest);
    if fill { fit.min(count.max(1)) } else { fit }
}

/// A series as the points of the line along a tile's foot, in a box `width` by `height` from its
/// top left: values spaced evenly across the width, the lowest 1 above the foot and the highest 1
/// below the top; one value, or equal values, a level line through the middle.
pub fn wall_series_points(values: &[f64], width: f32, height: f32) -> Vec<Pos2> {
    if values.is_empty() {
        return Vec::new();
    }
    let min = values.iter().copied().fold(f64::INFINITY, f64::min);
    let max = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let span = max - min;
    let y = |value: f64| {
        if span == 0.0 {
            height / 2.0
        } else {
            1.0 + (height - 2.0) * (1.0 - ((value - min) / span) as f32)
        }
    };
    if values.len() == 1 {
        return vec![pos2(0.0, y(values[0])), pos2(width, y(values[0]))];
    }
    let step = width / (values.len() - 1) as f32;
    values
        .iter()
        .enumerate()
        .map(|(index, &value)| pos2(index as f32 * step, y(value)))
        .collect()
}

/// One source on a [`StatusWall`], read at a glance from across a room, after sokkel-ui's
/// `StatusTile`: its name under a quiet caption, its status as a word with a dot, one large figure
/// with its unit, a line of detail, its freshness, and its readings over time faint along the
/// foot. The status colors the tile's edge, a rule 2 thick along its top and a glow 64 tall under
/// it: good while up, warning while degraded, critical and breathing with the live pulse while
/// down; unknown has no color, a dashed edge and a hollow dot.
///
/// With [`StatusTile::selectable`] the whole tile is one button saying whether it is
/// [`StatusTile::selected`]; with [`StatusTile::href`] one link. Tab reaches it; Enter presses
/// either, Space the button. Shown alone with `ui.add` it takes the room's width and its own
/// height; its response's `clicked` is the press.
#[derive(Clone, Debug)]
#[must_use = "add it with `ui.add(...)` or put it on a `StatusWall`"]
pub struct StatusTile {
    id: String,
    name: String,
    status: WallStatus,
    caption: Option<String>,
    icon: Option<Icon>,
    value: Option<String>,
    unit: Option<String>,
    detail: Option<String>,
    detail_lines: usize,
    series: Vec<f64>,
    series_label: Option<String>,
    flag: Option<String>,
    updated_at: Option<Option<i64>>,
    now: Option<i64>,
    selected: bool,
    selectable: bool,
    href: Option<String>,
    words: StatusWallWords,
}

impl StatusTile {
    /// A tile for the source `name`, keyed by `id` on its wall.
    pub fn new(id: impl Into<String>, name: impl Into<String>, status: WallStatus) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            status,
            caption: None,
            icon: None,
            value: None,
            unit: None,
            detail: None,
            detail_lines: 1,
            series: Vec::new(),
            series_label: None,
            flag: None,
            updated_at: None,
            now: None,
            selected: false,
            selectable: false,
            href: None,
            words: StatusWallWords::default(),
        }
    }

    /// The tile's key on its wall, said back when it is pressed.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// A quiet line over the name, such as the source's kind.
    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    /// Drawn before the name, 16 across.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// The tile's one figure, such as its latency: `214`.
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// The figure's unit: `ms`.
    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = Some(unit.into());
        self
    }

    /// A line under the figure, such as why the source is degraded.
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// How many lines the detail may take before it is cut with an ellipsis: one by default.
    pub fn detail_lines(mut self, lines: usize) -> Self {
        self.detail_lines = lines.max(1);
        self
    }

    /// The detail wrapped to at most its lines at `width`, the last cut with an ellipsis.
    fn detail_galley(&self, ui: &Ui, t: &Tokens, detail: &str, width: f32) -> Arc<Galley> {
        if self.detail_lines <= 1 {
            return text(ui, t, "help", detail, width, false);
        }
        let spec = t.text("help");
        let rich = egui::RichText::new(detail)
            .size(spec.size)
            .line_height(Some(spec.line_height))
            .extra_letter_spacing(spec.tracking * spec.size)
            .variation("wght", spec.weight);
        let mut job = (*WidgetText::from(rich).into_layout_job(
            ui.style(),
            egui::FontSelection::FontId(egui::FontId::proportional(spec.size)),
            egui::Align::Min,
        ))
        .clone();
        job.wrap.max_width = width;
        job.wrap.max_rows = self.detail_lines;
        ui.fonts_mut(|f| f.layout_job(job))
    }

    /// The width a tile `outer` wide gives its pieces: inside its 1 edge, padded 12.
    fn inner_width(outer: f32) -> f32 {
        (outer - 2.0 * (1.0 + PAD)).max(1.0)
    }

    /// Readings over time, oldest first, drawn along the tile's foot in the status's color.
    pub fn series(mut self, series: impl Into<Vec<f64>>) -> Self {
        self.series = series.into();
        self
    }

    /// What the series shows, for a screen reader; without it the series is decoration.
    pub fn series_label(mut self, label: impl Into<String>) -> Self {
        self.series_label = Some(label.into());
        self
    }

    /// A small outline chip at the head's end, such as the word Simulated.
    pub fn flag(mut self, flag: impl Into<String>) -> Self {
        self.flag = Some(flag.into());
        self
    }

    /// When the source was last heard from, in milliseconds since the epoch, `None` for never:
    /// said as its freshness at the foot. Without it no freshness is drawn.
    pub fn updated_at(mut self, at: Option<i64>) -> Self {
        self.updated_at = Some(at);
        self
    }

    /// The moment the freshness counts from; without it, the system clock.
    pub fn now(mut self, now: i64) -> Self {
        self.now = Some(now);
        self
    }

    /// Draws the tile as the one chosen: edged and ringed in primary.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Makes the whole tile one button, as the web's `onSelect`.
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    /// Makes the whole tile one link, to the source's own page, opened in this tab.
    pub fn href(mut self, href: impl Into<String>) -> Self {
        self.href = Some(href.into());
        self
    }

    pub fn words(mut self, words: StatusWallWords) -> Self {
        self.words = words;
        self
    }

    fn interactive(&self) -> bool {
        self.selectable || self.href.is_some()
    }

    fn head_line(&self) -> bool {
        self.caption.is_some() || self.flag.is_some()
    }

    fn figure(&self) -> bool {
        self.value.is_some() || self.unit.is_some()
    }

    /// The tile's own height: its pieces' lines, 8 apart, inside a 1 edge padded 12, the series
    /// standing flush with the foot in place of the bottom padding.
    fn natural_height(&self, ui: &Ui, t: &Tokens, width: f32) -> f32 {
        let line = |role: &str| t.text(role).line_height;
        let mut height = 1.0 + PAD;
        if self.head_line() {
            height += line("xs").max(if self.flag.is_some() { 20.0 } else { 0.0 }) + 2.0;
        }
        height += line("label").max(16.0);
        height += GAP + line("label").max(10.0);
        if self.figure() {
            height += GAP + line("statistic").max(line("sm"));
        }
        if let Some(detail) = &self.detail {
            let lines = if self.detail_lines > 1 {
                self.detail_galley(ui, t, detail, Self::inner_width(width)).size().y
            } else {
                line("help")
            };
            height += GAP + lines;
        }
        if self.updated_at.is_some() {
            height += GAP + line("help");
        }
        if self.series.is_empty() {
            height += PAD + 1.0;
        } else {
            height += GAP + SERIES_HEIGHT + 1.0;
        }
        height
    }

    /// What a screen reader hears of a tile that is a control: its name and its status's word.
    fn spoken(&self) -> String {
        format!("{} {}", self.name, self.words.of(self.status))
    }

    /// Draws the tile into `rect`: the tile's control (or its hover) and whether it was pressed,
    /// a link by Enter or the pointer alone.
    fn draw(self, ui: &mut Ui, rect: Rect) -> (Response, bool) {
        let t = tokens(ui.ctx());
        let id = ui.unique_id().with(("status-tile", &self.id));
        let interactive = self.interactive();
        let response = ui.interact(rect, id, if interactive { Sense::click() } else { Sense::hover() });
        if interactive {
            let role = if self.href.is_some() {
                egui::Role::Link
            } else {
                egui::Role::Button
            };
            let spoken = self.spoken();
            let selected = self.selected;
            response.widget_info(|| {
                if role == egui::Role::Button {
                    egui::WidgetInfo::selected(role, true, selected, &spoken)
                } else {
                    egui::WidgetInfo::labeled(role, true, &spoken)
                }
            });
            if response.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
        }
        if ui.is_rect_visible(rect) {
            self.paint(ui, &t, rect, &response);
        }
        // a link follows on Enter alone, as a link does on the web; a button on Enter and Space
        let by_space = ui.input(|i| i.key_pressed(Key::Space) && !i.pointer.any_click());
        let pressed = response.clicked() && !(self.href.is_some() && by_space);
        if pressed && let Some(href) = &self.href {
            ui.ctx().open_url(egui::OpenUrl::same_tab(href));
        }
        (response, pressed)
    }

    fn paint(&self, ui: &mut Ui, t: &Tokens, rect: Rect, response: &Response) {
        let status = self.status;
        let known = status.known();
        let pulse = if status == WallStatus::Down {
            live_pulse(ui)
        } else {
            1.0
        };
        let paint = |state: &str, piece: &str| t.paint(&format!("status-wall.base.{state}.{piece}"));
        let rest = paint("rest", "tile").unwrap_or_default();
        let tile = paint(status.key(), "tile").unwrap_or_default();
        let ground = rest.ground.unwrap_or_else(|| t.color("card"));
        let ink = rest.ink.unwrap_or_else(|| t.color("card-foreground"));
        let radius = t.radius("surface");
        let inner_radius = (radius.nw as f32 - 1.0).max(0.0);
        let inner = rect.shrink(1.0);
        let painter = ui.painter();
        painter.rect_filled(rect, radius, ground);
        if self.interactive() && ui.rect_contains_pointer(rect) {
            let wash = paint("hover", "tile")
                .and_then(|p| p.ground)
                .unwrap_or_else(|| t.color("hover"));
            painter.rect_filled(rect, radius, wash);
        }
        if known {
            // the glow: the status at 10 or 18 percent at the top, nothing 64 down
            if let Some(glow) = paint(status.key(), "glow").and_then(|p| p.ground) {
                let height = GLOW_HEIGHT.min(inner.height());
                let band = Rect::from_min_size(inner.min, vec2(inner.width(), height));
                painter.add(top_band(
                    band,
                    inner_radius,
                    glow.gamma_multiply(pulse),
                    Color32::TRANSPARENT,
                ));
            }
            // the rule, 2 thick along the top inside the edge
            if let Some(rule) = tile.rule {
                let band = Rect::from_min_size(inner.min, vec2(inner.width(), 2.0));
                painter.add(top_band(band, inner_radius, rule, rule));
            }
        }
        // the edge: the status mixed into border, dashed border-strong while unknown, primary chosen
        let edge = if self.selected {
            paint("selected", "tile")
                .and_then(|p| p.edge)
                .unwrap_or_else(|| t.color("primary"))
        } else {
            tile.edge.unwrap_or_else(|| t.color("border-strong"))
        };
        if known {
            painter.rect_stroke(rect, radius, Stroke::new(1.0, edge), StrokeKind::Inside);
        } else {
            dashed_round_rect(
                painter,
                rect.shrink(0.5),
                radius.nw as f32 - 0.5,
                Stroke::new(1.0, edge),
            );
        }
        if self.selected {
            let (color, width) = paint("selected", "tile")
                .and_then(|p| p.ring)
                .unwrap_or_else(|| (t.color("primary"), 1.0));
            painter.rect_stroke(
                rect,
                CornerRadius::from(radius.nw.saturating_add(width as u8)),
                Stroke::new(width, color),
                StrokeKind::Outside,
            );
        }
        if response.has_focus() {
            let (color, width, offset) = paint("focus", "tile").and_then(|p| p.outline).unwrap_or_else(|| {
                (
                    t.color("ring"),
                    t.length("focus-ring-width"),
                    t.length("focus-ring-offset"),
                )
            });
            painter.rect_stroke(
                rect.expand(offset),
                CornerRadius::from(radius.nw.saturating_add(offset as u8)),
                Stroke::new(width, color),
                StrokeKind::Outside,
            );
        }

        // the pieces, top down
        let left = rect.left() + 1.0 + PAD;
        let right = rect.right() - 1.0 - PAD;
        let width = (right - left).max(1.0);
        let muted = t.color("muted-foreground");
        let mut y = rect.top() + 1.0 + PAD;
        if self.head_line() {
            let line = t
                .text("xs")
                .line_height
                .max(if self.flag.is_some() { 20.0 } else { 0.0 });
            let row = Rect::from_min_max(pos2(left, y), pos2(right, y + line));
            let mut end = right;
            if let Some(flag) = &self.flag {
                let mut child = ui.new_child(
                    UiBuilder::new()
                        .id_salt(("status-tile-flag", &self.id))
                        .max_rect(row)
                        .layout(egui::Layout::right_to_left(egui::Align::Center)),
                );
                child.add(Chip::new(flag).tone(ChipTone::Outline));
                end = child.min_rect().left() - 8.0;
            }
            if let Some(caption) = &self.caption {
                let caption_ink = paint("rest", "caption").and_then(|p| p.ink).unwrap_or(muted);
                let galley = text(ui, t, "xs", caption, (end - left).max(1.0), false);
                ui.painter()
                    .galley(pos2(left, row.center().y - galley.size().y / 2.0), galley, caption_ink);
            }
            y += line + 2.0;
        }
        // the icon and the name, 6 apart
        let line = t.text("label").line_height.max(16.0);
        let mid = y + line / 2.0;
        let mut x = left;
        if let Some(icon) = self.icon {
            icons::paint(ui.painter(), pos2(x + 8.0, mid), icon, 16.0, ink);
            x += 16.0 + 6.0;
        }
        let name_ink = paint("rest", "name").and_then(|p| p.ink).unwrap_or(ink);
        let galley = text(ui, t, "label", &self.name, (right - x).max(1.0), false);
        ui.painter()
            .galley(pos2(x, mid - galley.size().y / 2.0), galley, name_ink);
        y += line + GAP;

        // the status: a dot 10 across and the word, 6 apart
        let line = t.text("label").line_height.max(10.0);
        let mid = y + line / 2.0;
        let said = paint(status.key(), "status").unwrap_or_default();
        let mark = said.mark.unwrap_or_else(|| t.color("faint"));
        let center = pos2(left + 5.0, mid);
        if known {
            ui.painter().circle_filled(center, 5.0, mark.gamma_multiply(pulse));
        } else {
            ui.painter().rect_stroke(
                Rect::from_center_size(center, vec2(10.0, 10.0)),
                5.0,
                Stroke::new(1.0, mark),
                StrokeKind::Inside,
            );
        }
        let galley = text(
            ui,
            t,
            "label",
            self.words.of(status),
            (right - left - 16.0).max(1.0),
            false,
        );
        ui.painter().galley(
            pos2(left + 16.0, mid - galley.size().y / 2.0),
            galley,
            said.ink.unwrap_or(muted),
        );
        y += line;

        // the figure: the value and its unit on one baseline, 6 apart
        if self.figure() {
            y += GAP;
            let line = t.text("statistic").line_height.max(t.text("sm").line_height);
            let unit = self.unit.as_ref().map(|unit| text(ui, t, "sm", unit, width, false));
            let unit_width = unit.as_ref().map_or(0.0, |unit| unit.size().x + 6.0);
            let value = self
                .value
                .as_ref()
                .map(|value| text(ui, t, "statistic", value, (width - unit_width).max(1.0), true));
            // the value's line sets the baseline; a unit alone sits on the line's own
            let baseline = y + line - (t.text("statistic").line_height - baseline_of(value.as_ref(), 0.0)).max(0.0);
            let mut x = left;
            if let Some(value) = value {
                let value_ink = paint("rest", "value").and_then(|p| p.ink).unwrap_or(ink);
                let at = pos2(x, baseline - baseline_of(Some(&value), 0.0));
                x += value.size().x + 6.0;
                ui.painter().galley(at, value, value_ink);
            }
            if let Some(unit) = unit {
                let unit_ink = paint("rest", "unit").and_then(|p| p.ink).unwrap_or(muted);
                let base = if self.value.is_some() {
                    baseline
                } else {
                    y + line / 2.0 + baseline_of(Some(&unit), 0.0) - unit.size().y / 2.0
                };
                let at = pos2(x, base - baseline_of(Some(&unit), 0.0));
                ui.painter().galley(at, unit, unit_ink);
            }
            y += line;
        }

        // the detail: at most its lines, the last cut with an ellipsis
        if let Some(detail) = &self.detail {
            y += GAP;
            let detail_ink = paint("rest", "detail").and_then(|p| p.ink).unwrap_or(muted);
            let galley = self.detail_galley(ui, t, detail, width);
            let height = galley.size().y.max(t.text("help").line_height);
            ui.painter().galley(pos2(left, y), galley, detail_ink);
            y += height;
        }
        let _ = y;

        // from the foot up: the series flush with it, the freshness over it
        let mut foot = if self.series.is_empty() {
            rect.bottom() - 1.0 - PAD
        } else {
            rect.bottom() - 1.0
        };
        if !self.series.is_empty() {
            let band = Rect::from_min_max(pos2(inner.left(), foot - SERIES_HEIGHT), pos2(inner.right(), foot));
            let tone = paint(status.key(), "series")
                .and_then(|p| p.mark)
                .unwrap_or_else(|| t.color("faint"));
            paint_series(ui, &self.series, band, inner, inner_radius, tone);
            if let Some(label) = &self.series_label {
                let said = ui.interact(
                    band,
                    ui.unique_id().with(("status-tile-series", &self.id)),
                    Sense::hover(),
                );
                said.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, label));
            }
            foot -= SERIES_HEIGHT + GAP;
        }
        if let Some(at) = self.updated_at {
            let line = t.text("help").line_height;
            let row = Rect::from_min_max(pos2(left, foot - line), pos2(right, foot));
            let mut child = ui.new_child(
                UiBuilder::new()
                    .id_salt(("status-tile-foot", &self.id))
                    .max_rect(row)
                    .layout(egui::Layout::right_to_left(egui::Align::Center)),
            );
            let mut mark = Freshness::new(at);
            if let Some(now) = self.now {
                mark = mark.now(now);
            }
            child.add(mark);
        }
    }
}

impl Widget for StatusTile {
    fn ui(self, ui: &mut Ui) -> Response {
        let t = tokens(ui.ctx());
        let height = self.natural_height(ui, &t, ui.available_width());
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
        self.draw(ui, rect).0
    }
}

/// What a wall did in a frame.
pub struct StatusWallResponse {
    /// The whole wall.
    pub response: Response,
    /// Each tile's response, in the wall's order.
    pub tiles: Vec<Response>,
    /// The id of the tile pressed this frame, as the web's `onSelect`.
    pub pressed: Option<String>,
}

/// A wall of data sources for a screen across a room, after sokkel-ui's `StatusWall`: its
/// [`StatusTile`]s 12 apart in as many equal columns as fit with none narrower than the wall's
/// tile size (160, 224 or 288), one column where the room is narrower than that, at most
/// [`columns`](StatusWall::columns) when given, and with [`fill`](StatusWall::fill) the tiles
/// given sharing a row that has room for more; the tiles of a row as tall as the tallest, wrapping onto more rows and never scrolling sideways. A screen
/// reader meets it as a group named by `label`; Tab reaches each tile that is a control in the
/// wall's order.
pub struct StatusWall<'a> {
    id: Id,
    label: String,
    tiles: &'a [StatusTile],
    tile: WallTile,
    fill: bool,
    columns: Option<usize>,
}

impl<'a> StatusWall<'a> {
    /// A wall keyed by `id` of `tiles`, named `label` for a screen reader.
    pub fn new(id: impl egui::AsIdSalt, label: impl Into<String>, tiles: &'a [StatusTile]) -> Self {
        Self {
            id: Id::unique(id),
            label: label.into(),
            tiles,
            tile: WallTile::Md,
            fill: false,
            columns: None,
        }
    }

    /// Lets the tiles given share the row, so a few in a wide room leave no empty places at its
    /// end; without it a row keeps the places it has room for.
    pub fn fill(mut self, fill: bool) -> Self {
        self.fill = fill;
        self
    }

    /// At most this many tiles to a row, each then at least its share of the row less the gaps;
    /// fewer where the room is narrow.
    pub fn columns(mut self, columns: usize) -> Self {
        self.columns = Some(columns);
        self
    }

    /// The narrowest a tile gets: 160 (`Sm`), 224 (`Md`, the default) or 288 (`Lg`).
    pub fn tile(mut self, tile: WallTile) -> Self {
        self.tile = tile;
        self
    }

    pub fn show(self, ui: &mut Ui) -> StatusWallResponse {
        let t = tokens(ui.ctx());
        let width = ui.available_width();
        let columns = status_wall_columns(width, self.tile.width(), self.fill, self.columns, self.tiles.len());
        let tile_width = ((width - WALL_GAP * (columns as f32 - 1.0)) / columns as f32).max(1.0);
        let heights: Vec<f32> = self
            .tiles
            .chunks(columns)
            .map(|row| {
                row.iter()
                    .map(|tile| tile.natural_height(ui, &t, tile_width))
                    .fold(0.0, f32::max)
            })
            .collect();
        let total = heights.iter().sum::<f32>() + WALL_GAP * (heights.len().saturating_sub(1)) as f32;
        let (rect, response) = ui.allocate_exact_size(vec2(width, total), Sense::hover());
        let mut group = ui.new_child(UiBuilder::new().id_salt(self.id).max_rect(rect));
        ui.ctx().accesskit_node_builder(group.unique_id(), |node| {
            node.set_role(egui::accesskit::Role::Group);
            node.set_label(self.label.clone());
            node.set_bounds(egui::accesskit::Rect {
                x0: rect.min.x.into(),
                y0: rect.min.y.into(),
                x1: rect.max.x.into(),
                y1: rect.max.y.into(),
            });
        });
        let mut tiles = Vec::with_capacity(self.tiles.len());
        let mut pressed = None;
        let mut top = rect.top();
        for (row, height) in self.tiles.chunks(columns).zip(&heights) {
            for (column, tile) in row.iter().enumerate() {
                let at = pos2(rect.left() + column as f32 * (tile_width + WALL_GAP), top);
                let id = tile.id.clone();
                let (drawn, was_pressed) = tile
                    .clone()
                    .draw(&mut group, Rect::from_min_size(at, vec2(tile_width, *height)));
                if was_pressed {
                    pressed = Some(id);
                }
                tiles.push(drawn);
            }
            top += height + WALL_GAP;
        }
        StatusWallResponse {
            response,
            tiles,
            pressed,
        }
    }
}

/// One line of `text` in a role, cut with an ellipsis at `width`; tabular figures with `tabular`.
fn text(ui: &Ui, t: &Tokens, role: &str, text: &str, width: f32, tabular: bool) -> Arc<Galley> {
    let spec = t.text(role);
    if tabular {
        let mut format = egui::TextFormat {
            font_id: egui::FontId::proportional(spec.size),
            color: Color32::PLACEHOLDER,
            line_height: Some(spec.line_height),
            extra_letter_spacing: spec.tracking * spec.size,
            ..Default::default()
        };
        format.coords.push("wght", spec.weight);
        let mut job = crate::tabular_job(ui.ctx(), text, format);
        job.wrap.max_width = width;
        job.wrap.max_rows = 1;
        job.wrap.break_anywhere = true;
        return ui.fonts_mut(|f| f.layout_job(job));
    }
    let rich = egui::RichText::new(text)
        .size(spec.size)
        .line_height(Some(spec.line_height))
        .extra_letter_spacing(spec.tracking * spec.size)
        .variation("wght", spec.weight);
    WidgetText::from(rich).into_galley(
        ui,
        Some(TextWrapMode::Truncate),
        width,
        egui::FontId::proportional(spec.size),
    )
}

/// The first row's baseline from a galley's top; `or` without a galley.
fn baseline_of(galley: Option<&Arc<Galley>>, or: f32) -> f32 {
    galley
        .and_then(|galley| {
            let row = galley.rows.first()?;
            let glyph = row.glyphs.first()?;
            Some(row.pos.y + glyph.pos.y)
        })
        .unwrap_or(or)
}

/// Where the top edge of a rect rounded by `radius` stands at `x`.
fn top_edge(rect: Rect, radius: f32, x: f32) -> f32 {
    rect.top() + corner_drop(rect, radius, x)
}

/// Where the bottom edge of a rect rounded by `radius` stands at `x`.
fn bottom_edge(rect: Rect, radius: f32, x: f32) -> f32 {
    rect.bottom() - corner_drop(rect, radius, x)
}

/// How far a rounded corner's arc stands in from the straight edge at `x`.
fn corner_drop(rect: Rect, radius: f32, x: f32) -> f32 {
    if radius <= 0.0 {
        return 0.0;
    }
    let from = if x < rect.left() + radius {
        rect.left() + radius - x
    } else if x > rect.right() - radius {
        x - (rect.right() - radius)
    } else {
        return 0.0;
    };
    let from = from.min(radius);
    radius - (radius * radius - from * from).max(0.0).sqrt()
}

/// The x positions to sample a rounded rect's width at: each 1 through the corners, the ends of
/// the straight run, and `extra`.
fn samples(rect: Rect, radius: f32, extra: impl IntoIterator<Item = f32>) -> Vec<f32> {
    let mut xs: Vec<f32> = extra.into_iter().collect();
    let r = radius.ceil().max(0.0) as usize;
    for step in 0..=r {
        xs.push(rect.left() + step as f32);
        xs.push(rect.right() - step as f32);
    }
    xs.retain(|x| x.is_finite() && *x >= rect.left() && *x <= rect.right());
    xs.sort_by(f32::total_cmp);
    xs.dedup_by(|a, b| (*a - *b).abs() < 0.01);
    xs
}

/// A band along the top of a rect whose top corners are rounded by `radius`, from `top` at its top
/// edge to `bottom` at its foot, shaded linearly down.
fn top_band(band: Rect, radius: f32, top: Color32, bottom: Color32) -> Mesh {
    let mut mesh = Mesh::default();
    let shade = |y: f32| {
        let share = ((y - band.top()) / band.height().max(1.0)).clamp(0.0, 1.0);
        lerp_color(top, bottom, share)
    };
    for x in samples(band, radius, []) {
        let y = top_edge(band, radius, x).min(band.bottom());
        let index = mesh.vertices.len() as u32;
        mesh.colored_vertex(pos2(x, y), shade(y));
        mesh.colored_vertex(pos2(x, band.bottom()), bottom);
        if index >= 2 {
            mesh.add_triangle(index - 2, index - 1, index);
            mesh.add_triangle(index - 1, index, index + 1);
        }
    }
    mesh
}

fn lerp_color(from: Color32, to: Color32, share: f32) -> Color32 {
    let [a, b] = [from.to_array(), to.to_array()];
    let mix = |i: usize| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * share).round() as u8;
    Color32::from_rgba_premultiplied(mix(0), mix(1), mix(2), mix(3))
}

/// The readings as a line 1.5 thick at 70 percent of `tone` over an area at 12 percent, across
/// `band`, kept inside the tile's rounded foot.
fn paint_series(ui: &Ui, values: &[f64], band: Rect, inner: Rect, radius: f32, tone: Color32) {
    let points: Vec<Pos2> = wall_series_points(values, band.width(), band.height())
        .into_iter()
        .map(|p| band.min + p.to_vec2())
        .collect();
    let line_y = |x: f32| {
        let at = points.partition_point(|p| p.x < x);
        match at {
            0 => points[0].y,
            n if n >= points.len() => points[points.len() - 1].y,
            n => {
                let (a, b) = (points[n - 1], points[n]);
                let share = if b.x > a.x { (x - a.x) / (b.x - a.x) } else { 0.0 };
                a.y + (b.y - a.y) * share
            }
        }
    };
    let area = tone.gamma_multiply(0.12);
    let mut mesh = Mesh::default();
    let mut line: Vec<Pos2> = Vec::new();
    let mut runs: Vec<Vec<Pos2>> = Vec::new();
    for x in samples(band, radius, points.iter().map(|p| p.x)) {
        let floor = bottom_edge(inner, radius, x);
        let y = line_y(x);
        let index = mesh.vertices.len() as u32;
        mesh.colored_vertex(pos2(x, y.min(floor)), area);
        mesh.colored_vertex(pos2(x, floor), area);
        if index >= 2 {
            mesh.add_triangle(index - 2, index - 1, index);
            mesh.add_triangle(index - 1, index, index + 1);
        }
        // the line stops where the rounded foot would cut it
        if y <= floor - 0.75 {
            line.push(pos2(x, y));
        } else if !line.is_empty() {
            runs.push(std::mem::take(&mut line));
        }
    }
    if !line.is_empty() {
        runs.push(line);
    }
    let painter = ui.painter();
    painter.add(mesh);
    let stroke = Stroke::new(1.5, tone.gamma_multiply(0.7));
    for run in runs {
        if run.len() > 1 {
            painter.add(egui::Shape::line(run, stroke));
        }
    }
}

/// A rounded rect's edge drawn dashed, 4 on and 3 off, as `border-dashed` draws it.
fn dashed_round_rect(painter: &egui::Painter, rect: Rect, radius: f32, stroke: Stroke) {
    let r = radius.max(0.0).min(rect.width() / 2.0).min(rect.height() / 2.0);
    let mut path = Vec::new();
    let arc = |path: &mut Vec<Pos2>, center: Pos2, from: f32| {
        for step in 0..=6 {
            let angle = from + std::f32::consts::FRAC_PI_2 * step as f32 / 6.0;
            path.push(center + vec2(angle.cos(), angle.sin()) * r);
        }
    };
    use std::f32::consts::PI;
    arc(&mut path, pos2(rect.left() + r, rect.top() + r), PI);
    arc(&mut path, pos2(rect.right() - r, rect.top() + r), 1.5 * PI);
    arc(&mut path, pos2(rect.right() - r, rect.bottom() - r), 0.0);
    arc(&mut path, pos2(rect.left() + r, rect.bottom() - r), 0.5 * PI);
    path.push(path[0]);
    painter.extend(egui::Shape::dashed_line(&path, stroke, 4.0, 3.0));
}
