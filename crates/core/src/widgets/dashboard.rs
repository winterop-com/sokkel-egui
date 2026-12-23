//! A dashboard's grid and its panels, after sokkel-ui's `DashboardGrid` and `DashboardPanel`.

use std::sync::Arc;

use egui::{Color32, Galley, Id, Rect, Sense, Stroke, TextWrapMode, Ui, UiBuilder, WidgetText, pos2, vec2};

use crate::{ChangeDirection, TextRole, Tokens, Weight, icons, tokens};

/// How much of a dashboard's row a panel takes, of its twelve columns, when the grid is wide.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanelSpan {
    Sixth,
    Quarter,
    Third,
    Half,
    TwoThirds,
    Full,
}

impl PanelSpan {
    /// The columns this span takes in a grid `width` wide: as named from 896 (`@4xl`); below it a
    /// sixth takes a third (from 672, `@2xl`) or half, a quarter half, the rest the row.
    pub fn columns(self, width: f32) -> usize {
        let wide = width >= 896.0;
        match self {
            Self::Sixth if wide => 2,
            Self::Sixth if width >= 672.0 => 4,
            Self::Sixth | Self::Quarter if !wide => 6,
            Self::Quarter => 3,
            Self::Third if wide => 4,
            Self::Half if wide => 6,
            Self::TwoThirds if wide => 8,
            _ => 12,
        }
    }

    /// The columns a gauge's span takes, as sokkel-ui's `GaugePanel` lays itself out: under the
    /// grid's 672 any span short of full takes half the row, so gauges stand two to a row on a
    /// phone; else as [`columns`](Self::columns).
    pub fn paired_columns(self, width: f32) -> usize {
        if self != Self::Full && width < 672.0 {
            6
        } else {
            self.columns(width)
        }
    }
}

/// A cell's span, and whether it pairs under 672 as a gauge does.
#[derive(Clone, Copy)]
struct Spanning {
    span: PanelSpan,
    paired: bool,
}

impl Spanning {
    fn columns(self, width: f32) -> usize {
        if self.paired {
            self.span.paired_columns(width)
        } else {
            self.span.columns(width)
        }
    }
}

/// The height a grid's row holds its cells to, read by a panel so it stretches to its row.
#[derive(Clone, Copy)]
struct CellHeight(f32);

/// The height a panel would take unstretched, which the grid sizes its row by.
#[derive(Clone, Copy, Default)]
struct CellNatural(f32);

/// The height a panel drawn in `ui` stretches to: its grid row's, where the grid has measured it.
pub fn cell_height(ui: &Ui) -> Option<f32> {
    ui.data(|d| d.get_temp::<CellHeight>(ui.scope_id())).map(|h| h.0)
}

/// What a panel's body may grow by and how much it did, for a body that fills a stretched panel.
#[derive(Clone, Copy, Default)]
struct BodyRoom {
    room: f32,
    took: f32,
}

/// The height a panel's body may take beyond its own, where its panel stands stretched in a taller
/// grid row: for a part that grows to fill its panel, as the web's `grow` in a panel's column.
/// The part says what it took with [`took_room`].
pub fn body_room(ui: &Ui) -> f32 {
    ui.data(|d| d.get_temp::<BodyRoom>(ui.scope_id()))
        .map_or(0.0, |r| r.room)
}

/// Tells the panel the body grew by `height` into its [`body_room`], so the panel's own height,
/// which its row is sized by, leaves it out.
pub fn took_room(ui: &Ui, height: f32) {
    ui.data_mut(|d| {
        let room = d.get_temp_mut_or_default::<BodyRoom>(ui.scope_id());
        room.took += height;
    });
}

/// Tells the grid whose cell `cell` is (the id of the `Ui` the panel was given) how tall the panel in it is unstretched, so a row shrinks
/// again when its tallest panel does.
pub fn report_natural_height(ui: &Ui, cell: Id, height: f32) {
    ui.data_mut(|d| d.insert_temp(cell, CellNatural(height)));
}

/// Controls drawn at a panel's head.
type Tools<'a> = Box<dyn FnOnce(&mut Ui) + 'a>;

type Cell<'a> = (Spanning, Box<dyn FnOnce(&mut Ui) + 'a>);

/// The panels a grid lays out, each with its span.
pub struct GridCells<'a> {
    cells: Vec<Cell<'a>>,
}

