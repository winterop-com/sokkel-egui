//! One task on a board, after sokkel-ui's `TaskCard`.

use std::sync::Arc;

use egui::{Color32, Galley, Id, Margin, Rect, Sense, Stroke, StrokeKind, TextWrapMode, Ui, WidgetText, pos2, vec2};

use super::{
    Button, ButtonSize, ButtonVariant, Chip, ChipTone, ConfirmAnswer, ConfirmDialog, DescriptionLayout, TrackGlyph,
};
use crate::{DescriptionList, Icon, TextRole, icons, tokens};

/// Where a task stands, as sokkel-ui's `TaskState`: waiting to start, under way, held, finished,
/// or given up on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TaskState {
    #[default]
    Pending,
    Executing,
    Paused,
    Done,
    Failed,
}

impl TaskState {
    /// Every state, in the order a task moves through them.
    pub const ALL: [Self; 5] = [Self::Pending, Self::Executing, Self::Paused, Self::Done, Self::Failed];

    /// The state's chip: its tone, the token its dot is drawn in, and whether the dot is live.
    fn look(self) -> (ChipTone, &'static str, bool) {
        match self {
            Self::Pending => (ChipTone::Status("pending"), "status-pending", false),
            Self::Executing => (ChipTone::Status("running"), "status-running", true),
            Self::Paused => (ChipTone::Warning, "warning", false),
            Self::Done => (ChipTone::Good, "good", false),
            Self::Failed => (ChipTone::Critical, "critical", false),
        }
    }
}

/// The words a task card says, English by default, as sokkel-ui's `TaskCardWords`
/// (`taskCard.*`).
#[derive(Clone, Debug)]
pub struct TaskCardWords {
    pub pending: String,
    pub executing: String,
    pub paused: String,
    pub done: String,
    pub failed: String,
    /// What the elapsed time is called, for a screen reader and its tooltip.
    pub elapsed: String,
    /// Read between the line's two ends.
    pub to: String,
    /// The confirm dialog's Cancel, which keeps the task as it is.
    pub keep: String,
}

impl Default for TaskCardWords {
    fn default() -> Self {
        Self {
            pending: "pending".into(),
            executing: "executing".into(),
            paused: "paused".into(),
            done: "done".into(),
            failed: "failed".into(),
            elapsed: "Elapsed".into(),
            to: "to".into(),
            keep: "Keep".into(),
        }
    }
}

impl TaskCardWords {
    /// The word a state's chip says.
    pub fn state(&self, state: TaskState) -> &str {
        match state {
            TaskState::Pending => &self.pending,
            TaskState::Executing => &self.executing,
            TaskState::Paused => &self.paused,
            TaskState::Done => &self.done,
            TaskState::Failed => &self.failed,
        }
    }
}

/// What an end of a task's line draws before its name.
#[derive(Clone, Debug)]
enum EndGlyph {
    /// A Lucide icon 14 across in a color, or the card's ink.
    Icon(Icon, Option<Color32>),
    /// A track's glyph at its own size, in its affiliation's color and turned to its heading.
    Track(Box<TrackGlyph>),
}

impl EndGlyph {
    fn side(&self) -> f32 {
        match self {
            Self::Icon(..) => 14.0,
            Self::Track(glyph) => glyph.side(),
        }
    }
}

/// One end of a task's line: what it is called, and a glyph saying what it is.
#[derive(Clone, Debug)]
pub struct TaskEnd {
    pub name: String,
    glyph: Option<EndGlyph>,
}

impl TaskEnd {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            glyph: None,
        }
    }

    /// Drawn 14 across before the name, 6 apart, in `color` (a track's affiliation, say), or the
    /// card's ink without one.
    pub fn glyph(mut self, icon: Icon, color: Option<Color32>) -> Self {
        self.glyph = Some(EndGlyph::Icon(icon, color));
        self
    }

    /// A track's glyph before the name, 6 apart, at its own size (16 by default, as sokkel-ui's
    /// story draws one): its kind's shape in its affiliation's color, turned to its heading. It is
    /// decoration here, the line being said by its names.
    pub fn track(mut self, glyph: TrackGlyph) -> Self {
        self.glyph = Some(EndGlyph::Track(Box::new(glyph)));
        self
    }
}

