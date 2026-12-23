//! sokkel-egui's charts: one engine, egui's painter, as sokkel-ui draws every chart with one
//! engine. Each chart reads the `chart-1` to `chart-5` series colors, the chart text sizes and the
//! frame's muted ink and rules from the tokens, so it follows the theme and the scheme.
//!
//! A chart takes categories along x and named series of values, fills the width it is given and
//! takes its height from the caller. Under the pointer a line or a bar chart shows a guide and the
//! values at that category.

use egui::{
    Align2, Color32, CornerRadius, FontFamily, FontId, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, Widget, pos2,
    vec2,
};
use std::sync::Arc;

mod axis;
pub mod data;
mod flows;
mod kinds;
mod line_kinds;
mod look;
mod panel;
mod radial;
mod spread_kinds;
mod stacked;
mod treemap;
pub use flows::{FlowLink, FlowNode, by_day, flows};
pub use kinds::{
    AxisSide, Chart, ChartAxis, ChartBand, ChartKind, ChartLayer, ChartPanel, ChartSpec, ChartWords, GaugeDial,
    HistogramBins, LayerMark, LegendItem, Stack, chart_legend, mix_oklab, token_color,
};
pub use look::{
    ChartLegend, ChartMark, ChartStep, ChartTarget, LegendResponse, LegendState, PAINTS_READ, RUN_STATUSES,
    status_token,
};
pub use panel::{
    BarGauge, BarGaugeMode, BarPanel, BoxPlotPanel, ChartPanelResponse, DonutPanel, FirstRow, FunnelPanel, GaugePanel,
    HeatmapPanel, LegendStat, LegendWords, PanelWords, Spread, TimeSeriesPanel, WaterfallPanel, quantile, spread_of,
};
pub use radial::{RingFigure, dial_splits, gauge_figure, ring_figures};
pub use stacked::{Candle, LinkedPanel, Ohlc, PanelMark, Scales, Zoom, candles_of, moving_average};
pub use treemap::{TreeGroup, TreemapPanel, squarify, tree_of};

use sokkel_egui::{TextRole, Tokens, tokens};

/// One named run of values, one per category; `None` leaves a gap.
#[derive(Clone, Debug)]
pub struct Series {
    pub name: String,
    pub values: Vec<Option<f64>>,
    /// A color token's name; the series takes its place in `SERIES_ORDER` when `None`.
    pub color: Option<&'static str>,
    /// The stack it is drawn on with the series of the same stack, in a stacked chart; series of
    /// none share one stack of their own.
    pub stack: Option<&'static str>,
    /// A thin dashed line with no area, for a reference such as the period before.
    pub dashed: bool,
    /// A color already worked out, drawn before `color` and its place's: a chart of rows' series
    /// in the color its spec gives it.
    pub paint: Option<Color32>,
}

impl Series {
    pub fn new(name: impl Into<String>, values: impl IntoIterator<Item = f64>) -> Self {
        Self {
            name: name.into(),
            values: values.into_iter().map(Some).collect(),
            color: None,
            stack: None,
            dashed: false,
            paint: None,
        }
    }

    /// A run with gaps: `None` draws nothing at its category, as a bucket that has not come yet.
    pub fn gappy(name: impl Into<String>, values: impl IntoIterator<Item = Option<f64>>) -> Self {
        Self {
            values: values.into_iter().collect(),
            ..Self::new(name, [])
        }
    }

    /// Drawn on the series of `stack`, apart from the others, as a web series' `stack`.
    pub fn stack(mut self, stack: &'static str) -> Self {
        self.stack = Some(stack);
        self
    }

    /// A thin dashed line with no area, as a web series' `dashed`.
    pub fn dashed(mut self) -> Self {
        self.dashed = true;
        self
    }

    /// Drawn in this color token, as a web series' `color`, instead of its place's.
    pub fn color(mut self, token: &'static str) -> Self {
        self.color = Some(token);
        self
    }

    /// Drawn in this color, worked out already, instead of its token's or its place's.
    pub fn painted(mut self, color: Color32) -> Self {
        self.paint = Some(color);
        self
    }
}

/// The color of `series`, the n-th: its own token, or its place in `SERIES_ORDER`.
pub fn color_of(t: &Tokens, series: &Series, index: usize) -> Color32 {
    if let Some(paint) = series.paint {
        return paint;
    }
    series
        .color
        .map_or_else(|| series_color(t, index), |token| t.color(token))
}

/// The order series take their colors in, as sokkel-ui's charts take them (`SERIES_ORDER`):
/// `chart-1` is left to a single figure's own color.
pub const SERIES_ORDER: [&str; 8] = [
    "chart-2",
    "chart-3",
    "chart-4",
    "kind-teal",
    "kind-pink",
    "kind-green",
    "kind-blue",
    "chart-5",
];

/// The color of the n-th series, in `SERIES_ORDER`, round again past the eighth.
pub fn series_color(t: &Tokens, index: usize) -> Color32 {
    t.color(SERIES_ORDER[index % SERIES_ORDER.len()])
}

fn axis_font(t: &Tokens) -> FontId {
    FontId::new(t.length("chart-text-size"), FontFamily::Proportional)
}

/// How many steps a value axis up the side of a chart `height` tall draws: two below 140 (the
/// height rounded to 24, as the web measures its room), so a short chart's labels keep apart, and
/// five above, as sokkel-ui's `EChart` sets `splitNumber`.
pub(crate) fn steps_for(height: f32) -> usize {
    if (height / 24.0).round() * 24.0 < 140.0 { 2 } else { 5 }
}

/// A step for about `ticks` intervals between 0 and `max`, rounded as ECharts rounds its axis
/// interval: 1, 2, 3 or 5 times a power of ten.
fn nice_step(max: f64, ticks: usize) -> f64 {
    let raw = (max / ticks as f64).max(f64::MIN_POSITIVE);
    let power = 10f64.powf(raw.log10().floor());
    let fraction = raw / power;
    let nice = if fraction < 1.5 {
        1.0
    } else if fraction < 2.5 {
        2.0
    } else if fraction < 4.0 {
        3.0
    } else if fraction < 7.0 {
        5.0
    } else {
        10.0
    };
    nice * power
}

/// `step` widened to `least` where one is given (a positive, finite step), as ECharts'
/// `minInterval` keeps a value axis' interval from falling under it.
pub(crate) fn at_least(step: f64, least: Option<f64>) -> f64 {
    match least {
        Some(least) if least > 0.0 && least.is_finite() => step.max(least),
        _ => step,
    }
}

/// The least step a value axis takes for figures written to `decimals` places: one step of the
/// last place, 1 for none as counts are, 0.1 for one, as the web's `minStepOf`.
pub fn min_step_of(decimals: usize) -> f64 {
    format!("1e-{decimals}").parse().unwrap_or(1.0)
}

/// How a value axis writes its values: a unit after each, and a fixed number of decimals, or the
/// chart's own writer.
#[derive(Clone, Default)]
struct Writing {
    unit: String,
    decimals: Option<usize>,
    format: Option<Format>,
}

/// A chart's own way of writing a figure, such as money.
pub type Format = Arc<dyn Fn(f64) -> String + Send + Sync>;

