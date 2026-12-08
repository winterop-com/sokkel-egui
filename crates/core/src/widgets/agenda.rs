//! Several days' events as one list, after sokkel-ui's `Agenda`, and one day's events as a list,
//! after its `DayAgenda`: the calendar's agenda where a grid has no room.

use std::sync::Arc;

use egui::{
    Color32, CornerRadius, Galley, Id, Key, Rect, Response, Sense, TextWrapMode, Ui, WidgetInfo, WidgetText, pos2, vec2,
};

use super::emoji_picker::place;
use super::{CalendarEvent, PopoverAlign, PopoverSide, focus_ring_inset, is_phone, popup_frame};
use crate::{Day, Moment, TextRole, Tokens, Weight, tokens};

type Say<T> = Arc<dyn Fn(T) -> String + Send + Sync>;

/// The words every calendar view's list says, as sokkel-ui's `CalendarWords` (`calendar.*`), English
/// by default.
#[derive(Clone)]
pub struct CalendarViewWords {
    /// Said in the times' column of an all-day event (`calendar.allDay`).
    pub all_day: String,
    /// A time of day, by its minutes from midnight: `09:30`.
    pub time: Say<u32>,
    /// The line at now's name (`calendar.now`).
    pub now: String,
    /// Said by a day with nothing on it (`calendar.empty`).
    pub empty: String,
}

impl Default for CalendarViewWords {
    fn default() -> Self {
        Self {
            all_day: "All day".into(),
            time: Arc::new(|minutes| format!("{:02}:{:02}", minutes / 60, minutes % 60)),
            now: "Now".into(),
            empty: "Nothing scheduled".into(),
        }
    }
}

impl std::fmt::Debug for CalendarViewWords {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CalendarViewWords")
            .field("all_day", &self.all_day)
            .field("now", &self.now)
            .field("empty", &self.empty)
            .finish_non_exhaustive()
    }
}

/// The words an agenda says (`agenda.*`), English by default.
#[derive(Clone)]
pub struct AgendaWords {
    /// A day's head (`agenda.day`, en-US): `Thursday, December 3`.
    pub day: Say<Day>,
    pub today: String,
    pub tomorrow: String,
    /// Said when none of the days has anything on it.
    pub empty: String,
}

impl Default for AgendaWords {
    fn default() -> Self {
        Self {
            day: Arc::new(Day::full),
            today: "Today".into(),
            tomorrow: "Tomorrow".into(),
            empty: "Nothing scheduled".into(),
        }
    }
}

impl std::fmt::Debug for AgendaWords {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AgendaWords")
            .field("today", &self.today)
            .field("tomorrow", &self.tomorrow)
            .field("empty", &self.empty)
            .finish_non_exhaustive()
    }
}

/// What an agenda does with the days that have nothing on them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EmptyDays {
    /// Left out.
    #[default]
    Hide,
    /// Listed, each saying it is empty.
    Show,
}

/// What a press on an agenda's events did this frame.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AgendaResponse {
    /// The event pressed (by the pointer, or Enter or Space), by its index in the events given.
    pub pressed: Option<usize>,
    /// The id of the event whose details are open after this frame.
    pub open: Option<String>,
}

/// The events on `day`, by their index in `events`: the all-day ones covering it first, then the
/// timed ones touching it by when they start, as sokkel-ui's `eventsOn`.
pub fn events_on(events: &[CalendarEvent], day: Day) -> Vec<usize> {
    let from = Moment::new(day, 0, 0);
    let to = Moment::new(day.plus(1), 0, 0);
    let mut on: Vec<usize> = (0..events.len())
        .filter(|&i| {
            let event = &events[i];
            if event.all_day {
                event.start.day <= day && event.end.day >= day
            } else {
                event.start < to && event.end > from
            }
        })
        .collect();
    on.sort_by(|&a, &b| {
        let (a, b) = (&events[a], &events[b]);
        b.all_day.cmp(&a.all_day).then(a.start.cmp(&b.start))
    });
    on
}

/// What an event's details hold, drawn by the app.
type DetailFn<'a> = dyn FnMut(&mut Ui, &CalendarEvent) + 'a;
type Detail<'a> = Box<DetailFn<'a>>;

