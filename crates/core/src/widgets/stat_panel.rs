//! One reading as a dashboard tile, after sokkel-ui's `StatPanel`, and the threshold scale its
//! color comes from (`dashboard/thresholds`).

use egui::{Color32, Mesh, Sense, Shape, Stroke, TextWrapMode, Ui, WidgetText, pos2, vec2};

use super::dashboard::{cell_height, report_natural_height};
use super::{DropdownMenu, MenuItem};
use crate::{Catalog, ChangeDirection, Icon, TextRole, icons, tokens};

/// One step of a threshold scale, as sokkel-ui's `Threshold`: from `value` up, a reading takes the
/// color token `color`. The first step's `value` is ignored, so it covers everything below the second.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Threshold {
    pub value: Option<f64>,
    pub color: &'static str,
}

impl Threshold {
    /// The first step: everything below the next.
    pub const fn base(color: &'static str) -> Self {
        Self { value: None, color }
    }

    pub const fn from(value: f64, color: &'static str) -> Self {
        Self {
            value: Some(value),
            color,
        }
    }
}

/// The token a reading takes on a threshold scale, as sokkel-ui's `thresholdColor`.
pub fn threshold_color(value: Option<f64>, thresholds: &[Threshold]) -> Option<&'static str> {
    let first = thresholds.first()?;
    let Some(value) = value.filter(|v| v.is_finite()) else {
        return Some(first.color);
    };
    let mut color = first.color;
    for step in &thresholds[1..] {
        if step.value.is_some_and(|at| value >= at) {
            color = step.color;
        }
    }
    Some(color)
}

/// A number written for a reader, as sokkel-ui's `formatValue`: `decimals` places (none from 100
/// up or for a whole number when not given), thousands grouped with commas.
pub fn format_value(value: f64, decimals: Option<usize>) -> String {
    let places = decimals.unwrap_or(if value.abs() >= 100.0 || value.fract() == 0.0 {
        0
    } else {
        1
    });
    let written = format!("{:.*}", places, value.abs());
    let (whole, fraction) = written
        .split_once('.')
        .map_or((written.as_str(), None), |(w, f)| (w, Some(f)));
    let mut grouped = String::new();
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(c);
    }
    let sign = if value < 0.0 && written.chars().any(|c| c.is_ascii_digit() && c != '0') {
        "-"
    } else {
        ""
    };
    match fraction {
        Some(f) => format!("{sign}{grouped}.{f}"),
        None => format!("{sign}{grouped}"),
    }
}

/// A figure written short, as `Intl.NumberFormat`'s compact notation writes it with one decimal at
/// most: `999`, `1.2K`, `30K`, `577.2K`, `12.3K`, `1.3M`.
pub fn format_compact(value: f64) -> String {
    let size = value.abs();
    let sign = if value < 0.0 { "-" } else { "" };
    let steps = [(1e12, "T"), (1e9, "B"), (1e6, "M"), (1e3, "K")];
    let short = |v: f64| {
        let rounded = (v * 10.0).round() / 10.0;
        if rounded.fract() == 0.0 {
            format!("{}", rounded as i64)
        } else {
            format!("{rounded:.1}")
        }
    };
    for (index, (scale, suffix)) in steps.iter().enumerate() {
        if size >= *scale {
            let figure = (size / scale * 10.0).round() / 10.0;
            // 999.95K rounds to 1000K, which reads as the next step up
            if figure >= 1000.0 && index > 0 {
                let (up, word) = steps[index - 1];
                return format!("{sign}{}{word}", short(size / up));
            }
            return format!("{sign}{}{suffix}", short(size / scale));
        }
    }
    // 999.95 rounds to 1000, which compact notation writes as the next step up
    if (1000.0 - 0.05..1000.0).contains(&size) {
        return format!("{sign}1K");
    }
    format!("{sign}{}", short(size))
}

/// The words a stat tile says.
#[derive(Clone, Debug)]
pub struct StatWords {
    pub no_data: String,
    /// What the info mark is called for a screen reader.
    pub info: String,
    /// Said in the value's place when the read failed and the app gives no words of its own.
    pub failed: String,
    /// The failure's button.
    pub retry: String,
    /// Said under the value when it is stale and the app gives no time of its own.
    pub stale: String,
    /// The loading bar's name for a screen reader.
    pub loading: String,
    /// The label of the button that opens the tile's menu.
    pub menu: String,
    /// Written before the target's value under the meter.
    pub target: String,
}

impl Default for StatWords {
    fn default() -> Self {
        let panel = super::PanelStateWords::default();
        Self {
            no_data: "No data".into(),
            info: "About this panel".into(),
            failed: panel.failed,
            retry: panel.retry,
            stale: panel.stale,
            loading: panel.loading,
            menu: "Panel actions".into(),
            target: "Target".into(),
        }
    }
}

