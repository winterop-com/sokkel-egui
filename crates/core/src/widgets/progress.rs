//! How far something has come, after sokkel-ui's `Progress` primitive, and a health report, after
//! its `CheckList`.

use egui::{Color32, CornerRadius, Response, Sense, Stroke, TextWrapMode, Ui, Widget, WidgetText, pos2, vec2};

use super::download_button::format_percent;
use crate::{Icon, TextRole, icons, tokens};

/// A bar of how far something has come, after sokkel-ui's `Progress` with its `ProgressLabel` and
/// `ProgressValue`: the label at the start and the value at the end on one line, the track (4 tall,
/// `muted`, round) across the width 12 under them with the share in `primary`. The value is said
/// as `format_percent` writes a share unless the app writes it.
#[must_use = "add it with `ui.add(...)`"]
pub struct Progress {
    /// From 0 to 1.
    share: f32,
    label: Option<String>,
    /// The label at the body's weight in the muted ink, as `font-normal text-muted-foreground`.
    quiet: bool,
    /// The label and the value in the small words, as `text-xs`.
    small: bool,
    value: Option<String>,
    show_value: bool,
    name: Option<String>,
}

impl Progress {
    /// `value` from 0 to 100, as the web's `value` with its `max` of 100.
    pub fn new(value: f32) -> Self {
        Self {
            share: if value.is_finite() {
                (value / 100.0).clamp(0.0, 1.0)
            } else {
                0.0
            },
            label: None,
            quiet: false,
            small: false,
            value: None,
            show_value: true,
            name: None,
        }
    }

    /// What the bar is called for assistive technology, as the web's `aria-label`: said with its
    /// share in percent, as a progress indicator.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The label at the body's weight in the muted ink, as a label of facts rather than a title.
    pub fn quiet(mut self, quiet: bool) -> Self {
        self.quiet = quiet;
        self
    }

    /// The label and the value in the small words, as a progress in a table's cell.
    pub fn small(mut self, small: bool) -> Self {
        self.small = small;
        self
    }

    /// The value written by the app, in place of the share in percent.
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// No value at the end, the bar alone with its label.
    pub fn no_value(mut self) -> Self {
        self.show_value = false;
        self
    }
}

impl Widget for Progress {
    fn ui(self, ui: &mut Ui) -> Response {
        let t = tokens(ui.ctx());
        let width = ui.available_width();
        let role = if self.small { TextRole::Help } else { TextRole::Body };
        let label_role = if self.small || self.quiet {
            role
        } else {
            TextRole::Label
        };
        let label_ink = if self.quiet || self.small {
            t.color("muted-foreground")
        } else {
            t.color("foreground")
        };
        let said = self.value.clone().unwrap_or_else(|| format_percent(self.share));
        let value = self.show_value.then(|| {
            WidgetText::from(role.rich(&t, &said).color(t.color("muted-foreground"))).into_galley(
                ui,
                Some(TextWrapMode::Extend),
                f32::INFINITY,
                role.font(&t),
            )
        });
        let room = width - value.as_ref().map_or(0.0, |one| one.size().x + 12.0);
        let label = self.label.as_ref().map(|label| {
            WidgetText::from(label_role.rich(&t, label).color(label_ink)).into_galley(
                ui,
                Some(TextWrapMode::Truncate),
                room.max(0.0),
                label_role.font(&t),
            )
        });
        let line = if label.is_some() || value.is_some() {
            role.line_height(&t)
        } else {
            0.0
        };
        let gap = if line > 0.0 { 12.0 } else { 0.0 };
        let track = 4.0;
        let (rect, response) = ui.allocate_exact_size(vec2(width, line + gap + track), Sense::hover());
        if let Some(name) = &self.name {
            // its name, its share as a number and as the words that say it
            response.widget_info(|| {
                let mut info = egui::WidgetInfo::labeled(egui::Role::ProgressIndicator, true, name);
                info.value = Some(f64::from(self.share) * 100.0);
                info.current_text_value = Some(said.clone());
                info
            });
        }
        let painter = ui.painter();
        if let Some(label) = label {
            let y = rect.top() + (line - label.size().y) / 2.0;
            painter.galley(pos2(rect.left(), y), label, label_ink);
        }
        if let Some(value) = value {
            let y = rect.top() + (line - value.size().y) / 2.0;
            painter.galley(
                pos2(rect.right() - value.size().x, y),
                value,
                t.color("muted-foreground"),
            );
        }
        let bar = egui::Rect::from_min_size(pos2(rect.left(), rect.bottom() - track), vec2(width, track));
        let round = CornerRadius::same((track / 2.0) as u8);
        painter.rect_filled(bar, round, t.color("muted"));
        if self.share > 0.0 {
            let filled = egui::Rect::from_min_size(bar.min, vec2(width * self.share, track));
            painter.rect_filled(filled, round, t.color("primary"));
        }
        response
    }
}