/// A row's paddings and columns, after the web's `px-3 py-2`, `gap-3`, `w-12` and `w-1`.
const PAD_X: f32 = 12.0;
const PAD_Y: f32 = 8.0;
const GAP: f32 = 12.0;
const TIMES: f32 = 48.0;
const BAR: f32 = 4.0;
/// A day's head: `py-2` around a line of the action text, and its rule under it.
const HEAD: f32 = 8.0 + 20.0 + 8.0 + 1.0;
/// The details' width (`w-80`), padding (`p-3.5`), gap (`gap-3`) and distance from the event
/// (`sideOffset`).
const DETAILS: f32 = 320.0;
const DETAILS_PAD: f32 = 14.0;
const DETAILS_GAP: f32 = 12.0;
const DETAILS_OFFSET: f32 = 6.0;

/// One day's events as a list, after sokkel-ui's `DayAgenda`: the day view where a grid has no
/// room, as on a phone. All-day events first, then each timed one; each a row a finger tall at
/// least, `px-3 py-2`: its times in a 48 column in the help role (the start in foreground over the
/// end in muted-foreground, or All day), its calendar's kind color as a 4 bar, rounded, from 2
/// under the row's top to its foot, then its title in the action role and its detail under it in
/// the help role in muted-foreground, cut short. A row is a button: hover on the hover ground,
/// open on secondary, a muted event at 60% with its title struck through, and the focus ring inside
/// it from the keyboard only. On today a line in critical marks where now falls among them, the
/// time before it in critical-ink. With nothing on the day, `calendar.empty` in muted-foreground,
/// centered. Pressing an event opens its details (see [`DayAgenda::detail`]) and reports it.
pub struct DayAgenda<'a> {
    id: Id,
    day: Day,
    events: &'a [CalendarEvent],
    now: Option<Moment>,
    detail: Option<Detail<'a>>,
    open_event: Option<&'a mut Option<String>>,
    words: CalendarViewWords,
}

impl<'a> DayAgenda<'a> {
    pub fn new(id_salt: impl std::hash::Hash + std::fmt::Debug, day: Day, events: &'a [CalendarEvent]) -> Self {
        Self {
            id: Id::unique(("sokkel-day-agenda", id_salt)),
            day,
            events,
            now: None,
            detail: None,
            open_event: None,
            words: CalendarViewWords::default(),
        }
    }

    /// The current time, for the line at now.
    pub fn now(mut self, now: Moment) -> Self {
        self.now = Some(now);
        self
    }

    /// What an event's details hold, drawn in a popover under it; pressing an event opens them.
    pub fn detail(mut self, detail: impl FnMut(&mut Ui, &CalendarEvent) + 'a) -> Self {
        self.detail = Some(Box::new(detail));
        self
    }

    /// The id of the event whose details are open, held from outside.
    pub fn open_event(mut self, open: &'a mut Option<String>) -> Self {
        self.open_event = Some(open);
        self
    }

    pub fn words(mut self, words: CalendarViewWords) -> Self {
        self.words = words;
        self
    }

    pub fn show(mut self, ui: &mut Ui) -> AgendaResponse {
        let mut open = held_open(ui, self.id, self.open_event.as_deref());
        let mut hits = Vec::new();
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
            let list = List {
                events: self.events,
                now: self.now,
                words: &self.words,
                open: &open,
                clear: 0.0,
            };
            list.show(ui, self.day, 32.0, &mut hits);
        });
        let pressed = details(ui, self.id, self.events, &hits, &mut open, self.detail.as_deref_mut());
        keep_open(ui, self.id, self.open_event, &open);
        AgendaResponse { pressed, open }
    }
}

/// Several days' events as one list, a calendar's agenda, after sokkel-ui's `Agenda`: each day
/// under its head, then its events as [`DayAgenda`] lists them. A head is the day (`words.day`) in
/// the action text, today's in primary-ink, with Today or Tomorrow after it in the help role in
/// muted-foreground, `px-3 py-2` on the background over a rule in border; it stays at the top of
/// the scrolling container while its day's events pass under it, the next day's head pushing it up.
/// Days with nothing on them are left out, or with [`EmptyDays::Show`] listed with `calendar.empty`
/// under their heads; when no day has anything, `words.empty` alone. As wide as its container; the
/// app scrolls it.
pub struct Agenda<'a> {
    id: Id,
    days: &'a [Day],
    events: &'a [CalendarEvent],
    now: Option<Moment>,
    empty_days: EmptyDays,
    detail: Option<Detail<'a>>,
    open_event: Option<&'a mut Option<String>>,
    words: AgendaWords,
    calendar_words: CalendarViewWords,
}

