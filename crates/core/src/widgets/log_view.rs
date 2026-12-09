//! A log's lines, after sokkel-ui's `LogView`.

/// How loud a line is, as sokkel-ui's `LogLevel`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LogLevel {
    Debug,
    Info,
    Warning,
    Error,
}

impl LogLevel {
    /// Every level, in the order the log's level toggles stand.
    pub const ALL: [LogLevel; 4] = [Self::Debug, Self::Info, Self::Warning, Self::Error];

    /// The level as the log writes it.
    pub fn word(self) -> &'static str {
        match self {
            Self::Debug => "debug",
            Self::Info => "info",
            Self::Warning => "warning",
            Self::Error => "error",
        }
    }
}

/// One line of a log, as sokkel-ui's `LogLine`.
#[derive(Clone, Debug, PartialEq)]
pub struct LogLine {
    /// When it was written, already formatted: `14:02:11`.
    pub at: Option<String>,
    pub level: Option<LogLevel>,
    /// Where it came from: a step, a service, a logger.
    pub source: Option<String>,
    pub text: String,
    /// Extras after the text in muted ink, as `key=value` pairs.
    pub fields: Vec<(String, String)>,
}

impl LogLine {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            at: None,
            level: None,
            source: None,
            text: text.into(),
            fields: Vec::new(),
        }
    }
}

/// The words a log says.
#[derive(Clone, Debug)]
pub struct LogViewWords {
    /// Said while the log has no lines.
    pub empty: String,
    /// The button that scrolls back to the newest line once the reader has scrolled away from it.
    pub jump: String,
    /// The bar's button that empties the log (`logView.clear`).
    pub clear: String,
    /// The bar's toggle that folds repeated lines into one (`logView.collapse`).
    pub collapse: String,
    /// The bar's search field, its hint and its name (`logView.filter`).
    pub filter: String,
    /// Said while the log has lines but the levels and the filter leave none (`logView.noMatch`).
    pub no_match: String,
    /// What the level toggles are, as a group (`logView.levels`).
    pub levels: String,
    /// Each level's toggle, before its count: debug, info, warning and error (`logView.level`).
    pub level: [String; 4],
    /// A folded line's count, once and more often, `{}` the count (`logView.repeated`).
    pub repeated_one: String,
    pub repeated_other: String,
}

impl Default for LogViewWords {
    fn default() -> Self {
        Self {
            empty: "Nothing logged yet.".into(),
            jump: "Jump to newest".into(),
            clear: "Clear".into(),
            collapse: "Collapse".into(),
            filter: "Filter".into(),
            no_match: "No lines match.".into(),
            levels: "Levels".into(),
            level: ["Debug".into(), "Info".into(), "Warnings".into(), "Errors".into()],
            repeated_one: "{} time".into(),
            repeated_other: "{} times".into(),
        }
    }
}

/// A line as the log draws it, as the web's `ShownLogLine`: its place among all lines counted from
/// 0, and how many times it was written, with the repeats folded into it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShownLogLine {
    pub index: usize,
    pub count: usize,
}

/// The lines a log shows, as the web's `shownLines`: a line whose level is not in `levels` is left
/// out (a line with no level always shows); with `filter`, so is one whose text misses `query`,
/// case aside. With `collapse`, every later repeat of a line (its level, source and text) folds
/// into its first, which counts them; repeats fold before the levels and the query pick, so a
/// count is the whole log's.
pub fn shown_log_lines(
    lines: &[LogLine],
    levels: Option<&[LogLevel]>,
    query: &str,
    filter: bool,
    collapse: bool,
) -> Vec<ShownLogLine> {
    let mut shown: Vec<ShownLogLine> = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        let first = collapse
            .then(|| {
                shown.iter_mut().find(|each| {
                    let other = &lines[each.index];
                    other.level == line.level && other.source == line.source && other.text == line.text
                })
            })
            .flatten();
        match first {
            Some(first) => first.count += 1,
            None => shown.push(ShownLogLine { index, count: 1 }),
        }
    }
    let needle = query.trim().to_lowercase();
    shown.retain(|each| {
        let line = &lines[each.index];
        levels.is_none_or(|levels| line.level.is_none_or(|level| levels.contains(&level)))
            && (!filter || needle.is_empty() || line.text.to_lowercase().contains(&needle))
    });
    shown
}

