//! A dashboard's chart panels, after sokkel-ui's `TimeSeriesPanel` in its `ChartFrame`.

use egui::{Color32, Rect, Sense, Stroke, TextWrapMode, Ui, WidgetText, pos2, vec2};
use sokkel_egui::{
    Cell, Column, DataTable, PanelFigure, PanelStateWords, StaleMark, TableState, TableVariant, TextRole, Threshold,
    cell_height, format_value, report_natural_height, threshold_color, tokens,
};

use crate::data::{Cell as DataCell, Row};
use crate::{
    BarChart, Chart, ChartKind, ChartLegend, ChartSpec, ChartStep, ChartTarget, Fill, LegendItem, LegendResponse,
    LegendState, LineChart, Series, color_of, legend_of,
};

/// A figure a legend's table works out from each series' values, as sokkel-ui's `LegendStat`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LegendStat {
    Min,
    Max,
    Avg,
    Current,
}

impl LegendStat {
    /// The figure from `values`, the missing ones passed over; `None` when there are none.
    pub fn of(self, values: &[Option<f64>]) -> Option<f64> {
        let numbers: Vec<f64> = values.iter().flatten().copied().filter(|v| v.is_finite()).collect();
        let last = *numbers.last()?;
        Some(match self {
            LegendStat::Min => numbers.iter().copied().fold(f64::INFINITY, f64::min),
            LegendStat::Max => numbers.iter().copied().fold(f64::NEG_INFINITY, f64::max),
            LegendStat::Avg => numbers.iter().sum::<f64>() / numbers.len() as f64,
            LegendStat::Current => last,
        })
    }
}

/// The words a legend's table says, English by default.
#[derive(Clone, Debug)]
pub struct LegendWords {
    pub series: String,
    pub min: String,
    pub max: String,
    pub avg: String,
    pub current: String,
}

impl Default for LegendWords {
    fn default() -> Self {
        Self {
            series: "Series".into(),
            min: "Min".into(),
            max: "Max".into(),
            avg: "Avg".into(),
            current: "Current".into(),
        }
    }
}

impl LegendWords {
    fn of(&self, stat: LegendStat) -> &str {
        match stat {
            LegendStat::Min => &self.min,
            LegendStat::Max => &self.max,
            LegendStat::Avg => &self.avg,
            LegendStat::Current => &self.current,
        }
    }
}

/// More entries than this and a legend's table scrolls, 160 at most, as the web's `SHORT_LEGEND`.
const SHORT_LEGEND: usize = 6;

/// A panel's rows as a table in its chart's place, as the web's `ChartDataTable` of a time series:
/// a row for each series at each time, series by series, under the category, series and value
/// columns, the figures written as the chart writes them (the dash where one is missing) at the
/// columns' end; `height` tall, scrolling.
fn data_view(
    ui: &mut Ui,
    categories: &[String],
    series: &[Series],
    words: &PanelWords,
    height: f32,
    write: impl Fn(f64) -> String,
) {
    let rows: Vec<Vec<Cell>> = series
        .iter()
        .flat_map(|one| {
            categories.iter().enumerate().map(|(index, category)| {
                let value = one.values.get(index).copied().flatten();
                vec![
                    Cell::Text(category.clone()),
                    Cell::Text(one.name.clone()),
                    match value {
                        Some(value) => Cell::Number {
                            value,
                            text: write(value),
                        },
                        None => Cell::Number {
                            value: f64::NEG_INFINITY,
                            text: "\u{2014}".to_owned(),
                        },
                    },
                ]
            })
        })
        .collect();
    let t = tokens(ui.ctx());
    let width_of = |text: &str| {
        ui.painter()
            .layout_no_wrap(text.to_owned(), TextRole::Body.font(&t), Color32::WHITE)
            .size()
            .x
    };
    // each column as wide as its widest cell or head, as the web's `dataTrack`
    let widest = |column: usize, head: &str| {
        rows.iter()
            .filter_map(|row| match &row[column] {
                Cell::Text(text) | Cell::Number { text, .. } => Some(width_of(text)),
                _ => None,
            })
            .fold(width_of(head), f32::max)
            + 24.0
    };
    let columns = vec![
        Column::new(&words.category, widest(0, &words.category).min(224.0)),
        Column::new(&words.series, widest(1, &words.series).min(224.0)).fill(),
        Column::new(&words.value, widest(2, &words.value)).numeric(),
    ];
    let id = ui.scope_id().with("data-view");
    let mut state: TableState = ui.data_mut(|d| d.get_temp_mut_or_default::<TableState>(id).clone());
    DataTable::new(id, &columns, &rows, &mut state)
        .framed(false)
        .bar(false)
        .footer(false)
        .height(height)
        .show(ui);
    ui.data_mut(|d| d.insert_temp(id, state));
}

/// A legend as a table, as sokkel-ui's `ChartLegend` in `mode="table"`: each series a row of a
/// listed `Table`, its swatch and name, then `stats` worked out from its values and written with
/// `write`, in the mono face at the end of their columns. Each name is a button, as the list's
/// entries are: a press, Enter or Space hides or shows its series, hover or focus emphasizes it;
/// a hidden series' name is struck through in the muted ink with its swatch hollow, its figures
/// muted.
fn legend_table(
    ui: &mut Ui,
    entries: &[(String, Color32, Vec<Option<f64>>)],
    hidden: &[String],
    stats: &[LegendStat],
    words: &LegendWords,
    write: impl Fn(f64) -> String,
) -> LegendResponse {
    let t = tokens(ui.ctx());
    let mono = sokkel_egui::mono_font(
        ui.ctx(),
        sokkel_egui::mono_small_size(&t, TextRole::Help.font(&t).size),
        400.0,
    );
    let rows: Vec<Vec<Cell>> = entries
        .iter()
        .map(|(name, _, values)| {
            let off = hidden.contains(name);
            let mut row = vec![Cell::Slot { words: name.clone() }];
            row.extend(stats.iter().map(|stat| {
                let figure = stat.of(values).map_or_else(|| "\u{2014}".to_owned(), &write);
                if off {
                    Cell::MutedCode(figure)
                } else {
                    Cell::Mono(figure)
                }
            }));
            row
        })
        .collect();
    // a figure's column as wide as its widest figure or head, 64 at least with the room between
    // columns, as `minmax(4rem,auto)`
    let width_of = |text: &str, font: egui::FontId| {
        ui.painter()
            .layout_no_wrap(text.to_owned(), font, Color32::WHITE)
            .size()
            .x
    };
    let mut columns = vec![Column::new(&words.series, 116.0).fill().sortable(false)];
    for (index, stat) in stats.iter().enumerate() {
        let head = width_of(words.of(*stat), TextRole::Head.font(&t));
        let widest = rows
            .iter()
            .map(|row| match &row[index + 1] {
                Cell::Mono(text) | Cell::MutedCode(text) => width_of(text, mono.clone()),
                _ => 0.0,
            })
            .fold(head, f32::max);
        columns.push(
            Column::new(words.of(*stat), (widest + 12.0).max(52.0))
                .numeric()
                .sortable(false),
        );
    }
    let id = ui.scope_id().with("legend-table");
    let mut state: TableState = ui.data_mut(|d| d.get_temp_mut_or_default::<TableState>(id).clone());
    let answer = std::cell::RefCell::new(LegendResponse::default());
    let name = |ui: &mut Ui, index: usize, _column: usize| {
        let Some((key, color, _)) = entries.get(index) else {
            return;
        };
        if let Some(said) = legend_name(ui, key, *color, hidden.contains(key)) {
            let mut answer = answer.borrow_mut();
            match said {
                LegendName::Toggled => answer.toggled = Some(key.clone()),
                LegendName::Hovered => answer.hovered = Some(key.clone()),
            }
        }
    };
    let mut table = DataTable::new(id, &columns, &rows, &mut state)
        .variant(TableVariant::List)
        .framed(false)
        .bar(false)
        .footer(false)
        .slot(name);
    if entries.len() > SHORT_LEGEND {
        table = table.height(160.0);
    }
    table.show(ui);
    ui.data_mut(|d| d.insert_temp(id, state));
    answer.into_inner()
}

/// What a press or the pointer did to a legend table's name.
enum LegendName {
    Toggled,
    Hovered,
}

/// A series' name in a legend table, as the web's: a button filling its cell, its swatch (10
/// square, rounded by `radius-mini`) 6 before the name in the row's text; hidden, the name struck
/// through in the muted ink and the swatch hollow, a 1 wide ring inside in that ink. The focus
/// outline is drawn inside, rounded by `radius-sm`.
fn legend_name(ui: &mut Ui, key: &str, color: Color32, off: bool) -> Option<LegendName> {
    let t = tokens(ui.ctx());
    let size = vec2(ui.available_width(), ui.available_height());
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, !off, key));
    let ink = if off {
        t.color("muted-foreground")
    } else {
        t.color("foreground")
    };
    let painter = ui.painter();
    let middle = rect.center().y;
    let swatch = Rect::from_center_size(pos2(rect.left() + 5.0, middle), vec2(10.0, 10.0));
    if off {
        painter.rect_stroke(
            swatch,
            t.radius("mini"),
            Stroke::new(1.0, ink),
            egui::StrokeKind::Inside,
        );
    } else {
        painter.rect_filled(swatch, t.radius("mini"), color);
    }
    let galley = WidgetText::from(TextRole::Body.rich(&t, key)).into_galley(
        ui,
        Some(TextWrapMode::Truncate),
        (rect.width() - 16.0).max(1.0),
        TextRole::Body.font(&t),
    );
    let at = pos2(rect.left() + 16.0, middle - galley.size().y / 2.0);
    let words = Rect::from_min_size(at, galley.size());
    painter.galley(at, galley, ink);
    if off {
        painter.hline(words.x_range(), words.center().y, Stroke::new(1.0, ink));
    }
    if response.has_focus() {
        let (width, offset) = (t.length("focus-ring-width"), t.length("focus-ring-offset"));
        let inset = offset.abs() + width / 2.0;
        painter.rect_stroke(
            rect.shrink(inset),
            t.radius("sm"),
            Stroke::new(width, t.color("ring")),
            egui::StrokeKind::Middle,
        );
    }
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if response.clicked() {
        Some(LegendName::Toggled)
    } else if (response.hovered() || response.has_focus()) && !off {
        Some(LegendName::Hovered)
    } else {
        None
    }
}

/// A dashboard panel of values over time: lines over fading areas, or steps, dashed threshold lines
/// with their figures and targets with their labels, and a legend under it whose entries hide and
/// emphasize their series, in a chart's frame (a card with the plain border, its title and subtitle in a
/// 32 tall head, the chart 192 tall under it). Laid in a `DashboardGrid`, it stretches to its row.
#[must_use = "draw it with `show`"]
pub struct TimeSeriesPanel {
    title: String,
    subtitle: Option<String>,
    info: Option<String>,
    empty: bool,
    loading: bool,
    figure: Option<PanelFigure>,
    stale: Option<Option<String>>,
    failure: Option<Option<String>>,
    technical: Option<String>,
    retry: bool,
    data: bool,
    default_data: bool,
    view: Option<bool>,
    words: PanelWords,
    chart: LineChart,
    series: Vec<Series>,
    legend: bool,
    table: Option<(Vec<LegendStat>, LegendWords)>,
    height: f32,
}