/// A question asked before an action runs, for one that cannot be taken back.
#[derive(Clone, Debug)]
pub struct TaskActionConfirm {
    /// The dialog's title, the question itself ("Cancel Follow task-41?").
    pub question: String,
    /// One line on what the answer does.
    pub detail: Option<String>,
    /// The answer's label; the action's own by default.
    pub label: Option<String>,
}

impl TaskActionConfirm {
    pub fn new(question: impl Into<String>) -> Self {
        Self {
            question: question.into(),
            detail: None,
            label: None,
        }
    }

    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }
}

/// One thing to do with a task, as a small button in its row of actions.
#[derive(Clone, Debug)]
pub struct TaskAction {
    pub label: String,
    icon: Option<Icon>,
    primary: bool,
    destructive: bool,
    confirm: Option<TaskActionConfirm>,
    reason: Option<String>,
    busy: bool,
}

impl TaskAction {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            primary: false,
            destructive: false,
            confirm: None,
            reason: None,
            busy: false,
        }
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// The main action, drawn filled.
    pub fn primary(mut self, primary: bool) -> Self {
        self.primary = primary;
        self
    }

    /// Drawn in the destructive variant, for an action that ends the task.
    pub fn destructive(mut self, destructive: bool) -> Self {
        self.destructive = destructive;
        self
    }

    /// Asks first; an action with no confirm runs at once.
    pub fn confirm(mut self, confirm: TaskActionConfirm) -> Self {
        self.confirm = Some(confirm);
        self
    }

    /// Why it cannot run now; the button stays and says so.
    pub fn reason(mut self, reason: impl Into<String>) -> Self {
        self.reason = Some(reason.into());
        self
    }

    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }
}

/// What a task card did this frame.
pub struct TaskCardResponse {
    /// The card's whole response.
    pub response: egui::Response,
    /// The action run, by its index: pressed, or its confirm answered.
    pub chosen: Option<usize>,
}

/// An elapsed time as a clock reads it: `4:07` under an hour, `1:04:07` past one, never below
/// zero.
pub fn format_elapsed(ms: i64) -> String {
    let total = ms.max(0) / 1000;
    let (hours, minutes, seconds) = (total / 3600, (total % 3600) / 60, total % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

/// Now, in milliseconds since the epoch.
fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64)
}

/// One task on a board, after sokkel-ui's `TaskCard`: what it is and its id, its state as a status
/// chip with its dot in its tone (pending quiet, executing live, paused warning, done good, failed
/// critical), its elapsed time at the head's end, ticking each second while it executes on the
/// system clock, a line from who does it to what it is done to, each with its glyph, optional
/// facts in a wrapping row, and a row of small actions. An action with a confirm asks first, in a
/// confirm dialog whose Cancel says Keep. The card fills the width it is given.
pub struct TaskCard<'a> {
    id: Id,
    title: String,
    code: Option<String>,
    state: TaskState,
    started_at: Option<i64>,
    ended_at: Option<i64>,
    now: Option<i64>,
    elapsed: Option<i64>,
    from: Option<TaskEnd>,
    to: Option<TaskEnd>,
    facts: Option<DescriptionList<'a>>,
    actions: Vec<TaskAction>,
    selected: bool,
    words: TaskCardWords,
}

impl<'a> TaskCard<'a> {
    pub fn new(id: impl egui::AsIdSalt, title: impl Into<String>, state: TaskState) -> Self {
        Self {
            id: Id::unique(id),
            title: title.into(),
            code: None,
            state,
            started_at: None,
            ended_at: None,
            now: None,
            elapsed: None,
            from: None,
            to: None,
            facts: None,
            actions: Vec::new(),
            selected: false,
            words: TaskCardWords::default(),
        }
    }