impl<'a> Agenda<'a> {
    pub fn new(id_salt: impl std::hash::Hash + std::fmt::Debug, days: &'a [Day], events: &'a [CalendarEvent]) -> Self {
        Self {
            id: Id::unique(("sokkel-agenda", id_salt)),
            days,
            events,
            now: None,
            empty_days: EmptyDays::Hide,
            detail: None,
            open_event: None,
            words: AgendaWords::default(),
            calendar_words: CalendarViewWords::default(),
        }
    }

    /// The current time, for Today, Tomorrow and the line at now.
    pub fn now(mut self, now: Moment) -> Self {
        self.now = Some(now);
        self
    }

    /// The days with nothing on them: left out (by default), or listed.
    pub fn empty_days(mut self, empty_days: EmptyDays) -> Self {
        self.empty_days = empty_days;
        self
    }

    /// What an event's details hold, drawn in a popover under it; pressing an event opens them.
    pub fn detail(mut self, detail: impl FnMut(&mut Ui, &CalendarEvent) + 'a) -> Self {
        self.detail = Some(Box::new(detail));
        self
    }

    /// The id of the event whose details are open, held from outside.
    pub fn open_event(mut self, open: &'a mut Option<String>) -> Self {
        self.open_event = Some(open);
        self
    }

    pub fn words(mut self, words: AgendaWords) -> Self {
        self.words = words;
        self
    }

    /// The words of each day's list, as [`DayAgenda`] takes them.
    pub fn calendar_words(mut self, words: CalendarViewWords) -> Self {
        self.calendar_words = words;
        self
    }

    pub fn show(mut self, ui: &mut Ui) -> AgendaResponse {
        let t = tokens(ui.ctx());
        let mut open = held_open(ui, self.id, self.open_event.as_deref());
        let listed: Vec<(Day, bool)> = self
            .days
            .iter()
            .map(|&day| (day, events_on(self.events, day).is_empty()))
            .filter(|&(_, empty)| self.empty_days == EmptyDays::Show || !empty)
            .collect();
        if self.empty_days == EmptyDays::Hide && listed.is_empty() {
            ui.scope(|ui| {
                ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
                empty_line(ui, &t, &self.words.empty, 32.0);
            });
            keep_open(ui, self.id, self.open_event, &open);
            return AgendaResponse { pressed: None, open };
        }
        let mut hits = Vec::new();
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
            let width = ui.available_width();
            let left = ui.max_rect().left();
            let mut heads = Vec::new();
            for &(day, _) in &listed {
                let top = ui.cursor().top();
                let today = self.now.is_some_and(|now| now.day == day);
                let tomorrow = self.now.is_some_and(|now| now.day.plus(1) == day);
                let said = (self.words.day)(day);
                let tag = if today {
                    Some(self.words.today.as_str())
                } else if tomorrow {
                    Some(self.words.tomorrow.as_str())
                } else {
                    None
                };
                let date = galley(
                    ui,
                    TextRole::Action.rich(&t, &said),
                    TextRole::Action,
                    &t,
                    TextWrapMode::Truncate,
                    width - 2.0 * PAD_X,
                );
                let tag_galley = tag.map(|tag| {
                    galley(
                        ui,
                        TextRole::Help.rich(&t, tag),
                        TextRole::Help,
                        &t,
                        TextWrapMode::Extend,
                        f32::INFINITY,
                    )
                });
                let (_, head) = ui.allocate_exact_size(vec2(width, HEAD), Sense::hover());
                let name = match tag {
                    Some(tag) => format!("{said}, {tag}"),
                    None => said,
                };
                head.widget_info(|| WidgetInfo::labeled(egui::Role::Heading, true, &name));
                let list = List {
                    events: self.events,
                    now: self.now,
                    words: &self.calendar_words,
                    open: &open,
                    clear: HEAD,
                };
                list.show(ui, day, 12.0, &mut hits);
                heads.push((top, ui.cursor().top(), date, tag_galley, today));
            }
            // the heads stick at the top while their day's events scroll under them, the next one
            // pushing the last up, on the background over the events
            let view = ui.clip_rect().top();
            for (index, (top, foot, date, tag, today)) in heads.into_iter().enumerate() {
                let y = view.max(top).min(foot - HEAD);
                let band = Rect::from_min_size(pos2(left, y), vec2(width, HEAD));
                let painter = ui.painter();
                painter.rect_filled(band, 0.0, t.color("background"));
                painter.hline(
                    band.x_range(),
                    band.bottom() - 0.5,
                    egui::Stroke::new(1.0, t.color("border")),
                );
                let ink = if today {
                    t.color("primary-ink")
                } else {
                    t.color("foreground")
                };
                let at = pos2(band.left() + PAD_X, band.top() + PAD_Y);
                let base = baseline(&date);
                let after = date.size().x;
                painter.galley(at, date, ink);
                if let Some(tag) = tag {
                    let y = at.y + base - baseline(&tag);
                    painter.galley(pos2(at.x + after + 8.0, y), tag, t.color("muted-foreground"));
                }
                if y > top {
                    // the events under it are not reached through it
                    let _ = ui.interact(band, self.id.with(("head", index)), Sense::CLICK);
                }
            }
        });
        let pressed = details(ui, self.id, self.events, &hits, &mut open, self.detail.as_deref_mut());
        keep_open(ui, self.id, self.open_event, &open);
        AgendaResponse { pressed, open }
    }
}