impl TimeSeriesPanel {
    /// A panel titled `title` over the times in `x`, written for a reader.
    pub fn new(title: impl Into<String>, x: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            title: title.into(),
            subtitle: None,
            info: None,
            empty: false,
            loading: false,
            figure: None,
            stale: None,
            failure: None,
            technical: None,
            retry: false,
            data: true,
            default_data: false,
            view: None,
            words: PanelWords::default(),
            chart: LineChart::new(x).fill(Fill::Gradient),
            series: Vec::new(),
            legend: true,
            table: None,
            height: 192.0,
        }
    }

    /// Still reading: once that has lasted 300 ms the chart dims to half under a sliding bar and
    /// takes no presses, as the frame's `loading`.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// A headline figure after the title, as the frame's `figure`: dropping under the title when
    /// the two do not fit one line.
    pub fn figure(mut self, figure: PanelFigure) -> Self {
        self.figure = Some(figure);
        self
    }

    /// The figures fell behind, as the frame's `stale`: the chart kept, a clock and
    /// `words.stale` in the warning ink after the title.
    pub fn stale(mut self, stale: bool) -> Self {
        self.stale = stale.then_some(None);
        self
    }

    /// The figures fell behind, since when (`Updated 12 min ago`), marked after the title.
    pub fn stale_since(mut self, since: impl Into<String>) -> Self {
        self.stale = Some(Some(since.into()));
        self
    }

    /// The read failed, as the frame's `error`: a problem saying `words.failed` in the chart's
    /// place, no legend and no stale mark.
    pub fn failed(mut self, failed: bool) -> Self {
        self.failure = failed.then_some(None);
        self
    }

    /// The read failed, said in the app's words in the chart's place.
    pub fn error(mut self, error: impl Into<String>) -> Self {
        self.failure = Some(Some(error.into()));
        self
    }

    /// The raw message a failure came with, folded under its technical details.
    pub fn technical(mut self, technical: impl Into<String>) -> Self {
        self.technical = Some(technical.into());
        self
    }

    /// Offers Retry under a failure, an outline small button with a turning arrow, as the web's
    /// `onRetry`; [`show_response`](Self::show_response) answers when it is pressed.
    pub fn retry(mut self, retry: bool) -> Self {
        self.retry = retry;
        self
    }

    /// Whether the head offers the data view, as the frame's `data` (on by default): Data shows
    /// each series' figure at each time as a table in the chart's place, under the columns
    /// `words.category`, `words.series` and `words.value`, and Chart brings the chart back.
    pub fn data(mut self, data: bool) -> Self {
        self.data = data;
        self
    }

    /// Shows the rows at first rather than the chart, as the frame's `defaultView: 'data'`.
    pub fn default_data(mut self, shown: bool) -> Self {
        self.default_data = shown;
        self
    }

    /// Whether the rows show in the chart's place, held by the app, as the frame's `view` with
    /// `onViewChange`: the panel shows what this says, and
    /// [`show_response`](Self::show_response) answers the view Data or Chart asks for.
    pub fn view(mut self, shown: bool) -> Self {
        self.view = Some(shown);
        self
    }

    /// Steps rather than lines: each figure held flat until the next time, as the web's `step`.
    pub fn step(mut self, step: bool) -> Self {
        self.chart = self.chart.step(step);
        self
    }

    /// Where the value axis starts, as the web's `min`.
    pub fn min(mut self, min: f64) -> Self {
        self.chart = self.chart.min(min);
        self
    }

    /// Where the value axis ends, as the web's `max`.
    pub fn max(mut self, max: f64) -> Self {
        self.chart = self.chart.max(max);
        self
    }

    /// The threshold scale the panel's figures are read against, as the web's `thresholds`: each
    /// step after the first a dashed line 1 wide across at its value, in its color, its figure
    /// written at its end. The same scale a `ThresholdLegend` writes out.
    pub fn thresholds(mut self, scale: &[Threshold]) -> Self {
        self.chart = self.chart.thresholds(scale);
        self
    }

    /// A line across at a value, such as a target or a limit, as the web's `marks`: dashed, in its
    /// color (the muted ink by default), its label and value written at its end above it; the value
    /// axis reaches it.
    pub fn target(mut self, target: ChartTarget) -> Self {
        self.chart = self.chart.target(target);
        self
    }

    /// The legend as a table of `stats` worked out from each series' values, as the web's
    /// `legend="table"` with its `legendStats`.
    pub fn legend_table(mut self, stats: &[LegendStat]) -> Self {
        self.table = Some((stats.to_vec(), LegendWords::default()));
        self
    }

    /// The words of the legend's table.
    pub fn legend_words(mut self, words: LegendWords) -> Self {
        if let Some((_, held)) = &mut self.table {
            *held = words;
        }
        self
    }

    /// What the panel shows, behind the Info mark beside its title.
    pub fn info(mut self, info: impl Into<String>) -> Self {
        self.info = Some(info.into());
        self
    }

    /// Nothing to draw, as a segment with no figures: the body says so instead.
    pub fn empty(mut self, empty: bool) -> Self {
        self.empty = empty;
        self
    }

    /// Writes each figure under the pointer, and the axis' ticks short, as the web's `format`.
    pub fn format(mut self, format: impl Fn(f64) -> String + Send + Sync + 'static) -> Self {
        self.chart = self.chart.format(std::sync::Arc::new(format));
        self
    }

    pub fn words(mut self, words: PanelWords) -> Self {
        self.words = words;
        self
    }

    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn series(mut self, series: Series) -> Self {
        self.series.push(series.clone());
        self.chart = self.chart.series(series);
        self
    }

    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.chart = self.chart.unit(unit);
        self
    }

    /// The places each figure is written with. The value axis never ticks closer than one step
    /// of the last place, with or without `format` ([`crate::min_step_of`]): 0 ticks a panel of
    /// counts at whole figures, as the web's `panelFormat` sets the chart's `minStep`.
    pub fn decimals(mut self, decimals: usize) -> Self {
        self.chart = self.chart.decimals(decimals).min_step(crate::min_step_of(decimals));
        self
    }

    /// Lines alone, or the areas filled evenly, rather than fading.
    pub fn fill(mut self, fill: Fill) -> Self {
        self.chart = self.chart.fill(fill);
        self
    }

    pub fn label_every(mut self, every: usize) -> Self {
        self.chart = self.chart.label_every(every);
        self
    }

    /// A target in `color` with no label: a dashed line across at `value`, the axis reaching it,
    /// its value written at its end, as a goal's line.
    pub fn mark(mut self, value: f64, color: Color32) -> Self {
        self.chart = self.chart.mark(value, color);
        self
    }

    /// A threshold's step in `color`: a dashed line 1 wide across at `value`, its figure written at
    /// its end.
    pub fn threshold(mut self, value: f64, color: Color32) -> Self {
        self.chart = self.chart.threshold(value, color);
        self
    }

    /// Each series on top of those before it, as shares of a whole.
    pub fn stacked(mut self, stacked: bool) -> Self {
        self.chart = self.chart.stacked(stacked);
        self
    }

    /// Whether the legend is drawn under the chart.
    pub fn legend(mut self, legend: bool) -> Self {
        self.legend = legend;
        self
    }

    /// The chart's height, 192 (`h-48`) when not given.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    pub fn show(self, ui: &mut Ui) {
        self.show_response(ui, None::<fn(&mut Ui)>);
    }

    /// Draws the panel with `actions` at its head's end, as the web's `actions`: a time range.
    pub fn show_with(self, ui: &mut Ui, actions: Option<impl FnOnce(&mut Ui)>) {
        self.show_response(ui, actions);
    }

    /// Draws the panel as [`show_with`](Self::show_with) does and answers what it did: Retry
    /// pressed under a failure.
    pub fn show_response(self, ui: &mut Ui, actions: Option<impl FnOnce(&mut Ui)>) -> ChartPanelResponse {
        let actions: Option<HeadActions<'_>> = actions.map(|a| Box::new(a) as HeadActions<'_>);
        let (mut chart, height, legend_on, names, table) =
            (self.chart, self.height, self.legend, self.series, self.table);
        let retried = std::cell::Cell::new(false);
        // whether the rows show as a table in the chart's place, kept between frames
        let legend_id = ui.scope_id().with(("time-series-legend", &self.title));
        let view_id = legend_id.with("data-view");
        let tabled = std::cell::Cell::new(ui.data(|d| d.get_temp::<bool>(view_id)).unwrap_or(self.default_data));
        if let Some(held) = self.view {
            tabled.set(held);
        }
        let shown = tabled.get();
        let stale = self
            .stale
            .as_ref()
            .map(|since| since.as_deref().unwrap_or(self.words.stale.as_str()));
        let head = Head {
            subtitle: self.subtitle.as_deref(),
            info: self.info.as_deref(),
            empty: self.empty.then_some(self.words.empty.as_str()),
            loading: self.loading,
            figure: self.figure.as_ref(),
            stale,
            failure: self.failure.as_ref().map(|error| Failure {
                error: error.as_deref(),
                technical: self.technical.as_deref(),
                retry: self.retry.then_some(&retried),
            }),
            words: Some(&self.words),
            chart_height: Some(height),
            view: self.data.then_some(&tabled),
            ..Head::new(&self.title)
        };
        let title = self.title.clone();
        let panel_words = &self.words;
        // what the legend has hidden and emphasized, kept between frames
        let mut state = LegendState::load(ui, legend_id);
        let t = tokens(ui.ctx());
        // each series keeps its place's color while others are hidden
        for (index, series) in chart.series.iter_mut().enumerate() {
            series.paint = Some(color_of(&t, series, index));
        }
        chart.series.retain(|series| !state.hidden.contains(&series.name));
        let chart = chart.hovered(state.hovered.clone());
        chart_frame_with(ui, head, actions, |ui| {
            let writing = chart.writing.clone();
            let height = fill_height(ui, height);
            if tabled.get() {
                // the rows in the chart's place: each series' figure at each time
                data_view(ui, &chart.categories, &names, panel_words, height, |v| writing.value(v));
            } else {
                // the chart one image to a screen reader, named by the panel's title, as the
                // web's panel passes its title as the chart's `label`
                ui.add(chart.height(height))
                    .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, &title));
            }
            let under = ui.min_rect().bottom();
            if let (true, Some((stats, words))) = (legend_on && !names.is_empty(), &table) {
                ui.add_space(4.0);
                let t = tokens(ui.ctx());
                let entries: Vec<(String, Color32, Vec<Option<f64>>)> = names
                    .iter()
                    .enumerate()
                    .map(|(i, s)| (s.name.clone(), color_of(&t, s, i), s.values.clone()))
                    .collect();
                let answer = legend_table(ui, &entries, &state.hidden, stats, words, |v| writing.value(v));
                let before = state.clone();
                state.answer(&answer);
                if state != before {
                    ui.ctx().request_repaint();
                }
            } else if legend_on && !names.is_empty() {
                ui.add_space(4.0);
                let items: Vec<LegendItem> = names
                    .iter()
                    .enumerate()
                    .map(|(i, s)| LegendItem {
                        key: s.name.clone(),
                        label: s.name.clone(),
                        color: color_of(&t, s, i),
                        values: s.values.clone(),
                    })
                    .collect();
                let answer = ChartLegend::new(&items).hidden(&state.hidden).show(ui);
                let before = state.clone();
                state.answer(&answer);
                if state != before {
                    ui.ctx().request_repaint();
                }
            }
            drawn_under(ui, under);
        });
        state.store(ui, legend_id);
        ui.data_mut(|d| d.insert_temp(view_id, tabled.get()));
        ChartPanelResponse {
            retry: retried.get(),
            view: (tabled.get() != shown).then_some(tabled.get()),
        }
    }
}

/// What a chart panel answered this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChartPanelResponse {
    /// Retry was pressed under a failure: the app reads the figures again.
    pub retry: bool,
    /// Data or Chart was pressed: whether the rows are to show now, for an app that holds the
    /// view.
    pub view: Option<bool>,
}