impl StatWords {
    /// The words from the catalog installed on `ctx` (`statPanel.*`, and `panelState.*` for the
    /// states it shares with the dashboard panel), English where it lacks one.
    pub fn from_catalog(ctx: &egui::Context) -> Self {
        let catalog = Catalog::of(ctx);
        let english = Self::default();
        Self {
            no_data: catalog.word("statPanel.noData", &english.no_data),
            info: catalog.word("statPanel.info", &english.info),
            failed: catalog.word("panelState.failed", &english.failed),
            retry: catalog.word("panelState.retry", &english.retry),
            stale: catalog.word("panelState.stale", &english.stale),
            loading: catalog.word("statPanel.loading", &english.loading),
            menu: catalog.word("statPanel.menu", &english.menu),
            target: catalog.word("statPanel.target", &english.target),
        }
    }
}

/// One reading as a dashboard tile, as sokkel-ui's `StatPanel`: a small title, the value written
/// large, a trend drawn faintly behind it and a change against an earlier period. `thresholds`
/// pick the reading's color, which inks the value and its trend; `color` does when it has none. A
/// `None` value says there is no data, in neutral ink and without its trend. In a dashboard grid it
/// stretches to its row, and an arrangement's tools sit at the end of its head.
/// Where a stat tile shows its threshold color, as sokkel-ui's `colorMode`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StatColorMode {
    /// The value and its trend in the color.
    #[default]
    Value,
    /// The whole tile filled with it, its words in `on-fill`.
    Background,
    /// No color: the value in the card's ink.
    None,
}

pub struct StatPanel<'a> {
    color_mode: StatColorMode,
    title: String,
    value: Option<f64>,
    unit: Option<String>,
    decimals: Option<usize>,
    thresholds: &'a [Threshold],
    color: Option<&'static str>,
    sparkline: &'a [f64],
    delta: Option<String>,
    direction: Option<ChangeDirection>,
    compared: Option<String>,
    good: Option<bool>,
    format: Option<&'a dyn Fn(f64) -> String>,
    target: Option<(f64, Option<(f64, f64)>)>,
    info: Option<String>,
    note: Option<String>,
    words: Option<StatWords>,
    href: Option<String>,
    selected: Option<&'a mut bool>,
    menu: Option<(&'a [MenuItem], &'a mut Option<usize>)>,
    loading: bool,
    failure: Option<Option<String>>,
    retry: Option<&'a mut bool>,
    stale: Option<Option<String>>,
}

impl<'a> StatPanel<'a> {
    pub fn new(title: impl Into<String>, value: Option<f64>) -> Self {
        Self {
            color_mode: StatColorMode::Value,
            title: title.into(),
            value,
            unit: None,
            decimals: None,
            thresholds: &[],
            color: None,
            sparkline: &[],
            delta: None,
            direction: None,
            compared: None,
            good: None,
            format: None,
            target: None,
            info: None,
            note: None,
            words: None,
            href: None,
            selected: None,
            menu: None,
            loading: false,
            failure: None,
            retry: None,
            stale: None,
        }
    }

    /// Still reading: once that has lasted 300 ms the value dims to half under a sliding bar, as
    /// the dashboard panel's.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// The read failed: `words.failed` in the value's place, in the critical ink.
    pub fn failed(mut self, failed: bool) -> Self {
        self.failure = failed.then_some(None);
        self
    }

    /// The read failed, said in the app's words in the value's place.
    pub fn error(mut self, error: impl Into<String>) -> Self {
        self.failure = Some(Some(error.into()));
        self
    }

    /// A failure's Retry, a small quiet button with a turning arrow under its words, sets `retry`
    /// when pressed.
    pub fn retry(mut self, retry: &'a mut bool) -> Self {
        self.retry = Some(retry);
        self
    }

    /// The value kept from an earlier read: a clock and `words.stale` under it, in the warning ink.
    pub fn stale(mut self, stale: bool) -> Self {
        self.stale = stale.then_some(None);
        self
    }

    /// The value kept from an earlier read, since when (`Updated 12 min ago`), under it.
    pub fn stale_since(mut self, since: impl Into<String>) -> Self {
        self.stale = Some(Some(since.into()));
        self
    }

    /// Where the threshold color shows: the value (the default), the whole tile, or nowhere.
    pub fn color_mode(mut self, mode: StatColorMode) -> Self {
        self.color_mode = mode;
        self
    }