impl<'a> GridCells<'a> {
    /// A cell `span` wide; `add` draws in it, a `DashboardPanel` or a chart panel filling it.
    pub fn cell(&mut self, span: PanelSpan, add: impl FnOnce(&mut Ui) + 'a) {
        self.cells.push((Spanning { span, paired: false }, Box::new(add)));
    }

    /// A cell for a gauge, `span` wide where the grid is 672 or wider and half the row under it
    /// unless `span` is full ([`PanelSpan::paired_columns`]), as sokkel-ui's `GaugePanel` takes its
    /// place in the grid.
    pub fn gauge(&mut self, span: PanelSpan, add: impl FnOnce(&mut Ui) + 'a) {
        self.cells.push((Spanning { span, paired: true }, Box::new(add)));
    }

    /// A cell laid as [`GridCells::gauge`] when `paired`, else as [`GridCells::cell`].
    pub fn place(&mut self, span: PanelSpan, paired: bool, add: impl FnOnce(&mut Ui) + 'a) {
        self.cells.push((Spanning { span, paired }, Box::new(add)));
    }
}

/// The grid a dashboard's panels sit in: twelve columns, a panel's span following the grid's own
/// width, panels in a row stretched to the same height, `section-gap` apart (6 when dense).
pub struct DashboardGrid {
    id: Id,
    dense: bool,
}

impl DashboardGrid {
    pub fn new(id_salt: impl std::hash::Hash + std::fmt::Debug) -> Self {
        Self {
            id: Id::unique(("sokkel-dashboard", id_salt)),
            dense: false,
        }
    }

    pub fn dense(mut self, dense: bool) -> Self {
        self.dense = dense;
        self
    }

    pub fn show<'a>(self, ui: &mut Ui, add: impl FnOnce(&mut GridCells<'a>)) {
        let t = tokens(ui.ctx());
        let gap = if self.dense { 6.0 } else { t.density("section-gap") };
        let mut cells = GridCells { cells: Vec::new() };
        add(&mut cells);
        let width = ui.available_width();
        let column = (width - 11.0 * gap) / 12.0;
        // rows of cells whose columns fill at most twelve
        let mut rows: Vec<Vec<Cell<'a>>> = Vec::new();
        let mut used = 12;
        for cell in cells.cells {
            let columns = cell.0.columns(width);
            if used + columns > 12 {
                rows.push(Vec::new());
                used = 0;
            }
            used += columns;
            rows.last_mut().expect("a row was pushed").push(cell);
        }
        let count = rows.len();
        // the rows are `gap` apart and no more, whatever spacing the page holds its parts at
        let spacing = ui.spacing().item_spacing.y;
        ui.spacing_mut().item_spacing.y = 0.0;
        for (r, row) in rows.into_iter().enumerate() {
            let key = self.id.with(("row", r));
            let held = ui.data(|d| d.get_temp::<f32>(key)).unwrap_or(0.0);
            let top = ui.cursor().top();
            let mut x = ui.cursor().left();
            let mut tallest = 0.0_f32;
            for (i, (span, draw)) in row.into_iter().enumerate() {
                let columns = span.columns(width) as f32;
                let w = column * columns + gap * (columns - 1.0);
                // the cell's room runs down unbounded, so a panel measures its own height; the row's
                // height reaches it as `CellHeight`, to stretch to
                let rect = Rect::from_min_size(pos2(x, top), vec2(w, f32::INFINITY));
                let mut child = ui.new_child(
                    UiBuilder::new()
                        .id_salt(("cell", r, i))
                        .max_rect(rect)
                        .layout(egui::Layout::top_down(egui::Align::Min)),
                );
                child.data_mut(|d| d.insert_temp(child.scope_id(), CellHeight(held)));
                child.set_width(w);
                child.data_mut(|d| d.remove_temp::<CellNatural>(child.scope_id()));
                draw(&mut child);
                // a panel's own height, unstretched; anything else, the height it took
                let natural = child
                    .data(|d| d.get_temp::<CellNatural>(child.scope_id()))
                    .map_or(child.min_rect().height(), |n| n.0);
                tallest = tallest.max(natural);
                x += w + gap;
            }
            if (tallest - held).abs() > 0.5 {
                ui.data_mut(|d| d.insert_temp(key, tallest));
                ui.ctx().request_discard("a dashboard row changed height");
            }
            if r + 1 == count {
                // the grid as a whole stands its page's spacing from what follows
                ui.spacing_mut().item_spacing.y = spacing;
            }
            ui.allocate_rect(
                Rect::from_min_size(pos2(ui.cursor().left(), top), vec2(width, tallest)),
                Sense::hover(),
            );
            if r + 1 < count {
                ui.add_space(gap);
            }
        }
    }
}