/// A tick written by a chart's own writer, short, as the web's `compactWritten`: the figure the
/// writer writes for the tick is swapped for the compact one, keeping the words around it, so
/// `$30,000` reads `$30K`. Where it writes another figure, its text is kept.
fn compact_written(text: &str, value: f64) -> String {
    let bytes = text.as_bytes();
    let Some(start) = bytes.iter().position(u8::is_ascii_digit) else {
        return text.to_owned();
    };
    let mut end = start;
    while end < bytes.len() && (bytes[end].is_ascii_digit() || bytes[end] == b',') {
        end += 1;
    }
    if end + 1 < bytes.len() && bytes[end] == b'.' && bytes[end + 1].is_ascii_digit() {
        end += 1;
        while end < bytes.len() && bytes[end].is_ascii_digit() {
            end += 1;
        }
    }
    let figure: f64 = text[start..end].replace(',', "").parse().unwrap_or(f64::NAN);
    let size = value.abs();
    if (figure - size).abs() > (size * 0.01).max(0.5) {
        return text.to_owned();
    }
    format!("{}{}{}", &text[..start], format_tick(size), &text[end..])
}

/// A figure written for a value axis' tick, as the web's `formatTick`: short from ten up, `1.2K`
/// for 1,200, and with up to two decimals below.
fn format_tick(value: f64) -> String {
    if value.abs() < 10.0 {
        let fixed = format!("{value:.2}");
        fixed.trim_end_matches('0').trim_end_matches('.').to_owned()
    } else {
        sokkel_egui::format_compact(value)
    }
}

impl Writing {
    /// A value on the axis: its decimals with the trailing zeros dropped, and the unit.
    fn tick(&self, value: f64) -> String {
        if let Some(format) = &self.format {
            return format!("{}{}", compact_written(&format(value), value), self.unit);
        }
        let number = match self.decimals {
            Some(d) => {
                let fixed = format!("{value:.d$}");
                if fixed.contains('.') {
                    fixed.trim_end_matches('0').trim_end_matches('.').to_owned()
                } else {
                    fixed
                }
            }
            None => label(value),
        };
        format!("{number}{}", self.unit)
    }

    /// A value read out, as under the pointer: all its decimals, and the unit.
    fn value(&self, value: f64) -> String {
        if let Some(format) = &self.format {
            return format!("{}{}", format(value), self.unit);
        }
        match self.decimals {
            Some(d) => format!("{value:.d$}{}", self.unit),
            None => format!("{}{}", label(value), self.unit),
        }
    }
}

/// A value as an axis label: whole numbers grouped by thousands, small ones with a decimal.
fn label(value: f64) -> String {
    if value.abs() >= 1000.0 && value.fract() == 0.0 {
        let whole = format!("{}", value.abs() as i64);
        let grouped: Vec<String> = whole
            .as_bytes()
            .rchunks(3)
            .rev()
            .map(|c| String::from_utf8_lossy(c).into_owned())
            .collect();
        format!("{}{}", if value < 0.0 { "-" } else { "" }, grouped.join(","))
    } else if value.fract() == 0.0 {
        format!("{}", value as i64)
    } else {
        format!("{value:.1}")
    }
}

/// The plot's frame: the y scale from 0 to a nice top, its rules and labels, the x labels under
/// it, and the rect left for the marks.
struct Frame {
    plot: Rect,
    /// The scale's start: 0, or a round value under the lowest when fitted.
    low: f64,
    top: f64,
    /// Points on the axis' ends, as a line's are, rather than in the middle of each category's band.
    edge: bool,
    count: usize,
}

/// What a frame is drawn with beyond its categories and top value.
#[derive(Default)]
struct Axes {
    writing: Writing,
    /// Every nth category labeled; as many as fit when `None`.
    every: Option<usize>,
    edge: bool,
    /// The lowest value, when the scale fits the values rather than starting at zero.
    fit: Option<f64>,
    /// The room above the plot: 10, more where a marked category's label needs it.
    room: Option<f32>,
    /// Where the value axis starts and ends where the chart fixes them, as the web's `min` and `max`.
    bounds: (Option<f64>, Option<f64>),
    /// The least step between the value axis' ticks, as the web's `minStep`.
    least: Option<f64>,
}

