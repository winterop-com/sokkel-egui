//! The look every chart kind shares beyond its axes, as sokkel-design's `chart` spec draws it: the
//! tooltip on every popup's look, the lines across at a scale's steps and targets and down at marked
//! categories, a run state's status color, and the legend beside a chart whose entries hide and
//! emphasize their series ([`ChartLegend`]).

use std::sync::Arc;

use egui::{
    Align2, Color32, CornerRadius, FontFamily, FontId, Galley, Id, Margin, Painter, Rect, Response, Role, Sense, Shape,
    Stroke, StrokeKind, TextFormat, Ui, WidgetInfo, pos2, vec2,
};
use sokkel_egui::{Tokens, Weight, tokens};

use crate::kinds::LegendItem;

/// The run states every chart knows without being told, as sokkel-ui's `RUN_STATUSES`: each drawn
/// in its own `status-<state>` color where a spec asks for `statuses`.
pub const RUN_STATUSES: [&str; 9] = [
    "succeeded",
    "failed",
    "running",
    "queued",
    "pending",
    "waiting",
    "cancelled",
    "skipped",
    "completed_with_errors",
];

/// The color token a state's color is drawn in, as sokkel-ui's `STATUS_CSS`: the kind colors
/// `good`, `critical`, `warning` and `info` as themselves, `neutral` as `faint`, and a run state as
/// its own `status-<state>` token (`status-completed-with-errors`).
pub fn status_token(color: &str) -> String {
    match color {
        "good" | "critical" | "warning" | "info" => color.to_owned(),
        "neutral" => "faint".to_owned(),
        state => format!("status-{}", state.replace('_', "-")),
    }
}

/// A paint's color for a chart piece in a state, or the token `or` where the theme lacks the paint.
pub(crate) fn paint(
    t: &Tokens,
    key: &str,
    pick: impl Fn(&sokkel_egui::tokens::Paint) -> Option<Color32>,
    or: &str,
) -> Color32 {
    t.paint(key).and_then(|p| pick(&p)).unwrap_or_else(|| t.color(or))
}

/// The face of a chart's small text (`text.xs`), at `weight` on the variable face.
fn xs(t: &Tokens) -> (FontId, f32) {
    let spec = t.text("xs");
    (FontId::new(spec.size, FontFamily::Proportional), spec.weight)
}

/// `text` in the sans face at `text.xs`, at `weight`; drawn in the painter's color.
fn sans_galley(ui: &Ui, t: &Tokens, text: &str, weight: f32) -> Arc<Galley> {
    let (font, _) = xs(t);
    let rich = egui::RichText::new(text)
        .font(font.clone())
        .line_height(Some(t.text("xs").line_height))
        .variation("wght", weight);
    egui::WidgetText::from(rich).into_galley(ui, Some(egui::TextWrapMode::Extend), f32::INFINITY, font)
}

/// `text` in the code face inside `text.xs` at the medium weight (450), its figures at one width,
/// in `color`: a figure as a tooltip or a legend writes it.
fn figure_galley(ui: &Ui, t: &Tokens, text: &str, color: Color32) -> Arc<Galley> {
    let size = sokkel_egui::mono_small_size(t, t.text("xs").size);
    let font = sokkel_egui::mono_font(ui.ctx(), size, t.weight(Weight::Medium));
    let mut format = TextFormat::simple(font, color);
    format.line_height = Some(t.text("xs").line_height);
    ui.painter()
        .layout_job(sokkel_egui::tabular_job(ui.ctx(), text, format))
}

/// One row of a chart's tooltip: its swatch (none for a figure that is not a series'), its name and
/// its figure as written.
#[derive(Clone, Debug)]
pub(crate) struct TipRow {
    pub color: Option<Color32>,
    pub label: String,
    pub value: String,
}

impl TipRow {
    pub fn new(color: Option<Color32>, label: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            color,
            label: label.into(),
            value: value.into(),
        }
    }
}

impl From<(Color32, String, String)> for TipRow {
    /// A row from its swatch, name and figure; a transparent swatch is none.
    fn from((color, label, value): (Color32, String, String)) -> Self {
        Self::new((color != Color32::TRANSPARENT).then_some(color), label, value)
    }
}