/// Where `term` stands in `text`, in any case, as the web's `literalRanges`: byte ranges in order,
/// not overlapping, for the log to mark the query's matches.
pub fn log_query_ranges(text: &str, term: &str) -> Vec<std::ops::Range<usize>> {
    let needle: Vec<char> = term.trim().chars().flat_map(char::to_lowercase).collect();
    if needle.is_empty() {
        return Vec::new();
    }
    let mut ranges = Vec::new();
    let mut from = 0;
    while from < text.len() {
        // the match from here, its end in the text's bytes once every lowered char agrees
        let mut want = needle.iter();
        let mut end = None;
        let mut pending = want.next();
        for (at, c) in text[from..].char_indices() {
            let mut agrees = true;
            for lower in c.to_lowercase() {
                match pending {
                    Some(&w) if w == lower => pending = want.next(),
                    _ => {
                        agrees = false;
                        break;
                    }
                }
            }
            if !agrees {
                break;
            }
            if pending.is_none() {
                end = Some(from + at + c.len_utf8());
                break;
            }
        }
        match end {
            Some(end) => {
                ranges.push(from..end);
                from = end;
            }
            None => from += text[from..].chars().next().map_or(1, char::len_utf8),
        }
    }
    ranges
}

/// A level as the log writes it, in capitals, and the ink it is written in.
fn level_word(level: LogLevel) -> (&'static str, &'static str) {
    match level {
        LogLevel::Debug => ("DEBUG", "terminal-faint"),
        LogLevel::Info => ("INFO", "terminal-muted"),
        LogLevel::Warning => ("WARN", "terminal-warning"),
        LogLevel::Error => ("ERROR", "terminal-critical"),
    }
}

/// How many lines a log holds at each level: debug, info, warning and error.
pub fn log_level_counts(lines: &[LogLine]) -> [usize; 4] {
    let mut counts = [0; 4];
    for line in lines {
        if let Some(level) = line.level {
            counts[LogLevel::ALL.iter().position(|l| *l == level).unwrap_or(0)] += 1;
        }
    }
    counts
}

/// What a log's bar did this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LogViewResponse {
    /// The Clear button was pressed: the app drops its lines, as the web's `onClear`.
    pub cleared: bool,
}

/// A log on the terminal ground, as sokkel-ui's `LogView`: time, level, source and text in
/// columns (each as wide as the widest of the lines shown, 12 apart), levels inked, lines numbered, in the mono face 20 to a line. `follow` keeps the newest
/// line in view as lines arrive, until the reader scrolls up, and then offers Jump to newest.
/// Long lines scroll sideways. `framed` false drops its rounded corners, for a log set edge to
/// edge in a panel.
///
/// As a console, a bar over the log holds what the app lets the reader change, each shown once it
/// is given: a Clear button (`clear`), a Collapse toggle that folds repeats into one line with a
/// count (`collapse`), a search field (`query`) that with `filter` hides the lines that miss it,
/// and a toggle for each level with how many lines it holds (`levels`); the debug toggle shows only
/// while there are debug lines, or while it hides them.
pub struct LogView<'a> {
    id: egui::Id,
    lines: &'a [LogLine],
    follow: bool,
    numbered: bool,
    framed: bool,
    height: f32,
    grow: bool,
    /// As tall as its lines.
    fit: bool,
    words: LogViewWords,
    query: Option<&'a mut String>,
    filter: bool,
    levels: Option<&'a mut Vec<LogLevel>>,
    collapse: Option<&'a mut bool>,
    clear: bool,
}

impl<'a> LogView<'a> {
    pub fn new(id: impl std::hash::Hash + std::fmt::Debug, lines: &'a [LogLine]) -> Self {
        Self {
            id: egui::Id::unique(("sokkel-log", id)),
            lines,
            follow: false,
            numbered: true,
            framed: true,
            height: 288.0,
            grow: false,
            fit: false,
            words: LogViewWords::default(),
            query: None,
            filter: false,
            levels: None,
            collapse: None,
            clear: false,
        }
    }