/// A chart's height: `height`, or in its panel's window all the window has less what was drawn
/// under the chart the last time (its legend).
pub(crate) fn fill_height(ui: &Ui, height: f32) -> f32 {
    if !sokkel_egui::windowed(ui) {
        return height;
    }
    let under = ui
        .data(|d| d.get_temp::<f32>(ui.scope_id().with("under-chart")))
        .unwrap_or(0.0);
    (ui.available_height() - under).max(height)
}

/// Keeps how much was drawn under a chart since `top`, for [`fill_height`].
pub(crate) fn drawn_under(ui: &Ui, top: f32) {
    let under = ui.min_rect().bottom() - top;
    ui.data_mut(|d| d.insert_temp(ui.scope_id().with("under-chart"), under));
}

/// A chart's frame, as sokkel-ui's `ChartFrame`: a card with the plain border, its title and
/// subtitle in a 32 tall head with an arrangement's tools at its end, the body 8 in and under. In
/// a `DashboardGrid` it stretches to its row.
/// What a chart frame's head says, and whether its body has anything to draw.
#[derive(Clone, Copy, Default)]
pub(crate) struct Head<'a> {
    pub(crate) title: &'a str,
    pub(crate) subtitle: Option<&'a str>,
    /// What the panel shows, behind the Info mark beside the title.
    pub(crate) info: Option<&'a str>,
    /// Nothing to draw: the body says so instead, as the web's `empty`.
    pub(crate) empty: Option<&'a str>,
    /// Still reading: after 300 ms the body dims under a sliding bar, as the web's `loading`.
    pub(crate) loading: bool,
    /// A headline figure after the title, dropping under it when the two do not fit one line.
    pub(crate) figure: Option<&'a PanelFigure>,
    /// The figures fell behind: since when (or the frame's word), marked after the title.
    pub(crate) stale: Option<&'a str>,
    /// The read failed: what failed (or the frame's word) in the body's place, with Retry.
    pub(crate) failure: Option<Failure<'a>>,
    /// The frame's words for its states.
    pub(crate) words: Option<&'a PanelWords>,
    /// The chart's height: a failure stands in the middle of a box this tall, in the chart's place.
    pub(crate) chart_height: Option<f32>,
    /// Offers the data view: Data in the head shows the chart's rows as a table in its place, and
    /// Chart brings it back; true while the rows show.
    pub(crate) view: Option<&'a std::cell::Cell<bool>>,
}

/// A chart frame's failed read, as the web's `error`, `technical` and `onRetry`.
#[derive(Clone, Copy, Default)]
pub(crate) struct Failure<'a> {
    /// What failed, in the app's words; the frame's `failed` word when `None`.
    pub(crate) error: Option<&'a str>,
    /// The raw message, folded under the technical details.
    pub(crate) technical: Option<&'a str>,
    /// Offers Retry, set when it is pressed.
    pub(crate) retry: Option<&'a std::cell::Cell<bool>>,
}

impl<'a> Head<'a> {
    pub(crate) fn new(title: &'a str) -> Self {
        Self {
            title,
            ..Default::default()
        }
    }
}

/// The words a chart panel says, English by default, as the web's `CHART_FRAME_WORDS` and the
/// panel states' `PANEL_STATE_WORDS`.
#[derive(Clone, Debug)]
pub struct PanelWords {
    /// What the Info mark is called for a screen reader.
    pub info: String,
    /// Said in the body of a panel with nothing to draw.
    pub empty: String,
    /// Said in a failed panel's body when the app gives no words of its own.
    pub failed: String,
    /// The failure's button.
    pub retry: String,
    /// Said in a stale panel's mark when the app gives no time of its own.
    pub stale: String,
    /// The loading bar's name for a screen reader.
    pub loading: String,
    /// The head's button that shows the chart's rows as a table in its place.
    pub data: String,
    /// The head's button that brings the chart back from its rows.
    pub chart: String,
    /// The data view's column of the times or categories, as the web's `panel.category`.
    pub category: String,
    /// The data view's column of the series' names.
    pub series: String,
    /// The data view's column of the figures.
    pub value: String,
}

impl Default for PanelWords {
    fn default() -> Self {
        Self {
            info: "About this panel".into(),
            empty: "No data for this range.".into(),
            failed: "This panel could not load.".into(),
            retry: "Retry".into(),
            stale: "Not up to date".into(),
            loading: "Loading".into(),
            data: "Data".into(),
            chart: "Chart".into(),
            category: "Category".into(),
            series: "Series".into(),
            value: "Value".into(),
        }
    }
}

impl PanelWords {
    /// The words as the core's panel states take them.
    fn states(&self) -> PanelStateWords {
        PanelStateWords {
            empty: self.empty.clone(),
            failed: self.failed.clone(),
            retry: self.retry.clone(),
            stale: self.stale.clone(),
            loading: self.loading.clone(),
        }
    }
}

pub(crate) fn chart_frame(ui: &mut Ui, head_of: Head<'_>, body: impl FnOnce(&mut Ui)) {
    chart_frame_with(ui, head_of, None, body);
}

/// What a chart's head draws at its end, before an arrangement's tools.
type HeadActions<'a> = Box<dyn FnOnce(&mut Ui) + 'a>;

fn chart_frame_with(ui: &mut Ui, head_of: Head<'_>, actions: Option<HeadActions<'_>>, body: impl FnOnce(&mut Ui)) {
    let (title, subtitle) = (head_of.title, head_of.subtitle);
    let words = head_of.words.cloned().unwrap_or_default();
    let cell = ui.scope_id();
    // a failed read in the body's place, with its technical details and Retry, in the middle of a
    // box as tall as the chart where it has one
    let failed = |ui: &mut Ui, failure: Failure<'_>| {
        let mut pressed = false;
        let retry = failure.retry.is_some().then_some(&mut pressed);
        let tall_key = cell.with("chart-frame-failure-height");
        let top = ui.cursor().top();
        let box_height = head_of.chart_height.unwrap_or(0.0);
        let drawn: f32 = ui.data(|d| d.get_temp(tall_key)).unwrap_or(box_height);
        ui.add_space(((box_height - drawn) / 2.0).max(0.0));
        let start = ui.cursor().top();
        sokkel_egui::panel_failure(ui, cell, failure.error, failure.technical, retry, &words.states());
        let height = ui.min_rect().bottom() - start;
        if (height - drawn).abs() > 0.5 {
            ui.data_mut(|d| d.insert_temp(tall_key, height));
            ui.ctx().request_discard("a chart frame's failure changed height");
        }
        let used = ui.min_rect().bottom() - top;
        if box_height > used {
            ui.add_space(box_height - used);
        }
        if pressed && let Some(retry) = failure.retry {
            retry.set(true);
        }
    };
    // in its window the chart alone fills what the window has
    if sokkel_egui::windowed(ui) {
        match head_of.failure {
            Some(failure) => failed(ui, failure),
            None => body(ui),
        }
        return;
    }
    let t = tokens(ui.ctx());
    let width = ui.available_width();
    let stretch = cell_height(ui).unwrap_or(0.0);
    let ink = t.color("muted-foreground");
    egui::Frame::new()
        .fill(t.color("card"))
        .stroke(Stroke::new(1.0, t.color("border")))
        .corner_radius(t.radius("surface"))
        .show(ui, |ui| {
            ui.set_width(width - 2.0);
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            // the head: 32 tall, 12 in, the title and subtitle 6 apart
            let (head, _) = ui.allocate_exact_size(vec2(width - 2.0, 32.0), Sense::hover());
            // the tools at the head's end first, shown while the pointer is over the frame, so
            // the title gives way to them
            let over = ui
                .data(|d| d.get_temp::<egui::Rect>(cell.with("frame-rect")))
                .is_some_and(|rect| ui.rect_contains_pointer(rect));
            sokkel_egui::quiet_tools(ui, cell, !over);
            let mut tools = ui.new_child(
                egui::UiBuilder::new()
                    .id_salt("chart-panel-tools")
                    .max_rect(head.shrink2(vec2(6.0, 0.0)))
                    .layout(egui::Layout::right_to_left(egui::Align::Center)),
            );
            sokkel_egui::panel_tools(&mut tools, cell);
            // the data view's button, before the tools: seen while the pointer is over the frame,
            // it holds the focus or the rows show
            if let Some(view) = head_of
                .view
                .filter(|_| head_of.failure.is_none() && head_of.empty.is_none())
            {
                tools.spacing_mut().item_spacing.x = 4.0;
                let said = if view.get() { &words.chart } else { &words.data };
                if view_button(&mut tools, said, over || view.get()).clicked() {
                    view.set(!view.get());
                }
            }
            if let Some(actions) = actions {
                tools.spacing_mut().item_spacing.x = 4.0;
                actions(&mut tools);
            }
            let taken = tools.min_rect().width();
            let inner = width - 2.0 - 18.0 - if taken > 1.0 { taken + 4.0 } else { 0.0 };
            let title_text = |room: f32| {
                WidgetText::from(
                    TextRole::Help
                        .rich(&t, title)
                        .variation("wght", t.weight(sokkel_egui::Weight::Medium)),
                )
                .into_galley(ui, Some(TextWrapMode::Truncate), room, TextRole::Help.font(&t))
            };
            // a failed panel says so in its body, and marks no head as stale
            let stale = head_of
                .stale
                .filter(|_| head_of.failure.is_none())
                .map(|said| StaleMark::lay(ui, &t, said, (inner / 2.0).max(40.0)));
            // the title, the stale mark, the Info mark 20 wide and the subtitle, each 6 apart, then
            // a figure 4 after them while the line holds it whole, else on a line of its own
            let stale_room = stale.as_ref().map_or(0.0, |mark| mark.size().x + 6.0);
            let info_room = if head_of.info.is_some() { 26.0 } else { 0.0 };
            let figure = head_of.figure.map(|figure| (figure, figure.size(ui)));
            let titles = title_text(f32::INFINITY).size().x
                + stale_room
                + info_room
                + subtitle.map_or(0.0, |s| {
                    6.0 + WidgetText::from(TextRole::Help.rich(&t, s))
                        .into_galley(ui, Some(TextWrapMode::Extend), f32::INFINITY, TextRole::Help.font(&t))
                        .size()
                        .x
                });
            let under = figure.is_some_and(|(_, size)| titles + 4.0 + size.x > inner);
            let line = match figure {
                Some((_, size)) if !under => inner - 4.0 - size.x,
                _ => inner,
            };
            let title = title_text((line - stale_room - info_room).max(1.0));
            let subtitle = subtitle.map(|s| {
                WidgetText::from(TextRole::Help.rich(&t, s)).into_galley(
                    ui,
                    Some(TextWrapMode::Truncate),
                    (line - title.size().x - stale_room - info_room - 6.0).max(1.0),
                    TextRole::Help.font(&t),
                )
            });
            let top = head.center().y - title.size().y / 2.0;
            let mut x = head.left() + 12.0 + title.size().x;
            ui.painter()
                .galley(pos2(head.left() + 12.0, top), title, t.color("card-foreground"));
            if let Some(mark) = stale {
                let painter = ui.painter().clone();
                let width = mark.size().x;
                mark.paint(
                    ui,
                    &painter,
                    cell,
                    pos2(x + 6.0, head.center().y),
                    t.color("warning-ink"),
                );
                x += 6.0 + width;
            }
            if let Some(info) = head_of.info {
                let center = pos2(x + 6.0 + 10.0, head.center().y);
                sokkel_egui::info_tip(ui, center, info, &words.info);
                x += info_room;
            }
            if let Some(subtitle) = subtitle {
                let width = subtitle.size().x;
                ui.painter().galley(pos2(x + 6.0, top), subtitle, ink);
                x += 6.0 + width;
            }
            if let Some((figure, size)) = figure {
                let id = cell.with("chart-frame-figure");
                if under {
                    // its own line under the title's, 32 tall as the head's
                    let (below, _) = ui.allocate_exact_size(vec2(width - 2.0, 32.0), Sense::hover());
                    let left = below.left() + 12.0;
                    figure.paint_at(ui, id, left, below.center().y, below.right() - 12.0);
                } else {
                    figure.paint_at(ui, id, x + 4.0, head.center().y, x + 4.0 + size.x);
                }
            }
            let long = sokkel_egui::long_wait(
                ui,
                cell,
                head_of.loading && head_of.empty.is_none() && head_of.failure.is_none(),
            );
            let body_frame = egui::Frame::new()
                .inner_margin(egui::Margin {
                    left: 8,
                    right: 8,
                    top: 0,
                    bottom: 8,
                })
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    // still reading after 300 ms: the chart at half strength
                    if long {
                        ui.multiply_opacity(0.5);
                    }
                    if let Some(failure) = head_of.failure {
                        failed(ui, failure);
                    } else if let Some(empty) = head_of.empty {
                        // 16 in and 32 over and under, centered, as the web's empty body
                        ui.add_space(24.0);
                        ui.vertical_centered(|ui| {
                            ui.label(TextRole::Body.rich(&t, empty).color(ink));
                        });
                        ui.add_space(32.0);
                    } else if !sokkel_egui::panel_away(ui, cell) {
                        let top = ui.cursor().top();
                        // the room a taller row gives past the panel's own height, for a body that
                        // grows into it
                        let natural: f32 = ui.data(|d| d.get_temp(cell.with("natural"))).unwrap_or(0.0);
                        let room = if natural > 0.0 {
                            (stretch - natural).max(0.0)
                        } else {
                            0.0
                        };
                        ui.data_mut(|d| {
                            d.insert_temp(grow_id(), room);
                            d.insert_temp(grew_id(), 0.0_f32);
                        });
                        body(ui);
                        sokkel_egui::body_drawn(ui, cell, ui.min_rect().bottom() - top);
                    }
                });
            if long {
                // the bar along the body's top, which takes no presses while it reads
                let veil = body_frame.response.rect;
                let _ = ui.interact(veil, cell.with("loading-veil"), Sense::click_and_drag());
                sokkel_egui::loading_bar(ui, cell, veil, &words.loading);
            }
            let used = ui.min_rect().height() + 2.0;
            let frame = ui.min_rect().expand(1.0);
            ui.data_mut(|d| d.insert_temp(cell.with("frame-rect"), frame));
            let grew: f32 = ui.data_mut(|d| d.remove_temp(grew_id())).unwrap_or(0.0);
            ui.data_mut(|d| {
                d.remove::<f32>(grow_id());
                d.insert_temp(cell.with("natural"), used - grew);
            });
            report_natural_height(ui, cell, used - grew);
            if stretch > used {
                ui.add_space(stretch - used);
            }
        });
}