/// The hovered place's figures at the pointer, on every popup's look as sokkel-ui's
/// `tooltipMarkup` draws them: the popover's ground inside a 1px `border-strong` edge, rounded by
/// `radius-surface` over `elevation-pop`, padded 10 across and 6 down, at least 144 wide, in
/// `text.xs`. The title over the rows at the medium weight; a row per figure, 4 apart: its swatch
/// 10 square rounded by `radius-mini`, 8 to its name in the muted ink, and its figure at the end,
/// 16 after the name at least, in the code face at 450 with its figures at one width.
pub(crate) fn tooltip(response: &Response, t: &Arc<Tokens>, title: &str, rows: Vec<TipRow>) {
    let key = "chart.base.rest.tooltip";
    let frame = egui::Frame::new()
        .fill(paint(t, key, |p| p.ground, "popover"))
        .stroke(Stroke::new(1.0, paint(t, key, |p| p.edge, "border-strong")))
        .corner_radius(t.radius("surface"))
        .shadow(t.shadow("elevation-pop"))
        .inner_margin(Margin::symmetric(10, 6));
    let mut tip = egui::Tooltip::for_enabled(response).at_pointer().gap(12.0);
    tip.popup = tip.popup.frame(frame);
    let t = t.clone();
    let title = title.to_owned();
    tip.show(move |ui| {
        let ink = paint(&t, key, |p| p.ink, "popover-foreground");
        let muted = paint(&t, "chart.base.rest.tooltipLabel", |p| p.ink, "muted-foreground");
        let figure_ink = paint(&t, "chart.base.rest.tooltipValue", |p| p.ink, "popover-foreground");
        let line = t.text("xs").line_height;
        let head = (!title.is_empty()).then(|| sans_galley(ui, &t, &title, t.weight(Weight::Medium)));
        let laid: Vec<(Option<Color32>, Arc<Galley>, Arc<Galley>)> = rows
            .iter()
            .map(|row| {
                (
                    row.color,
                    sans_galley(ui, &t, &row.label, xs(&t).1),
                    figure_galley(ui, &t, &row.value, figure_ink),
                )
            })
            .collect();
        // at least 144 wide, its 10 of pad each side and its edge inside that
        let mut width: f32 = 144.0 - 2.0 * 10.0 - 2.0;
        if let Some(head) = &head {
            width = width.max(head.size().x);
        }
        for (color, label, value) in &laid {
            let swatch = if color.is_some() { 10.0 + 8.0 } else { 0.0 };
            width = width.max(swatch + label.size().x + 16.0 + value.size().x);
        }
        let count = laid.len() + usize::from(head.is_some());
        let tall = count as f32 * line + count.saturating_sub(1) as f32 * 4.0;
        let (rect, response) = ui.allocate_exact_size(vec2(width, tall), Sense::hover());
        // a reader hears the tip as it is written: the title, then each row's name and figure
        let said = std::iter::once(title.clone())
            .filter(|title| !title.is_empty())
            .chain(rows.iter().map(|row| format!("{} {}", row.label, row.value)))
            .collect::<Vec<_>>()
            .join(", ");
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &said));
        let painter = ui.painter();
        let mut y = rect.top();
        if let Some(head) = head {
            painter.galley(pos2(rect.left(), y + (line - head.size().y) / 2.0), head, ink);
            y += line + 4.0;
        }
        for (color, label, value) in laid {
            let middle = y + line / 2.0;
            let mut x = rect.left();
            if let Some(color) = color {
                let swatch = Rect::from_center_size(pos2(x + 5.0, middle), vec2(10.0, 10.0));
                painter.rect_filled(swatch, t.radius("mini"), color);
                x += 10.0 + 8.0;
            }
            painter.galley(pos2(x, middle - label.size().y / 2.0), label, muted);
            painter.galley(
                pos2(rect.right() - value.size().x, middle - value.size().y / 2.0),
                value,
                figure_ink,
            );
            y += line + 4.0;
        }
    });
}

/// One step of a scale, from its `value` up to the next step's, as the web's `ChartStep`: a
/// gauge's threshold or a bullet's band; across a chart of categories each step after the first
/// is a dashed line at its value. The first step's `value` is ignored: it starts where the axis does.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChartStep {
    pub value: Option<f64>,
    /// A color token; the muted ink where it names none (a bullet's bands without one are shades of
    /// it, darkest first).
    pub color: Option<String>,
    /// What the step means, such as Poor, shown in a bullet's legend.
    pub label: Option<String>,
}