    /// Written after the value: `%`, `ms`, `/min`.
    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        let unit = unit.into();
        self.unit = (!unit.is_empty()).then_some(unit);
        self
    }

    pub fn decimals(mut self, decimals: usize) -> Self {
        self.decimals = Some(decimals);
        self
    }

    pub fn thresholds(mut self, thresholds: &'a [Threshold]) -> Self {
        self.thresholds = thresholds;
        self
    }

    /// A fixed color token, when the tile has no thresholds.
    pub fn color(mut self, color: &'static str) -> Self {
        self.color = Some(color);
        self
    }

    /// The values behind the reading, drawn as a faint area.
    pub fn sparkline(mut self, values: &'a [f64]) -> Self {
        self.sparkline = values;
        self
    }

    /// The change written for a reader: `+12%`, `-0.4s`, or as a locale writes it (`\u{2212}12 %`).
    /// Its arrow goes as [`StatPanel::direction`] says, else down for a leading minus (`-` or
    /// `\u{2212}`) and up otherwise.
    pub fn delta(mut self, delta: impl Into<String>) -> Self {
        self.delta = Some(delta.into());
        self
    }

    /// Which way the change goes, for its arrow, where the written change does not say, such as
    /// `(3)` or a sign after the figure; [`ChangeDirection::Flat`] draws an arrow across.
    pub fn direction(mut self, direction: ChangeDirection) -> Self {
        self.direction = Some(direction);
        self
    }

    /// What the change is against (`vs yesterday`), said after it at the lighter weight and cut
    /// short where the room ends.
    pub fn compared(mut self, compared: impl Into<String>) -> Self {
        self.compared = Some(compared.into());
        self
    }

    /// Whether the change is an improvement; neutral when not given.
    pub fn good(mut self, good: Option<bool>) -> Self {
        self.good = good;
        self
    }

    /// Writes the value; `decimals` and grouped thousands when not given.
    pub fn format(mut self, format: &'a dyn Fn(f64) -> String) -> Self {
        self.format = Some(format);
        self
    }

    /// The value the reading aims for, drawn as a meter under it with the target written out, as
    /// the web's `target`; the meter runs from 0 to the larger of the two unless `range` is given.
    pub fn target(mut self, target: f64, range: Option<(f64, f64)>) -> Self {
        self.target = Some((target, range));
        self
    }

    /// What the tile counts, said in a tooltip on the Info mark in its head.
    pub fn info(mut self, info: impl Into<String>) -> Self {
        self.info = Some(info.into());
        self
    }

    /// A line under the value, muted: `MRR times twelve`, `3 invoices`.
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// The tile's words over the catalog's (`statPanel.*`).
    pub fn words(mut self, words: StatWords) -> Self {
        self.words = Some(words);
        self
    }

    /// Where the tile goes, such as the records its figure counts: the whole tile is one link,
    /// named by its title and value, its info and menu still their own; a press opens the address.
    pub fn href(mut self, href: impl Into<String>) -> Self {
        self.href = Some(href.into());
        self
    }

    /// The whole tile one button in place of a link, as the web's `onSelect`: a press (or Enter or
    /// Space on it) sets `selected`.
    pub fn selected(mut self, selected: &'a mut bool) -> Self {
        self.selected = Some(selected);
        self
    }

    /// The tile menu's `items` behind a button at the end of its head (an ellipsis, named
    /// `words.menu`), as the web's `menu`; the item pressed is put in `chosen`.
    pub fn menu(mut self, items: &'a [MenuItem], chosen: &'a mut Option<usize>) -> Self {
        self.menu = Some((items, chosen));
        self
    }

    pub fn show(self, ui: &mut Ui) {
        let t = tokens(ui.ctx());
        let cell = ui.scope_id();
        let width = ui.available_width();
        let words = self.words.clone().unwrap_or_else(|| StatWords::from_catalog(ui.ctx()));
        let interactive = self.href.is_some() || self.selected.is_some();
        // taller with a target's meter, as the web's `min-h-36`
        let natural = if self.target.is_some() && self.value.is_some() {
            144.0
        } else {
            112.0
        };
        // the head's pieces, laid out before the tile is sized: a change that does not fit beside
        // the title whole takes a line of its own under it, and the tile grows by that line
        let tools_key = cell.with("stat-panel-tools-width");
        let tools_width: f32 = ui.data(|d| d.get_temp(tools_key)).unwrap_or(0.0);
        let head_width = width - 20.0;
        let mut room = head_width - if tools_width > 1.0 { tools_width + 4.0 } else { 0.0 };
        if self.info.is_some() {
            room -= 24.0;
        }
        if self.menu.is_some() {
            room -= 24.0;
        }
        let medium = t.weight(crate::Weight::Medium);
        let lay = |ui: &Ui, text: &str, weight: Option<f32>, wrap: TextWrapMode, max: f32| {
            let mut rich = TextRole::Help.rich(&t, text);
            if let Some(weight) = weight {
                rich = rich.variation("wght", weight);
            }
            WidgetText::from(rich).into_galley(ui, Some(wrap), max, TextRole::Help.font(&t))
        };
        let change = match (&self.delta, self.value) {
            (Some(delta), Some(_)) => {
                let written = lay(ui, delta, Some(medium), TextWrapMode::Extend, f32::INFINITY);
                let compared = self
                    .compared
                    .as_ref()
                    .map(|c| lay(ui, c, None, TextWrapMode::Extend, f32::INFINITY));
                Some((delta, written, compared))
            }
            _ => None,
        };
        // the arrow 14, 2, the change, and what it is against 4 after it
        let change_width = change.as_ref().map_or(0.0, |(_, written, compared)| {
            16.0 + written.size().x + compared.as_ref().map_or(0.0, |c| 4.0 + c.size().x)
        });
        let title_whole = lay(ui, &self.title, Some(medium), TextWrapMode::Extend, f32::INFINITY);
        // half a point of give, as the fit of rows allows, for widths egui measures in fractions
        let under = change.is_some() && title_whole.size().x + 4.0 + change_width > room + 0.5;
        // the title on at most two lines, the second cut short, as the web's `line-clamp-2`
        let title = if under || change.is_none() {
            let mut job = egui::text::LayoutJob::default();
            TextRole::Help
                .rich(&t, &self.title)
                .variation("wght", medium)
                .append_to(&mut job, ui.style(), egui::FontSelection::Default, egui::Align::Center);
            job.wrap.max_width = room.max(1.0);
            // lines break between words, as the web's do: a word wider than the room keeps the
            // title on one line, cut short, rather than breaking inside it
            let whole_words = self.title.split_whitespace().all(|word| {
                lay(ui, word, Some(medium), TextWrapMode::Extend, f32::INFINITY)
                    .size()
                    .x
                    <= room + 0.5
            });
            job.wrap.max_rows = if whole_words { 2 } else { 1 };
            ui.fonts_mut(|f| f.layout_job(job))
        } else {
            title_whole
        };
        let clamped = title.elided;
        // the title centered on the head's first 24, or from its top where it takes two lines
        let title_offset = ((24.0 - title.size().y) / 2.0).max(0.0);
        let title_height = title.size().y;
        // the change's own line, 2 under the title's
        let change_height = change.as_ref().map_or(0.0, |(_, written, _)| written.size().y);
        let head_foot = title_offset + title_height + if under { 2.0 + change_height } else { 0.0 };
        let grown = (head_foot - 24.0).max(0.0);
        let natural = natural + grown;
        let height = cell_height(ui).unwrap_or(0.0).max(natural);
        report_natural_height(ui, cell, natural);
        // a tile with an address or a press is one control, its cover, under the head's tools
        let sense = if interactive { Sense::click() } else { Sense::hover() };
        let (rect, cover) = ui.allocate_exact_size(vec2(width, height), sense);
        let hot = interactive && cover.hovered();
        let radius = t.radius("surface");
        let tone = self
            .value
            .and_then(|v| threshold_color(Some(v), self.thresholds).or(self.color));
        let filled = self.color_mode == StatColorMode::Background && tone.is_some();
        let ink = match self.color_mode {
            StatColorMode::Value => tone.map(|k| t.color(k)),
            StatColorMode::Background if filled => Some(t.color("on-fill")),
            _ => None,
        };
        let muted = if filled {
            t.color("on-fill").gamma_multiply(0.9)
        } else {
            t.color("muted-foreground")
        };
        let painter = ui.painter().clone();
        let state = if hot { "hover" } else { "rest" };
        match tone.filter(|_| filled) {
            Some(tone) => fill_toward(&painter, &t, rect, radius, tone),
            None => {
                let ground = super::ground(&t, &format!("stat-panel.base.{state}.tile"), "card");
                painter.rect_filled(rect, radius, ground);
            }
        }
        // the trend behind the value across the foot: 45% of the tile, a quarter with a target
        if self.value.is_some() && self.sparkline.len() >= 2 {
            let color = ink.unwrap_or(muted);
            let share = if self.target.is_some() { 0.25 } else { 0.45 };
            let area = egui::Rect::from_min_max(pos2(rect.left(), rect.bottom() - rect.height() * share), rect.max);
            spark_area(&painter.with_clip_rect(rect.shrink(1.0)), area, self.sparkline, color);
        }
        if !filled {
            painter.rect_stroke(
                rect,
                radius,
                Stroke::new(
                    1.0,
                    super::edge(&t, &format!("stat-panel.base.{state}.tile"), "border-strong"),
                ),
                egui::StrokeKind::Inside,
            );
        }
        // the head: the title muted, the change at its end or under it, then an arrangement's tools
        let head = egui::Rect::from_min_size(rect.min + vec2(10.0, 4.0), vec2(head_width, 24.0));
        let mut tools = ui.new_child(
            egui::UiBuilder::new()
                .id_salt("stat-panel-tools")
                .max_rect(head)
                .layout(egui::Layout::right_to_left(egui::Align::Center)),
        );
        super::panel_tools(&mut tools, cell);
        let drawn_tools = tools.min_rect().width();
        if (drawn_tools - tools_width).abs() > 0.5 {
            ui.data_mut(|d| d.insert_temp(tools_key, drawn_tools));
            ui.ctx().request_discard("a stat panel's tools changed width");
        }
        let mut end = head.right() - if drawn_tools > 1.0 { drawn_tools + 4.0 } else { 0.0 };
        if let Some((items, chosen)) = self.menu {
            let place = egui::Rect::from_center_size(pos2(end - 10.0, head.center().y), vec2(20.0, 20.0));
            let button = super::finger_hit(ui, place, cell.with("stat-panel-menu"), Sense::click());
            button.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &words.menu));
            let popup = button.id.with("menu");
            if button.has_focus() && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown)) {
                egui::Popup::open_id(ui.ctx(), popup);
            }
            let open = egui::Popup::is_id_open(ui.ctx(), popup);
            let ink = match (button.hovered() || open, filled) {
                (true, true) => t.color("on-fill"),
                (true, false) => super::ink(&t, "stat-panel.base.hover.tool", "foreground"),
                (false, _) => muted,
            };
            icons::paint(&painter, place.center(), Icon::Ellipsis, 14.0, ink);
            super::focus_ring(&painter, &t, place, t.radius("md"), &button);
            let button = if open {
                button
            } else {
                super::tooltip(button, &words.menu)
            };
            if let Some(index) = DropdownMenu::new(items).end(true).width(176.0).show(&button) {
                *chosen = Some(index);
            }
            end -= 24.0;
        }
        if let Some(info) = &self.info {
            super::info_tip(ui, pos2(end - 10.0, head.center().y), info, &words.info);
            end -= 24.0;
        }
        let title_top = head.top() + title_offset;
        let title_bottom = title_top + title.size().y;
        let title_rect = egui::Rect::from_min_size(pos2(head.left(), title_top), title.size());
        painter.galley(title_rect.min, title, muted);
        // a title cut short gives its whole text on hover
        if clamped {
            let hit = ui.interact(title_rect, cell.with("stat-panel-title"), Sense::hover());
            super::tooltip(hit, &self.title);
        }
        if let Some((delta, written, compared)) = change {
            let color = match self.good {
                _ if filled => muted,
                None => muted,
                Some(true) => super::ink(&t, "stat-panel.base.good.delta", "good-ink"),
                Some(false) => super::ink(&t, "stat-panel.base.bad.delta", "critical-ink"),
            };
            let (x, middle) = if under {
                (head.left(), title_bottom + 2.0 + change_height / 2.0)
            } else {
                (end - change_width, head.center().y)
            };
            let arrow = self.direction.unwrap_or_else(|| ChangeDirection::of(delta)).icon();
            icons::paint(&painter, pos2(x + 7.0, middle), arrow, 14.0, color);
            let written_x = x + 16.0;
            let written_width = written.size().x;
            painter.galley(pos2(written_x, middle - written.size().y / 2.0), written, color);
            if let Some(compared) = compared {
                let at = written_x + written_width + 4.0;
                // cut short where the room ends
                let compared = match &self.compared {
                    Some(text) if at + compared.size().x > end => {
                        lay(ui, text, None, TextWrapMode::Truncate, (end - at).max(1.0))
                    }
                    _ => compared,
                };
                painter.galley(pos2(at, middle - compared.size().y / 2.0), compared, color);
            }
        }
        let head = head.with_max_y(head.bottom() + grown);
        // the cover: named by the title and the value, it follows its address or answers its press
        if interactive {
            let written = match self.value {
                None => words.no_data.clone(),
                Some(value) => match self.format {
                    Some(format) => format(value),
                    None => format_value(value, self.decimals),
                },
            };
            let name = format!("{}: {written}", self.title);
            let role = if self.href.is_some() {
                egui::Role::Link
            } else {
                egui::Role::Button
            };
            cover.widget_info(|| egui::WidgetInfo::labeled(role, true, &name));
            if hot {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if cover.clicked() {
                if let Some(href) = &self.href {
                    ui.ctx().open_url(egui::OpenUrl::same_tab(href));
                }
                if let Some(selected) = self.selected {
                    *selected = true;
                }
            }
            super::focus_ring_inset(&painter, &t, rect, radius, &cover);
        }
        // still reading after 300 ms: what is under the head at half strength, the bar over it
        let long = super::panel_state::long_wait(ui, cell, self.loading);
        let painter = if long {
            let mut dim = painter.clone();
            dim.multiply_opacity(0.5);
            dim
        } else {
            painter
        };
        if long {
            let under = egui::Rect::from_min_max(pos2(rect.left(), head.bottom()), rect.max);
            super::panel_state::loading_bar(ui, cell, under, &words.loading);
        }
        // a failed read in the value's place: what failed, then Retry
        if let Some(error) = &self.failure {
            let area = egui::Rect::from_min_max(
                pos2(rect.left() + 10.0, head.bottom()),
                pos2(rect.right() - 10.0, rect.bottom() - 12.0),
            );
            let said = error.clone().unwrap_or_else(|| words.failed.clone());
            let ink = if filled {
                t.color("on-fill").gamma_multiply(0.9)
            } else {
                t.color("critical-ink")
            };
            // each line centered, as the web's `text-center`
            let mut job = egui::text::LayoutJob::default();
            TextRole::Help.rich(&t, &said).append_to(
                &mut job,
                ui.style(),
                egui::FontSelection::Default,
                egui::Align::Center,
            );
            job.wrap.max_width = area.width().max(1.0);
            job.halign = egui::Align::Center;
            let lines = ui.fonts_mut(|f| f.layout_job(job));
            let label = self.retry.as_ref().map(|_| {
                WidgetText::from(TextRole::Help.rich(&t, &words.retry)).into_galley(
                    ui,
                    Some(TextWrapMode::Extend),
                    f32::INFINITY,
                    TextRole::Help.font(&t),
                )
            });
            let total = lines.size().y + label.as_ref().map_or(0.0, |_| 6.0 + 20.0);
            let top = area.center().y - total / 2.0;
            let words_height = lines.size().y;
            painter.galley(pos2(area.center().x, top), lines, ink);
            if let (Some(retry), Some(label)) = (self.retry, label) {
                // the head's tool, as wide as its words: a 12 arrow, 4, the words, 6 in each side
                let size = vec2(6.0 + 12.0 + 4.0 + label.size().x + 6.0, 20.0);
                let place =
                    egui::Rect::from_min_size(pos2(area.center().x - size.x / 2.0, top + words_height + 6.0), size);
                let pressed = ui.interact(place, cell.with("stat-retry"), Sense::click());
                pressed.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &words.retry));
                let ink = if pressed.hovered() {
                    painter.rect_filled(place, t.radius("md"), t.color("hover"));
                    t.color("foreground")
                } else {
                    muted
                };
                icons::paint(
                    &painter,
                    pos2(place.left() + 12.0, place.center().y),
                    Icon::RotateCw,
                    12.0,
                    ink,
                );
                painter.galley(
                    pos2(place.left() + 22.0, place.center().y - label.size().y / 2.0),
                    label,
                    ink,
                );
                super::focus_ring(&painter, &t, place, t.radius("md"), &pressed);
                if pressed.clicked() {
                    *retry = true;
                }
            }
            return;
        }
        // the value kept from an earlier read: a clock and since when under it
        let stale = self.stale.as_ref().map(|since| {
            let said = since.clone().unwrap_or_else(|| words.stale.clone());
            super::panel_state::StaleMark::lay(ui, &t, &said, rect.width() - 20.0)
        });
        let stale_height = stale.as_ref().map_or(0.0, |m| m.size().y);
        // the value, centered in what is left, 28 over the foot
        let body = egui::Rect::from_min_max(
            pos2(rect.left() + 10.0, head.bottom()),
            pos2(rect.right() - 10.0, rect.bottom() - 28.0),
        );
        match self.value {
            None => {
                let galley = WidgetText::from(TextRole::DetailTitle.rich(&t, &words.no_data)).into_galley(
                    ui,
                    Some(TextWrapMode::Truncate),
                    body.width(),
                    TextRole::DetailTitle.font(&t),
                );
                let top = body.center().y - (galley.size().y + stale_height) / 2.0;
                let galley_height = galley.size().y;
                painter.galley(pos2(body.center().x - galley.size().x / 2.0, top), galley, muted);
                if let Some(mark) = stale {
                    let at = pos2(
                        body.center().x - mark.size().x / 2.0,
                        top + galley_height + stale_height / 2.0,
                    );
                    mark.paint(ui, &painter, cell, at, t.color("warning-ink"));
                }
            }
            Some(value) => {
                let written = match self.format {
                    Some(format) => format(value),
                    None => format_value(value, self.decimals),
                };
                let figure = WidgetText::from(TextRole::Statistic.rich(&t, written)).into_galley(
                    ui,
                    Some(TextWrapMode::Extend),
                    f32::INFINITY,
                    TextRole::Statistic.font(&t),
                );
                let unit = self.unit.as_ref().map(|u| {
                    WidgetText::from(
                        TextRole::Body
                            .rich(&t, u)
                            .variation("wght", t.weight(crate::Weight::Medium)),
                    )
                    .into_galley(
                        ui,
                        Some(TextWrapMode::Extend),
                        f32::INFINITY,
                        TextRole::Body.font(&t),
                    )
                });
                let note = self.note.as_ref().map(|n| {
                    WidgetText::from(TextRole::Help.rich(&t, n)).into_galley(
                        ui,
                        Some(TextWrapMode::Truncate),
                        body.width(),
                        TextRole::Help.font(&t),
                    )
                });
                let note_height = note.as_ref().map_or(0.0, |n| n.size().y);
                // the meter: 8 down, a 6 tall track, 4, the target's line, 12 under it
                let target_line = self.target.map(|(target, _)| {
                    let written = match self.format {
                        Some(format) => format(target),
                        None => format_value(target, self.decimals),
                    };
                    let written = format!("{written}{}", self.unit.clone().unwrap_or_default());
                    (
                        WidgetText::from(TextRole::Help.rich(&t, &words.target)).into_galley(
                            ui,
                            Some(TextWrapMode::Extend),
                            f32::INFINITY,
                            TextRole::Help.font(&t),
                        ),
                        WidgetText::from(egui::RichText::new(written).font(crate::mono_font(
                            ui.ctx(),
                            crate::mono_small_size(&t, TextRole::Help.font(&t).size),
                            400.0,
                        )))
                        .into_galley(
                            ui,
                            Some(TextWrapMode::Extend),
                            f32::INFINITY,
                            TextRole::Help.font(&t),
                        ),
                    )
                });
                let meter_height = target_line
                    .as_ref()
                    .map_or(0.0, |(label, _)| 8.0 + 6.0 + 4.0 + label.size().y + 12.0);
                let total = figure.size().x + unit.as_ref().map_or(0.0, |u| u.size().x + 4.0);
                let x = body.center().x - total / 2.0;
                // the value, the note and the meter under it centered together
                let top = body.center().y - (figure.size().y + stale_height + note_height + meter_height) / 2.0;
                if let Some(mark) = stale {
                    let at = pos2(
                        body.center().x - mark.size().x / 2.0,
                        top + figure.size().y + stale_height / 2.0,
                    );
                    mark.paint(ui, &painter, cell, at, t.color("warning-ink"));
                }
                if let Some(note) = note {
                    let at = pos2(
                        body.center().x - note.size().x / 2.0,
                        top + figure.size().y + stale_height,
                    );
                    painter.galley(at, note, muted);
                }
                if let (Some((target, range)), Some((label, figure_text))) = (self.target, target_line) {
                    let reading = ink.unwrap_or(muted);
                    let width = body.width().min(192.0);
                    let track_top = top + figure.size().y + stale_height + note_height + 8.0;
                    let track =
                        egui::Rect::from_min_size(pos2(body.center().x - width / 2.0, track_top), vec2(width, 6.0));
                    let (low, high) = range.unwrap_or((0.0, value.max(target)));
                    let at = |v: f64| (((v - low) / (high - low).max(f64::MIN_POSITIVE)).clamp(0.0, 1.0)) as f32;
                    let corner = t.radius("mini");
                    let track_ground = if filled {
                        super::ground(&t, "stat-panel.base.filled.track", "on-fill")
                    } else {
                        super::ground(&t, "stat-panel.base.rest.track", "muted")
                    };
                    painter.rect_filled(track, corner, track_ground);
                    let reach = egui::Rect::from_min_size(track.min, vec2(width * at(value), 6.0));
                    painter.rect_filled(reach, corner, reading);
                    let mark = track.left() + width * at(target);
                    let tick = egui::Rect::from_min_max(
                        pos2(mark - 1.0, track.top() - 4.0),
                        pos2(mark + 1.0, track.bottom() + 4.0),
                    );
                    let tick_ink = if filled {
                        super::ground(&t, "stat-panel.base.filled.tick", "on-fill")
                    } else {
                        super::ground(&t, "stat-panel.base.rest.tick", "foreground")
                    };
                    painter.rect_filled(tick, corner, tick_ink);
                    let line_top = track.bottom() + 4.0;
                    let both = label.size().x + 4.0 + figure_text.size().x;
                    let left = body.center().x - both / 2.0;
                    let label_width = label.size().x;
                    painter.galley(pos2(left, line_top), label, muted);
                    painter.galley(pos2(left + label_width + 4.0, line_top), figure_text, muted);
                }
                let base = top + figure.rows.first().map_or(0.0, |r| r.max_y());
                let figure_width = figure.size().x;
                painter.galley(pos2(x, top), figure, ink.unwrap_or(t.color("card-foreground")));
                if let Some(unit) = unit {
                    let unit_base = unit.rows.first().map_or(0.0, |r| r.max_y());
                    painter.galley(
                        pos2(x + figure_width + 4.0, base - unit_base),
                        unit,
                        ink.unwrap_or(muted),
                    );
                }
            }
        }
    }
}