/// A dashboard panel's headline figure, written in its head beside the title, after sokkel-ui's
/// `PanelFigure`: the value, its unit, the change with its arrow inked by whether it is good, and
/// what the change is against, such as `81` runs, `+40%` against yesterday at this time.
#[derive(Clone, Debug)]
pub struct PanelFigure {
    value: String,
    unit: Option<String>,
    change: Option<String>,
    direction: Option<ChangeDirection>,
    good: Option<bool>,
    compared: Option<String>,
}

impl PanelFigure {
    pub fn new(value: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            unit: None,
            change: None,
            direction: None,
            good: None,
            compared: None,
        }
    }

    /// What the value is counted in, 2 after it, quieter.
    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = Some(unit.into());
        self
    }

    /// The change written for a reader (`+40%`, `-3`, or as a locale writes it, `\u{2212}3`), and
    /// whether it is good news (good-ink) or bad (critical-ink); muted when `None`. Its arrow goes
    /// as [`PanelFigure::direction`] says, else down for a leading minus and up otherwise.
    pub fn change(mut self, change: impl Into<String>, good: Option<bool>) -> Self {
        self.change = Some(change.into());
        self.good = good;
        self
    }

    /// Which way the change goes, for its arrow; [`ChangeDirection::Flat`] draws an arrow across.
    pub fn direction(mut self, direction: ChangeDirection) -> Self {
        self.direction = Some(direction);
        self
    }

    /// What the change is against, such as `vs. yesterday at this time`: muted, cut short.
    pub fn compared(mut self, compared: impl Into<String>) -> Self {
        self.compared = Some(compared.into());
        self
    }

    /// How wide and tall the figure is drawn on one line, for a frame that places it: a chart's.
    pub fn size(&self, ui: &Ui) -> egui::Vec2 {
        let laid = LaidFigure::lay(ui, &tokens(ui.ctx()), self);
        vec2(laid.width(), laid.height())
    }

    /// Draws the figure from `left` on the line whose middle is `middle`, what it is against cut
    /// short at `end`, said to a screen reader as one label under `id`; for a frame of its own,
    /// such as a chart's, as `DashboardPanel` draws it in its head.
    pub fn paint_at(&self, ui: &Ui, id: Id, left: f32, middle: f32, end: f32) {
        let t = tokens(ui.ctx());
        let laid = LaidFigure::lay(ui, &t, self);
        let place = Rect::from_min_size(
            pos2(left, middle - laid.height() / 2.0),
            vec2((end - left).min(laid.width()).max(1.0), laid.height()),
        );
        let said = ui.interact(place, id, Sense::hover());
        said.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, self.said()));
        laid.paint(ui, &t, self, left, middle, end);
    }

    /// What a screen reader hears: the value and unit, the change and what it is against.
    fn said(&self) -> String {
        let mut said = self.value.clone();
        if let Some(unit) = &self.unit {
            said = format!("{said} {unit}");
        }
        for part in [&self.change, &self.compared].into_iter().flatten() {
            said = format!("{said} {part}");
        }
        said
    }
}

/// The figure's pieces laid out, 6 apart on one line.
struct LaidFigure {
    value: Arc<Galley>,
    unit: Option<Arc<Galley>>,
    change: Option<(Arc<Galley>, egui::Color32, crate::Icon)>,
    compared: Option<Arc<Galley>>,
}

/// The piece between the figure's pieces, the unit's gap after the value and the arrow's size.
const FIGURE_GAP: f32 = 6.0;
const FIGURE_UNIT_GAP: f32 = 2.0;
const FIGURE_ARROW: f32 = 14.0;