impl Frame {
    fn draw(ui: &Ui, rect: Rect, t: &Tokens, categories: &[String], max: f64, axes: &Axes) -> Self {
        let painter = ui.painter();
        let font = axis_font(t);
        let ink = t.color("muted-foreground");
        let rule = t.color("border");
        let (low, top, step) = match axes.fit {
            Some(min) => crate::kinds::value_ticks_in(min, max, true, steps_for(rect.height()), axes.least),
            None => {
                let max = if max > 0.0 { max } else { 1.0 };
                let step = at_least(nice_step(max, steps_for(rect.height())), axes.least);
                (0.0, (max / step - 1e-9).ceil().max(1.0) * step, step)
            }
        };
        // a fixed end holds, the step taken again over the range between them, as ECharts' `min`
        // and `max`
        let (low, top, step) = match axes.bounds {
            (None, None) => (low, top, step),
            (from, to) => {
                let low = from.unwrap_or(low);
                let span = to.map_or(max - low, |to| to - low).max(f64::MIN_POSITIVE);
                let step = at_least(nice_step(span, steps_for(rect.height())), axes.least);
                let top = to.unwrap_or_else(|| low + (span / step - 1e-9).ceil().max(1.0) * step);
                (low, top.max(low + f64::MIN_POSITIVE), step)
            }
        };
        let ticks = ((top - low) / step + 1e-9).floor() as usize;
        let widest = (0..=ticks)
            .map(|i| {
                painter
                    .layout_no_wrap(axes.writing.tick(low + i as f64 * step), font.clone(), ink)
                    .size()
                    .x
            })
            .fold(0.0, f32::max);
        // the grid 4 in, 10 from the top and the end and 4 from the foot, its labels inside it, as
        // ECharts lays it with `outerBoundsContain: 'axisLabel'`: the value labels 8 before the
        // plot, the top one's upper half over it, and the x labels 8 under it, as tall as their
        // size
        let size = font.size;
        let line = painter.layout_no_wrap("0".into(), font.clone(), ink).size().y;
        let plot = Rect::from_min_max(
            pos2(
                rect.left() + 4.0 + widest + 8.0,
                rect.top() + axes.room.unwrap_or(10.0) + size / 2.0,
            ),
            pos2(rect.right() - 10.0, rect.bottom() - 4.0 - 8.0 - size),
        );
        // where an x label's galley stands: its line centered on the label's box
        let under = plot.bottom() + 8.0 + (size - line) / 2.0;
        for i in 0..=ticks {
            let value = low + i as f64 * step;
            let y = plot.bottom() - ((value - low) / (top - low)) as f32 * plot.height();
            // the baseline is a rule; the lines above it are quieter
            let stroke = if i == 0 {
                Stroke::new(1.0, rule)
            } else {
                Stroke::new(1.0, rule.gamma_multiply(0.5))
            };
            painter.hline(plot.x_range(), y, stroke);
            painter.text(
                pos2(plot.left() - 8.0, y),
                Align2::RIGHT_CENTER,
                axes.writing.tick(value),
                font.clone(),
                ink,
            );
        }
        let frame = Self {
            plot,
            low,
            top,
            edge: axes.edge,
            count: categories.len(),
        };
        // every nth label as asked, or as ECharts' `interval: 'auto'` picks it: the widest label
        // and 30% more, 7 at least, over the room between two categories, rounded down, labels
        // that many categories apart and one more
        let label_width = categories
            .iter()
            .map(|c| painter.layout_no_wrap(c.clone(), font.clone(), ink).size().x)
            .fold(0.0, f32::max);
        let unit = if frame.edge {
            frame.plot.width() / categories.len().saturating_sub(1).max(1) as f32
        } else {
            frame.band(categories.len())
        };
        let auto = ((label_width * 1.3).max(7.0) / unit.max(f32::EPSILON)).floor() as usize + 1;
        let every = axes.every.unwrap_or(auto).max(1);
        let picked: Vec<usize> = (0..categories.len()).filter(|i| i % every == 0).collect();
        if axes.every.is_none() && frame.edge && categories.len() > 1 {
            // a line's axis, its labels picked for it: the first and last always show, aligned
            // inward so neither runs past the chart, and a label too close to them gives way, as
            // the web's `edgeAxis`
            let last = categories.len() - 1;
            let place = |i: usize| {
                let width = painter
                    .layout_no_wrap(categories[i].clone(), font.clone(), ink)
                    .size()
                    .x;
                let x = frame.x(i);
                match i {
                    0 => (x, x + width),
                    i if i == last => (x - width, x),
                    _ => (x - width / 2.0, x + width / 2.0),
                }
            };
            // two labels closer than 4 read as one word, so one of them gives way
            let clear = |(a, b): (f32, f32), (c, d): (f32, f32)| b + 4.0 <= c || d + 4.0 <= a;
            let mut labels = vec![0];
            labels.extend(picked.iter().copied().filter(|i| *i != 0 && *i != last));
            labels.push(last);
            // as ECharts does it: the first and last labels' neighbors give way to them, then,
            // from the left, a label over the one kept before it is hidden, the last one too
            if labels.len() > 2 && !clear(place(labels[1]), place(0)) {
                labels.remove(1);
            }
            if labels.len() > 2 && !clear(place(labels[labels.len() - 2]), place(last)) {
                labels.remove(labels.len() - 2);
            }
            let mut shown: Vec<usize> = Vec::new();
            for i in labels {
                if shown.last().is_none_or(|kept| clear(place(*kept), place(i))) {
                    shown.push(i);
                }
            }
            for i in shown {
                let align = match i {
                    0 => Align2::LEFT_TOP,
                    i if i == last => Align2::RIGHT_TOP,
                    _ => Align2::CENTER_TOP,
                };
                painter.text(pos2(frame.x(i), under), align, &categories[i], font.clone(), ink);
            }
            return frame;
        }
        for i in picked {
            painter.text(
                pos2(frame.x(i), under),
                Align2::CENTER_TOP,
                &categories[i],
                font.clone(),
                ink,
            );
        }
        frame
    }

    /// Where category `i` stands across: on the axis' ends for a line, in its band's middle otherwise.
    fn x(&self, i: usize) -> f32 {
        if self.edge {
            let gaps = self.count.saturating_sub(1).max(1) as f32;
            self.plot.left() + self.plot.width() * i as f32 / gaps
        } else {
            self.plot.left() + self.band(self.count) * (i as f32 + 0.5)
        }
    }

    fn y(&self, value: f64) -> f32 {
        self.plot.bottom() - ((value - self.low) / (self.top - self.low)) as f32 * self.plot.height()
    }

    fn band(&self, count: usize) -> f32 {
        self.plot.width() / count.max(1) as f32
    }

    /// The category under the pointer, if it is over the plot: the nearest point on a line.
    fn hovered(&self, response: &Response, count: usize) -> Option<usize> {
        let pos = response.hover_pos()?;
        if !self.plot.expand2(vec2(0.0, 8.0)).contains(pos) {
            return None;
        }
        let at = if self.edge {
            let gaps = count.saturating_sub(1).max(1) as f32;
            ((pos.x - self.plot.left()) / self.plot.width() * gaps).round().max(0.0) as usize
        } else {
            ((pos.x - self.plot.left()) / self.band(count)) as usize
        };
        Some(at.min(count.saturating_sub(1)))
    }
}

/// A legend: a swatch and a name per series, in a row, the series in `SERIES_ORDER`'s colors.
pub fn legend(ui: &mut Ui, names: &[&str]) {
    let t = tokens(ui.ctx());
    let items: Vec<(&str, Color32)> = names
        .iter()
        .enumerate()
        .map(|(i, n)| (*n, series_color(&t, i)))
        .collect();
    legend_of(ui, &items);
}

/// A legend of named swatches, each in its own color.
pub fn legend_of(ui: &mut Ui, items: &[(&str, Color32)]) {
    let t = tokens(ui.ctx());
    ui.horizontal_wrapped(|ui| {
        // a line of the legend is 24 tall, as the web's legend items are
        ui.spacing_mut().interact_size.y = 24.0;
        ui.spacing_mut().item_spacing.x = 16.0;
        // each item one piece, the swatch 6 before its name, so a long legend wraps between items
        for (name, color) in items {
            let galley = egui::WidgetText::from(TextRole::Help.rich(&t, *name)).into_galley(
                ui,
                Some(egui::TextWrapMode::Extend),
                f32::INFINITY,
                TextRole::Help.font(&t),
            );
            let (rect, _) = ui.allocate_exact_size(vec2(10.0 + 6.0 + galley.size().x, 24.0), Sense::hover());
            let swatch = egui::Rect::from_center_size(pos2(rect.left() + 5.0, rect.center().y), vec2(10.0, 10.0));
            ui.painter().rect_filled(swatch, CornerRadius::same(2), *color);
            ui.painter().galley(
                pos2(rect.left() + 16.0, rect.center().y - galley.size().y / 2.0),
                galley,
                t.color("muted-foreground"),
            );
        }
    });
}

/// How tall `legend_of` stands with `items` in `width`: its lines of 24, wrapped between items.
pub fn legend_height(ui: &Ui, items: &[(&str, Color32)], width: f32) -> f32 {
    let t = tokens(ui.ctx());
    let gap_y = ui.spacing().item_spacing.y;
    let mut lines = 1;
    let mut x = 0.0;
    for (name, _) in items {
        let galley = egui::WidgetText::from(TextRole::Help.rich(&t, *name)).into_galley(
            ui,
            Some(egui::TextWrapMode::Extend),
            f32::INFINITY,
            TextRole::Help.font(&t),
        );
        let wide = 16.0 + galley.size().x;
        if x > 0.0 && x + wide > width {
            lines += 1;
            x = 0.0;
        }
        x += wide + 16.0;
    }
    if items.is_empty() {
        0.0
    } else {
        lines as f32 * 24.0 + (lines - 1) as f32 * gap_y
    }
}