    /// The search, held by the app: the bar's search field types into it, and with `filter` the
    /// lines that miss it are hidden.
    pub fn query(mut self, query: &'a mut String) -> Self {
        self.query = Some(query);
        self
    }

    /// Hides the lines whose text misses the query.
    pub fn filter(mut self, filter: bool) -> Self {
        self.filter = filter;
        self
    }

    /// The levels shown, held by the app: a line of another is hidden, and the bar shows a toggle
    /// for each level with its count.
    pub fn levels(mut self, levels: &'a mut Vec<LogLevel>) -> Self {
        self.levels = Some(levels);
        self
    }

    /// Whether repeats of a line fold into its first with a count, held by the app: the bar shows
    /// the Collapse toggle.
    pub fn collapse(mut self, collapse: &'a mut bool) -> Self {
        self.collapse = Some(collapse);
        self
    }

    /// A Clear button in the bar; its press is the response's `cleared`.
    pub fn clear(mut self, clear: bool) -> Self {
        self.clear = clear;
        self
    }

    pub fn follow(mut self, follow: bool) -> Self {
        self.follow = follow;
        self
    }

    pub fn numbered(mut self, numbered: bool) -> Self {
        self.numbered = numbered;
        self
    }

    pub fn framed(mut self, framed: bool) -> Self {
        self.framed = framed;
        self
    }

    /// How tall the log stands; 288 (`h-72`) by default.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// As tall as its lines (20 each, 8 over and under them), as the web's log with no height of
    /// its own given.
    pub fn fit(mut self, fit: bool) -> Self {
        self.fit = fit;
        self
    }

    /// Grows past its height into the room a stretched dashboard panel has, as the web's `grow`
    /// with `h-72` its basis: 288 alone, as tall as its row beside a taller panel.
    pub fn grow(mut self, grow: bool) -> Self {
        self.grow = grow;
        self
    }

    pub fn words(mut self, words: LogViewWords) -> Self {
        self.words = words;
        self
    }