impl LaidFigure {
    fn lay(ui: &Ui, t: &Tokens, figure: &PanelFigure) -> Self {
        let muted = t.color("muted-foreground");
        let value = figure_text(
            ui,
            t,
            TextRole::Body,
            &figure.value,
            t.weight(Weight::Semibold),
            true,
            t.color("card-foreground"),
            None,
        );
        let help = t.text("help").weight;
        let unit = figure
            .unit
            .as_ref()
            .map(|unit| figure_text(ui, t, TextRole::Help, unit, help, false, muted, None));
        let change = figure.change.as_ref().map(|change| {
            let ink = match figure.good {
                None => muted,
                Some(true) => t.color("good-ink"),
                Some(false) => t.color("critical-ink"),
            };
            let arrow = figure.direction.unwrap_or_else(|| ChangeDirection::of(change)).icon();
            (
                figure_text(ui, t, TextRole::Help, change, t.weight(Weight::Medium), true, ink, None),
                ink,
                arrow,
            )
        });
        let compared = figure
            .compared
            .as_ref()
            .map(|compared| figure_text(ui, t, TextRole::Help, compared, help, false, muted, None));
        Self {
            value,
            unit,
            change,
            compared,
        }
    }

    fn width(&self) -> f32 {
        let mut w = self.value.size().x;
        if let Some(unit) = &self.unit {
            w += FIGURE_UNIT_GAP + unit.size().x;
        }
        if let Some((change, ..)) = &self.change {
            w += FIGURE_GAP + FIGURE_ARROW + 2.0 + change.size().x;
        }
        if let Some(compared) = &self.compared {
            w += FIGURE_GAP + compared.size().x;
        }
        w
    }

    fn height(&self) -> f32 {
        self.value.size().y
    }

    /// Draws the figure from `left` on the line whose middle is `middle`, what it is against cut
    /// short at `end`.
    fn paint(self, ui: &Ui, t: &Tokens, figure: &PanelFigure, left: f32, middle: f32, end: f32) {
        let painter = ui.painter();
        let top = middle - self.value.size().y / 2.0;
        let baseline = top + self.value.rows.first().map_or(0.0, |r| r.max_y());
        let mut x = left + self.value.size().x;
        painter.galley(pos2(left, top), self.value, t.color("card-foreground"));
        if let Some(unit) = self.unit {
            x += FIGURE_UNIT_GAP;
            let unit_base = unit.rows.first().map_or(0.0, |r| r.max_y());
            let w = unit.size().x;
            painter.galley(pos2(x, baseline - unit_base), unit, t.color("muted-foreground"));
            x += w;
        }
        if let Some((change, ink, arrow)) = self.change {
            x += FIGURE_GAP;
            icons::paint(painter, pos2(x + FIGURE_ARROW / 2.0, middle), arrow, FIGURE_ARROW, ink);
            x += FIGURE_ARROW + 2.0;
            let w = change.size().x;
            painter.galley(pos2(x, middle - change.size().y / 2.0), change, ink);
            x += w;
        }
        if let (Some(compared), Some(text)) = (self.compared, &figure.compared) {
            x += FIGURE_GAP;
            let muted = t.color("muted-foreground");
            let compared = if x + compared.size().x > end {
                figure_text(
                    ui,
                    t,
                    TextRole::Help,
                    text,
                    t.text("help").weight,
                    false,
                    muted,
                    Some((end - x).max(1.0)),
                )
            } else {
                compared
            };
            painter.galley(pos2(x, middle - compared.size().y / 2.0), compared, muted);
        }
    }
}

/// `text` in `role` at `weight` and in `color`, with tabular figures when `tabular`, on one line
/// cut with an ellipsis at `width` when given.
#[allow(clippy::too_many_arguments)]
fn figure_text(
    ui: &Ui,
    t: &Tokens,
    role: TextRole,
    text: &str,
    weight: f32,
    tabular: bool,
    color: Color32,
    width: Option<f32>,
) -> Arc<Galley> {
    let spec = t.text(role.key());
    let mut format = egui::TextFormat {
        font_id: egui::FontId::proportional(spec.size),
        color,
        line_height: Some(spec.line_height),
        extra_letter_spacing: spec.tracking * spec.size,
        ..Default::default()
    };
    format.coords.push("wght", weight);
    let mut job = if tabular {
        crate::tabular_job(ui.ctx(), text, format)
    } else {
        egui::text::LayoutJob::single_section(text.to_owned(), format)
    };
    if let Some(width) = width {
        job.wrap.max_width = width;
        job.wrap.max_rows = 1;
        job.wrap.break_anywhere = true;
    }
    ui.fonts_mut(|f| f.layout_job(job))
}