/// A tooltip of rows with their figures, written by `writing`; a row with none is left out.
fn tooltip(
    response: Response,
    t: Arc<Tokens>,
    category: &str,
    rows: Vec<(Color32, String, Option<f64>)>,
    writing: &Writing,
) {
    let rows = rows
        .into_iter()
        .filter_map(|(color, name, value)| Some(look::TipRow::new(Some(color), name, writing.value(value?))))
        .collect();
    look::tooltip(&response, &t, category, rows);
}

/// The tooltip's rows at category `i`: a row per series with a figure there, as the web's
/// `axisTooltip` leaves a missing one out.
fn tip_rows(t: &Tokens, series: &[Series], i: usize, writing: &Writing) -> Vec<look::TipRow> {
    series
        .iter()
        .enumerate()
        .filter_map(|(index, s)| {
            let value = s.values.get(i).copied().flatten()?;
            Some(look::TipRow::new(
                Some(color_of(t, s, index)),
                s.name.clone(),
                writing.value(value),
            ))
        })
        .collect()
}

fn max_of<'a>(values: impl Iterator<Item = &'a Option<f64>>) -> f64 {
    values.flatten().copied().fold(0.0, f64::max)
}

/// Lines over categories, one per series, with an optional shaded band (a range such as a forecast's
/// interval) and an optional area under the first series.
#[must_use = "add it with `ui.add(...)`"]
pub struct LineChart {
    categories: Vec<String>,
    series: Vec<Series>,
    band: Option<(Vec<f64>, Vec<f64>)>,
    area: bool,
    fill: Fill,
    writing: Writing,
    every: Option<usize>,
    /// Dashed lines across: thresholds, steps and targets.
    across: Vec<look::Across>,
    /// Dashed lines down at marked categories.
    downs: Vec<look::Down>,
    /// The series emphasized from outside, as a legend's hovered entry: the others are blurred.
    hovered: Option<String>,
    height: f32,
    stacked: bool,
    fit: bool,
    step: bool,
    bounds: (Option<f64>, Option<f64>),
    /// The least step between the value axis' ticks.
    least: Option<f64>,
    /// Dashed lines across whose color is a token, taken when drawn.
    tokened: Vec<(look::Across, String)>,
}

/// How the areas under a line chart's series are filled: not at all, fading from each line toward
/// the axis (40% of its color to 4%), or evenly (15%).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Fill {
    #[default]
    None,
    Gradient,
    Solid,
}

impl LineChart {
    pub fn new(categories: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            categories: categories.into_iter().map(Into::into).collect(),
            series: Vec::new(),
            band: None,
            area: false,
            fill: Fill::None,
            writing: Writing::default(),
            every: None,
            across: Vec::new(),
            downs: Vec::new(),
            hovered: None,
            height: 240.0,
            stacked: false,
            fit: false,
            step: false,
            bounds: (None, None),
            least: None,
            tokened: Vec::new(),
        }
    }

    pub fn series(mut self, series: Series) -> Self {
        self.series.push(series);
        self
    }

    /// Each figure held flat until the next category, then a step up or down to the next figure
    /// (ECharts' `step: 'end'`), its area filled under the flats.
    pub fn step(mut self, step: bool) -> Self {
        self.step = step;
        self
    }

    /// The value axis fitted to the values, from a round value under the lowest, rather than
    /// starting at zero, as the web's `fit` (ECharts' `scale`).
    pub fn fit(mut self, fit: bool) -> Self {
        self.fit = fit;
        self
    }

    /// Each series drawn on top of those before it, the area between them filled, as the `stacked`
    /// line kind draws shares of a whole; the pointer still reads each series' own value.
    pub fn stacked(mut self, stacked: bool) -> Self {
        self.stacked = stacked;
        self
    }

    /// Where the value axis starts, as the web's `min`; the figures past it are cut off.
    pub fn min(mut self, min: f64) -> Self {
        self.bounds.0 = Some(min);
        self
    }

    /// The least step between the value axis' ticks, as the web's `minStep`: 1 for counts, so 0
    /// to 1 ticks at 0 and 1, never at 0.2 and 0.4.
    pub fn min_step(mut self, step: f64) -> Self {
        self.least = Some(step);
        self
    }

    /// Where the value axis ends, as the web's `max`; the figures past it are cut off.
    pub fn max(mut self, max: f64) -> Self {
        self.bounds.1 = Some(max);
        self
    }

    /// The area under every series filled, as the `area` kind fills it.
    pub fn fill(mut self, fill: Fill) -> Self {
        self.fill = fill;
        self
    }

    /// The unit written after each value, on the axis and under the pointer ("ms", "%").
    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.writing.unit = unit.into();
        self
    }

    /// The decimals a value is written with; the axis drops trailing zeros.
    pub fn decimals(mut self, decimals: usize) -> Self {
        self.writing.decimals = Some(decimals);
        self
    }

    /// Labels every nth category on the axis, from the first; as many as fit when not given.
    pub fn label_every(mut self, every: usize) -> Self {
        self.every = Some(every);
        self
    }

    /// Writes each figure under the pointer, and the axis' ticks short, as the web's `format`.
    pub fn format(mut self, format: Format) -> Self {
        self.writing.format = Some(format);
        self
    }

    /// A dashed line across at `value` in `color`, a threshold's step, drawn where the axis reaches it.
    pub fn threshold(mut self, value: f64, color: Color32) -> Self {
        self.across.push(look::Across {
            value,
            color,
            text: None,
            tick: true,
            reach: false,
            width: 1.0,
        });
        self
    }

    /// A threshold scale's steps after the first, each a dashed line 1 wide across at its value in
    /// its color token, its figure written at its end, as the web's `steps`.
    pub fn thresholds(mut self, scale: &[sokkel_egui::Threshold]) -> Self {
        for step in scale.iter().skip(1) {
            if let Some(value) = step.value {
                let line = look::Across {
                    value,
                    color: Color32::TRANSPARENT,
                    text: None,
                    tick: true,
                    reach: false,
                    width: 1.0,
                };
                self.tokened.push((line, step.color.to_owned()));
            }
        }
        self
    }

    /// A target: a dashed line across at its value in its color token (the muted ink by default),
    /// the axis reaching it, its label and value written at its end above it, as the web's
    /// `targets`.
    pub fn target(mut self, target: ChartTarget) -> Self {
        let line = look::Across {
            value: target.value,
            color: Color32::TRANSPARENT,
            text: target.label,
            tick: true,
            reach: true,
            width: 1.0,
        };
        let token = target.color.unwrap_or_else(|| "muted-foreground".to_owned());
        self.tokened.push((line, token));
        self
    }

    /// A target: a dashed line across at `value` in `color`, the axis reaching it, its value written
    /// at its end above it, as the web's `targets` draw a goal's line.
    pub fn mark(mut self, value: f64, color: Color32) -> Self {
        self.across.push(look::Across {
            value,
            color,
            text: None,
            tick: true,
            reach: true,
            width: 1.0,
        });
        self
    }

    /// A dashed line across: a step after the first, or a target.
    pub(crate) fn across(mut self, line: look::Across) -> Self {
        self.across.push(line);
        self
    }

    /// A dashed line down at a category, with its label at its top.
    pub(crate) fn down(mut self, line: look::Down) -> Self {
        self.downs.push(line);
        self
    }

    /// The series emphasized, the others blurred, as a legend's hovered entry asks.
    pub(crate) fn hovered(mut self, name: Option<String>) -> Self {
        self.hovered = name;
        self
    }

    /// A shaded range from `low` to `high` per category, in the first series' color.
    pub fn band(mut self, low: Vec<f64>, high: Vec<f64>) -> Self {
        self.band = Some((low, high));
        self
    }

    /// A wash under the first series.
    pub fn area(mut self, area: bool) -> Self {
        self.area = area;
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }
}