impl ChartStep {
    pub fn new(value: Option<f64>) -> Self {
        Self {
            value,
            ..Default::default()
        }
    }

    pub fn color(mut self, token: impl Into<String>) -> Self {
        self.color = Some(token.into());
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }
}

/// A line down the chart at one category of `x`, as the web's `ChartMark`: where a forecast
/// starts, a release.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChartMark {
    pub x: String,
    /// What it marks, written at its top.
    pub label: Option<String>,
    /// A color token; the muted ink by default.
    pub color: Option<String>,
}

impl ChartMark {
    pub fn new(x: impl Into<String>) -> Self {
        Self {
            x: x.into(),
            ..Default::default()
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn color(mut self, token: impl Into<String>) -> Self {
        self.color = Some(token.into());
        self
    }
}

/// A line across the chart at one value, as the web's `ChartTarget`: a target or a reference, the
/// value axis reaching it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChartTarget {
    pub value: f64,
    /// What it is, written before its value at its end, such as Target.
    pub label: Option<String>,
    /// A color token; the muted ink by default.
    pub color: Option<String>,
}

impl ChartTarget {
    pub fn new(value: f64) -> Self {
        Self {
            value,
            ..Default::default()
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn color(mut self, token: impl Into<String>) -> Self {
        self.color = Some(token.into());
        self
    }
}

/// A dashed line across a plot at a value, already in its color and with its words: a step after
/// the first, a target, a threshold.
#[derive(Clone, Debug)]
pub(crate) struct Across {
    pub value: f64,
    pub color: Color32,
    /// Written at the line's end, above it.
    pub text: Option<String>,
    /// Its value written short after `text`, by the chart's own writer.
    pub tick: bool,
    /// The value axis reaches it, as a target's does.
    pub reach: bool,
    pub width: f32,
}

/// A dashed line down a plot at a category, already in its color, with its label at its top.
#[derive(Clone, Debug)]
pub(crate) struct Down {
    pub at: usize,
    pub color: Color32,
    pub label: Option<String>,
}

/// The dash and gap a mark line is drawn with, as ECharts' `dashed` at 1 wide.
const DASH: (f32, f32) = (4.0, 4.0);

/// The size of a step's or a mark's words: `chart-text-size-small`.
pub(crate) fn small_font(t: &Tokens) -> FontId {
    FontId::new(t.length("chart-text-size-small"), FontFamily::Proportional)
}

/// The room above a plot its marks' labels take, as the web's `markRoom`: the small text and 12
/// where a mark has a label, else 10.
pub(crate) fn mark_room(t: &Tokens, downs: &[Down]) -> f32 {
    if downs.iter().any(|d| d.label.is_some()) {
        t.length("chart-text-size-small") + 12.0
    } else {
        10.0
    }
}

/// Lines across `plot` at their values (`y` places one), each dashed in its color, its words
/// written at its end above it in the small text, as ECharts' `insideEndTop`; one past the axis is
/// left out.
pub(crate) fn draw_across(
    painter: &Painter,
    t: &Tokens,
    plot: Rect,
    lines: &[Across],
    y: impl Fn(f64) -> Option<f32>,
    tick: impl Fn(f64) -> String,
) {
    for line in lines {
        let Some(at) = y(line.value) else { continue };
        if at < plot.top() - 0.5 || at > plot.bottom() + 0.5 {
            continue;
        }
        painter.extend(Shape::dashed_line(
            &[pos2(plot.left(), at), pos2(plot.right(), at)],
            Stroke::new(line.width, line.color),
            DASH.0,
            DASH.1,
        ));
        let text = match (&line.text, line.tick) {
            (Some(text), true) => Some(format!("{text} {}", tick(line.value))),
            (None, true) => Some(tick(line.value)),
            (text, false) => text.clone(),
        };
        if let Some(text) = text {
            painter.text(
                pos2(plot.right(), at - 5.0),
                Align2::RIGHT_BOTTOM,
                text,
                small_font(t),
                line.color,
            );
        }
    }
}

/// Lines down `plot` at their categories (`x` places one), each dashed in its color with its label
/// over its top in the small text, as ECharts' markLine label at `end`.
pub(crate) fn draw_down(painter: &Painter, t: &Tokens, plot: Rect, lines: &[Down], x: impl Fn(usize) -> f32) {
    for line in lines {
        let at = x(line.at);
        painter.extend(Shape::dashed_line(
            &[pos2(at, plot.bottom()), pos2(at, plot.top())],
            Stroke::new(1.0, line.color),
            DASH.0,
            DASH.1,
        ));
        if let Some(label) = &line.label {
            painter.text(
                pos2(at, plot.top() - 5.0),
                Align2::CENTER_BOTTOM,
                label,
                small_font(t),
                line.color,
            );
        }
    }
}

/// A figure on a line with none before or after it: a dot 5 across, as the line has nothing to join
/// it to.
pub(crate) fn lone_point(painter: &egui::Painter, at: egui::Pos2, color: egui::Color32) {
    painter.circle_filled(at, 2.5, color);
}

/// The axis pointer at a category of a plot of lines: a dashed line 1 wide in the muted ink.
pub(crate) fn pointer_line(painter: &Painter, t: &Tokens, x: f32, plot: Rect) {
    painter.extend(Shape::dashed_line(
        &[pos2(x, plot.top()), pos2(x, plot.bottom())],
        Stroke::new(1.0, t.color("muted-foreground")),
        DASH.0,
        DASH.1,
    ));
}

/// The axis pointer behind a category's bars: its band shaded in the muted ink at 14%.
pub(crate) fn pointer_shade(painter: &Painter, t: &Tokens, band: Rect) {
    painter.rect_filled(band, CornerRadius::ZERO, t.color_at("muted-foreground", 0.14));
}

/// How strong a series is drawn while another one is emphasized, as the theme's `blur`: a line at
/// 20%, an area at 4% and a bar or a point at 25%; all of it otherwise.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Blur {
    pub line: f32,
    pub area: f32,
    pub mark: f32,
}

impl Blur {
    pub const NONE: Blur = Blur {
        line: 1.0,
        area: 1.0,
        mark: 1.0,
    };
    pub const BLURRED: Blur = Blur {
        line: 0.2,
        area: 0.04,
        mark: 0.25,
    };