/// A panel of a dashboard: a head with its title and subtitle over a rule, its body padded 16
/// (flush for a table or a graph), and a footer of muted words over a rule, in a card with the
/// strong border and the surface's corners. In a `DashboardGrid` it stretches to its row.
///
/// With [`figure`](DashboardPanel::figure) a headline figure stands 8 after the title and subtitle
/// on the title's line; where the two do not fit one line it drops under the title, 8 below it,
/// and the head grows by that line.
///
/// Its states stay apart, so no reader takes a failure for no data: `loading` dims the body under
/// a sliding bar once it has lasted 300 ms; `empty` says `words.empty` in the body's place;
/// `failed` (or `error`) draws a problem in its place with the raw message folded away and Retry;
/// `stale` keeps the content and marks the head with a clock and since when, in the warning ink.
pub struct DashboardPanel<'a> {
    title: String,
    subtitle: Option<String>,
    figure: Option<PanelFigure>,
    flush: bool,
    footer: Option<String>,
    actions: Option<Tools<'a>>,
    loading: bool,
    empty: bool,
    failure: Option<Option<String>>,
    technical: Option<String>,
    retry: Option<&'a mut bool>,
    stale: Option<Option<String>>,
    words: super::PanelStateWords,
}

impl<'a> DashboardPanel<'a> {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            subtitle: None,
            figure: None,
            flush: false,
            footer: None,
            actions: None,
            loading: false,
            empty: false,
            failure: None,
            technical: None,
            retry: None,
            stale: None,
            words: super::PanelStateWords::default(),
        }
    }

    /// Still reading: once that has lasted 300 ms the body dims to half under a sliding bar and
    /// takes no presses, as the web's `LoadingOverlay`.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Nothing to show for this range: `words.empty` in the body's place, centered.
    pub fn empty(mut self, empty: bool) -> Self {
        self.empty = empty;
        self
    }

    /// The read failed: a problem saying `words.failed` in the body's place, and no stale mark.
    pub fn failed(mut self, failed: bool) -> Self {
        self.failure = failed.then_some(None);
        self
    }

    /// The read failed, said in the app's words in the body's place.
    pub fn error(mut self, error: impl Into<String>) -> Self {
        self.failure = Some(Some(error.into()));
        self
    }

    /// The raw message a failure came with, folded away under its technical details.
    pub fn technical(mut self, technical: impl Into<String>) -> Self {
        self.technical = Some(technical.into());
        self
    }

    /// A failure's Retry, an outline small button with a turning arrow, sets `retry` when pressed.
    pub fn retry(mut self, retry: &'a mut bool) -> Self {
        self.retry = Some(retry);
        self
    }

    /// The content kept from an earlier read: a clock and `words.stale` in the head.
    pub fn stale(mut self, stale: bool) -> Self {
        self.stale = stale.then_some(None);
        self
    }

    /// The content kept from an earlier read, since when (`Updated 12 min ago`), in the head.
    pub fn stale_since(mut self, since: impl Into<String>) -> Self {
        self.stale = Some(Some(since.into()));
        self
    }

    /// The words of its states.
    pub fn state_words(mut self, words: super::PanelStateWords) -> Self {
        self.words = words;
        self
    }

    /// Controls at the head's end, such as a small ghost button to the page the panel sums up.
    pub fn actions(mut self, actions: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.actions = Some(Box::new(actions));
        self
    }

    /// Muted words beside the title, such as what the figures are in.
    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// A headline figure in the head beside the title, dropping under it when the two do not fit
    /// one line.
    pub fn figure(mut self, figure: PanelFigure) -> Self {
        self.figure = Some(figure);
        self
    }

    /// The body to the card's edges rather than padded.
    pub fn flush(mut self, flush: bool) -> Self {
        self.flush = flush;
        self
    }

    /// A line of muted words under the body, over a rule.
    pub fn footer(mut self, footer: impl Into<String>) -> Self {
        self.footer = Some(footer.into());
        self
    }

    /// Draws the panel with `body` in it; a failed or empty panel draws its state in the body's
    /// place, the body run unseen for what it answers.
    pub fn show<R>(self, ui: &mut Ui, body: impl FnOnce(&mut Ui) -> R) -> R {
        // in its window the content alone fills what the window has
        if super::windowed(ui) {
            let cell = ui.scope_id();
            return content(
                ui,
                cell,
                &self.failure,
                self.technical.as_deref(),
                self.retry,
                self.empty,
                &self.words,
                body,
            );
        }
        let t = tokens(ui.ctx());
        let width = ui.available_width();
        let stretch = cell_height(ui).unwrap_or(0.0);
        let cell = ui.scope_id();
        let radius = t.radius("surface");
        let ink = t.color("muted-foreground");
        let rule = Stroke::new(1.0, t.color("border"));
        egui::Frame::new()
            .fill(t.color("card"))
            .stroke(Stroke::new(1.0, t.color("border-strong")))
            .corner_radius(radius)
            .show(ui, |ui| {
                ui.set_width(width - 2.0);
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                let inner = width - 2.0 - 24.0;
                // the head: at least 40 tall, 12 in, the title and the subtitle 8 apart on one line,
                // and a figure 8 after them while the line holds it whole, else on a line of its own
                let tools_key = cell.with("dashboard-panel-tools-width");
                let tools_width: f32 = ui.data(|d| d.get_temp(tools_key)).unwrap_or(0.0);
                let line = inner - if tools_width > 1.0 { tools_width + 8.0 } else { 0.0 };
                // a failed panel says so in its body, and marks no head as stale
                let stale = match (&self.stale, &self.failure) {
                    (Some(since), None) => Some(since.clone().unwrap_or_else(|| self.words.stale.clone())),
                    _ => None,
                };
                let figure = self.figure.as_ref().map(|f| LaidFigure::lay(ui, &t, f));
                let whole = |text: &str, role: TextRole| {
                    WidgetText::from(role.rich(&t, text)).into_galley(
                        ui,
                        Some(TextWrapMode::Extend),
                        f32::INFINITY,
                        role.font(&t),
                    )
                };
                let titles_width = whole(&self.title, TextRole::Label).size().x
                    + self
                        .subtitle
                        .as_ref()
                        .map_or(0.0, |s| 8.0 + whole(s, TextRole::Help).size().x);
                let under = figure.as_ref().is_some_and(|f| titles_width + 8.0 + f.width() > line);
                let title_room = match &figure {
                    Some(f) if !under => line - 8.0 - f.width(),
                    _ => line,
                };
                let title = WidgetText::from(TextRole::Label.rich(&t, &self.title)).into_galley(
                    ui,
                    Some(TextWrapMode::Truncate),
                    title_room.max(1.0),
                    TextRole::Label.font(&t),
                );
                let subtitle = self.subtitle.as_ref().map(|s| {
                    WidgetText::from(TextRole::Help.rich(&t, s)).into_galley(
                        ui,
                        Some(TextWrapMode::Truncate),
                        (title_room - title.size().x - 8.0).max(1.0),
                        TextRole::Help.font(&t),
                    )
                });
                // the figure's own line, 8 under the title's and 6 over the rule
                let band = 40.0;
                let title_bottom = band / 2.0 + title.size().y / 2.0;
                let head_height = match &figure {
                    Some(f) if under => band.max(title_bottom + 8.0 + f.height() + 6.0),
                    _ => band,
                };
                let (head, _) = ui.allocate_exact_size(vec2(width - 2.0, head_height), Sense::hover());
                ui.painter().hline(head.x_range(), head.bottom() - 0.5, rule);
                let middle = head.top() + band / 2.0;
                let x = head.left() + 12.0;
                let title_width = title.size().x;
                // the two sit on one baseline: the title's line centered, the subtitle's foot level with it
                let title_top = middle - title.size().y / 2.0;
                let baseline = title_top + title.rows.first().map_or(0.0, |r| r.max_y());
                ui.painter()
                    .galley(pos2(x, title_top), title, t.color("card-foreground"));
                let mut titles_end = x + title_width;
                if let Some(subtitle) = subtitle {
                    let sub_base = subtitle.rows.first().map_or(0.0, |r| r.max_y());
                    let sub_width = subtitle.size().x;
                    ui.painter()
                        .galley(pos2(x + title_width + 8.0, baseline - sub_base), subtitle, ink);
                    titles_end += 8.0 + sub_width;
                }
                if let (Some(laid), Some(given)) = (figure, &self.figure) {
                    let (left, line_middle, end) = if under {
                        let middle = head.top() + title_bottom + 8.0 + laid.height() / 2.0;
                        (x, middle, x + inner)
                    } else {
                        (titles_end + 8.0, middle, x + line)
                    };
                    let place = Rect::from_min_size(
                        pos2(left, line_middle - laid.height() / 2.0),
                        vec2((end - left).min(laid.width()).max(1.0), laid.height()),
                    );
                    let said = ui.interact(place, cell.with("dashboard-panel-figure"), Sense::hover());
                    said.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, given.said()));
                    laid.paint(ui, &t, given, left, line_middle, end);
                }
                let arranged = ui.data(|d| d.get_temp::<super::arrange::ArrangeMark>(cell)).is_some();
                let own = super::panel_menu::has_head_tools(ui, cell);
                let mut drawn_tools = 0.0;
                if self.actions.is_some() || arranged || own || stale.is_some() {
                    let end = egui::Rect::from_min_max(
                        pos2(head.left() + 12.0, head.top()),
                        pos2(head.right() - 12.0, head.top() + band - 1.0),
                    );
                    let mut tools = ui.new_child(
                        UiBuilder::new()
                            .id_salt("dashboard-panel-actions")
                            .max_rect(end)
                            .layout(egui::Layout::right_to_left(egui::Align::Center)),
                    );
                    tools.spacing_mut().item_spacing.x = 8.0;
                    // an arrangement's tools at the very end, then the panel's own actions
                    if arranged || own {
                        tools.scope(|ui| super::panel_tools(ui, cell));
                    }
                    if let Some(actions) = self.actions {
                        actions(&mut tools);
                    }
                    // the stale mark before the actions, cut short to leave the title its room
                    if let Some(said) = &stale {
                        let max = tools.available_width().min(inner / 2.0).max(40.0);
                        let mark = super::panel_state::StaleMark::lay(&tools, &t, said, max);
                        let (place, _) = tools.allocate_exact_size(mark.size(), Sense::hover());
                        let painter = tools.painter().clone();
                        mark.paint(&tools, &painter, cell, place.left_center(), t.color("warning-ink"));
                    }
                    drawn_tools = tools.min_rect().width();
                }
                if (drawn_tools - tools_width).abs() > 0.5 {
                    ui.data_mut(|d| d.insert_temp(tools_key, drawn_tools));
                    ui.ctx().request_discard("a dashboard panel's tools changed width");
                }
                let footer = self.footer.as_ref().map(|f| {
                    WidgetText::from(TextRole::Help.rich(&t, f)).into_galley(
                        ui,
                        Some(TextWrapMode::Truncate),
                        inner.max(1.0),
                        TextRole::Help.font(&t),
                    )
                });
                let footer_height = footer.as_ref().map_or(0.0, |f| f.size().y + 12.0);
                let failed = self.failure.is_some();
                let margin = if self.flush || (self.empty && !failed) { 0 } else { 16 };
                let long = super::panel_state::long_wait(ui, cell, self.loading);
                let (failure, technical, retry, empty, words) = (
                    &self.failure,
                    self.technical.as_deref(),
                    self.retry,
                    self.empty,
                    &self.words,
                );
                // the room the body may grow into: the row's height past the panel's own
                // the panel's own height last frame, kept apart from what the grid clears each frame
                let natural = ui.data(|d| d.get_temp::<f32>(cell.with("natural"))).unwrap_or(0.0);
                let room = if natural > 0.0 {
                    (stretch - natural).max(0.0)
                } else {
                    0.0
                };
                let framed = egui::Frame::new()
                    .inner_margin(egui::Margin::same(margin))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        // still reading after 300 ms: the content at half strength
                        if long {
                            ui.multiply_opacity(0.5);
                        }
                        ui.data_mut(|d| d.insert_temp(ui.scope_id(), BodyRoom { room, took: 0.0 }));
                        let out = super::panel_menu::body_or_away(ui, cell, |ui| {
                            content(ui, cell, failure, technical, retry, empty, words, body)
                        });
                        let took = ui
                            .data(|d| d.get_temp::<BodyRoom>(ui.scope_id()))
                            .map_or(0.0, |r| r.took);
                        (out, took)
                    });
                let (out, took) = framed.inner;
                if long {
                    // the bar over the body, which takes no presses while it reads
                    let veil = framed.response.rect;
                    let _ = ui.interact(veil, cell.with("loading-veil"), Sense::click_and_drag());
                    super::panel_state::loading_bar(ui, cell, veil, &self.words.loading);
                }
                // the body grows so the footer sits at the foot of a stretched panel; what the body
                // took of the room is not the panel's own height
                let used = ui.min_rect().height() + footer_height + 2.0 - took;
                ui.data_mut(|d| {
                    d.insert_temp(cell, CellNatural(used));
                    d.insert_temp(cell.with("natural"), used);
                });
                if stretch > used {
                    ui.add_space(stretch - used);
                }
                if let Some(footer) = footer {
                    let (foot, _) = ui.allocate_exact_size(vec2(width - 2.0, footer_height), Sense::hover());
                    ui.painter().hline(foot.x_range(), foot.top() + 0.5, rule);
                    ui.painter()
                        .galley(pos2(foot.left() + 12.0, foot.top() + 6.0), footer, ink);
                }
                out
            })
            .inner
    }
}