impl Widget for LineChart {
    fn ui(mut self, ui: &mut Ui) -> Response {
        let t = tokens(ui.ctx());
        // the lines across in a token's color, in their colors now
        for (mut line, token) in std::mem::take(&mut self.tokened) {
            line.color = crate::kinds::token_color(&t, &token);
            self.across.push(line);
        }
        let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), self.height), Sense::hover());
        let count = self.categories.len();
        // where each series is drawn: its values, or stacked on the series before it
        let mut tops: Vec<Vec<Option<f64>>> = Vec::new();
        // the series each is stacked on: the one before it in its stack, as the web's `stackOf`
        let mut below: Vec<Option<usize>> = Vec::new();
        let mut last_of: Vec<(&str, usize)> = Vec::new();
        for (index, series) in self.series.iter().enumerate() {
            let stack = if self.stacked {
                Some(series.stack.unwrap_or("all"))
            } else {
                series.stack
            };
            let under = stack.and_then(|k| last_of.iter().rev().find(|(name, _)| *name == k).map(|(_, at)| *at));
            if let Some(k) = stack {
                last_of.push((k, index));
            }
            let drawn: Vec<Option<f64>> = match under {
                Some(at) => series
                    .values
                    .iter()
                    .enumerate()
                    .map(|(i, v)| v.map(|v| v + tops[at].get(i).copied().flatten().unwrap_or(0.0)))
                    .collect(),
                None => series.values.clone(),
            };
            below.push(under);
            tops.push(drawn);
        }
        let band_top = self
            .band
            .as_ref()
            .map_or(0.0, |(_, high)| high.iter().copied().fold(0.0, f64::max));
        let max = tops.iter().map(|v| max_of(v.iter())).fold(band_top, f64::max);
        // the value axis reaches each target, as the web's `reachTargets`
        let reached = self.across.iter().filter(|line| line.reach).map(|line| line.value);
        let max = reached.clone().fold(max, f64::max);
        let fit = self.fit.then(|| {
            tops.iter()
                .flat_map(|v| v.iter().flatten().copied())
                .chain(reached)
                .fold(f64::INFINITY, f64::min)
        });
        let axes = Axes {
            writing: self.writing.clone(),
            every: self.every,
            edge: true,
            fit: fit.filter(|min| min.is_finite()),
            room: Some(look::mark_room(&t, &self.downs)),
            bounds: self.bounds,
            least: self.least,
        };
        let frame = Frame::draw(ui, rect, &t, &self.categories, max, &axes);
        let x = |i: usize| frame.x(i);
        let hovered_at = frame.hovered(&response, count);
        // a series is emphasized by its point under the pointer, else by the legend's hovered entry
        let pointed = hovered_at.and_then(|i| {
            let pointer = response.hover_pos()?;
            tops.iter()
                .enumerate()
                .filter_map(|(index, values)| {
                    let v = values.get(i).copied().flatten()?;
                    let d = pointer.distance(pos2(x(i), frame.y(v)));
                    (d <= 6.0).then_some((d, index))
                })
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(_, index)| self.series[index].name.clone())
        });
        let emphasized = pointed.or_else(|| self.hovered.clone());
        let blur = |index: usize| look::Blur::of(&self.series[index].name, emphasized.as_deref());
        // fixed ends cut off the figures past them, as ECharts clips a series to its grid
        let clipped = match self.bounds {
            (None, None) => ui.painter().clone(),
            _ => ui
                .painter()
                .with_clip_rect(frame.plot.expand(2.0).intersect(ui.clip_rect())),
        };
        let painter = &clipped;
        let step = self.step;
        // the areas first, so every line lies over every area; the highest point is the gradient's top
        let fill = if self.stacked && self.fill == Fill::None {
            Fill::Solid
        } else {
            self.fill
        };
        if fill != Fill::None {
            let crest = frame.y(max);
            let floor = frame.plot.bottom();
            for (index, values) in tops.iter().enumerate() {
                // a reference is a line alone
                if self.series[index].dashed {
                    continue;
                }
                let color = color_of(&t, &self.series[index], index);
                let in_stack = self.stacked || self.series[index].stack.is_some();
                let blurred = blur(index) != look::Blur::NONE;
                let shade = |y: f32| match fill {
                    Fill::Gradient => {
                        let at = ((y - crest) / (floor - crest).max(1.0)).clamp(0.0, 1.0);
                        let strength = 0.40 + (0.04 - 0.40) * at;
                        color.gamma_multiply(if blurred { strength * 0.04 } else { strength })
                    }
                    // blurred, an area is at 4%, as the theme's `blur.areaStyle`
                    _ if blurred => color.gamma_multiply(0.04),
                    // a stack's areas are stronger, as the web fills them
                    _ if in_stack => color.gamma_multiply(0.55),
                    _ => color.gamma_multiply(0.15),
                };
                let mut mesh = egui::Mesh::default();
                // stacked, an area runs down to the series under it; else to the axis
                let under = |i: usize| match below[index] {
                    Some(at) => tops[at].get(i).copied().flatten().map_or(floor, |v| frame.y(v)),
                    None => floor,
                };
                for i in 0..values.len().saturating_sub(1) {
                    if let (Some(a), Some(b)) = (values[i], values[i + 1]) {
                        let base = mesh.vertices.len() as u32;
                        // a step holds its figure, and the one under it, to the next category
                        let b = if step { a } else { b };
                        let (ya, yb) = (frame.y(a), frame.y(b));
                        let (fa, fb) = (under(i), if step { under(i) } else { under(i + 1) });
                        mesh.colored_vertex(pos2(x(i), ya), shade(ya));
                        mesh.colored_vertex(pos2(x(i + 1), yb), shade(yb));
                        mesh.colored_vertex(pos2(x(i + 1), fb), shade(fb));
                        mesh.colored_vertex(pos2(x(i), fa), shade(fa));
                        mesh.add_triangle(base, base + 1, base + 2);
                        mesh.add_triangle(base, base + 2, base + 3);
                    }
                }
                painter.add(Shape::mesh(mesh));
            }
        }
        let writing = &self.writing;
        look::draw_across(
            painter,
            &t,
            frame.plot,
            &self.across,
            |value| (value >= frame.low && value <= frame.top).then(|| frame.y(value)),
            |value| writing.value(value),
        );
        look::draw_down(painter, &t, frame.plot, &self.downs, x);
        if let Some((low, high)) = &self.band {
            let color = self
                .series
                .first()
                .map_or_else(|| series_color(&t, 0), |one| color_of(&t, one, 0))
                .gamma_multiply(0.18);
            // a band is concave in general; fill it a slice at a time
            for i in 0..high.len().saturating_sub(1) {
                let quad = vec![
                    pos2(x(i), frame.y(high[i])),
                    pos2(x(i + 1), frame.y(high[i + 1])),
                    pos2(x(i + 1), frame.y(low[i + 1])),
                    pos2(x(i), frame.y(low[i])),
                ];
                painter.add(Shape::convex_polygon(quad, color, Stroke::NONE));
            }
        }
        for (index, series) in self.series.iter().enumerate() {
            let color = color_of(&t, series, index);
            if self.area && index == 0 && fill == Fill::None {
                for i in 0..series.values.len().saturating_sub(1) {
                    if let (Some(a), Some(b)) = (series.values[i], series.values[i + 1]) {
                        let quad = vec![
                            pos2(x(i), frame.y(a)),
                            pos2(x(i + 1), frame.y(b)),
                            pos2(x(i + 1), frame.plot.bottom()),
                            pos2(x(i), frame.plot.bottom()),
                        ];
                        painter.add(Shape::convex_polygon(
                            quad,
                            color.gamma_multiply(0.14 * blur(index).area),
                            Stroke::NONE,
                        ));
                    }
                }
            }
            let color = color.gamma_multiply(blur(index).line);
            // a run of values between gaps is one line; a reference is thin and dashed
            let line = |points: Vec<Pos2>| {
                if let [alone] = points[..] {
                    look::lone_point(painter, alone, color);
                } else if series.dashed {
                    painter.extend(Shape::dashed_line(&points, Stroke::new(1.25, color), 5.0, 2.5));
                } else {
                    painter.add(Shape::line(points, Stroke::new(2.0, color)));
                }
            };
            let mut run: Vec<Pos2> = Vec::new();
            for (i, value) in tops[index].iter().enumerate() {
                match value {
                    Some(v) => {
                        // a step runs flat to here at the figure before, then up or down
                        if step && let Some(last) = run.last().copied() {
                            run.push(pos2(x(i), last.y));
                        }
                        run.push(pos2(x(i), frame.y(*v)));
                    }
                    None => line(std::mem::take(&mut run)),
                }
            }
            line(run);
        }
        if let Some(i) = hovered_at {
            look::pointer_line(painter, &t, x(i), frame.plot);
            for (index, values) in tops.iter().enumerate() {
                if let Some(Some(v)) = values.get(i) {
                    painter.circle(
                        pos2(x(i), frame.y(*v)),
                        4.0,
                        t.color("background"),
                        Stroke::new(
                            2.0,
                            color_of(&t, &self.series[index], index).gamma_multiply(blur(index).line),
                        ),
                    );
                }
            }
            let rows = tip_rows(&t, &self.series, i, &self.writing);
            look::tooltip(&response, &t, &self.categories[i], rows);
        }
        response
    }
}