    /// Draws the bar, if any, and the log.
    pub fn show(mut self, ui: &mut egui::Ui) -> LogViewResponse {
        use egui::{Align2, Rect, Sense, pos2, vec2};
        let t = crate::tokens(ui.ctx());
        let mut out = LogViewResponse::default();
        if self.clear || self.collapse.is_some() || self.query.is_some() || self.levels.is_some() {
            out.cleared = self.bar(ui);
        }
        let levels = self.levels.as_deref().map(Vec::as_slice);
        let query = self.query.as_deref().map_or("", String::as_str);
        let collapse = self.collapse.as_deref().copied().unwrap_or(false);
        let shown = shown_log_lines(self.lines, levels, query, self.filter, collapse);
        let mono = crate::mono_font(
            ui.ctx(),
            crate::mono_small_size(&t, crate::TextRole::Help.font(&t).size),
            400.0,
        );
        let width = ui.available_width();
        let extra = if self.grow { crate::body_room(ui) } else { 0.0 };
        if extra > 0.0 {
            crate::took_room(ui, extra);
        }
        let tall = if self.fit {
            shown.len().max(1) as f32 * 20.0 + 16.0
        } else {
            self.height + extra
        };
        let (outer, _) = ui.allocate_exact_size(vec2(width, tall), Sense::hover());
        let radius = if self.framed {
            t.radius("surface")
        } else {
            egui::CornerRadius::ZERO
        };
        ui.painter().rect_filled(outer, radius, t.color("terminal"));
        let mut inside = ui.new_child(egui::UiBuilder::new().max_rect(outer).id_salt(self.id));
        inside.set_clip_rect(outer.intersect(ui.clip_rect()));
        if shown.is_empty() {
            let said = if self.lines.is_empty() {
                &self.words.empty
            } else {
                &self.words.no_match
            };
            inside.painter().text(
                pos2(outer.left() + 12.0, outer.top() + 8.0 + 10.0),
                Align2::LEFT_CENTER,
                said,
                mono,
                t.color("terminal-muted"),
            );
            return out;
        }
        let measure = |text: &str| {
            inside
                .painter()
                .layout_no_wrap(text.to_owned(), mono.clone(), egui::Color32::WHITE)
                .size()
                .x
        };
        // every line keeps the columns any line has, so they stay aligned; each column as wide as
        // the widest of the lines shown, as the web's table sizes its cells (its level cell's
        // `w-14` gives way to the text's `w-full`)
        let shown_lines = || shown.iter().map(|each| &self.lines[each.index]);
        let has_at = self.lines.iter().any(|l| l.at.is_some());
        let at_w = shown_lines()
            .filter_map(|l| l.at.as_deref())
            .map(measure)
            .fold(0.0, f32::max);
        let has_level = self.lines.iter().any(|l| l.level.is_some());
        let level_w = shown_lines()
            .filter_map(|l| l.level)
            .map(|level| measure(level_word(level).0))
            .fold(0.0, f32::max);
        let has_source = self.lines.iter().any(|l| l.source.is_some());
        let source_w = shown_lines()
            .filter_map(|l| l.source.as_deref())
            .map(measure)
            .fold(0.0, f32::max);
        let number_w = if self.numbered { 40.0 } else { 12.0 };
        let gap = 12.0;
        let columns = number_w
            + if has_at { at_w + gap } else { 0.0 }
            + if has_level { level_w + gap } else { 0.0 }
            + if has_source { source_w + gap } else { 0.0 };
        let texts: Vec<String> = shown
            .iter()
            .map(|each| {
                let l = &self.lines[each.index];
                let count = if each.count > 1 {
                    format!("  {}  ", each.count)
                } else {
                    String::new()
                };
                if l.fields.is_empty() {
                    format!("{}{count}", l.text)
                } else {
                    let fields: Vec<String> = l.fields.iter().map(|(k, v)| format!("{k}={v}")).collect();
                    format!("{}  {}{count}", l.text, fields.join(" "))
                }
            })
            .collect();
        let widest = texts.iter().map(|s| measure(s)).fold(0.0, f32::max);
        let row = 20.0;
        let content = vec2((columns + widest + 12.0).max(width), shown.len() as f32 * row + 16.0);
        let jump_key = self.id.with("jump");
        let jump = inside.data_mut(|d| d.remove_temp::<bool>(jump_key)).unwrap_or(false);
        let mut area = egui::ScrollArea::both()
            .id_salt(self.id.with("scroll"))
            .auto_shrink([false, false])
            .stick_to_bottom(self.follow);
        if jump {
            area = area.vertical_scroll_offset(f32::MAX);
        }
        let output = area.show(&mut inside, |ui| {
            let (rect, _) = ui.allocate_exact_size(content, Sense::hover());
            let first = ((ui.clip_rect().top() - rect.top() - 8.0) / row).floor().max(0.0) as usize;
            let last = (((ui.clip_rect().bottom() - rect.top()) / row).ceil() as usize).min(shown.len());
            let hover = ui.input(|i| i.pointer.hover_pos());
            for (place, each) in shown.iter().enumerate().take(last).skip(first) {
                let index = each.index;
                let line = &self.lines[index];
                let top = rect.top() + 8.0 + place as f32 * row;
                let band = Rect::from_min_size(pos2(rect.left(), top), vec2(rect.width(), row));
                let painter = ui.painter();
                if hover.is_some_and(|p| band.contains(p) && ui.clip_rect().contains(p)) {
                    painter.rect_filled(band, 0.0, t.color("terminal-bar"));
                }
                let middle = band.center().y;
                let mut x = band.left();
                if self.numbered {
                    painter.text(
                        pos2(x + 40.0 - 12.0, middle),
                        Align2::RIGHT_CENTER,
                        (index + 1).to_string(),
                        mono.clone(),
                        t.color("terminal-faint"),
                    );
                }
                x += number_w;
                if has_at {
                    if let Some(at) = &line.at {
                        painter.text(
                            pos2(x, middle),
                            Align2::LEFT_CENTER,
                            at,
                            mono.clone(),
                            t.color("terminal-muted"),
                        );
                    }
                    x += at_w + gap;
                }
                if has_level {
                    if let Some(level) = line.level {
                        let (word, ink) = level_word(level);
                        painter.text(pos2(x, middle), Align2::LEFT_CENTER, word, mono.clone(), t.color(ink));
                    }
                    x += level_w + gap;
                }
                if has_source {
                    if let Some(source) = &line.source {
                        painter.text(
                            pos2(x, middle),
                            Align2::LEFT_CENTER,
                            source,
                            mono.clone(),
                            t.color("terminal-accent"),
                        );
                    }
                    x += source_w + gap;
                }
                let ink = if line.level == Some(LogLevel::Error) {
                    t.color("terminal-critical")
                } else {
                    t.color("terminal-foreground")
                };
                // the query's matches marked on the terminal's accent at 30 percent, in its
                // foreground, as the web's Highlight in its terminal tone
                let ranges = log_query_ranges(&line.text, query);
                let width_of = |piece: &str| {
                    painter
                        .layout_no_wrap(piece.to_owned(), mono.clone(), egui::Color32::WHITE)
                        .size()
                        .x
                };
                let mut job = egui::text::LayoutJob::default();
                let mut at = 0;
                let plain = egui::TextFormat::simple(mono.clone(), ink);
                let lit = egui::TextFormat::simple(mono.clone(), t.color("terminal-foreground"));
                for range in &ranges {
                    let start = range.start;
                    let x0 = x + width_of(&line.text[..start]);
                    let mark = Rect::from_min_max(
                        pos2(x0, middle - 8.0),
                        pos2(x0 + width_of(&line.text[range.clone()]), middle + 8.0),
                    );
                    painter.rect_filled(mark, t.radius("mini"), t.color_at("terminal-accent", 0.3));
                    job.append(&line.text[at..start], 0.0, plain.clone());
                    job.append(&line.text[range.clone()], 0.0, lit.clone());
                    at = range.end;
                }
                job.append(&line.text[at..], 0.0, plain);
                let galley = painter.layout_job(job);
                let mut text = Rect::from_min_size(pos2(x, middle - galley.size().y / 2.0), galley.size());
                painter.galley(text.min, galley, ink);
                if !line.fields.is_empty() {
                    let fields: Vec<String> = line.fields.iter().map(|(k, v)| format!("{k}={v}")).collect();
                    text = painter.text(
                        pos2(text.right() + 8.0, middle),
                        Align2::LEFT_CENTER,
                        fields.join(" "),
                        mono.clone(),
                        t.color("terminal-faint"),
                    );
                }
                if each.count > 1 {
                    // the count of a folded line: a pill on the bar's ground, 8 after the text
                    let galley =
                        painter.layout_no_wrap(each.count.to_string(), mono.clone(), t.color("terminal-muted"));
                    let pill = Rect::from_min_size(
                        pos2(text.right() + 8.0, middle - galley.size().y / 2.0),
                        vec2(galley.size().x + 12.0, galley.size().y),
                    );
                    painter.rect_filled(pill, egui::CornerRadius::same(255), t.color("terminal-bar"));
                    painter.galley(pill.min + vec2(6.0, 0.0), galley, t.color("terminal-muted"));
                    let said = if each.count == 1 {
                        &self.words.repeated_one
                    } else {
                        &self.words.repeated_other
                    };
                    let said = said.replace("{}", &each.count.to_string());
                    let mark = ui.interact(pill, self.id.with(("count", index)), Sense::hover());
                    mark.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, &said));
                }
            }
        });
        // a following log the reader scrolled up from offers the way back
        let room = output.inner_rect.height();
        let away = output.state.clamped_offset().y < content.y - room - 8.0;
        if self.follow && away {
            let galley = inside.painter().layout_no_wrap(
                self.words.jump.clone(),
                crate::TextRole::Help.font(&t),
                t.color("terminal-foreground"),
            );
            let size = vec2(12.0 + 14.0 + 6.0 + galley.size().x + 12.0, 24.0);
            let spot = Rect::from_min_size(outer.right_bottom() - size - vec2(12.0, 12.0), size);
            let response = inside.interact(spot, self.id.with("jump-button"), Sense::click());
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &self.words.jump));
            let ground = if response.hovered() {
                t.color_at("terminal-muted", 0.3)
            } else {
                t.color("terminal-bar")
            };
            let painter = inside.painter();
            painter.rect_filled(spot, egui::CornerRadius::same(12), ground);
            crate::icons::paint(
                painter,
                pos2(spot.left() + 12.0 + 7.0, spot.center().y),
                crate::Icon::ArrowDown,
                14.0,
                t.color("terminal-foreground"),
            );
            painter.galley(
                pos2(spot.left() + 12.0 + 14.0 + 6.0, spot.center().y - galley.size().y / 2.0),
                galley,
                t.color("terminal-foreground"),
            );
            if response.clicked() {
                inside.data_mut(|d| d.insert_temp(jump_key, true));
                inside.ctx().request_repaint();
            }
        }
        out
    }

    /// The bar over the log, 6 above it, its pieces 6 apart: Clear and Collapse at its start, the
    /// search field and the level toggles at its end. True when Clear was pressed.
    fn bar(&mut self, ui: &mut egui::Ui) -> bool {
        use super::{Button, ButtonSize, ButtonVariant, SearchField};
        let t = crate::tokens(ui.ctx());
        let mut cleared = false;
        let counts = log_level_counts(self.lines);
        let height = t.density("control-sm");
        let pad = if self.framed { 0.0 } else { 8.0 };
        if !self.framed {
            ui.add_space(6.0);
        }
        let width = ui.available_width() - 2.0 * pad;
        let (row, _) = ui.allocate_exact_size(egui::vec2(width + 2.0 * pad, height), egui::Sense::hover());
        let row = row.shrink2(egui::vec2(pad, 0.0));
        let mut start = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(row)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        start.spacing_mut().item_spacing.x = 6.0;
        if self.clear {
            let pressed = start.add(
                Button::new(&self.words.clear)
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Xs),
            );
            cleared = pressed.clicked();
        }
        if let Some(collapse) = self.collapse.as_deref_mut() {
            let pressed = start.add(
                Button::new(&self.words.collapse)
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Xs)
                    .pressed(*collapse),
            );
            if pressed.clicked() {
                *collapse = !*collapse;
            }
        }
        let mut end = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(row)
                .layout(egui::Layout::right_to_left(egui::Align::Center)),
        );
        end.spacing_mut().item_spacing.x = 2.0;
        if let Some(levels) = self.levels.as_deref_mut() {
            // debug lines are rare in a console: their toggle shows only while there are some,
            // or while it hides them
            for (at, level) in LogLevel::ALL.iter().enumerate().rev() {
                let on = levels.contains(level);
                if *level == LogLevel::Debug && counts[0] == 0 && on {
                    continue;
                }
                let (icon, ink) = match level {
                    LogLevel::Debug => (crate::Icon::Bug, "muted-foreground"),
                    LogLevel::Info => (crate::Icon::Info, "info-ink"),
                    LogLevel::Warning => (crate::Icon::TriangleAlert, "warning-ink"),
                    LogLevel::Error => (crate::Icon::CircleX, "critical-ink"),
                };
                let mut toggle = Button::new(counts[at].to_string())
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Xs)
                    .icon(icon)
                    .pressed(on);
                toggle.icon_ink = Some(t.color(if on { ink } else { "faint" }));
                let pressed = end.add(toggle);
                let said = format!("{} {}", self.words.level[at], counts[at]);
                pressed.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, &said));
                if pressed.clicked() {
                    let next: Vec<LogLevel> = LogLevel::ALL
                        .iter()
                        .copied()
                        .filter(|each| if each == level { !on } else { levels.contains(each) })
                        .collect();
                    *levels = next;
                }
            }
            end.add_space(4.0);
        }
        if let Some(query) = self.query.as_deref_mut() {
            SearchField::new(self.id.with("filter"), query)
                .placeholder(&self.words.filter)
                .width(176.0_f32.min(width))
                .height(height)
                .show(&mut end);
        }
        ui.add_space(6.0);
        cleared
    }
}

#[cfg(test)]
mod tests {
    use super::log_query_ranges;

    #[test]
    fn the_query_is_found_in_any_case_and_never_overlapping() {
        assert_eq!(log_query_ranges("Retry 2 of 3: retrying", " RETRY "), [0..5, 14..19]);
        assert_eq!(log_query_ranges("aaaa", "aa"), [0..2, 2..4]);
        assert_eq!(log_query_ranges("Wrote fjord.csv", ""), []);
        assert_eq!(log_query_ranges("Ærlig ÆRLIG", "ærlig"), [0..6, 7..13]);
    }
}