/// The data view's button in a chart's head, as the web's: `text.xs` in the muted ink, 6 in on
/// each side and as tall as an extra-small control, rounded `radius-md`, on the hover ground in the
/// foreground ink under the pointer; its focus outline in `ring` outside it. Unseen (yet pressed
/// and reached from the keyboard) unless `shown` or focused.
fn view_button(ui: &mut Ui, said: &str, shown: bool) -> egui::Response {
    let t = tokens(ui.ctx());
    let galley = WidgetText::from(TextRole::Help.rich(&t, said)).into_galley(
        ui,
        Some(TextWrapMode::Extend),
        f32::INFINITY,
        TextRole::Help.font(&t),
    );
    let size = vec2(galley.size().x + 12.0, t.density("control-xs"));
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, said));
    if !shown && !response.has_focus() {
        return response;
    }
    let painter = ui.painter();
    let lit = response.hovered();
    if lit {
        painter.rect_filled(rect, t.radius("md"), t.color("hover"));
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let ink = if lit {
        t.color("foreground")
    } else {
        t.color("muted-foreground")
    };
    painter.galley(rect.center() - galley.size() / 2.0, galley, ink);
    if response.has_focus() {
        let (width, offset) = (t.length("focus-ring-width"), t.length("focus-ring-offset"));
        painter.rect_stroke(
            rect.expand(offset + width / 2.0),
            t.radius("md"),
            Stroke::new(width, t.color("ring")),
            egui::StrokeKind::Middle,
        );
    }
    response
}

fn grow_id() -> egui::Id {
    egui::Id::unique("sokkel-chart-grow")
}

fn grew_id() -> egui::Id {
    egui::Id::unique("sokkel-chart-grew")
}

/// The room a chart's body may grow into where its panel stands stretched in a taller row; the
/// body takes it all, and its row is not sized by it.
fn grow_room(ui: &Ui) -> f32 {
    let room: f32 = ui.data(|d| d.get_temp(grow_id())).unwrap_or(0.0);
    ui.data_mut(|d| d.insert_temp(grew_id(), room));
    room
}

/// The frame's options a dashboard panel passes through to its chart frame, as the web's
/// `ChartFrame` takes them: the subtitle, the Info mark, loading, empty, a failed read with its
/// technical details and Retry, stale and the words. The menu, expand and the window come from a
/// [`PanelMenu`](sokkel_egui::PanelMenu) the panel is drawn in, and actions from `show_with`.
#[derive(Clone, Default)]
pub(crate) struct PanelFrame {
    pub(crate) subtitle: Option<String>,
    pub(crate) info: Option<String>,
    pub(crate) empty: bool,
    pub(crate) loading: bool,
    pub(crate) stale: Option<Option<String>>,
    pub(crate) failure: Option<Option<String>>,
    pub(crate) technical: Option<String>,
    pub(crate) retry: bool,
    pub(crate) words: PanelWords,
}

impl PanelFrame {
    /// The head these options give a frame titled `title`, Retry reported in `retried`.
    pub(crate) fn head<'a>(
        &'a self,
        title: &'a str,
        retried: &'a std::cell::Cell<bool>,
        chart_height: Option<f32>,
    ) -> Head<'a> {
        Head {
            subtitle: self.subtitle.as_deref(),
            info: self.info.as_deref(),
            empty: self.empty.then_some(self.words.empty.as_str()),
            loading: self.loading,
            stale: self
                .stale
                .as_ref()
                .map(|since| since.as_deref().unwrap_or(self.words.stale.as_str())),
            failure: self.failure.as_ref().map(|error| Failure {
                error: error.as_deref(),
                technical: self.technical.as_deref(),
                retry: self.retry.then_some(retried),
            }),
            words: Some(&self.words),
            chart_height,
            ..Head::new(title)
        }
    }
}

/// The frame's options as builder methods on a panel holding a [`PanelFrame`] in `frame`.
macro_rules! frame_options {
    () => {
        /// Written after the title in the muted ink, as the frame's `subtitle`.
        pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
            self.frame.subtitle = Some(subtitle.into());
            self
        }

        /// What the panel shows, behind the Info mark beside its title.
        pub fn info(mut self, info: impl Into<String>) -> Self {
            self.frame.info = Some(info.into());
            self
        }

        /// Still reading: once that has lasted 300 ms the body dims to half under a sliding bar
        /// and takes no presses, as the frame's `loading`.
        pub fn loading(mut self, loading: bool) -> Self {
            self.frame.loading = loading;
            self
        }

        /// Nothing to draw: the body says `words.empty` instead, as the frame's `empty`.
        pub fn empty(mut self, empty: bool) -> Self {
            self.frame.empty = empty;
            self
        }

        /// The figures fell behind, as the frame's `stale`: the body kept, a clock and
        /// `words.stale` in the warning ink after the title.
        pub fn stale(mut self, stale: bool) -> Self {
            self.frame.stale = stale.then_some(None);
            self
        }

        /// The figures fell behind, since when (`Updated 12 min ago`), marked after the title.
        pub fn stale_since(mut self, since: impl Into<String>) -> Self {
            self.frame.stale = Some(Some(since.into()));
            self
        }

        /// The read failed, as the frame's `error`: a problem saying `words.failed` in the body's
        /// place, and no stale mark.
        pub fn failed(mut self, failed: bool) -> Self {
            self.frame.failure = failed.then_some(None);
            self
        }

        /// The read failed, said in the app's words in the body's place.
        pub fn error(mut self, error: impl Into<String>) -> Self {
            self.frame.failure = Some(Some(error.into()));
            self
        }

        /// The raw message a failure came with, folded under its technical details.
        pub fn technical(mut self, technical: impl Into<String>) -> Self {
            self.frame.technical = Some(technical.into());
            self
        }

        /// Offers Retry under a failure, as the frame's `onRetry`; `show_response` answers when it
        /// is pressed.
        pub fn retry(mut self, retry: bool) -> Self {
            self.frame.retry = retry;
            self
        }

        /// The frame's words for its states.
        pub fn words(mut self, words: PanelWords) -> Self {
            self.frame.words = words;
            self
        }
    };
}

/// A panel's writer as the web's `panelFormat` gives its chart: `format` writing every figure,
/// unit and all, else `formatValue` with `decimals` and the unit after it.
fn panel_format(unit: &str, decimals: Option<usize>, format: Option<crate::Format>) -> (crate::Format, String) {
    match format {
        Some(format) => (format, String::new()),
        None => (
            std::sync::Arc::new(move |value: f64| format_value(value, decimals)),
            unit.to_owned(),
        ),
    }
}

/// A dashboard panel of one reading on a dial, as sokkel-ui's `GaugePanel`: drawn as the chart's
/// gauge kind (`ChartKind::Gauge`, its arc dial), so a dashboard's gauges match the charts'. The
/// arc on the grid's track filled in the color its thresholds give the reading, the thresholds
/// a thin band outside it (one band in the dial's color without them), the figure in the middle
/// written by `format` (else `decimals` and `unit`) and the label under it; the dash for no
/// reading. 128 tall, 112 with its figure small on a phone. In the chart frame, with the frame's
/// options; the chart one image node named by the title. In a `DashboardGrid` lay it with
/// `GridCells::gauge`, so it takes half the row under 672.
#[must_use = "draw it with `show`"]
pub struct GaugePanel<'a> {
    title: String,
    value: Option<f64>,
    min: f64,
    max: f64,
    thresholds: &'a [Threshold],
    color: &'static str,
    unit: String,
    decimals: Option<usize>,
    format: Option<crate::Format>,
    label: Option<String>,
    height: Option<f32>,
    frame: PanelFrame,
}

impl<'a> GaugePanel<'a> {
    pub fn new(title: impl Into<String>, value: Option<f64>) -> Self {
        Self {
            title: title.into(),
            value,
            min: 0.0,
            max: 100.0,
            thresholds: &[],
            color: "chart-2",
            unit: String::new(),
            decimals: None,
            format: None,
            label: None,
            height: None,
            frame: PanelFrame::default(),
        }
    }

    frame_options!();