/// Bars over categories, the series side by side in each, or stacked.
#[must_use = "add it with `ui.add(...)`"]
pub struct BarChart {
    categories: Vec<String>,
    series: Vec<Series>,
    writing: Writing,
    stacked: bool,
    horizontal: bool,
    height: f32,
    /// As the web's bar kind draws a chart of rows: each bar, or each stack, rounded at its far
    /// end alone by the mark corner, and stacked bars parted by a line in the card.
    parted: bool,
    /// Values the value axis reaches, as a chart of rows' targets.
    reach: Vec<f64>,
    /// The series emphasized from outside, as a legend's hovered entry: the others are blurred.
    hovered: Option<String>,
    /// The least step between the value axis' ticks.
    least: Option<f64>,
}

impl BarChart {
    pub fn new(categories: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            categories: categories.into_iter().map(Into::into).collect(),
            series: Vec::new(),
            writing: Writing::default(),
            stacked: false,
            horizontal: false,
            height: 240.0,
            parted: false,
            reach: Vec::new(),
            hovered: None,
            least: None,
        }
    }

    pub fn series(mut self, series: Series) -> Self {
        self.series.push(series);
        self
    }

    /// Drawn as the bar kind of a chart of rows draws: see `parted`.
    pub(crate) fn parted(mut self) -> Self {
        self.parted = true;
        self
    }

    /// The value axis reaching these values where the figures do not, as the web's `reachTargets`.
    pub(crate) fn reach(mut self, values: impl IntoIterator<Item = f64>) -> Self {
        self.reach.extend(values);
        self
    }

    /// The series emphasized, the others blurred, as a legend's hovered entry asks.
    pub(crate) fn hovered(mut self, name: Option<String>) -> Self {
        self.hovered = name;
        self
    }

    /// A bar's corners and edge: rounded at its far end where it ends its stack (every bar but a
    /// parted stack's inner ones), and a parted stack's segments edged in the card.
    fn bar_look(&self, t: &Tokens, index: usize, category: usize, lying: bool) -> (CornerRadius, Stroke) {
        let far = |r: u8| {
            if lying {
                CornerRadius {
                    nw: 0,
                    sw: 0,
                    ne: r,
                    se: r,
                }
            } else {
                CornerRadius {
                    nw: r,
                    ne: r,
                    sw: 0,
                    se: 0,
                }
            }
        };
        if !self.parted {
            return (far(2), Stroke::NONE);
        }
        let r = (t.length("radius") * 0.4).floor().max(0.0) as u8;
        if !self.stacked {
            return (far(r), Stroke::NONE);
        }
        let ends = !self.series[index + 1..]
            .iter()
            .any(|s| s.values.get(category).copied().flatten().is_some_and(|v| v != 0.0));
        (
            if ends { far(r) } else { CornerRadius::ZERO },
            Stroke::new(1.0, t.color("card")),
        )
    }

    pub fn stacked(mut self, stacked: bool) -> Self {
        self.stacked = stacked;
        self
    }

    /// The least step between the value axis' ticks, as the web's `minStep`: 1 for counts, so 0
    /// to 1 ticks at 0 and 1, never at 0.2 and 0.4.
    pub fn min_step(mut self, step: f64) -> Self {
        self.least = Some(step);
        self
    }

    /// Writes each figure under the pointer, and the axis' ticks short, as the web's `format`.
    pub fn format(mut self, format: Format) -> Self {
        self.writing.format = Some(format);
        self
    }

    /// The bars lying down: the categories down the left, the values across.
    pub fn horizontal(mut self, horizontal: bool) -> Self {
        self.horizontal = horizontal;
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }
}