    /// Its id, in the code face after the title.
    pub fn code(mut self, code: impl Into<String>) -> Self {
        self.code = Some(code.into());
        self
    }

    /// When it started, in milliseconds since the epoch; the elapsed time counts from here.
    pub fn started_at(mut self, ms: i64) -> Self {
        self.started_at = Some(ms);
        self
    }

    /// When it ended, in milliseconds since the epoch; the elapsed time stops here.
    pub fn ended_at(mut self, ms: i64) -> Self {
        self.ended_at = Some(ms);
        self
    }

    /// The moment the elapsed time counts to while it runs; without it, the system clock while
    /// it executes.
    pub fn now(mut self, ms: i64) -> Self {
        self.now = Some(ms);
        self
    }

    /// Its elapsed time in milliseconds, in place of [`TaskCard::started_at`].
    pub fn elapsed(mut self, ms: i64) -> Self {
        self.elapsed = Some(ms);
        self
    }

    /// Who or what does it, the line's start.
    pub fn from(mut self, end: TaskEnd) -> Self {
        self.from = Some(end);
        self
    }

    /// What it is done to, the line's end.
    pub fn to(mut self, end: TaskEnd) -> Self {
        self.to = Some(end);
        self
    }

    /// Facts about it, drawn as a description list in its row layout at its small size.
    pub fn facts(mut self, facts: DescriptionList<'a>) -> Self {
        self.facts = Some(facts);
        self
    }

    /// Its actions, as a row of small buttons at its foot.
    pub fn actions(mut self, actions: impl IntoIterator<Item = TaskAction>) -> Self {
        self.actions = actions.into_iter().collect();
        self
    }