/// The open event, held from outside or by the list.
fn held_open(ui: &Ui, id: Id, held: Option<&Option<String>>) -> Option<String> {
    match held {
        Some(open) => open.clone(),
        None => ui.data(|d| d.get_temp::<Option<String>>(id.with("open"))).flatten(),
    }
}

fn keep_open(ui: &Ui, id: Id, held: Option<&mut Option<String>>, open: &Option<String>) {
    match held {
        Some(held) => held.clone_from(open),
        None => ui.data_mut(|d| {
            d.insert_temp(id.with("open"), open.clone());
        }),
    }
}

/// An event's row as drawn this frame.
struct Hit {
    index: usize,
    response: Response,
}

/// One day's list as an agenda draws it.
struct List<'b> {
    events: &'b [CalendarEvent],
    now: Option<Moment>,
    words: &'b CalendarViewWords,
    open: &'b Option<String>,
    /// How much over a row stays covered (a head stuck at the top), to keep a row reached by the
    /// keyboard clear of it.
    clear: f32,
}

impl List<'_> {
    /// The day's events, `py-1`, or its empty line `pad` over and under.
    fn show(&self, ui: &mut Ui, day: Day, pad: f32, hits: &mut Vec<Hit>) {
        let t = tokens(ui.ctx());
        let list = events_on(self.events, day);
        if list.is_empty() {
            empty_line(ui, &t, &self.words.empty, pad);
            return;
        }
        let now_at = self.now.filter(|now| now.day == day).map(|now| {
            list.iter()
                .position(|&i| !self.events[i].all_day && self.events[i].start > now)
                .unwrap_or(list.len())
        });
        ui.add_space(4.0);
        for (k, &index) in list.iter().enumerate() {
            if now_at == Some(k) {
                self.now_line(ui, &t);
            }
            let response = self.row(ui, &t, index);
            hits.push(Hit { index, response });
        }
        if now_at == Some(list.len()) {
            self.now_line(ui, &t);
        }
        ui.add_space(4.0);
    }

    fn row(&self, ui: &mut Ui, t: &Tokens, index: usize) -> Response {
        let event = &self.events[index];
        let width = ui.available_width();
        let fade = |c: Color32| if event.muted { c.gamma_multiply(0.6) } else { c };
        let help = |ui: &Ui, text: &str, wrap: TextWrapMode, room: f32| {
            galley(ui, TextRole::Help.rich(t, text), TextRole::Help, t, wrap, room)
        };
        let times: Vec<(Arc<Galley>, Color32)> = if event.all_day {
            vec![(
                help(ui, &self.words.all_day, TextWrapMode::Wrap, TIMES),
                t.color("muted-foreground"),
            )]
        } else {
            vec![
                (
                    help(ui, &(self.words.time)(event.start.minutes), TextWrapMode::Extend, TIMES),
                    t.color("foreground"),
                ),
                (
                    help(ui, &(self.words.time)(event.end.minutes), TextWrapMode::Extend, TIMES),
                    t.color("muted-foreground"),
                ),
            ]
        };
        let room = (width - 2.0 * PAD_X - TIMES - GAP - BAR - GAP).max(1.0);
        let mut title = TextRole::Action
            .rich(t, &event.title)
            .color(fade(t.color("foreground")));
        if event.muted {
            title = title.strikethrough();
        }
        let title = galley(ui, title, TextRole::Action, t, TextWrapMode::Wrap, room);
        let detail = event
            .detail
            .as_deref()
            .map(|detail| help(ui, detail, TextWrapMode::Truncate, room));
        let times_tall: f32 = times.iter().map(|(g, _)| g.size().y).sum();
        let content_tall = title.size().y + detail.as_ref().map_or(0.0, |d| d.size().y);
        let height = t
            .length("spacing-finger")
            .max(2.0 * PAD_Y + times_tall.max(content_tall));
        let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
        let mut name: Vec<String> = if event.all_day {
            vec![self.words.all_day.clone()]
        } else {
            vec![
                (self.words.time)(event.start.minutes),
                (self.words.time)(event.end.minutes),
            ]
        };
        name.push(event.title.clone());
        name.extend(event.detail.clone());
        response.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, name.join(" ")));
        if response.gained_focus() {
            ui.scroll_to_rect(rect.with_min_y(rect.top() - self.clear), None);
        }
        let painter = ui.painter();
        if self.open.as_deref() == Some(event.id.as_str()) {
            painter.rect_filled(rect, 0.0, fade(t.color("secondary")));
        } else if response.hovered() {
            painter.rect_filled(rect, 0.0, fade(t.color("hover")));
        }
        let mut y = rect.top() + PAD_Y;
        for (galley, ink) in times {
            let tall = galley.size().y;
            painter.galley(pos2(rect.left() + PAD_X, y), galley, fade(ink));
            y += tall;
        }
        let bar_x = rect.left() + PAD_X + TIMES + GAP;
        let bar = Rect::from_min_max(
            pos2(bar_x, rect.top() + PAD_Y + 2.0),
            pos2(bar_x + BAR, rect.bottom() - PAD_Y),
        );
        painter.rect_filled(
            bar,
            CornerRadius::same(2),
            fade(t.color(&format!("kind-{}", event.color))),
        );
        let x = bar.right() + GAP;
        let title_tall = title.size().y;
        painter.galley(pos2(x, rect.top() + PAD_Y), title, fade(t.color("foreground")));
        if let Some(detail) = detail {
            painter.galley(
                pos2(x, rect.top() + PAD_Y + title_tall),
                detail,
                fade(t.color("muted-foreground")),
            );
        }
        focus_ring_inset(painter, t, rect, CornerRadius::ZERO, &response);
        response
    }

    /// The line at now: `px-3 py-1`, the time in the help role at medium weight in critical-ink in
    /// the times' column, then a 2 line in critical from 8 after it to the row's end, an 8 dot at
    /// its start.
    fn now_line(&self, ui: &mut Ui, t: &Tokens) {
        let Some(now) = self.now else { return };
        let width = ui.available_width();
        let time = galley(
            ui,
            TextRole::Help
                .rich(t, (self.words.time)(now.minutes))
                .variation("wght", t.weight(Weight::Medium)),
            TextRole::Help,
            t,
            TextWrapMode::Extend,
            f32::INFINITY,
        );
        let height = 4.0 + TextRole::Help.line_height(t) + 4.0;
        let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
        response.widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, &self.words.now));
        let painter = ui.painter();
        let cy = rect.center().y;
        painter.galley(
            pos2(rect.left() + PAD_X, cy - time.size().y / 2.0),
            time,
            t.color("critical-ink"),
        );
        let from = rect.left() + PAD_X + TIMES + 8.0;
        let line = Rect::from_min_max(pos2(from, cy - 1.0), pos2(rect.right() - PAD_X, cy + 1.0));
        painter.rect_filled(line, 0.0, t.color("critical"));
        painter.circle_filled(pos2(from, cy), 4.0, t.color("critical"));
    }
}