impl Widget for BarChart {
    fn ui(self, ui: &mut Ui) -> Response {
        let t = tokens(ui.ctx());
        let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), self.height), Sense::hover());
        let count = self.categories.len();
        let total = |i: usize| {
            self.series
                .iter()
                .filter_map(|s| s.values.get(i).copied().flatten())
                .sum::<f64>()
        };
        let max = if self.stacked {
            (0..count).map(total).fold(0.0, f64::max)
        } else {
            self.series.iter().map(|s| max_of(s.values.iter())).fold(0.0, f64::max)
        };
        let max = self.reach.iter().copied().fold(max, f64::max);
        if self.horizontal {
            self.lying(ui, &t, rect, max, &response);
            return response;
        }
        let axes = Axes {
            writing: self.writing.clone(),
            least: self.least,
            ..Default::default()
        };
        let frame = Frame::draw(ui, rect, &t, &self.categories, max, &axes);
        let step = frame.band(count);
        let hovered = frame.hovered(&response, count);
        let painter = ui.painter();
        if let Some(i) = hovered {
            let column = Rect::from_x_y_ranges(
                frame.plot.left() + step * i as f32..=frame.plot.left() + step * (i + 1) as f32,
                frame.plot.y_range(),
            );
            look::pointer_shade(painter, &t, column);
        }
        let groups = if self.stacked { 1 } else { self.series.len().max(1) };
        let width = (step * 0.7 / groups as f32).min(28.0);
        let mut bars: Vec<(Rect, usize, usize)> = Vec::new();
        for i in 0..count {
            let center = frame.plot.left() + step * (i as f32 + 0.5);
            let mut base = 0.0;
            for (index, series) in self.series.iter().enumerate() {
                let Some(value) = series.values.get(i).copied().flatten() else {
                    continue;
                };
                let (left, from, to) = if self.stacked {
                    let from = base;
                    base += value;
                    (center - width / 2.0, from, base)
                } else {
                    (center - width * groups as f32 / 2.0 + width * index as f32, 0.0, value)
                };
                let bar = Rect::from_min_max(pos2(left + 1.0, frame.y(to)), pos2(left + width - 1.0, frame.y(from)));
                bars.push((bar, index, i));
            }
        }
        // the bar under the pointer emphasizes its series, else the legend's hovered entry does
        let pointed = response
            .hover_pos()
            .and_then(|p| bars.iter().find(|(bar, _, _)| bar.contains(p)))
            .map(|(_, index, _)| self.series[*index].name.clone());
        let emphasized = pointed.or_else(|| self.hovered.clone());
        for (bar, index, i) in bars {
            let (corner, edge) = self.bar_look(&t, index, i, false);
            let series = &self.series[index];
            let blur = look::Blur::of(&series.name, emphasized.as_deref());
            painter.rect(
                bar,
                corner,
                color_of(&t, series, index).gamma_multiply(blur.mark),
                edge,
                egui::StrokeKind::Inside,
            );
        }
        if let Some(i) = hovered {
            let rows = tip_rows(&t, &self.series, i, &self.writing);
            look::tooltip(&response, &t, &self.categories[i], rows);
        }
        response
    }
}

/// A small line with no axis, for a table cell or a stat: its values scaled to its box, a wash
/// under it and a dot on the last value.
#[must_use = "add it with `ui.add(...)`"]
pub struct Sparkline {
    values: Vec<f64>,
    size: egui::Vec2,
    color: Option<usize>,
}

impl Sparkline {
    pub fn new(values: impl IntoIterator<Item = f64>) -> Self {
        Self {
            values: values.into_iter().collect(),
            size: vec2(120.0, 32.0),
            color: None,
        }
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = vec2(width, height);
        self
    }

    /// The chart color to draw in, 0 to 4 for `chart-1` to `chart-5`.
    pub fn color(mut self, series: usize) -> Self {
        self.color = Some(series);
        self
    }
}

impl Widget for Sparkline {
    fn ui(self, ui: &mut Ui) -> Response {
        let t = tokens(ui.ctx());
        let (rect, response) = ui.allocate_exact_size(self.size, Sense::hover());
        if self.values.len() < 2 {
            return response;
        }
        let color = series_color(&t, self.color.unwrap_or(0));
        let (low, high) = self
            .values
            .iter()
            .fold((f64::MAX, f64::MIN), |(lo, hi), v| (lo.min(*v), hi.max(*v)));
        let span = (high - low).max(f64::EPSILON);
        let inner = rect.shrink2(vec2(3.0, 3.0));
        let at = |i: usize, v: f64| {
            pos2(
                inner.left() + inner.width() * i as f32 / (self.values.len() - 1) as f32,
                inner.bottom() - ((v - low) / span) as f32 * inner.height(),
            )
        };
        let points: Vec<Pos2> = self.values.iter().enumerate().map(|(i, v)| at(i, *v)).collect();
        let painter = ui.painter();
        for pair in points.windows(2) {
            let quad = vec![
                pair[0],
                pair[1],
                pos2(pair[1].x, rect.bottom()),
                pos2(pair[0].x, rect.bottom()),
            ];
            painter.add(Shape::convex_polygon(quad, color.gamma_multiply(0.12), Stroke::NONE));
        }
        painter.add(Shape::line(points.clone(), Stroke::new(1.5, color)));
        if let Some(last) = points.last() {
            painter.circle_filled(*last, 2.5, color);
        }
        response
    }
}

impl BarChart {
    /// The bars lying down: the categories' names down the left, the values' rules across with
    /// their labels under them, each category's bars in its band.
    fn lying(&self, ui: &Ui, t: &Arc<Tokens>, rect: Rect, max: f64, response: &Response) {
        let painter = ui.painter();
        let font = axis_font(t);
        let ink = t.color("muted-foreground");
        let rule = t.color("border");
        let max = if max > 0.0 { max } else { 1.0 };
        let step = at_least(nice_step(max, 5), self.least);
        let top = (max / step - 1e-9).ceil().max(1.0) * step;
        let ticks = (top / step).round() as usize;
        let names = self
            .categories
            .iter()
            .map(|c| painter.layout_no_wrap(c.clone(), font.clone(), ink).size().x)
            .fold(0.0, f32::max);
        let line = painter.layout_no_wrap("0".into(), font.clone(), ink).size().y;
        let plot = Rect::from_min_max(
            pos2(rect.left() + names + 8.0, rect.top() + 6.0),
            pos2(rect.right() - 16.0, rect.bottom() - 12.0 - line),
        );
        let x = |value: f64| plot.left() + (value / top) as f32 * plot.width();
        for i in 0..=ticks {
            let value = i as f64 * step;
            let stroke = if i == 0 {
                Stroke::new(1.0, rule)
            } else {
                Stroke::new(1.0, rule.gamma_multiply(0.5))
            };
            painter.vline(x(value), plot.y_range(), stroke);
            painter.text(
                pos2(x(value), plot.bottom() + 8.0),
                Align2::CENTER_TOP,
                self.writing.tick(value),
                font.clone(),
                ink,
            );
        }
        let count = self.categories.len().max(1);
        let band = plot.height() / count as f32;
        let groups = if self.stacked { 1 } else { self.series.len().max(1) };
        let thick = (band * 0.7 / groups as f32).min(28.0);
        let pointer = response.hover_pos().filter(|p| plot.contains(*p));
        let hovered = pointer
            .map(|p| (((p.y - plot.top()) / band) as usize).min(count - 1))
            .filter(|i| *i < self.categories.len());
        if let Some(i) = hovered {
            let row = Rect::from_x_y_ranges(
                plot.x_range(),
                plot.top() + band * i as f32..=plot.top() + band * (i + 1) as f32,
            );
            look::pointer_shade(painter, t, row);
        }
        let mut bars: Vec<(Rect, usize, usize)> = Vec::new();
        for (i, category) in self.categories.iter().enumerate() {
            let middle = plot.top() + band * (i as f32 + 0.5);
            painter.text(
                pos2(plot.left() - 8.0, middle),
                Align2::RIGHT_CENTER,
                category,
                font.clone(),
                ink,
            );
            let mut base = 0.0;
            for (index, series) in self.series.iter().enumerate() {
                let Some(value) = series.values.get(i).copied().flatten() else {
                    continue;
                };
                let (y, from, to) = if self.stacked {
                    let from = base;
                    base += value;
                    (middle - thick / 2.0, from, base)
                } else {
                    (middle - thick * groups as f32 / 2.0 + thick * index as f32, 0.0, value)
                };
                let bar = Rect::from_min_max(pos2(x(from), y + 1.0), pos2(x(to), y + thick - 1.0));
                bars.push((bar, index, i));
            }
        }
        // the bar under the pointer emphasizes its series, else the legend's hovered entry does
        let pointed = pointer
            .and_then(|p| bars.iter().find(|(bar, _, _)| bar.contains(p)))
            .map(|(_, index, _)| self.series[*index].name.clone());
        let emphasized = pointed.or_else(|| self.hovered.clone());
        for (bar, index, i) in bars {
            let (corner, edge) = self.bar_look(t, index, i, true);
            let series = &self.series[index];
            let blur = look::Blur::of(&series.name, emphasized.as_deref());
            painter.rect(
                bar,
                corner,
                color_of(t, series, index).gamma_multiply(blur.mark),
                edge,
                egui::StrokeKind::Inside,
            );
        }
        if let Some(i) = hovered {
            let rows = tip_rows(t, &self.series, i, &self.writing);
            look::tooltip(response, t, &self.categories[i], rows);
        }
    }
}