/// What a check found.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum CheckStatus {
    #[default]
    Ok,
    Warn,
    Fail,
}

impl CheckStatus {
    fn color(self) -> &'static str {
        match self {
            CheckStatus::Ok => "good",
            CheckStatus::Warn => "warning",
            CheckStatus::Fail => "critical",
        }
    }
}

/// One health check: what was checked, what it found, and what to do when it is not ok; `group`
/// names the check it nests under.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Check {
    pub name: String,
    pub status: CheckStatus,
    pub detail: Option<String>,
    pub hint: Option<String>,
    pub group: Option<String>,
}

impl Check {
    pub fn new(name: impl Into<String>, status: CheckStatus) -> Self {
        Self {
            name: name.into(),
            status,
            ..Self::default()
        }
    }

    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn hint(mut self, hint: Option<impl Into<String>>) -> Self {
        self.hint = hint.map(Into::into);
        self
    }

    pub fn group(mut self, group: impl Into<String>) -> Self {
        self.group = Some(group.into());
        self
    }
}

/// The worst status among some checks, `Ok` for none, as the web's `worstStatus`.
pub fn worst_status(checks: &[&Check]) -> CheckStatus {
    checks.iter().map(|one| one.status).max().unwrap_or_default()
}

/// The checks as a two-level tree by each check's `group`, as the web's `checkTree`: a check nests
/// under the top-level check its groups lead up to; one naming a group not in the list, or whose
/// groups run in a circle, stays at the top level, and the order is the order given.
pub fn check_tree(checks: &[Check]) -> Vec<(&Check, Vec<&Check>)> {
    let parent = |check: &Check| -> Option<&Check> {
        let group = check.group.as_deref()?;
        if group == check.name {
            return None;
        }
        checks.iter().find(|one| one.name == group)
    };
    let top = |check: &Check| -> Option<&Check> {
        let mut seen = vec![check.name.as_str()];
        let mut up = parent(check);
        while let Some(at) = up {
            if seen.contains(&at.name.as_str()) {
                return None;
            }
            seen.push(at.name.as_str());
            match parent(at) {
                Some(next) => up = Some(next),
                None => return Some(at),
            }
        }
        None
    };
    let homes: Vec<Option<&Check>> = checks.iter().map(top).collect();
    let mut nodes: Vec<(&Check, Vec<&Check>)> = checks
        .iter()
        .zip(&homes)
        .filter(|(_, home)| home.is_none())
        .map(|(check, _)| (check, Vec::new()))
        .collect();
    for (check, home) in checks.iter().zip(&homes) {
        if let Some(home) = home
            && let Some(node) = nodes.iter_mut().find(|(one, _)| std::ptr::eq(*one, *home))
        {
            node.1.push(check);
        }
    }
    nodes
}

/// A health report, after sokkel-ui's `CheckList`: each check with its verdict as an 8 dot (`good`,
/// `warning`, `critical`), its name, what it found under it in the small muted words and a hint in
/// `warning-ink` when it needs attention, 12 across and 8 over and under. A check with checks under
/// it wears the worst of them and opens to show them under a rule; one that is not ok starts open.
pub struct CheckList<'a> {
    id: egui::Id,
    checks: &'a [Check],
}

impl<'a> CheckList<'a> {
    pub fn new(id: impl egui::AsIdSalt, checks: &'a [Check]) -> Self {
        Self {
            id: egui::Id::unique(id),
            checks,
        }
    }

    pub fn show(self, ui: &mut Ui) {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for (check, children) in check_tree(self.checks) {
                if children.is_empty() {
                    line(ui, check, check.status, 12.0, 8.0, None);
                    continue;
                }
                let mut all = vec![check];
                all.extend(children.iter().copied());
                let status = worst_status(&all);
                let key = self.id.with(&check.name);
                let mut open = ui
                    .ctx()
                    .data(|d| d.get_temp::<bool>(key))
                    .unwrap_or(status != CheckStatus::Ok);
                let response = line(ui, check, status, 12.0, 8.0, Some(open));
                if response.clicked() {
                    open = !open;
                }
                ui.ctx().data_mut(|d| d.insert_temp(key, open));
                if open {
                    let t = tokens(ui.ctx());
                    let top = ui.cursor().top();
                    ui.horizontal(|ui| {
                        ui.add_space(17.0);
                        ui.vertical(|ui| {
                            for child in &children {
                                line(ui, child, child.status, 12.0, 6.0, None);
                            }
                        });
                    });
                    let bottom = ui.min_rect().bottom();
                    let x = ui.min_rect().left() + 17.0;
                    ui.painter().vline(x, top..=bottom, Stroke::new(1.0, t.color("border")));
                }
            }
        });
    }
}