    /// The blur of `name` while `hovered` is emphasized: none for it, or where none is.
    pub fn of(name: &str, hovered: Option<&str>) -> Blur {
        match hovered {
            Some(one) if one != name => Self::BLURRED,
            _ => Self::NONE,
        }
    }
}

/// The paints the charts read for their shared look, each checked in every theme and scheme.
pub const PAINTS_READ: &[&str] = &[
    "chart.base.rest.tooltip",
    "chart.base.rest.tooltipLabel",
    "chart.base.rest.tooltipValue",
    "chart.base.rest.legendItem",
    "chart.base.hover.legendItem",
    "chart.base.focus.legendItem",
    "chart.base.hidden.legendItem",
    "chart.base.rest.legendFigure",
];

/// What a chart's legend holds between frames: the series it hides, and the one hovered or
/// focused, emphasized. A frame around a chart keeps one; an app may keep its own.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LegendState {
    pub hidden: Vec<String>,
    pub hovered: Option<String>,
}

impl LegendState {
    /// Kept in egui's memory under `id`, as a chart's frame keeps it.
    pub fn load(ui: &Ui, id: Id) -> Self {
        ui.data(|d| d.get_temp::<LegendState>(id)).unwrap_or_default()
    }

    pub fn store(self, ui: &Ui, id: Id) {
        ui.data_mut(|d| d.insert_temp(id, self));
    }