    /// The dial's height: 128 when not given (112 on a phone), as the web's `bodyClassName` sets
    /// it.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    pub fn range(mut self, min: f64, max: f64) -> Self {
        self.min = min;
        self.max = max;
        self
    }

    pub fn thresholds(mut self, thresholds: &'a [Threshold]) -> Self {
        self.thresholds = thresholds;
        self
    }

    /// The arc's color token when there are no thresholds.
    pub fn color(mut self, color: &'static str) -> Self {
        self.color = color;
        self
    }

    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = unit.into();
        self
    }

    pub fn decimals(mut self, decimals: usize) -> Self {
        self.decimals = Some(decimals);
        self
    }

    /// Writes the figure, unit and all, in place of `decimals` and `unit`, as the web's `format`.
    pub fn format(mut self, format: impl Fn(f64) -> String + Send + Sync + 'static) -> Self {
        self.format = Some(std::sync::Arc::new(format));
        self
    }

    /// A word under the figure, such as what it measures, as the web's `label`.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The chart spec the panel draws, as the web's `GaugePanel` gives its `Chart`.
    fn spec(&self, phone: bool) -> ChartSpec {
        let figure = "value".to_owned();
        let value = self.value.map_or(DataCell::Null, DataCell::Number);
        let (format, unit) = panel_format(&self.unit, self.decimals, self.format.clone());
        ChartSpec {
            label: self.title.clone(),
            rows: vec![Row::of([(figure.clone(), value)])],
            y: vec![figure.clone()],
            format: Some(format),
            unit,
            min: Some(self.min),
            max: Some(self.max),
            steps: self
                .thresholds
                .iter()
                .map(|step| ChartStep {
                    value: step.value,
                    color: Some(step.color.to_owned()),
                    label: None,
                })
                .collect(),
            colors: vec![(figure, self.color.to_owned())],
            total: self.label.clone(),
            small: phone,
            ..ChartSpec::default()
        }
    }

    pub fn show(self, ui: &mut Ui) {
        self.show_response(ui, None::<fn(&mut Ui)>);
    }

    /// Draws the panel with `actions` at its head's end, as the web's `actions`.
    pub fn show_with(self, ui: &mut Ui, actions: Option<impl FnOnce(&mut Ui)>) {
        self.show_response(ui, actions);
    }

    /// Draws the panel as [`show_with`](Self::show_with) does and answers what it did: Retry
    /// pressed under a failure.
    pub fn show_response(self, ui: &mut Ui, actions: Option<impl FnOnce(&mut Ui)>) -> ChartPanelResponse {
        let actions: Option<HeadActions<'_>> = actions.map(|a| Box::new(a) as HeadActions<'_>);
        let phone = sokkel_egui::is_phone(ui.ctx());
        let height = self.height.unwrap_or(if phone { 112.0 } else { 128.0 });
        let spec = self.spec(phone);
        let retried = std::cell::Cell::new(false);
        let head = self.frame.head(&self.title, &retried, Some(height));
        chart_frame_with(ui, head, actions, |ui| {
            let height = fill_height(ui, height);
            ui.add(Chart::new(ChartKind::Gauge, &spec).height(height));
        });
        ChartPanelResponse {
            retry: retried.get(),
            view: None,
        }
    }
}

/// How a bar gauge fills its bars, as the web's `mode`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BarGaugeMode {
    /// Each bar fades in from the track: from its color at 30 percent at its start to the color.
    #[default]
    Gradient,
    /// Each bar flat in its color.
    Basic,
}

/// Writes a figure, unit and all, as the web's `format`.
type Write = Box<dyn Fn(f64) -> String>;

/// A dashboard panel of readings as bars against one scale from `min` to `max`, as sokkel-ui's
/// `BarGauge`: a row each, its name in the code face, a meter on the muted track filled as far as
/// the reading in the color its thresholds give it (fading in from the track, or flat in
/// [`BarGaugeMode::Basic`]), and its figure in that color; a missing reading is the dash over an
/// empty track. In the chart frame, with the frame's options; it draws no chart, so it has no data
/// view.
#[must_use = "draw it with `show`"]
pub struct BarGauge<'a> {
    title: String,
    bars: Vec<(String, Option<f64>)>,
    min: f64,
    max: f64,
    thresholds: &'a [Threshold],
    color: &'static str,
    unit: String,
    decimals: Option<usize>,
    format: Option<Write>,
    mode: BarGaugeMode,
    frame: PanelFrame,
}

impl<'a> BarGauge<'a> {
    pub fn new(title: impl Into<String>, bars: impl IntoIterator<Item = (String, Option<f64>)>) -> Self {
        Self {
            title: title.into(),
            bars: bars.into_iter().collect(),
            min: 0.0,
            max: 100.0,
            thresholds: &[],
            color: "chart-2",
            unit: String::new(),
            decimals: None,
            format: None,
            mode: BarGaugeMode::Gradient,
            frame: PanelFrame::default(),
        }
    }

    frame_options!();

    pub fn range(mut self, min: f64, max: f64) -> Self {
        self.min = min;
        self.max = max;
        self
    }

    pub fn thresholds(mut self, thresholds: &'a [Threshold]) -> Self {
        self.thresholds = thresholds;
        self
    }

    /// The bars' color token when there are no thresholds.
    pub fn color(mut self, color: &'static str) -> Self {
        self.color = color;
        self
    }

    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = unit.into();
        self
    }

    pub fn decimals(mut self, decimals: usize) -> Self {
        self.decimals = Some(decimals);
        self
    }

    /// Writes each figure, unit and all, in place of `decimals` and `unit`, as the web's `format`.
    pub fn format(mut self, format: impl Fn(f64) -> String + 'static) -> Self {
        self.format = Some(Box::new(format));
        self
    }

    /// Gradient (the default) or flat bars.
    pub fn mode(mut self, mode: BarGaugeMode) -> Self {
        self.mode = mode;
        self
    }

    pub fn show(self, ui: &mut Ui) {
        self.show_response(ui, None::<fn(&mut Ui)>);
    }

    /// Draws the panel with `actions` at its head's end, as the web's `actions`.
    pub fn show_with(self, ui: &mut Ui, actions: Option<impl FnOnce(&mut Ui)>) {
        self.show_response(ui, actions);
    }

    /// Draws the panel as [`show_with`](Self::show_with) does and answers what it did: Retry
    /// pressed under a failure.
    pub fn show_response(self, ui: &mut Ui, actions: Option<impl FnOnce(&mut Ui)>) -> ChartPanelResponse {
        let actions: Option<HeadActions<'_>> = actions.map(|a| Box::new(a) as HeadActions<'_>);
        let retried = std::cell::Cell::new(false);
        let head = self.frame.head(&self.title, &retried, None);
        let t = tokens(ui.ctx());
        // the name and the figure in the code face at `text.xs`, the figure at the medium weight
        let size = sokkel_egui::mono_small_size(&t, TextRole::Help.font(&t).size);
        let mono = sokkel_egui::mono_font(ui.ctx(), size, 400.0);
        let value_font = sokkel_egui::mono_font(ui.ctx(), size, t.weight(sokkel_egui::Weight::Medium));
        let write = |value: f64| match &self.format {
            Some(format) => format(value),
            None => format!("{}{}", format_value(value, self.decimals), self.unit),
        };
        let bars = &self.bars;
        let (min, max, thresholds, color, mode) = (self.min, self.max, self.thresholds, self.color, self.mode);
        chart_frame_with(ui, head, actions, |ui| {
            ui.add_space(4.0);
            let width = ui.available_width();
            // each row as tall as the small text's line (the bar 16 in it), 6 between, as the
            // web's `text-xs` and `gap-1.5`
            let row = t.text("help").line_height.max(16.0);
            let pitch = row + 6.0;
            let height = bars.len() as f32 * pitch - if bars.is_empty() { 0.0 } else { 6.0 };
            let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
            let corner = egui::CornerRadius::same((t.length("radius") * 0.4).round() as u8);
            for (i, (name, value)) in bars.iter().enumerate() {
                let painter = ui.painter().clone();
                let top = rect.top() + i as f32 * pitch;
                let middle = top + row / 2.0;
                let tone = t.color(threshold_color(*value, thresholds).unwrap_or(color));
                let written = value.map_or_else(|| "\u{2014}".to_owned(), write);
                let format = egui::TextFormat::simple(value_font.clone(), tone);
                let job = sokkel_egui::tabular_job(ui.ctx(), &written, format);
                let value_galley = painter.layout_job(job);
                let value_width = value_galley.size().x.max(40.0);
                // the name cut short with an ellipsis past its column of 96, as the web's `truncate`
                let mut job = egui::text::LayoutJob::single_section(
                    name.clone(),
                    egui::TextFormat::simple(mono.clone(), t.color("muted-foreground")),
                );
                job.wrap = egui::text::TextWrapping::truncate_at_width(96.0);
                let name_galley = painter.layout_job(job);
                // the name in a column of 96, the track 8 after it, the figure 8 after the track
                painter.galley(
                    pos2(rect.left(), middle - name_galley.size().y / 2.0),
                    name_galley,
                    t.color("muted-foreground"),
                );
                painter.galley(
                    pos2(
                        rect.right() - value_galley.size().x,
                        middle - value_galley.size().y / 2.0,
                    ),
                    value_galley,
                    tone,
                );
                let track = egui::Rect::from_min_max(
                    pos2(rect.left() + 96.0 + 8.0, middle - 8.0),
                    pos2(rect.right() - value_width - 8.0, middle + 8.0),
                );
                // each track a meter named by its reading's name, with its scale and its reading
                let meter = ui.interact(track, ui.scope_id().with(("bar-gauge", i)), Sense::hover());
                meter.widget_info(|| {
                    let mut info = egui::WidgetInfo::labeled(egui::Role::Meter, true, name);
                    info.value = *value;
                    info
                });
                ui.ctx().accesskit_node_builder(meter.id, |node| {
                    node.set_min_numeric_value(min);
                    node.set_max_numeric_value(max);
                });
                painter.rect_filled(track, corner, t.color("muted"));
                let share = value.map_or(0.0, |v| ((v - min) / (max - min)).clamp(0.0, 1.0)) as f32;
                if share > 0.0 {
                    let bar = egui::Rect::from_min_size(track.min, vec2(track.width() * share, track.height()));
                    match mode {
                        BarGaugeMode::Basic => {
                            painter.rect_filled(bar, corner, tone);
                        }
                        // from the tone at 30% over the track to the tone itself, its corners the
                        // track's
                        BarGaugeMode::Gradient => {
                            painter.add(across(ui, bar, corner, tone.gamma_multiply(0.3), tone));
                        }
                    }
                }
            }
            ui.add_space(4.0);
        });
        ChartPanelResponse {
            retry: retried.get(),
            view: None,
        }
    }
}

/// A rounded rectangle filled from `from` at its left edge to `to` at its right, as a CSS
/// `linear-gradient(90deg, ...)` under `rounded-*`: the rounded shape tessellated (its edges
/// feathered) in white, then each vertex colored by where it stands across.
pub(crate) fn across(ui: &Ui, rect: Rect, corner: egui::CornerRadius, from: Color32, to: Color32) -> egui::Shape {
    let mut tessellator = egui::epaint::Tessellator::new(
        ui.ctx().pixels_per_point(),
        ui.ctx().tessellation_options(|options| *options),
        [1, 1],
        Vec::new(),
    );
    let mut mesh = egui::Mesh::default();
    tessellator.tessellate_rect(
        &egui::epaint::RectShape::filled(rect, corner, Color32::WHITE),
        &mut mesh,
    );
    for vertex in &mut mesh.vertices {
        let along = ((vertex.pos.x - rect.left()) / rect.width().max(f32::EPSILON)).clamp(0.0, 1.0);
        let color = lerp_color(from, to, along);
        vertex.color = color.gamma_multiply(f32::from(vertex.color.a()) / 255.0);
    }
    egui::Shape::mesh(mesh)
}

/// The color `share` of the way from `from` to `to`, premultiplied as egui paints.
fn lerp_color(from: Color32, to: Color32, share: f32) -> Color32 {
    let mix = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * share).round() as u8;
    Color32::from_rgba_premultiplied(
        mix(from.r(), to.r()),
        mix(from.g(), to.g()),
        mix(from.b(), to.b()),
        mix(from.a(), to.a()),
    )
}