/// A line saying there is nothing, in muted-foreground, centered, `pad` over and under.
fn empty_line(ui: &mut Ui, t: &Tokens, words: &str, pad: f32) {
    let width = ui.available_width();
    let said = galley(
        ui,
        TextRole::Body.rich(t, words),
        TextRole::Body,
        t,
        TextWrapMode::Wrap,
        (width - 2.0 * PAD_X).max(1.0),
    );
    let (rect, response) = ui.allocate_exact_size(vec2(width, 2.0 * pad + said.size().y), Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, words));
    ui.painter().galley(
        pos2(rect.center().x - said.size().x / 2.0, rect.top() + pad),
        said,
        t.color("muted-foreground"),
    );
}

fn galley(ui: &Ui, rich: egui::RichText, role: TextRole, t: &Tokens, wrap: TextWrapMode, room: f32) -> Arc<Galley> {
    WidgetText::from(rich).into_galley(ui, Some(wrap), room, role.font(t))
}

/// A galley's first baseline, from its top.
fn baseline(galley: &Galley) -> f32 {
    galley
        .rows
        .first()
        .and_then(|row| row.row.glyphs.first().map(|g| row.pos.y + g.pos.y))
        .unwrap_or(galley.size().y)
}

/// The event pressed this frame, and its details: a press opens them (or shuts them, pressed
/// again) when there are any, in a popover under the event on a popup's look, 320 wide (the
/// window less the overlay inset each side on a phone), 14 padded; Escape shuts them with the focus
/// back on the event, and so does a press away from them.
fn details(
    ui: &Ui,
    id: Id,
    events: &[CalendarEvent],
    hits: &[Hit],
    open: &mut Option<String>,
    detail: Option<&mut DetailFn<'_>>,
) -> Option<usize> {
    let ctx = ui.ctx().clone();
    let anchor_key = id.with("anchor");
    let mut pressed = None;
    for hit in hits {
        if hit.response.clicked() {
            pressed = Some(hit.index);
            if detail.is_some() {
                let event = &events[hit.index];
                if open.as_deref() == Some(event.id.as_str()) {
                    *open = None;
                } else {
                    *open = Some(event.id.clone());
                    ctx.data_mut(|d| d.insert_temp(anchor_key, hit.response.id));
                }
                ctx.request_repaint();
            }
        }
    }
    let Some(detail) = detail else {
        return pressed;
    };
    let Some(open_id) = open.clone() else {
        return pressed;
    };
    let anchor_id: Option<Id> = ctx.data(|d| d.get_temp(anchor_key));
    let anchor = hits
        .iter()
        .find(|hit| Some(hit.response.id) == anchor_id && events[hit.index].id == open_id)
        .or_else(|| hits.iter().find(|hit| events[hit.index].id == open_id));
    let Some(anchor) = anchor else {
        return pressed;
    };
    let event = &events[anchor.index];
    let t = tokens(&ctx);
    let inset = t.density("overlay-inset");
    let window = ctx.content_rect();
    let width = if is_phone(&ctx) {
        window.width() - 2.0 * inset
    } else {
        DETAILS
    };
    let area_id = id.with("details");
    let size = ctx
        .memory(|m| m.area_rect(area_id))
        .map_or(vec2(width, 120.0), |rect| vec2(width, rect.height()));
    let at = place(
        anchor.response.rect,
        size,
        window,
        PopoverSide::Bottom,
        PopoverAlign::Start,
        DETAILS_OFFSET,
        inset,
    );
    let area = egui::Area::new(area_id)
        .order(egui::Order::Foreground)
        .fixed_pos(at)
        .show(&ctx, |ui| {
            popup_frame(&t)
                .inner_margin(egui::Margin::same(DETAILS_PAD as i8))
                .show(ui, |ui| {
                    let inner = width - 2.0 - 2.0 * DETAILS_PAD;
                    ui.set_width(inner);
                    ui.set_max_width(inner);
                    ui.spacing_mut().item_spacing.y = DETAILS_GAP;
                    detail(ui, event);
                });
        });
    area.response
        .widget_info(|| WidgetInfo::labeled(egui::Role::Dialog, true, &event.title));
    let escape = ui.input(|i| i.key_pressed(Key::Escape));
    let away = pressed.is_none()
        && ui.input(|i| i.pointer.any_pressed())
        && ctx.pointer_interact_pos().is_some_and(|at| {
            !area.response.rect.contains(at) && !hits.iter().any(|hit| hit.response.rect.contains(at))
        });
    if escape || away {
        *open = None;
        if escape {
            anchor.response.request_focus();
        }
        ctx.request_repaint();
    }
    pressed
}