    /// The legend's answer taken in: a toggled entry hidden or shown again (no longer hovered once
    /// hidden), and the entry hovered or focused.
    pub fn answer(&mut self, answer: &LegendResponse) {
        if let Some(key) = &answer.toggled {
            match self.hidden.iter().position(|one| one == key) {
                Some(at) => {
                    self.hidden.remove(at);
                }
                None => self.hidden.push(key.clone()),
            }
        }
        self.hovered = answer.hovered.clone();
        if let Some(key) = &self.hovered
            && self.hidden.contains(key)
        {
            self.hovered = None;
        }
    }
}

/// What a legend answers each frame: the entry toggled by a press, Enter or Space, and the one
/// hovered or focused (none for a hidden one).
#[derive(Clone, Debug, Default)]
pub struct LegendResponse {
    pub toggled: Option<String>,
    pub hovered: Option<String>,
}

/// A legend beside a chart rather than in it, as sokkel-ui's `ChartLegend` in list mode: a
/// wrapping row of entries 4 apart across and 2 down, each a button 24 tall (a finger tall on a
/// phone), padded 6 across, holding its swatch (10 square, rounded by `radius-mini`), 6 to its
/// label in `text.xs` in the muted ink, and its figure in the code face where asked. A press, Enter
/// or Space hides or shows its series; hover or focus emphasizes it, the entry on the hover ground
/// in the foreground ink. A hidden entry is at `disabled-opacity`, its label struck through and its
/// swatch hollow, a 1 wide ring inside in the entry's ink. The focus outline is drawn inside.
#[must_use = "draw it with `show`"]
pub struct ChartLegend<'a> {
    items: &'a [LegendItem],
    hidden: &'a [String],
    figures: bool,
    format: Option<crate::Format>,
}

impl<'a> ChartLegend<'a> {
    pub fn new(items: &'a [LegendItem]) -> Self {
        Self {
            items,
            hidden: &[],
            figures: false,
            format: None,
        }
    }

    /// The entries whose series are hidden.
    pub fn hidden(mut self, hidden: &'a [String]) -> Self {
        self.hidden = hidden;
        self
    }

    /// Each entry's figure, its last, written after its label, as the web's `figures`.
    pub fn figures(mut self, figures: bool) -> Self {
        self.figures = figures;
        self
    }

    /// How a figure is written; two decimals below ten and one above by default.
    pub fn format(mut self, format: crate::Format) -> Self {
        self.format = Some(format);
        self
    }

    pub fn show(self, ui: &mut Ui) -> LegendResponse {
        let t = tokens(ui.ctx());
        let mut answer = LegendResponse::default();
        let (_, weight) = xs(&t);
        let rest = "chart.base.rest.legendItem";
        let hover = "chart.base.hover.legendItem";
        let ink = paint(&t, rest, |p| p.ink, "muted-foreground");
        let hover_ink = paint(&t, hover, |p| p.ink, "foreground");
        let hover_ground = paint(&t, hover, |p| p.ground, "hover");
        let figure_ink = paint(&t, "chart.base.rest.legendFigure", |p| p.ink, "foreground");
        let faded = t
            .paint("chart.base.hidden.legendItem")
            .and_then(|p| p.opacity)
            .or_else(|| t.number("disabled-opacity"))
            .unwrap_or(0.5);
        let focus = t.paint("chart.base.focus.legendItem").and_then(|p| p.outline);
        let tall = if sokkel_egui::is_phone(ui.ctx()) {
            24f32.max(t.length("spacing-finger"))
        } else {
            24.0
        };
        let radius = t.radius("md");
        // a wrapped row is as tall as the entries, 2 under the one before, as `gap-y-0.5`
        let mut spacing = ui.spacing().clone();
        spacing.interact_size.y = tall;
        spacing.item_spacing = vec2(4.0, 2.0);
        ui.scope(|ui| {
            *ui.spacing_mut() = spacing;
            ui.horizontal_wrapped(|ui| {
                for item in self.items {
                    let off = self.hidden.contains(&item.key);
                    let figure = if self.figures {
                        item.values
                            .iter()
                            .rev()
                            .flatten()
                            .next()
                            .map(|value| match &self.format {
                                Some(format) => format(*value),
                                None => figure_of(*value),
                            })
                    } else {
                        None
                    };
                    let label = sans_galley(ui, &t, &item.label, weight);
                    let figure = figure.map(|text| figure_galley(ui, &t, &text, figure_ink));
                    let wide =
                        6.0 + 10.0 + 6.0 + label.size().x + figure.as_ref().map_or(0.0, |f| 6.0 + f.size().x) + 6.0;
                    let (rect, response) = ui.allocate_exact_size(vec2(wide, tall), Sense::click());
                    response.widget_info(|| WidgetInfo::selected(Role::Button, true, !off, &item.label));
                    if response.clicked() {
                        answer.toggled = Some(item.key.clone());
                    }
                    if (response.hovered() || response.has_focus()) && !off {
                        answer.hovered = Some(item.key.clone());
                    }
                    if response.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    let mut painter = ui.painter().clone();
                    if off {
                        painter.multiply_opacity(faded);
                    }
                    let lit = response.hovered();
                    if lit {
                        painter.rect_filled(rect, radius, hover_ground);
                    }
                    let color = if lit { hover_ink } else { ink };
                    let middle = rect.center().y;
                    let swatch = Rect::from_center_size(pos2(rect.left() + 6.0 + 5.0, middle), vec2(10.0, 10.0));
                    if off {
                        painter.rect_stroke(swatch, t.radius("mini"), Stroke::new(1.0, color), StrokeKind::Inside);
                    } else {
                        painter.rect_filled(swatch, t.radius("mini"), item.color);
                    }
                    let at = pos2(swatch.right() + 6.0, middle - label.size().y / 2.0);
                    let label_rect = Rect::from_min_size(at, label.size());
                    painter.galley(at, label, color);
                    if off {
                        painter.hline(label_rect.x_range(), label_rect.center().y, Stroke::new(1.0, color));
                    }
                    if let Some(figure) = figure {
                        painter.galley(
                            pos2(label_rect.right() + 6.0, middle - figure.size().y / 2.0),
                            figure,
                            figure_ink,
                        );
                    }
                    if response.has_focus() {
                        let (color, width, offset) = focus.unwrap_or((
                            t.color("ring"),
                            t.length("focus-ring-width"),
                            -t.length("focus-ring-offset"),
                        ));
                        // drawn inside the entry, `offset` in from its edge
                        let inset = offset.abs() + width / 2.0;
                        let inner = CornerRadius::from(radius.nw.saturating_sub(inset as u8));
                        ui.painter().rect_stroke(
                            rect.shrink(inset),
                            inner,
                            Stroke::new(width, color),
                            StrokeKind::Middle,
                        );
                    }
                }
            });
        });
        answer
    }
}