/// A tile filled with its tone, as the web's background mode after the contrast round: a 135 degree
/// gradient from the tone's ink (the tone where it has none) to that ink mixed 80% with the
/// foreground by 70% of the way; in the dark scheme from the tone mixed 45% into the background to
/// 34%. Every mix is in oklab, as the web's `color-mix(in oklab, ...)`.
fn fill_toward(painter: &egui::Painter, t: &crate::Tokens, rect: egui::Rect, radius: egui::CornerRadius, tone: &str) {
    let mix = super::sound_visualizer::mix_oklab;
    let (from, to) = if t.dark {
        let ground = t.color("background");
        (mix(ground, t.color(tone), 0.45), mix(ground, t.color(tone), 0.34))
    } else {
        let ink = t.color_or(&format!("{tone}-ink"), t.color(tone));
        (ink, mix(t.color("foreground"), ink, 0.8))
    };
    // the rounded tile tessellated, each vertex colored by where it falls along the diagonal
    let mut mesh = Mesh::default();
    let mut tessellator = egui::epaint::Tessellator::new(
        painter.ctx().pixels_per_point(),
        egui::epaint::TessellationOptions::default(),
        [1, 1],
        Vec::new(),
    );
    tessellator.tessellate_shape(egui::Shape::rect_filled(rect, radius, Color32::WHITE), &mut mesh);
    let span = rect.width() + rect.height();
    for vertex in &mut mesh.vertices {
        let along = ((vertex.pos.x - rect.left()) + (vertex.pos.y - rect.top())) / span;
        let share = (along / 0.7).clamp(0.0, 1.0);
        let color = mix(from, to, share);
        let alpha = vertex.color.a();
        vertex.color = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha);
    }
    painter.add(Shape::mesh(mesh));
}