    /// Draws it as the task chosen: edged and ringed in primary.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn words(mut self, words: TaskCardWords) -> Self {
        self.words = words;
        self
    }

    /// The elapsed time to show, if any, and whether it ticks on the system clock.
    fn elapsed_ms(&self) -> (Option<i64>, bool) {
        if let Some(ms) = self.elapsed {
            return (Some(ms), false);
        }
        let Some(start) = self.started_at else {
            return (None, false);
        };
        let ticking = self.ended_at.is_none() && self.now.is_none() && self.state == TaskState::Executing;
        let until = self.ended_at.or(self.now).unwrap_or_else(now_ms);
        (Some(until - start), ticking)
    }

    pub fn show(mut self, ui: &mut Ui) -> TaskCardResponse {
        let t = tokens(ui.ctx());
        let rest = t.paint("task-card.base.rest.container").unwrap_or_default();
        let chosen_paint = self
            .selected
            .then(|| t.paint("task-card.base.selected.container"))
            .flatten();
        let ground = rest.ground.unwrap_or_else(|| t.color("card"));
        let ink = rest.ink.unwrap_or_else(|| t.color("card-foreground"));
        let edge = chosen_paint
            .and_then(|p| p.edge)
            .or(rest.edge)
            .unwrap_or_else(|| t.color("border"));
        let ring = chosen_paint.and_then(|p| p.ring);
        let muted = t
            .paint("task-card.base.rest.elapsed")
            .and_then(|p| p.ink)
            .unwrap_or_else(|| t.color("muted-foreground"));
        let radius = t.radius("surface");
        let (elapsed, ticking) = self.elapsed_ms();
        if ticking {
            ui.ctx().request_repaint_after(std::time::Duration::from_secs(1));
        }
        let asking_id = self.id.with("asking");
        let mut chosen = None;
        let mut asking: Option<usize> = ui.data(|d| d.get_temp(asking_id));

        let frame = egui::Frame::new()
            .fill(ground)
            .stroke(Stroke::new(1.0, edge))
            .corner_radius(radius)
            .inner_margin(Margin::same(12));
        let shown = frame.show(ui, |ui| {
            // a column whatever layout the card is given
            ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                self.body(ui, ink, muted, elapsed)
            })
            .inner
        });
        let card_id = shown.inner.0;
        if let Some(i) = shown.inner.1 {
            if self.actions[i].confirm.is_some() {
                asking = Some(i);
            } else {
                chosen = Some(i);
            }
        }
        let rect = shown.response.rect;
        ui.ctx().accesskit_node_builder(card_id, |node| {
            node.set_role(egui::accesskit::Role::Article);
            node.set_label(self.title.clone());
            node.set_bounds(egui::accesskit::Rect {
                x0: rect.min.x.into(),
                y0: rect.min.y.into(),
                x1: rect.max.x.into(),
                y1: rect.max.y.into(),
            });
        });
        if let Some((color, width)) = ring {
            let outer = egui::CornerRadius::from(radius.nw.saturating_add(width as u8));
            ui.painter()
                .rect_stroke(rect, outer, Stroke::new(width, color), StrokeKind::Outside);
        }

        // the question an action with a confirm asks before it runs
        if let Some(i) = asking {
            match self.actions.get(i).and_then(|a| a.confirm.as_ref().map(|c| (a, c))) {
                Some((action, confirm)) => {
                    let mut dialog = ConfirmDialog::new(
                        self.id.with("confirm"),
                        confirm.question.clone(),
                        confirm.label.clone().unwrap_or_else(|| action.label.clone()),
                    )
                    .destructive(action.destructive)
                    .cancel(self.words.keep.clone());
                    if let Some(detail) = &confirm.detail {
                        dialog = dialog.detail(detail.clone());
                    }
                    match dialog.show(ui.ctx()) {
                        Some(ConfirmAnswer::Confirm) => {
                            chosen = Some(i);
                            asking = None;
                        }
                        Some(_) => asking = None,
                        None => {}
                    }
                }
                None => asking = None,
            }
        }
        ui.data_mut(|d| match asking {
            Some(i) => {
                d.insert_temp(asking_id, i);
            }
            None => {
                d.remove_temp::<usize>(asking_id);
            }
        });
        TaskCardResponse {
            response: shown.response,
            chosen,
        }
    }

    /// The card's column: the head, the line, the facts and the actions; returns the column's id
    /// and the action pressed, by its index.
    fn body(&mut self, ui: &mut Ui, ink: Color32, muted: Color32, elapsed: Option<i64>) -> (Id, Option<usize>) {
        let card_id = ui.unique_id();
        let mut pressed_at = None;
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
        let width = ui.available_width();
        self.head(ui, width, ink, muted, elapsed);
        if self.from.is_some() || self.to.is_some() {
            self.line(ui, width, ink, muted);
        }
        if let Some(facts) = self.facts.take()
            && !facts.is_empty()
        {
            facts.layout(DescriptionLayout::Row).small(true).show(ui);
        }
        if !self.actions.is_empty() {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                for (i, action) in self.actions.iter().enumerate() {
                    let variant = if action.destructive {
                        ButtonVariant::Destructive
                    } else if action.primary {
                        ButtonVariant::Default
                    } else {
                        ButtonVariant::Outline
                    };
                    let mut button = Button::new(&action.label)
                        .size(ButtonSize::Sm)
                        .variant(variant)
                        .busy(action.busy);
                    if let Some(icon) = action.icon {
                        button = button.icon(icon);
                    }
                    if let Some(reason) = &action.reason {
                        button = button.reason(reason);
                    }
                    let pressed = ui.push_id(i, |ui| ui.add(button)).inner.clicked();
                    if pressed && action.reason.is_none() && !action.busy {
                        pressed_at = Some(i);
                    }
                }
            });
        }
        (card_id, pressed_at)
    }

    /// The head: the title, its id and the state's chip 8 apart, the elapsed time at the end.
    fn head(&self, ui: &mut Ui, width: f32, ink: Color32, muted: Color32, elapsed: Option<i64>) {
        let t = tokens(ui.ctx());
        let gap = 8.0;
        let title_rich = TextRole::Body
            .rich(&t, &self.title)
            .variation("wght", t.weight(crate::Weight::Medium));
        let title_font = TextRole::Body.font(&t);
        let mono = crate::code_font(ui.ctx(), &t, TextRole::Help);
        let lay = |ui: &Ui, rich: egui::RichText, font: egui::FontId, room: f32| -> Arc<Galley> {
            let wrap = if room.is_finite() {
                TextWrapMode::Truncate
            } else {
                TextWrapMode::Extend
            };
            WidgetText::from(rich).into_galley(ui, Some(wrap), room.max(1.0), font)
        };
        let word = self.words.state(self.state).to_owned();
        let badge = lay(
            ui,
            TextRole::Badge.rich(&t, &word),
            TextRole::Badge.font(&t),
            f32::INFINITY,
        );
        // the chip: 6 in, the dot's 8 and 4, its words, 6 out
        let chip_w = 6.0 + 8.0 + 4.0 + badge.size().x + 6.0;
        let clock = elapsed.map(|ms| {
            let text = format_elapsed(ms);
            (
                lay(
                    ui,
                    egui::RichText::new(&text).font(mono.clone()),
                    mono.clone(),
                    f32::INFINITY,
                ),
                text,
            )
        });
        let clock_w = clock.as_ref().map_or(0.0, |(g, _)| g.size().x + gap);
        // the title shrinks once, the id twice, by their widths, as `shrink-[2]` does
        let title_n = lay(ui, title_rich.clone(), title_font.clone(), f32::INFINITY).size().x;
        let code_n = self.code.as_ref().map_or(0.0, |c| {
            lay(
                ui,
                egui::RichText::new(c).font(mono.clone()),
                mono.clone(),
                f32::INFINITY,
            )
            .size()
            .x
        });
        let code_gap = if self.code.is_some() { gap } else { 0.0 };
        let room = (width - chip_w - gap - clock_w - code_gap).max(2.0);
        let over = (title_n + code_n - room).max(0.0);
        let (title_w, code_w) = if over > 0.0 {
            let basis = title_n + 2.0 * code_n;
            (
                (title_n - over * title_n / basis).max(1.0),
                (code_n - over * 2.0 * code_n / basis).max(1.0),
            )
        } else {
            (title_n, code_n)
        };
        let title = lay(ui, title_rich, title_font, title_w + 0.5);
        let code = self.code.as_ref().map(|c| {
            lay(
                ui,
                egui::RichText::new(c).font(mono.clone()),
                mono.clone(),
                code_w + 0.5,
            )
        });
        // one line of `text.sm`, as tall as the chip at least
        let height = TextRole::Body.line_height(&t).max(20.0);
        let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
        let middle = |g: &Galley| rect.center().y - g.size().y / 2.0;
        let mut x = rect.left();
        let title_rect = Rect::from_min_size(pos2(x, middle(&title)), title.size());
        say(ui, "title", title_rect, egui::Role::Heading, &self.title);
        x += title.size().x;
        ui.painter().galley(title_rect.min, title, ink);
        if let (Some(code), Some(said)) = (code, &self.code) {
            x += gap;
            let at = Rect::from_min_size(pos2(x, middle(&code)), code.size());
            say(ui, "code", at, egui::Role::Label, said);
            x += code.size().x;
            ui.painter().galley(at.min, code, muted);
        }
        x += gap;
        let (tone, dot, live) = self.state.look();
        let chip_rect = Rect::from_min_size(pos2(x, rect.center().y - 10.0), vec2(chip_w, 20.0));
        say(ui, "state", chip_rect, egui::Role::Label, &word);
        // a child the head's row already holds, so the column's cursor stays under the row
        let mut chip_ui = ui.new_child(egui::UiBuilder::new().id_salt("state").max_rect(chip_rect));
        chip_ui.add(Chip::new(word).tone(tone).dot(t.color(dot), live));
        if let Some((galley, text)) = clock {
            let at = Rect::from_min_size(pos2(rect.right() - galley.size().x, middle(&galley)), galley.size());
            let hover = ui.interact(at, ui.unique_id().with("elapsed"), Sense::hover());
            let said = format!("{} {text}", self.words.elapsed);
            hover.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &said));
            hover.on_hover_text(&self.words.elapsed);
            ui.painter().galley(at.min, galley, muted);
        }
    }

    /// The line from who does it to what it is done to: each end's glyph and name 6 apart, an
    /// arrow 14 across in muted between them, 8 apart.
    fn line(&self, ui: &mut Ui, width: f32, ink: Color32, muted: Color32) {
        let t = tokens(ui.ctx());
        let font = TextRole::Body.font(&t);
        let icon = 14.0;
        let ends: Vec<&TaskEnd> = [self.from.as_ref(), self.to.as_ref()].into_iter().flatten().collect();
        let both = ends.len() == 2;
        let lay = |room: f32, name: &str| {
            let wrap = if room.is_finite() {
                TextWrapMode::Truncate
            } else {
                TextWrapMode::Extend
            };
            WidgetText::from(TextRole::Body.rich(&t, name)).into_galley(ui, Some(wrap), room.max(1.0), font.clone())
        };
        let lead = |end: &TaskEnd| end.glyph.as_ref().map_or(0.0, |g| g.side() + 6.0);
        let fixed: f32 = ends.iter().map(|e| lead(e)).sum::<f32>() + if both { 8.0 + icon + 8.0 } else { 0.0 };
        let naturals: Vec<f32> = ends.iter().map(|e| lay(f32::INFINITY, &e.name).size().x).collect();
        let total: f32 = naturals.iter().sum();
        let over = (total + fixed - width).max(0.0);
        let galleys: Vec<Arc<Galley>> = ends
            .iter()
            .zip(&naturals)
            .map(|(end, natural)| {
                if over > 0.0 {
                    lay((natural - over * natural / total).max(1.0) + 0.5, &end.name)
                } else {
                    lay(f32::INFINITY, &end.name)
                }
            })
            .collect();
        let height = TextRole::Body.line_height(&t);
        let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
        let said = ends
            .iter()
            .map(|e| e.name.as_str())
            .collect::<Vec<_>>()
            .join(&format!(" {} ", self.words.to));
        say(ui, "line", rect, egui::Role::Label, &said);
        let painter = ui.painter();
        let y = rect.center().y;
        let mut x = rect.left();
        for (i, (end, galley)) in ends.iter().zip(galleys).enumerate() {
            if i == 1 {
                x += 8.0;
                icons::paint(painter, pos2(x + icon / 2.0, y), Icon::ArrowRight, icon, muted);
                x += icon + 8.0;
            }
            match &end.glyph {
                Some(EndGlyph::Icon(glyph, color)) => {
                    icons::paint(painter, pos2(x + icon / 2.0, y), *glyph, icon, color.unwrap_or(ink));
                    x += icon + 6.0;
                }
                Some(EndGlyph::Track(glyph)) => {
                    let side = glyph.side();
                    glyph.paint(painter, pos2(x + side / 2.0, y), ink);
                    x += side + 6.0;
                }
                None => {}
            }
            let w = galley.size().x;
            painter.galley(pos2(x, y - galley.size().y / 2.0), galley, ink);
            x += w;
        }
    }
}

/// A piece a screen reader reads as `role` with `label`, over `rect`.
fn say(ui: &Ui, salt: &str, rect: Rect, role: egui::Role, label: &str) {
    let response = ui.interact(rect, ui.unique_id().with(salt), Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(role, true, label));
}