/// One check's line: its dot, its name with what it found and its hint under it, and a chevron
/// when it opens; pressed, when it does.
fn line(ui: &mut Ui, check: &Check, status: CheckStatus, across: f32, over: f32, open: Option<bool>) -> Response {
    let t = tokens(ui.ctx());
    let width = ui.available_width();
    let chevron = if open.is_some() { 16.0 + 10.0 } else { 0.0 };
    let words = (width - across * 2.0 - 8.0 - 10.0 - chevron).max(0.0);
    let galley = |text: &str, role: TextRole, ink: Color32| {
        WidgetText::from(role.rich(&t, text).color(ink)).into_galley(ui, Some(TextWrapMode::Wrap), words, role.font(&t))
    };
    let name = galley(&check.name, TextRole::Body, t.color("foreground"));
    let detail = check
        .detail
        .as_deref()
        .map(|one| galley(one, TextRole::Help, t.color("muted-foreground")));
    let hint = check
        .hint
        .as_deref()
        .map(|one| galley(one, TextRole::Help, t.color("warning-ink")));
    let height =
        name.size().y + detail.as_ref().map_or(0.0, |one| one.size().y) + hint.as_ref().map_or(0.0, |one| one.size().y);
    let sense = if open.is_some() { Sense::click() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(vec2(width, height + over * 2.0), sense);
    let painter = ui.painter();
    if open.is_some() && response.hovered() {
        painter.rect_filled(rect, CornerRadius::ZERO, t.color("hover"));
    }
    let left = rect.left() + across;
    let mut y = rect.top() + over;
    painter.circle_filled(pos2(left + 4.0, y + 6.0 + 4.0), 4.0, t.color(status.color()));
    let x = left + 8.0 + 10.0;
    let name_height = name.size().y;
    painter.galley(pos2(x, y), name, t.color("foreground"));
    y += name_height;
    for one in [detail, hint].into_iter().flatten() {
        let tall = one.size().y;
        painter.galley(pos2(x, y), one, t.color("muted-foreground"));
        y += tall;
    }
    if let Some(open) = open {
        let glyph = if open { Icon::ChevronDown } else { Icon::ChevronRight };
        icons::paint(
            painter,
            pos2(rect.right() - across - 8.0, rect.top() + over + 2.0 + 8.0),
            glyph,
            16.0,
            t.color("muted-foreground"),
        );
    }
    response
}

/// Which paint a progress cell's bar takes while partial: `primary`, as [`Progress`] fills, or
/// `good`, as a done bar is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ProgressCellTone {
    #[default]
    Primary,
    Good,
}

/// How a progress cell stands for its count, as the web's `ProgressCellState`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProgressCellState {
    /// Some steps done, not all.
    Rest,
    /// Partial with the good tone.
    Good,
    /// Every step done.
    Done,
    /// Nothing done yet, or no steps.
    Zero,
    /// It failed at the step it reached.
    Failed,
}

/// The whole steps in `max`, none for a total under 1 or one that is not a number.
fn progress_total(max: f64) -> u64 {
    if max.is_finite() && max > 0.0 {
        max.floor() as u64
    } else {
        0
    }
}

/// The steps done, whole, from 0 up to the total, as the web's `progressDone`; a total under 1 has
/// none.
pub fn progress_done(value: f64, max: f64) -> u64 {
    if !value.is_finite() {
        return 0;
    }
    (value.max(0.0).floor() as u64).min(progress_total(max))
}

/// The share of the steps done, 0 to 1, which a column of progress cells sorts by, as the web's
/// `progressShare`: 1 of 2 before 7 of 12 before 2 of 3, and a thing with no steps as 0.
pub fn progress_share(value: f64, max: f64) -> f64 {
    match progress_total(max) {
        0 => 0.0,
        total => progress_done(value, max) as f64 / total as f64,
    }
}