/// One reading on an arc from `min` to `max`, after sokkel-ui's gauge kind in its `arc` shape: a
/// thick arc filled to the reading in its tone over the grid's track, the thresholds' colors as a
/// thin band outside it, and the figure written in the middle in its tone.
#[must_use = "add it with `ui.add(...)`"]
pub struct Gauge {
    value: Option<f64>,
    min: f64,
    max: f64,
    /// The band's steps: from each value up, a color.
    steps: Vec<(Option<f64>, Color32)>,
    tone: Color32,
    written: String,
    height: f32,
}

impl Gauge {
    pub fn new(value: Option<f64>, min: f64, max: f64, tone: Color32, written: impl Into<String>) -> Self {
        Self {
            value,
            min,
            max,
            steps: Vec::new(),
            tone,
            written: written.into(),
            height: 128.0,
        }
    }

    /// The thresholds' band: from each step's value up (the first from `min`), its color.
    pub fn steps(mut self, steps: Vec<(Option<f64>, Color32)>) -> Self {
        self.steps = steps;
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }
}

impl Widget for Gauge {
    fn ui(self, ui: &mut Ui) -> Response {
        let t = tokens(ui.ctx());
        let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), self.height), Sense::hover());
        let painter = ui.painter();
        // from 215 degrees round to -35, its center at 60% down, as ECharts places the arc
        let center = pos2(rect.center().x, rect.top() + rect.height() * 0.6);
        let half = rect.width().min(rect.height()) / 2.0;
        let (start, end) = (215.0_f32.to_radians(), (-35.0_f32).to_radians());
        let span = (self.max - self.min).max(f64::EPSILON);
        let share = |v: f64| (((v - self.min) / span).clamp(0.0, 1.0)) as f32;
        let arc = |from: f32, to: f32, radius: f32, width: f32, color: Color32| {
            let steps = ((to - from).abs() * 48.0).ceil().max(2.0) as usize;
            let points: Vec<Pos2> = (0..=steps)
                .map(|k| {
                    let a = start + (end - start) * (from + (to - from) * k as f32 / steps as f32);
                    pos2(center.x + radius * a.cos(), center.y - radius * a.sin())
                })
                .collect();
            painter.add(Shape::line(points, Stroke::new(width, color)));
        };
        // the thick arc at 88%, 14 wide: the track, then the reading
        let radius = half * 0.88 - 7.0;
        arc(0.0, 1.0, radius, 14.0, t.color("border"));
        if let Some(value) = self.value {
            arc(0.0, share(value), radius, 14.0, self.tone);
        }
        // the band at 98%, 3 wide, each step from its value to the next one's
        for (i, (from, color)) in self.steps.iter().enumerate() {
            let a = from.map_or(0.0, share);
            let b = self.steps.get(i + 1).and_then(|s| s.0).map_or(1.0, share);
            if b > a {
                arc(a, b, half * 0.98 - 1.5, 3.0, *color);
            }
        }
        let shown = if self.value.is_some() {
            self.written
        } else {
            "-".to_owned()
        };
        let figure = egui::WidgetText::from(
            TextRole::Statistic
                .rich(&t, shown)
                .variation("wght", t.weight(sokkel_egui::Weight::Semibold)),
        )
        .into_galley(
            ui,
            Some(egui::TextWrapMode::Extend),
            f32::INFINITY,
            TextRole::Statistic.font(&t),
        );
        let at = pos2(center.x, center.y + radius * 0.02) - figure.size() / 2.0;
        painter.galley(at, figure, self.tone);
        response
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_are_ones_twos_threes_or_fives_as_echarts_picks() {
        let close = |a: f64, b: f64| (a - b).abs() < 1e-9;
        assert!(close(nice_step(186.0, 5), 30.0));
        assert!(close(nice_step(0.14, 5), 0.03));
        assert!(close(nice_step(100.0, 5), 20.0));
        assert!(close(nice_step(1284.0, 5), 300.0));
        assert!(close(nice_step(40.0, 5), 10.0));
    }

    #[test]
    fn a_writers_ticks_read_short() {
        let money = Writing {
            format: Some(std::sync::Arc::new(|v: f64| {
                format!("${}", sokkel_egui::format_value(v, Some(0)))
            })),
            ..Default::default()
        };
        assert_eq!(money.tick(30_000.0), "$30K");
        assert_eq!(money.tick(5000.0), "$5K");
        assert_eq!(money.tick(0.0), "$0");
        assert_eq!(money.value(30_000.0), "$30,000");
        assert_eq!(sokkel_egui::format_compact(577_236.0), "577.2K");
        assert_eq!(sokkel_egui::format_compact(1_259_417.0), "1.3M");
        assert_eq!(sokkel_egui::format_compact(999.0), "999");
    }

    #[test]
    fn axis_values_drop_trailing_zeros_and_keep_the_unit() {
        let writing = Writing {
            unit: "%".into(),
            decimals: Some(2),
            format: None,
        };
        assert_eq!(writing.tick(0.0), "0%");
        assert_eq!(writing.tick(0.15), "0.15%");
        assert_eq!(writing.tick(0.1), "0.1%");
        assert_eq!(writing.value(0.1), "0.10%");
    }

    #[test]
    fn labels_group_thousands() {
        assert_eq!(label(1284.0), "1,284");
        assert_eq!(label(12.0), "12");
        assert_eq!(label(0.5), "0.5");
        assert_eq!(label(-25000.0), "-25,000");
    }
}