/// An area under a line of values, stretched to `area`: 32% of the color to 4%, the line at 70%.
fn spark_area(painter: &egui::Painter, area: egui::Rect, values: &[f64], color: Color32) {
    let (min, max) = values.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| {
        (lo.min(*v), hi.max(*v))
    });
    let span = if max - min == 0.0 { 1.0 } else { max - min };
    let last = (values.len() - 1) as f32;
    // the web's 40-high box: values from 36 down to 4
    let point = |i: usize, v: f64| {
        let y = 36.0 - ((v - min) / span) as f32 * 32.0;
        pos2(
            area.left() + i as f32 / last * area.width(),
            area.top() + y / 40.0 * area.height(),
        )
    };
    let mut mesh = Mesh::default();
    let top = color.gamma_multiply(0.32);
    let foot = color.gamma_multiply(0.04);
    let shade = |y: f32| {
        let at = ((y - area.top()) / area.height().max(1.0)).clamp(0.0, 1.0);
        top.lerp_to_gamma(foot, at)
    };
    for i in 0..values.len() - 1 {
        let (a, b) = (point(i, values[i]), point(i + 1, values[i + 1]));
        let base = mesh.vertices.len() as u32;
        mesh.colored_vertex(a, shade(a.y));
        mesh.colored_vertex(b, shade(b.y));
        mesh.colored_vertex(pos2(b.x, area.bottom()), foot);
        mesh.colored_vertex(pos2(a.x, area.bottom()), foot);
        mesh.add_triangle(base, base + 1, base + 2);
        mesh.add_triangle(base, base + 2, base + 3);
    }
    painter.add(Shape::mesh(mesh));
    let line: Vec<_> = values.iter().enumerate().map(|(i, v)| point(i, *v)).collect();
    painter.add(Shape::line(line, Stroke::new(1.25, color.gamma_multiply(0.7))));
}