/// How a cell stands for its count, as the web's `progressState`: failed wins, then done (every
/// step of at least one), then nothing done, then the tone.
pub fn progress_state(value: f64, max: f64, failed: bool, tone: ProgressCellTone) -> ProgressCellState {
    if failed {
        return ProgressCellState::Failed;
    }
    let (total, done) = (progress_total(max), progress_done(value, max));
    if total > 0 && done == total {
        ProgressCellState::Done
    } else if done == 0 {
        ProgressCellState::Zero
    } else if tone == ProgressCellTone::Good {
        ProgressCellState::Good
    } else {
        ProgressCellState::Rest
    }
}

/// The count's room in figures, `max/max` written out, as the web's `progressCountChars`: cells
/// with the same total line their bars up.
pub fn progress_count_chars(max: f64) -> usize {
    progress_total(max).to_string().len() * 2 + 1
}

/// The words a progress cell says, both another part's: `progressRing.label` and
/// `downloadButton.progress`.
#[derive(Clone, Debug)]
pub struct ProgressCellWords {
    /// Its name to a screen reader.
    pub label: String,
    /// Its value to a screen reader, `{count}` steps done of `{total}`.
    pub value: String,
}

impl Default for ProgressCellWords {
    fn default() -> Self {
        Self {
            label: "Progress".into(),
            value: "{count} of {total}".into(),
        }
    }
}

impl ProgressCellWords {
    /// The words from the catalog installed on `ctx`, English where it lacks one.
    pub fn from_catalog(ctx: &egui::Context) -> Self {
        let catalog = crate::Catalog::of(ctx);
        let english = Self::default();
        Self {
            label: catalog.word("progressRing.label", &english.label),
            value: catalog.word("downloadButton.progress", &english.value),
        }
    }

    /// What it says for `done` steps of `total`, each grouped as the locale writes a count.
    pub fn say(&self, done: u64, total: u64) -> String {
        crate::words::say(
            &self.value,
            &[
                ("count", &crate::numbers::locale_number(done as f64)),
                ("total", &crate::numbers::locale_number(total as f64)),
            ],
        )
    }
}

/// How far a thing with counted steps has come, small enough for a table's cell, after sokkel-ui's
/// `ProgressCell`: a track 4 tall on `muted` filling the width the count leaves (48 at least), 8
/// before the count `done/total` in the code face at `text.xs`, tabular. The bar in `primary`
/// while partial (`good` with [`ProgressCellTone::Good`]), `good` once every step is done,
/// `critical` when failed; the count in `muted-foreground`, `faint` with nothing done,
/// `critical-ink` when failed; the whole cell at the disabled opacity when quiet. A progress
/// indicator to a screen reader, named by its label and its value said "2 of 3"; a column of them
/// sorts by [`progress_share`].
#[must_use = "add it with `ui.add(...)`"]
pub struct ProgressCell {
    value: f64,
    max: f64,
    tone: ProgressCellTone,
    failed: bool,
    quiet: bool,
    count_chars: Option<usize>,
    words: Option<ProgressCellWords>,
}

impl ProgressCell {
    /// `value` steps done of `max`: past `max` it reads as `max`, under 0 as 0.
    pub fn new(value: f64, max: f64) -> Self {
        Self {
            value,
            max,
            tone: ProgressCellTone::Primary,
            failed: false,
            quiet: false,
            count_chars: None,
            words: None,
        }
    }

    /// The bar's paint while partial; a done bar is good and a failed one critical either way.
    pub fn tone(mut self, tone: ProgressCellTone) -> Self {
        self.tone = tone;
        self
    }

    /// It stopped where it failed: the bar in critical and the count in critical-ink.
    pub fn failed(mut self, failed: bool) -> Self {
        self.failed = failed;
        self
    }

    /// A row no longer going (cancelled, skipped): the whole cell at the disabled opacity.
    pub fn quiet(mut self, quiet: bool) -> Self {
        self.quiet = quiet;
        self
    }

    /// The count's least width in figures: the widest count the column holds (`12/12` is 5), so
    /// the bars in a column line up. By default the room `max/max` takes.
    pub fn count_chars(mut self, chars: usize) -> Self {
        self.count_chars = Some(chars);
        self
    }

    /// Its words, over the catalog's.
    pub fn words(mut self, words: ProgressCellWords) -> Self {
        self.words = Some(words);
        self
    }

    /// The state its count gives.
    pub fn state(&self) -> ProgressCellState {
        progress_state(self.value, self.max, self.failed, self.tone)
    }
}