/// Where a heatmap panel draws the first of its `y`, as the web's `firstRow`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FirstRow {
    /// At the bottom, as on a value axis.
    #[default]
    Bottom,
    /// At the top, as in a table: Monday over Tuesday.
    Top,
}

/// A dashboard panel of a heatmap, as sokkel-ui's `HeatmapPanel`: a value for each pair of an x
/// and a y category, drawn as the chart's heatmap kind (`ChartKind::Heatmap`), each cell shaded on
/// the scale from 0 to the largest figure through `scale`'s tokens (one shades from the card in
/// seven steps, several step through), several figures for one pair summed, the scale and its
/// ends beside the grid, the hovered cell edged in the foreground with its tooltip. In the chart
/// frame with the frame's options and its data view (each pair's figure under the category,
/// series and value columns); the chart one image node named by the title; 192 tall by default.
#[must_use = "draw it with `show`"]
pub struct HeatmapPanel {
    title: String,
    height: f32,
    x: Vec<String>,
    y: Vec<String>,
    cells: Vec<(usize, usize, f64)>,
    scale: Vec<&'static str>,
    unit: String,
    decimals: Option<usize>,
    format: Option<crate::Format>,
    first_row: FirstRow,
    label_every: Option<usize>,
    show_scale: bool,
    figure: Option<PanelFigure>,
    data: bool,
    default_data: bool,
    view: Option<bool>,
    frame: PanelFrame,
}

impl HeatmapPanel {
    pub fn new(
        title: impl Into<String>,
        x: impl IntoIterator<Item = impl Into<String>>,
        y: impl IntoIterator<Item = impl Into<String>>,
        cells: impl IntoIterator<Item = (usize, usize, f64)>,
    ) -> Self {
        Self {
            title: title.into(),
            height: 192.0,
            x: x.into_iter().map(Into::into).collect(),
            y: y.into_iter().map(Into::into).collect(),
            cells: cells.into_iter().collect(),
            scale: vec!["warning"],
            unit: String::new(),
            decimals: None,
            format: None,
            first_row: FirstRow::Bottom,
            label_every: None,
            show_scale: true,
            figure: None,
            data: true,
            default_data: false,
            view: None,
            frame: PanelFrame::default(),
        }
    }

    frame_options!();

    /// The body's height, 192 when not given.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// The scale's tokens: one to shade toward from the card, or several to step through.
    pub fn scale(mut self, scale: impl IntoIterator<Item = &'static str>) -> Self {
        self.scale = scale.into_iter().collect();
        self
    }

    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = unit.into();
        self
    }

    pub fn decimals(mut self, decimals: usize) -> Self {
        self.decimals = Some(decimals);
        self
    }

    /// Writes every figure, unit and all, in place of `decimals` and `unit`, as the web's
    /// `format`; the scale's ends written short by it.
    pub fn format(mut self, format: impl Fn(f64) -> String + Send + Sync + 'static) -> Self {
        self.format = Some(std::sync::Arc::new(format));
        self
    }

    /// Where the first of `y` is drawn: at the bottom (the default) or at the top.
    pub fn first_row(mut self, first_row: FirstRow) -> Self {
        self.first_row = first_row;
        self
    }

    /// Labels every `every`th of `x`; left out, as many as fit.
    pub fn label_every(mut self, every: usize) -> Self {
        self.label_every = Some(every.max(1));
        self
    }

    /// Whether the scale stands beside the grid (true by default); without it the grid keeps 10
    /// at its end.
    pub fn show_scale(mut self, show: bool) -> Self {
        self.show_scale = show;
        self
    }

    /// A headline figure after the title, as the frame's `figure`.
    pub fn figure(mut self, figure: PanelFigure) -> Self {
        self.figure = Some(figure);
        self
    }

    /// Whether the head offers the data view (on by default): Data shows each pair's figure as a
    /// table in the chart's place, and Chart brings it back.
    pub fn data(mut self, data: bool) -> Self {
        self.data = data;
        self
    }

    /// Shows the rows at first rather than the chart, as the frame's `defaultView: 'data'`.
    pub fn default_data(mut self, shown: bool) -> Self {
        self.default_data = shown;
        self
    }

    /// Whether the rows show in the chart's place, held by the app, as the frame's `view`.
    pub fn view(mut self, shown: bool) -> Self {
        self.view = Some(shown);
        self
    }

    /// The chart spec the panel draws, as the web's `HeatmapPanel` gives its `Chart`: a row per
    /// pair's figure (several for one pair summed), a pair with none a row with no figure.
    fn spec(&self) -> ChartSpec {
        let (category, series, figure) = ("category", "series", "value");
        let mut rows = Vec::new();
        for (row, name) in self.y.iter().enumerate() {
            for (column, label) in self.x.iter().enumerate() {
                let figures: Vec<f64> = self
                    .cells
                    .iter()
                    .filter(|(x, y, _)| *x == column && *y == row)
                    .map(|(_, _, value)| *value)
                    .collect();
                let values = if figures.is_empty() {
                    vec![DataCell::Null]
                } else {
                    figures.into_iter().map(DataCell::Number).collect()
                };
                for value in values {
                    rows.push(Row::of([
                        (category, DataCell::Text(label.clone())),
                        (series, DataCell::Text(name.clone())),
                        (figure, value),
                    ]));
                }
            }
        }
        let (format, unit) = panel_format(&self.unit, self.decimals, self.format.clone());
        // the chart draws the first of its series order at the top
        let order = match self.first_row {
            FirstRow::Top => self.y.clone(),
            FirstRow::Bottom => self.y.iter().rev().cloned().collect(),
        };
        let words = &self.frame.words;
        ChartSpec {
            label: self.title.clone(),
            rows,
            x: Some(category.to_owned()),
            y: vec![figure.to_owned()],
            series: Some(series.to_owned()),
            order: Some(self.x.clone()),
            series_order: Some(order),
            field_names: vec![
                (category.to_owned(), words.category.clone()),
                (series.to_owned(), words.series.clone()),
                (figure.to_owned(), words.value.clone()),
            ],
            format: Some(format),
            unit,
            min: Some(0.0),
            scale: self.scale.iter().map(|token| (*token).to_owned()).collect(),
            label_every: self.label_every,
            show_scale: self.show_scale,
            ..ChartSpec::default()
        }
    }

    pub fn show(self, ui: &mut Ui) {
        self.show_response(ui, None::<fn(&mut Ui)>);
    }

    /// Draws the panel with `actions` at its head's end, as the web's `actions`.
    pub fn show_with(self, ui: &mut Ui, actions: Option<impl FnOnce(&mut Ui)>) {
        self.show_response(ui, actions);
    }

    /// Draws the panel as [`show_with`](Self::show_with) does and answers what it did: Retry
    /// pressed under a failure, Data or Chart pressed.
    pub fn show_response(self, ui: &mut Ui, actions: Option<impl FnOnce(&mut Ui)>) -> ChartPanelResponse {
        let actions: Option<HeadActions<'_>> = actions.map(|a| Box::new(a) as HeadActions<'_>);
        let spec = self.spec();
        let view_id = ui.scope_id().with(("heatmap-panel", &self.title)).with("data-view");
        let tabled = std::cell::Cell::new(ui.data(|d| d.get_temp::<bool>(view_id)).unwrap_or(self.default_data));
        if let Some(held) = self.view {
            tabled.set(held);
        }
        let shown = tabled.get();
        let retried = std::cell::Cell::new(false);
        let mut head = self.frame.head(&self.title, &retried, Some(self.height));
        head.figure = self.figure.as_ref();
        head.view = self.data.then_some(&tabled);
        let words = &self.frame.words;
        let height = self.height;
        chart_frame_with(ui, head, actions, |ui| {
            let height = fill_height(ui, height);
            if tabled.get() {
                // each pair's figure, row by row, as the chart sums them
                let (categories, series) = spec.pivot().map_or_else(
                    || (Vec::new(), Vec::new()),
                    |data| {
                        let series = data
                            .series
                            .into_iter()
                            .map(|one| Series::gappy(one.name, one.values))
                            .collect::<Vec<_>>();
                        (data.categories, series)
                    },
                );
                data_view(ui, &categories, &series, words, height, |v| spec.written(Some(v)));
            } else {
                ui.add(Chart::new(ChartKind::Heatmap, &spec).height(height));
            }
        });
        ui.data_mut(|d| d.insert_temp(view_id, tabled.get()));
        ChartPanelResponse {
            retry: retried.get(),
            view: (tabled.get() != shown).then_some(tabled.get()),
        }
    }
}

/// A dashboard panel of bars, as sokkel-ui's `BarPanel`: one or more series per category, side
/// by side or stacked, upright or lying down, on a 192 tall body.
#[must_use = "draw it with `show`"]
pub struct BarPanel {
    title: String,
    subtitle: Option<String>,
    info: Option<String>,
    empty: bool,
    words: PanelWords,
    chart: BarChart,
    series: Vec<Series>,
    legend: bool,
    height: f32,
}

impl BarPanel {
    pub fn new(title: impl Into<String>, x: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            title: title.into(),
            subtitle: None,
            info: None,
            empty: false,
            words: PanelWords::default(),
            height: 192.0,
            chart: BarChart::new(x).height(192.0),
            series: Vec::new(),
            legend: true,
        }
    }

    /// What the panel shows, behind the Info mark beside its title.
    pub fn info(mut self, info: impl Into<String>) -> Self {
        self.info = Some(info.into());
        self
    }

    /// Nothing to draw, as a segment with no figures: the body says so instead.
    pub fn empty(mut self, empty: bool) -> Self {
        self.empty = empty;
        self
    }

    /// Writes each figure under the pointer, and the axis' ticks short, as the web's `format`.
    pub fn format(mut self, format: impl Fn(f64) -> String + Send + Sync + 'static) -> Self {
        self.chart = self.chart.format(std::sync::Arc::new(format));
        self
    }

    pub fn words(mut self, words: PanelWords) -> Self {
        self.words = words;
        self
    }

    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn series(mut self, series: Series) -> Self {
        self.series.push(Series {
            values: Vec::new(),
            ..series.clone()
        });
        self.chart = self.chart.series(series);
        self
    }

    pub fn stacked(mut self, stacked: bool) -> Self {
        self.chart = self.chart.stacked(stacked);
        self
    }

    pub fn horizontal(mut self, horizontal: bool) -> Self {
        self.chart = self.chart.horizontal(horizontal);
        self
    }

    /// The chart's height, 192 (`h-48`) when not given.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// The legend under the bars; shown for more than one series unless turned off.
    pub fn legend(mut self, legend: bool) -> Self {
        self.legend = legend;
        self
    }

    pub fn show(self, ui: &mut Ui) {
        let (chart, names, legend_on, height) = (self.chart, self.series, self.legend, self.height);
        let head = Head {
            subtitle: self.subtitle.as_deref(),
            info: self.info.as_deref(),
            empty: self.empty.then_some(self.words.empty.as_str()),
            ..Head::new(&self.title)
        };
        chart_frame(ui, head, |ui| {
            let height = fill_height(ui, height);
            ui.add(chart.height(height));
            let under = ui.min_rect().bottom();
            if legend_on && names.len() > 1 {
                ui.add_space(4.0);
                let t = tokens(ui.ctx());
                let items: Vec<(&str, Color32)> = names
                    .iter()
                    .enumerate()
                    .map(|(i, s)| (s.name.as_str(), color_of(&t, s, i)))
                    .collect();
                legend_of(ui, &items);
            }
            drawn_under(ui, under);
        });
    }
}