/// A panel's body as its state says: a failure in its place (a problem with the raw message folded
/// away and Retry), `words.empty` centered in its place, or the app's own content. In a state's
/// place the content is still run, unseen and untouchable, for what it answers.
#[allow(clippy::too_many_arguments)]
fn content<R>(
    ui: &mut Ui,
    cell: Id,
    failure: &Option<Option<String>>,
    technical: Option<&str>,
    retry: Option<&mut bool>,
    empty: bool,
    words: &super::PanelStateWords,
    body: impl FnOnce(&mut Ui) -> R,
) -> R {
    let t = tokens(ui.ctx());
    if let Some(error) = failure {
        panel_failure(ui, cell, error.as_deref(), technical, retry, words);
        return unseen(ui, body);
    }
    if empty {
        // 16 across and 32 down, centered
        let width = ui.available_width();
        let galley = WidgetText::from(TextRole::Body.rich(&t, &words.empty)).into_galley(
            ui,
            Some(TextWrapMode::Wrap),
            (width - 32.0).max(1.0),
            TextRole::Body.font(&t),
        );
        let (rect, response) = ui.allocate_exact_size(vec2(width, galley.size().y + 64.0), Sense::hover());
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &words.empty));
        let at = pos2(rect.center().x - galley.size().x / 2.0, rect.top() + 32.0);
        ui.painter().galley(at, galley, t.color("muted-foreground"));
        return unseen(ui, body);
    }
    body(ui)
}