/// A legend's figure, as the web's `figureFormat`: grouped, two decimals below ten and one above,
/// trailing zeros dropped.
pub(crate) fn figure_of(value: f64) -> String {
    let decimals = if value.abs() < 10.0 { 2 } else { 1 };
    let fixed = format!("{value:.decimals$}");
    let (whole, fraction) = fixed.split_once('.').unwrap_or((&fixed, ""));
    let fraction = fraction.trim_end_matches('0');
    let negative = whole.starts_with('-');
    let digits = whole.trim_start_matches('-');
    let grouped: Vec<String> = digits
        .as_bytes()
        .rchunks(3)
        .rev()
        .map(|c| String::from_utf8_lossy(c).into_owned())
        .collect();
    let mut out = format!("{}{}", if negative { "-" } else { "" }, grouped.join(","));
    if !fraction.is_empty() {
        out.push('.');
        out.push_str(fraction);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn states_are_drawn_in_their_tokens() {
        assert_eq!(status_token("completed_with_errors"), "status-completed-with-errors");
        assert_eq!(status_token("failed"), "status-failed");
        assert_eq!(status_token("good"), "good");
        assert_eq!(status_token("neutral"), "faint");
    }

    #[test]
    fn a_legend_figure_has_two_decimals_below_ten() {
        assert_eq!(figure_of(1.23456), "1.23");
        assert_eq!(figure_of(1234.56), "1,234.6");
        assert_eq!(figure_of(-12.0), "-12");
        assert_eq!(figure_of(2.5), "2.5");
    }

    #[test]
    fn a_toggled_entry_is_hidden_then_shown() {
        let mut state = LegendState::default();
        let pressed = LegendResponse {
            toggled: Some("failed".into()),
            hovered: Some("failed".into()),
        };
        state.answer(&pressed);
        assert_eq!(state.hidden, ["failed"]);
        assert_eq!(state.hovered, None);
        state.answer(&pressed);
        assert!(state.hidden.is_empty());
        assert_eq!(state.hovered.as_deref(), Some("failed"));
    }

    #[test]
    fn only_another_series_is_blurred() {
        assert_eq!(Blur::of("a", None), Blur::NONE);
        assert_eq!(Blur::of("a", Some("a")), Blur::NONE);
        assert_eq!(Blur::of("a", Some("b")), Blur::BLURRED);
    }
}