impl Widget for ProgressCell {
    fn ui(self, ui: &mut Ui) -> Response {
        let t = tokens(ui.ctx());
        let words = self
            .words
            .clone()
            .unwrap_or_else(|| ProgressCellWords::from_catalog(ui.ctx()));
        let total = progress_total(self.max);
        let done = progress_done(self.value, self.max);
        let state = self.state();
        let (fill, ink) = match state {
            ProgressCellState::Rest | ProgressCellState::Zero => ("primary", "muted-foreground"),
            ProgressCellState::Good | ProgressCellState::Done => ("good", "muted-foreground"),
            ProgressCellState::Failed => ("critical", "critical-ink"),
        };
        let ink = if state == ProgressCellState::Zero { "faint" } else { ink };
        let opacity = if self.quiet {
            t.number("disabled-opacity").unwrap_or(super::DISABLED)
        } else {
            1.0
        };
        let ink = t.color(ink).gamma_multiply(opacity);
        let font = crate::code_font(ui.ctx(), &t, TextRole::Help);
        let format = egui::TextFormat::simple(font.clone(), ink);
        let job = crate::tabular_job(ui.ctx(), &format!("{done}/{total}"), format);
        let count = ui.painter().layout_job(job);
        // the room of `count_chars` figures, as CSS's `ch` is the width of a zero
        let zero = ui.fonts_mut(|fonts| fonts.glyph_width(&font, '0'));
        let chars = self.count_chars.unwrap_or_else(|| progress_count_chars(self.max));
        let room = count.size().x.max(zero * chars as f32);
        let (gap, track_min, track) = (8.0, 48.0, 4.0);
        let line = TextRole::Help.line_height(&t).max(count.size().y);
        let width = ui.available_width().max(track_min + gap + room);
        let (rect, response) = ui.allocate_exact_size(vec2(width, line), Sense::hover());
        let said = words.say(done, total);
        response.widget_info(|| {
            let mut info = egui::WidgetInfo::labeled(egui::Role::ProgressIndicator, true, &words.label);
            info.value = Some(done as f64);
            info.current_text_value = Some(said.clone());
            info
        });
        let painter = ui.painter();
        let bar = egui::Rect::from_min_size(
            pos2(rect.left(), rect.center().y - track / 2.0),
            vec2(rect.width() - gap - room, track),
        );
        let round = CornerRadius::same((track / 2.0) as u8);
        painter.rect_filled(bar, round, t.color("muted").gamma_multiply(opacity));
        if done > 0 && total > 0 {
            let share = done as f32 / total as f32;
            let filled = egui::Rect::from_min_size(bar.min, vec2(bar.width() * share, track));
            painter.rect_filled(filled, round, t.color(fill).gamma_multiply(opacity));
        }
        painter.galley(
            pos2(bar.right() + gap, rect.center().y - count.size().y / 2.0),
            count,
            ink,
        );
        response
    }
}

#[cfg(test)]
mod progress_cell_tests {
    use super::*;

    #[test]
    fn the_count_reads_whole_steps_within_the_total() {
        assert_eq!(progress_done(2.7, 3.0), 2);
        assert_eq!(progress_done(9.0, 3.0), 3);
        assert_eq!(progress_done(-1.0, 3.0), 0);
        assert_eq!(progress_done(2.0, 0.0), 0);
        assert_eq!(progress_done(f64::NAN, 3.0), 0);
    }

    #[test]
    fn a_column_sorts_by_the_share_done() {
        let (half, seven, two) = (
            progress_share(1.0, 2.0),
            progress_share(7.0, 12.0),
            progress_share(2.0, 3.0),
        );
        assert!(half < seven && seven < two);
        assert_eq!(progress_share(3.0, 0.0), 0.0);
    }

    #[test]
    fn failed_wins_then_done_then_nothing_then_the_tone() {
        use ProgressCellState as S;
        assert_eq!(progress_state(5.0, 5.0, true, ProgressCellTone::Primary), S::Failed);
        assert_eq!(progress_state(5.0, 5.0, false, ProgressCellTone::Primary), S::Done);
        assert_eq!(progress_state(0.0, 5.0, false, ProgressCellTone::Good), S::Zero);
        assert_eq!(progress_state(0.0, 0.0, false, ProgressCellTone::Primary), S::Zero);
        assert_eq!(progress_state(3.0, 5.0, false, ProgressCellTone::Good), S::Good);
        assert_eq!(progress_state(3.0, 5.0, false, ProgressCellTone::Primary), S::Rest);
    }

    #[test]
    fn the_count_takes_the_room_of_its_total_twice_and_the_value_groups_figures() {
        assert_eq!(progress_count_chars(12.0), 5);
        assert_eq!(progress_count_chars(0.0), 3);
        assert_eq!(ProgressCellWords::default().say(1200, 1500), "1,200 of 1,500");
        assert_eq!(ProgressCellWords::default().say(2, 3), "2 of 3");
    }
}