/// A failed panel's body, as the web's `PanelFailure`: a problem saying `error` (else
/// `words.failed`), the raw message folded away under its technical details, and Retry, an outline
/// small button with a turning arrow that sets `retry` when pressed. For a frame of its own, such
/// as a chart's, as `DashboardPanel` draws it in its body's place.
pub fn panel_failure(
    ui: &mut Ui,
    id: Id,
    error: Option<&str>,
    technical: Option<&str>,
    retry: Option<&mut bool>,
    words: &super::PanelStateWords,
) {
    let title = error.map_or_else(|| words.failed.clone(), str::to_owned);
    let mut problem = super::Problem::new(id.with("failure"), title);
    if let Some(technical) = technical {
        problem = problem.technical(technical);
    }
    match retry {
        Some(retry) => {
            let label = words.retry.clone();
            problem.show_with(
                ui,
                Some(&mut |ui: &mut Ui| {
                    let button = crate::Button::new(label.clone())
                        .variant(crate::ButtonVariant::Outline)
                        .size(crate::ButtonSize::Sm)
                        .icon(crate::Icon::RotateCw);
                    if ui.add(button).clicked() {
                        *retry = true;
                    }
                }),
            );
        }
        None => {
            problem.show(ui);
        }
    }
}

/// Runs `body` in a child no one sees or touches, as an away panel's body is run.
fn unseen<R>(ui: &mut Ui, body: impl FnOnce(&mut Ui) -> R) -> R {
    let mut hidden = ui.new_child(UiBuilder::new().id_salt("state-body").invisible());
    body(&mut hidden)
}