/// A dashboard panel of stages narrowing by their figure, as sokkel-ui's `ChartPanel` of the
/// `funnel` kind: each stage as wide as its figure against the largest (8% at least), 2 apart, a
/// trapezoid to the next stage's width, the last a band of its own; each written inside with its
/// figure and its share of the first, the stages fading from the first series color toward the
/// card. On a 256 tall body, as the web's `h-64`.
#[must_use = "draw it with `show`"]
pub struct FunnelPanel {
    title: String,
    subtitle: Option<String>,
    info: Option<String>,
    empty: bool,
    words: PanelWords,
    stages: Vec<(String, f64)>,
    format: Option<crate::Format>,
    height: f32,
}

impl FunnelPanel {
    pub fn new(title: impl Into<String>, stages: impl IntoIterator<Item = (String, f64)>) -> Self {
        Self {
            title: title.into(),
            subtitle: None,
            info: None,
            empty: false,
            words: PanelWords::default(),
            stages: stages.into_iter().collect(),
            format: None,
            height: 256.0,
        }
    }

    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// What the panel shows, behind the Info mark beside its title.
    pub fn info(mut self, info: impl Into<String>) -> Self {
        self.info = Some(info.into());
        self
    }

    pub fn empty(mut self, empty: bool) -> Self {
        self.empty = empty;
        self
    }

    /// Writes each stage's figure; grouped thousands when not given.
    pub fn format(mut self, format: impl Fn(f64) -> String + Send + Sync + 'static) -> Self {
        self.format = Some(std::sync::Arc::new(format));
        self
    }

    pub fn words(mut self, words: PanelWords) -> Self {
        self.words = words;
        self
    }

    /// The body's height, 256 when not given.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    pub fn show(self, ui: &mut Ui) {
        let head = Head {
            subtitle: self.subtitle.as_deref(),
            info: self.info.as_deref(),
            empty: self.empty.then_some(self.words.empty.as_str()),
            ..Head::new(&self.title)
        };
        let (stages, format, height) = (&self.stages, self.format.clone(), self.height);
        chart_frame(ui, head, |ui| {
            let height = fill_height(ui, height);
            let t = tokens(ui.ctx());
            let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
            let area = rect.shrink(8.0);
            let count = stages.len();
            if count == 0 {
                return;
            }
            let gap = 2.0;
            let tall = (area.height() - gap * (count - 1) as f32) / count as f32;
            let most = stages.iter().map(|(_, v)| *v).fold(1.0, f64::max);
            let width_of = |value: f64| area.width() * (0.08 + 0.92 * (value / most).clamp(0.0, 1.0) as f32);
            let first = stages[0].1;
            let share = |value: f64| {
                let percent = if first == 0.0 { 0.0 } else { value / first * 100.0 };
                if percent >= 10.0 || percent == 0.0 {
                    format!("{}%", percent.round() as i64)
                } else {
                    format!("{percent:.1}%")
                }
            };
            let written = |value: f64| match &format {
                Some(f) => f(value),
                None => sokkel_egui::format_value(value, None),
            };
            let base = t.color(crate::SERIES_ORDER[0]);
            let card = t.color("card");
            let painter = ui.painter();
            let font = TextRole::Help.font(&t);
            let mut hovered = None;
            for (index, (name, value)) in stages.iter().enumerate() {
                let top = area.top() + index as f32 * (tall + gap);
                let bottom = top + tall;
                let upper = width_of(*value);
                let lower = stages.get(index + 1).map_or(upper, |(_, next)| width_of(*next));
                let middle = area.center().x;
                let shape = vec![
                    pos2(middle - upper / 2.0, top),
                    pos2(middle + upper / 2.0, top),
                    pos2(middle + lower / 2.0, bottom),
                    pos2(middle - lower / 2.0, bottom),
                ];
                // the first stage 80% of the color over the card, the last 35%
                let strength = if count <= 1 {
                    0.80
                } else {
                    (80.0 - 45.0 * index as f32 / (count - 1) as f32).round() / 100.0
                };
                let fill = card.lerp_to_gamma(base, strength);
                let over = response.hover_pos().is_some_and(|p| {
                    p.y >= top && p.y < bottom + gap && (p.x - middle).abs() <= upper.max(lower) / 2.0
                });
                if over {
                    hovered = Some(index);
                }
                painter.add(egui::Shape::convex_polygon(shape, fill, Stroke::new(1.0, card)));
                let mut label = TextRole::Help.rich(&t, format!("{name}  {} · {}", written(*value), share(*value)));
                if over {
                    label = label.variation("wght", t.weight(sokkel_egui::Weight::Semibold));
                }
                let galley =
                    WidgetText::from(label).into_galley(ui, Some(TextWrapMode::Extend), f32::INFINITY, font.clone());
                painter.galley(
                    pos2(
                        middle - galley.size().x / 2.0,
                        (top + bottom) / 2.0 - galley.size().y / 2.0,
                    ),
                    galley,
                    t.color("foreground"),
                );
            }
            if let Some(index) = hovered {
                let (name, value) = &stages[index];
                let strength = if count <= 1 {
                    0.80
                } else {
                    (80.0 - 45.0 * index as f32 / (count - 1) as f32).round() / 100.0
                };
                let color = card.lerp_to_gamma(base, strength);
                let rows = vec![(color, name.clone(), Some(*value))];
                let writing = crate::Writing {
                    format: format.clone(),
                    ..Default::default()
                };
                crate::tooltip(response.clone(), t.clone(), name, rows, &writing);
            }
        });
    }
}

/// A dashboard panel of a ring of slices, each category's share of the whole, as sokkel-ui's
/// `ChartPanel` of the `donut` kind: the ring from 58% to 82% of the radius, the slices 1 degree
/// apart and edged in the card, from the top clockwise, the total written in its middle over its
/// word, and a legend under it. On a 256 tall body, as the web's `h-64`.
#[must_use = "draw it with `show`"]
pub struct DonutPanel {
    title: String,
    subtitle: Option<String>,
    info: Option<String>,
    empty: bool,
    words: PanelWords,
    slices: Vec<(String, f64, &'static str)>,
    total: Option<String>,
    format: Option<crate::Format>,
    height: f32,
}

impl DonutPanel {
    /// Each slice's name, value and color token.
    pub fn new(title: impl Into<String>, slices: impl IntoIterator<Item = (String, f64, &'static str)>) -> Self {
        Self {
            title: title.into(),
            subtitle: None,
            info: None,
            empty: false,
            words: PanelWords::default(),
            slices: slices.into_iter().collect(),
            total: None,
            format: None,
            height: 256.0,
        }
    }

    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn info(mut self, info: impl Into<String>) -> Self {
        self.info = Some(info.into());
        self
    }

    pub fn empty(mut self, empty: bool) -> Self {
        self.empty = empty;
        self
    }

    /// The total written in the ring's middle, over this word.
    pub fn total(mut self, word: impl Into<String>) -> Self {
        self.total = Some(word.into());
        self
    }

    pub fn format(mut self, format: impl Fn(f64) -> String + Send + Sync + 'static) -> Self {
        self.format = Some(std::sync::Arc::new(format));
        self
    }

    pub fn words(mut self, words: PanelWords) -> Self {
        self.words = words;
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    pub fn show(self, ui: &mut Ui) {
        let head = Head {
            subtitle: self.subtitle.as_deref(),
            info: self.info.as_deref(),
            empty: self.empty.then_some(self.words.empty.as_str()),
            ..Head::new(&self.title)
        };
        let (slices, total_word, format, height) = (&self.slices, &self.total, self.format.clone(), self.height);
        chart_frame(ui, head, |ui| {
            let height = fill_height(ui, height);
            let t = tokens(ui.ctx());
            // the legend stands inside the body, under the ring, as the web's chart holds its legend
            let items: Vec<(&str, Color32)> = slices.iter().map(|(n, _, k)| (n.as_str(), t.color(k))).collect();
            let legend = crate::legend_height(ui, &items, ui.available_width()) + 4.0;
            let ring = (height - legend).max(height / 2.0) + grow_room(ui);
            let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), ring), Sense::hover());
            let center = rect.center();
            let radius = rect.width().min(rect.height()) / 2.0;
            let (inner, outer) = (radius * 0.58, radius * 0.82);
            let total: f64 = slices.iter().map(|s| s.1.max(0.0)).sum();
            let written = |v: f64| match &format {
                Some(f) => f(v),
                None => sokkel_egui::format_value(v, None),
            };
            let painter = ui.painter();
            let shapes: Vec<crate::kinds::Slice> = slices
                .iter()
                .map(|(_, value, token)| crate::kinds::Slice {
                    color: t.color(token),
                    value: *value,
                    emphasized: false,
                })
                .collect();
            let hovered = crate::kinds::draw_slices(
                painter,
                t.color("card"),
                center,
                (inner, outer),
                &shapes,
                2.0,
                response.hover_pos(),
            )
            .map(|index| (index, shapes[index].color));
            if let Some(word) = total_word {
                let figure = WidgetText::from(
                    TextRole::Statistic
                        .rich(&t, written(total))
                        .size(t.length("chart-stat-size"))
                        .variation("wght", t.weight(sokkel_egui::Weight::Semibold)),
                )
                .into_galley(
                    ui,
                    Some(TextWrapMode::Extend),
                    f32::INFINITY,
                    TextRole::Statistic.font(&t),
                );
                let below = WidgetText::from(TextRole::Help.rich(&t, word)).into_galley(
                    ui,
                    Some(TextWrapMode::Extend),
                    f32::INFINITY,
                    TextRole::Help.font(&t),
                );
                let tall = figure.size().y + 2.0 + below.size().y;
                let top = center.y - tall / 2.0;
                let (fw, bw) = (figure.size().x, below.size().x);
                painter.galley(pos2(center.x - fw / 2.0, top), figure, t.color("foreground"));
                painter.galley(
                    pos2(center.x - bw / 2.0, top + tall - below.size().y),
                    below,
                    t.color("muted-foreground"),
                );
            }
            if let Some((index, color)) = hovered {
                let (name, value, _) = &slices[index];
                let share = if total == 0.0 { 0.0 } else { value / total * 100.0 };
                let writing = crate::Writing {
                    format: Some(std::sync::Arc::new({
                        let format = format.clone();
                        move |v: f64| {
                            let text = match &format {
                                Some(f) => f(v),
                                None => sokkel_egui::format_value(v, None),
                            };
                            format!("{text} ({share:.1}%)")
                        }
                    })),
                    ..Default::default()
                };
                crate::tooltip(
                    response.clone(),
                    t.clone(),
                    "",
                    vec![(color, name.clone(), Some(*value))],
                    &writing,
                );
            }
            ui.add_space(4.0);
            legend_of(ui, &items);
            drawn_under(ui, rect.bottom());
        });
    }
}

/// A dashboard panel of a running total, as sokkel-ui's `ChartPanel` of the `waterfall` kind: each
/// step a bar rising or falling from where the one before ended, joined by a dotted line, and the
/// total's bar at the end; rises in `good`, falls in `critical` and the total in `chart-2`. On a
/// 256 tall body, as the web's `h-64`.
#[must_use = "draw it with `show`"]
pub struct WaterfallPanel {
    title: String,
    subtitle: Option<String>,
    info: Option<String>,
    empty: bool,
    words: PanelWords,
    steps: Vec<(String, f64)>,
    total: String,
    format: Option<crate::Format>,
    height: f32,
}

impl WaterfallPanel {
    pub fn new(title: impl Into<String>, steps: impl IntoIterator<Item = (String, f64)>) -> Self {
        Self {
            title: title.into(),
            subtitle: None,
            info: None,
            empty: false,
            words: PanelWords::default(),
            steps: steps.into_iter().collect(),
            total: "Total".into(),
            format: None,
            height: 256.0,
        }
    }

    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn info(mut self, info: impl Into<String>) -> Self {
        self.info = Some(info.into());
        self
    }

    pub fn empty(mut self, empty: bool) -> Self {
        self.empty = empty;
        self
    }

    /// The total's bar's name, `Total` when not given.
    pub fn total(mut self, word: impl Into<String>) -> Self {
        self.total = word.into();
        self
    }

    pub fn format(mut self, format: impl Fn(f64) -> String + Send + Sync + 'static) -> Self {
        self.format = Some(std::sync::Arc::new(format));
        self
    }

    pub fn words(mut self, words: PanelWords) -> Self {
        self.words = words;
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    pub fn show(self, ui: &mut Ui) {
        let head = Head {
            subtitle: self.subtitle.as_deref(),
            info: self.info.as_deref(),
            empty: self.empty.then_some(self.words.empty.as_str()),
            ..Head::new(&self.title)
        };
        let (steps, total_word, format, height) = (&self.steps, &self.total, self.format.clone(), self.height);
        chart_frame(ui, head, |ui| {
            let height = fill_height(ui, height);
            let t = tokens(ui.ctx());
            let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
            // each bar from where the one before ended, then the total from 0
            let mut bars: Vec<(String, f64, f64, f64)> = Vec::new();
            let mut level = 0.0;
            for (name, change) in steps {
                bars.push((name.clone(), level, level + change, *change));
                level += change;
            }
            bars.push((total_word.clone(), 0.0, level, level));
            let names: Vec<String> = bars.iter().map(|b| b.0.clone()).collect();
            let max = bars.iter().map(|b| b.1.max(b.2)).fold(0.0, f64::max);
            let writing = crate::Writing {
                format: format.clone(),
                ..Default::default()
            };
            let axes = crate::Axes {
                writing: writing.clone(),
                ..Default::default()
            };
            let frame = crate::Frame::draw(ui, rect, &t, &names, max, &axes);
            let band = frame.band(names.len());
            let width = (band * 0.62).min(40.0);
            let painter = ui.painter();
            let last = bars.len() - 1;
            let hovered = frame.hovered(&response, names.len());
            for (index, (_, from, to, change)) in bars.iter().enumerate() {
                let x = frame.x(index);
                let top = frame.y(from.max(*to));
                let bottom = frame.y(from.min(*to));
                let token = if index == last {
                    "chart-2"
                } else if *change >= 0.0 {
                    "good"
                } else {
                    "critical"
                };
                let bar =
                    egui::Rect::from_min_max(pos2(x - width / 2.0, top), pos2(x + width / 2.0, bottom.max(top + 1.0)));
                painter.rect_filled(bar, egui::CornerRadius::same(2), t.color(token));
                if index < last {
                    let y = frame.y(*to);
                    painter.extend(egui::Shape::dashed_line(
                        &[pos2(x + width / 2.0, y), pos2(x + band - width / 2.0, y)],
                        Stroke::new(1.0, t.color("muted-foreground")),
                        2.0,
                        2.0,
                    ));
                }
            }
            if let Some(i) = hovered {
                let (name, _, to, change) = &bars[i];
                let rows = if i == last {
                    vec![(t.color("chart-2"), total_word.clone(), Some(*to))]
                } else {
                    let token = if *change >= 0.0 { "good" } else { "critical" };
                    vec![
                        (t.color(token), "Change".to_owned(), Some(*change)),
                        (t.color("muted-foreground"), total_word.clone(), Some(*to)),
                    ]
                };
                crate::tooltip(response.clone(), t.clone(), name, rows, &writing);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::LegendStat;

    #[test]
    fn a_legend_works_out_its_figures_past_the_gaps() {
        let values = [Some(4.0), None, Some(1.0), Some(7.0), None];
        assert_eq!(LegendStat::Min.of(&values), Some(1.0));
        assert_eq!(LegendStat::Max.of(&values), Some(7.0));
        assert_eq!(LegendStat::Avg.of(&values), Some(4.0));
        assert_eq!(LegendStat::Current.of(&values), Some(7.0));
        assert_eq!(LegendStat::Avg.of(&[None]), None);
    }
}

/// A spread of values: the furthest within one and a half box heights, the quartiles and the
/// median, the values beyond, and how many there were, as the web's `spreadOf`.
#[derive(Clone, Debug, PartialEq)]
pub struct Spread {
    pub low: f64,
    pub lower: f64,
    pub median: f64,
    pub upper: f64,
    pub high: f64,
    pub outliers: Vec<f64>,
    pub count: usize,
}

/// The value at `at` (0 to 1) along sorted values, between two neighbours linearly, as the web's
/// `quantile`.
pub fn quantile(sorted: &[f64], at: f64) -> Option<f64> {
    if sorted.is_empty() {
        return None;
    }
    let index = (sorted.len() - 1) as f64 * at;
    let (low, high) = (index.floor() as usize, index.ceil() as usize);
    Some(sorted[low] + (sorted[high] - sorted[low]) * (index - low as f64))
}

/// The spread of `values`, or `None` for none, as the web's `spreadOf`.
pub fn spread_of(values: &[f64]) -> Option<Spread> {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let lower = quantile(&sorted, 0.25)?;
    let median = quantile(&sorted, 0.5)?;
    let upper = quantile(&sorted, 0.75)?;
    let reach = (upper - lower) * 1.5;
    let inside: Vec<f64> = sorted
        .iter()
        .copied()
        .filter(|v| *v >= lower - reach && *v <= upper + reach)
        .collect();
    Some(Spread {
        low: inside[0],
        lower,
        median,
        upper,
        high: inside[inside.len() - 1],
        outliers: sorted
            .iter()
            .copied()
            .filter(|v| *v < lower - reach || *v > upper + reach)
            .collect(),
        count: sorted.len(),
    })
}

/// A dashboard panel of each category's spread, as sokkel-ui's `ChartPanel` of the `boxplot` kind:
/// a box from the lower to the upper quartile (the first series color at 22% inside its 1.25 edge)
/// with the median across it, whiskers out to the furthest values within one and a half box
/// heights, the values beyond as hollow points, on a value axis fitted to the values. On a 192
/// tall body, as the web's `h-48`.
pub struct BoxPlotPanel {
    title: String,
    subtitle: Option<String>,
    info: Option<String>,
    empty: bool,
    words: PanelWords,
    groups: Vec<(String, Vec<f64>)>,
    unit: String,
    height: f32,
}

impl BoxPlotPanel {
    /// Each category's name and its values, in order.
    pub fn new(title: impl Into<String>, groups: impl IntoIterator<Item = (String, Vec<f64>)>) -> Self {
        Self {
            title: title.into(),
            subtitle: None,
            info: None,
            empty: false,
            words: PanelWords::default(),
            groups: groups.into_iter().collect(),
            unit: String::new(),
            height: 192.0,
        }
    }

    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// What the panel shows, behind the Info mark beside its title.
    pub fn info(mut self, info: impl Into<String>) -> Self {
        self.info = Some(info.into());
        self
    }

    pub fn empty(mut self, empty: bool) -> Self {
        self.empty = empty;
        self
    }

    /// Written after each tick, as `%`.
    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = unit.into();
        self
    }

    pub fn show(self, ui: &mut Ui) {
        let head = Head {
            subtitle: self.subtitle.as_deref(),
            info: self.info.as_deref(),
            empty: self.empty.then_some(self.words.empty.as_str()),
            ..Head::new(&self.title)
        };
        let (groups, unit, height) = (self.groups, self.unit, self.height);
        chart_frame(ui, head, |ui| {
            let t = tokens(ui.ctx());
            let height = fill_height(ui, height);
            let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), height), Sense::hover());
            let spreads: Vec<Option<Spread>> = groups.iter().map(|(_, v)| spread_of(v)).collect();
            let values = spreads
                .iter()
                .flatten()
                .flat_map(|s| s.outliers.iter().copied().chain([s.low, s.high]));
            let (mut least, mut most) = (f64::INFINITY, f64::NEG_INFINITY);
            for v in values {
                least = least.min(v);
                most = most.max(v);
            }
            if !least.is_finite() {
                return;
            }
            // a value axis fitted to the values, as `scale: true`
            let step = crate::nice_step((most - least).max(1.0), 5);
            let bottom = (least / step).floor() * step;
            let top = (most / step).ceil() * step;
            let font = crate::axis_font(&t);
            let muted = t.color("muted-foreground");
            let painter = ui.painter_at(rect);
            let tick_words: Vec<String> = {
                let mut out = Vec::new();
                let mut v = bottom;
                while v <= top + step / 2.0 {
                    out.push(format!("{}{unit}", crate::format_tick(v)));
                    v += step;
                }
                out
            };
            let gutter = tick_words
                .iter()
                .map(|w| painter.layout_no_wrap(w.clone(), font.clone(), muted).size().x)
                .fold(0.0_f32, f32::max)
                + 8.0
                + 4.0;
            let label_room = 20.0;
            let plot = Rect::from_min_max(
                rect.min + egui::vec2(gutter, 10.0),
                rect.max - egui::vec2(10.0, label_room + 4.0),
            );
            let y_of =
                |v: f64| plot.bottom() - ((v - bottom) / (top - bottom).max(f64::MIN_POSITIVE)) as f32 * plot.height();
            for (index, words) in tick_words.iter().enumerate() {
                let v = bottom + step * index as f64;
                let y = y_of(v);
                painter.hline(plot.x_range(), y, Stroke::new(1.0, t.color("border")));
                painter.text(
                    egui::pos2(plot.left() - 8.0, y),
                    egui::Align2::RIGHT_CENTER,
                    words,
                    font.clone(),
                    muted,
                );
            }
            let color = crate::series_color(&t, 0);
            let card = t.color("card");
            let mix = |a: u8, b: u8| (a as f32 * 0.22 + b as f32 * 0.78).round() as u8;
            let fill = Color32::from_rgb(
                mix(color.r(), card.r()),
                mix(color.g(), card.g()),
                mix(color.b(), card.b()),
            );
            let band = plot.width() / groups.len().max(1) as f32;
            let box_width = (band * 0.5).clamp(8.0, 40.0);
            let mut last_label = f32::NEG_INFINITY;
            for (index, ((name, _), spread)) in groups.iter().zip(&spreads).enumerate() {
                let x = plot.left() + band * (index as f32 + 0.5);
                // a label where it clears the one before it
                let galley = painter.layout_no_wrap(name.clone(), font.clone(), muted);
                if x - galley.size().x / 2.0 > last_label + 8.0 {
                    painter.galley(
                        egui::pos2(x - galley.size().x / 2.0, plot.bottom() + 4.0),
                        galley.clone(),
                        muted,
                    );
                    last_label = x + galley.size().x / 2.0;
                }
                let Some(s) = spread else { continue };
                let edge = Stroke::new(1.25, color);
                painter.vline(x, y_of(s.upper)..=y_of(s.high), edge);
                painter.vline(x, y_of(s.low)..=y_of(s.lower), edge);
                painter.hline(x - box_width / 2.0..=x + box_width / 2.0, y_of(s.high), edge);
                painter.hline(x - box_width / 2.0..=x + box_width / 2.0, y_of(s.low), edge);
                let body = Rect::from_min_max(
                    egui::pos2(x - box_width / 2.0, y_of(s.upper)),
                    egui::pos2(x + box_width / 2.0, y_of(s.lower)),
                );
                painter.rect(body, 0.0, fill, edge, egui::StrokeKind::Middle);
                painter.hline(body.x_range(), y_of(s.median), edge);
                for out in &s.outliers {
                    painter.circle(egui::pos2(x, y_of(*out)), 2.5, t.color("card"), edge);
                }
            }
        });
    }
}
