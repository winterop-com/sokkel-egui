//! A station's departures as its board shows them, after sokkel-ui's `DepartureBoard` and
//! sokkel-design's `departure-board`.

use std::sync::Arc;

use egui::{Color32, CornerRadius, Galley, Id, Rect, Response, Sense, Stroke, Ui, UiBuilder, WidgetText, pos2, vec2};

use super::{LineBadge, LineBadgeSize, ServiceNoticeLine};
use crate::{Icon, TextRole, Tokens, Weight, icons, tokens};

/// How wide the board is before each row lays its stops, status and operator out in columns of
/// their own (sokkel-ui's `@2xl`, 42rem); narrower, the stops or note go under the destination.
pub const DEPARTURE_BOARD_WIDE: f32 = 672.0;
/// How wide the board is before its sides take 16 rather than 12 (sokkel-ui's `@3xl`, 48rem).
const ROOMY: f32 = 768.0;
/// The columns' gap (`gap-x-3`).
const GAP: f32 = 12.0;
/// The gap between a status word, its mark and the narrow row's track (`gap-2`).
const MARK_GAP: f32 = 8.0;
/// The track column's least width (`minmax(2.5rem, auto)`).
const TRACK_LEAST: f32 = 40.0;
/// The subtitle's gap after the title (`ms-2`).
const SUBTITLE_GAP: f32 = 8.0;
/// The head's padding above and below (`py-2`).
const HEAD_PAD_Y: f32 = 8.0;
/// The padding above and below the line saying how many more (`py-1.5`).
const MORE_PAD_Y: f32 = 6.0;
/// The empty board's padding above and below its words (`py-6`).
const EMPTY_PAD_Y: f32 = 24.0;
/// The weight of the lighter subtitle (`font-normal`).
const NORMAL: f32 = 400.0;

/// How a departure runs: on time; late, with a new time; cancelled; replaced, such as by a bus; or
/// leaving from another track than planned.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DepartureStatus {
    #[default]
    OnTime,
    Delayed,
    Cancelled,
    Replaced,
    Changed,
}

impl DepartureStatus {
    /// The status's name in sokkel-ui (`data-status`) and the contract's states.
    pub fn key(self) -> &'static str {
        match self {
            Self::OnTime => "onTime",
            Self::Delayed => "delayed",
            Self::Cancelled => "cancelled",
            Self::Replaced => "replaced",
            Self::Changed => "changed",
        }
    }

    /// The mark beside a status that changes the journey: a triangle cancelled, a bus replaced, an
    /// i on another track.
    pub fn mark(self) -> Option<Icon> {
        self.mark_with(None)
    }

    /// The mark beside this status in a departure given `tone`: a toned departure takes one
    /// whatever its status, a triangle for a critical one, an i for a warning one, unless the
    /// status names its own (a bus replaced, a triangle cancelled).
    pub fn mark_with(self, tone: Option<DepartureTone>) -> Option<Icon> {
        match (self, tone) {
            (Self::OnTime | Self::Delayed, None) => None,
            (Self::Replaced, _) => Some(Icon::Bus),
            (Self::Cancelled, _) | (_, Some(DepartureTone::Critical)) => Some(Icon::TriangleAlert),
            _ => Some(Icon::Info),
        }
    }
}

/// How loud a departure is beyond its status: one to watch, or one about to be lost. Its time, mark,
/// status word and note take the tone's ink (`warning-ink`, `critical-ink`), a critical mark
/// pulsing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DepartureTone {
    Warning,
    Critical,
}

impl DepartureTone {
    /// The tone's name in sokkel-ui (`data-tone`) and the contract's states.
    pub fn key(self) -> &'static str {
        match self {
            Self::Warning => "warning",
            Self::Critical => "critical",
        }
    }
}

/// One departure on the board.
#[derive(Clone, Debug)]
pub struct Departure {
    pub id: String,
    /// When it leaves, as the app writes it, such as 12:05.
    pub time: String,
    /// The new time, when it runs late: the planned one is struck through over it.
    pub expected: Option<String>,
    /// The line it runs as, drawn as its badge.
    pub line: Option<ServiceNoticeLine>,
    /// Where it goes.
    pub destination: String,
    /// Where it calls on the way, in order.
    pub via: Vec<String>,
    /// The track or platform it leaves from.
    pub track: Option<String>,
    pub status: DepartureStatus,
    /// What the status means, in the app's words, such as which stretch is cancelled: in the
    /// status's ink, in place of the stops.
    pub note: Option<String>,
    /// Who runs it, such as an operator's mark, at the row's end once the board is wide.
    pub operator: Option<WidgetText>,
    /// The row's own ink in place of the status's warning: its time, mark, word and note. Given to
    /// an on-time departure, it draws the mark and the note too.
    pub tone: Option<DepartureTone>,
    /// The row's own word in the status column, in place of the board's word for its status.
    pub status_word: Option<String>,
}

impl Departure {
    /// A departure keyed by `id`, leaving at `time` for `destination`, on time.
    pub fn new(id: impl Into<String>, time: impl Into<String>, destination: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            time: time.into(),
            expected: None,
            line: None,
            destination: destination.into(),
            via: Vec::new(),
            track: None,
            status: DepartureStatus::OnTime,
            note: None,
            operator: None,
            tone: None,
            status_word: None,
        }
    }

    /// Late, leaving at `expected` instead: its status becomes delayed.
    pub fn expected(mut self, expected: impl Into<String>) -> Self {
        self.expected = Some(expected.into());
        self.status = DepartureStatus::Delayed;
        self
    }

    pub fn line(mut self, line: ServiceNoticeLine) -> Self {
        self.line = Some(line);
        self
    }

    pub fn via(mut self, stops: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.via = stops.into_iter().map(Into::into).collect();
        self
    }

    pub fn track(mut self, track: impl Into<String>) -> Self {
        self.track = Some(track.into());
        self
    }

    pub fn status(mut self, status: DepartureStatus) -> Self {
        self.status = status;
        self
    }

    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    pub fn operator(mut self, operator: impl Into<WidgetText>) -> Self {
        self.operator = Some(operator.into());
        self
    }

    /// Draws its time, mark, word and note in `tone`'s ink, the critical mark pulsing; an on-time
    /// departure given a tone takes the mark and the note too.
    pub fn tone(mut self, tone: DepartureTone) -> Self {
        self.tone = Some(tone);
        self
    }

    /// The row's own word in the status column, in place of the board's word for its status.
    pub fn status_word(mut self, word: impl Into<String>) -> Self {
        self.status_word = Some(word.into());
        self
    }

    /// Late with a new time to show.
    fn late(&self) -> bool {
        self.status == DepartureStatus::Delayed && self.expected.is_some()
    }
}

/// The words a departure board says, each with an English default.
#[derive(Clone, Debug)]
pub struct DepartureBoardWords {
    pub title: String,
    /// The track column's head, and before a row's track to a screen reader.
    pub track: String,
    /// The status said in its column, by status.
    pub cancelled: String,
    pub replaced: String,
    pub changed: String,
    /// A late departure's status: `{time}` stands for its new time.
    pub delayed: String,
    /// Before the stops it calls at.
    pub via: String,
    /// Said where there is nothing to leave.
    pub empty: String,
    /// The last line where rows are left out: `{count}` stands for how many
    /// (`departureBoard.more`).
    pub more: String,
}

impl Default for DepartureBoardWords {
    fn default() -> Self {
        Self {
            title: "Departures".into(),
            track: "Track".into(),
            cancelled: "Cancelled".into(),
            replaced: "Replacement bus".into(),
            changed: "New track".into(),
            delayed: "New time {time}".into(),
            via: "via".into(),
            empty: "No departures".into(),
            more: "and {count} more".into(),
        }
    }
}

impl DepartureBoardWords {
    /// What a departure's status says, if anything: its own word where it has one, else nothing on
    /// time, nor late without a new time.
    pub fn status(&self, departure: &Departure) -> Option<String> {
        if let Some(word) = &departure.status_word {
            return Some(word.clone());
        }
        match departure.status {
            DepartureStatus::OnTime => None,
            DepartureStatus::Delayed => departure
                .expected
                .as_ref()
                .map(|time| self.delayed.replace("{time}", time)),
            DepartureStatus::Cancelled => Some(self.cancelled.clone()),
            DepartureStatus::Replaced => Some(self.replaced.clone()),
            DepartureStatus::Changed => Some(self.changed.clone()),
        }
    }

    /// The stops after the word via, joined by middle dots.
    pub fn stops(&self, via: &[String]) -> String {
        format!("{} {}", self.via, via.join(" · "))
    }

    /// The last line saying how many rows are left out, its thousands grouped.
    pub fn more(&self, count: usize) -> String {
        self.more.replace("{count}", &super::table::thousands(count))
    }
}

/// How many rows fit a room `room` tall, given each row's bottom edge from the room's top and the
/// height `line` of the line saying how many more there are, as sokkel-ui's `rowsThatFit`: every
/// row when all fit and nothing is left out beyond them (`more` 0), else as many as fit above that
/// line.
pub fn rows_that_fit(bottoms: &[f32], room: f32, line: f32, more: usize) -> usize {
    if more == 0 && bottoms.last().is_none_or(|&last| last <= room + 0.5) {
        return bottoms.len();
    }
    bottoms
        .iter()
        .position(|&bottom| bottom > room - line + 0.5)
        .unwrap_or(bottoms.len())
}

/// `Md` for a board in a page, `Lg` for a screen on a wall read from across a hall: its rows 56
/// tall in the page title's text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DepartureBoardSize {
    #[default]
    Md,
    Lg,
}

/// The text and lengths of a size, as sokkel-ui's `TEXT` table sets them.
struct Measures {
    time: TextRole,
    destination: TextRole,
    /// The destination's own weight, where the size sets one (`md`'s `font-medium`).
    destination_weight: Option<Weight>,
    aside: TextRole,
    head: TextRole,
    clock: TextRole,
    track_head: TextRole,
    row_least: f32,
    row_pad: f32,
    mark: f32,
    icon: f32,
    badge: LineBadgeSize,
}

impl DepartureBoardSize {
    fn measures(self) -> Measures {
        match self {
            Self::Md => Measures {
                time: TextRole::Body,
                destination: TextRole::Body,
                destination_weight: Some(Weight::Medium),
                aside: TextRole::Help,
                head: TextRole::SectionTitle,
                clock: TextRole::SectionTitle,
                track_head: TextRole::Help,
                row_least: 40.0,
                row_pad: 6.0,
                mark: 24.0,
                icon: 14.0,
                badge: LineBadgeSize::Md,
            },
            Self::Lg => Measures {
                time: TextRole::PageTitle,
                destination: TextRole::PageTitle,
                destination_weight: None,
                aside: TextRole::Body,
                head: TextRole::PageTitle,
                clock: TextRole::Statistic,
                track_head: TextRole::Body,
                row_least: 56.0,
                row_pad: 8.0,
                mark: 32.0,
                icon: 20.0,
                badge: LineBadgeSize::Lg,
            },
        }
    }
}

/// A text role's face with the weight and line height a piece sets.
#[derive(Clone, Copy)]
struct Face {
    size: f32,
    line_height: f32,
    tracking: f32,
    weight: f32,
}

impl Face {
    fn of(t: &Tokens, role: TextRole) -> Self {
        let spec = t.text(role.key());
        Self {
            size: spec.size,
            line_height: spec.line_height,
            tracking: spec.tracking,
            weight: spec.weight,
        }
    }

    fn weight(mut self, weight: f32) -> Self {
        self.weight = weight;
        self
    }

    /// `leading-tight`: lines 1.25 times the size.
    fn tight(mut self) -> Self {
        self.line_height = 1.25 * self.size;
        self
    }
}

/// How one piece of text is drawn.
#[derive(Clone, Copy)]
struct Ink {
    color: Color32,
    tabular: bool,
    struck: bool,
}

/// `text` in `face` and `ink`, on one line cut with an ellipsis at `width` when given.
fn galley(ui: &Ui, face: Face, text: &str, ink: Ink, width: Option<f32>) -> Arc<Galley> {
    let mut format = egui::TextFormat {
        font_id: egui::FontId::proportional(face.size),
        color: ink.color,
        line_height: Some(face.line_height),
        extra_letter_spacing: face.tracking * face.size,
        ..Default::default()
    };
    format.coords.push("wght", face.weight);
    if ink.struck {
        format.strikethrough = Stroke::new(1.0, ink.color);
    }
    let mut job = if ink.tabular {
        crate::tabular_job(ui.ctx(), text, format)
    } else {
        egui::text::LayoutJob::single_section(text.to_owned(), format)
    };
    if let Some(width) = width {
        job.wrap.max_width = width.max(0.0);
        job.wrap.max_rows = 1;
        job.wrap.break_anywhere = true;
    }
    ui.fonts_mut(|f| f.layout_job(job))
}

/// One row's pieces, laid out before the columns are known.
struct Row<'d> {
    departure: &'d Departure,
    time: Arc<Galley>,
    expected: Option<Arc<Galley>>,
    badge: Option<(LineBadge, egui::Vec2)>,
    /// The status said in its column (wide only).
    word: Option<Arc<Galley>>,
    said: Option<String>,
    mark: Option<Icon>,
    track: Option<Arc<Galley>>,
    /// The stops or the note, and its ink.
    aside: Option<(String, Color32)>,
    operator: Option<Arc<Galley>>,
    /// The row's own ink: its tone's, else the status's warning.
    own: Color32,
}

/// The columns' widths and where each starts.
struct Columns {
    x: [f32; 7],
    w: [f32; 7],
}

/// A station's departures as its board shows them, after sokkel-ui's `DepartureBoard`: a card
/// rounded by `radius-surface`, a head in primary with the title in semibold (a second title
/// beside it lighter), the track column's head over the track column and the clock at its end;
/// then one row a departure, a rule apart, every row on one grid so each column lines up down the
/// board. A row holds the time (a late one's struck through in muted-foreground over its new time
/// in warning-ink), the line's badge, the destination (struck through when cancelled), the status
/// in warning-ink with its round mark in warning, the track (in warning-ink when it changed), the
/// stops after the word via joined by middle dots in muted-foreground, which a troubled
/// departure's note takes the place of in warning-ink, and the operator's mark.
///
/// Under 672 of its own width ([`DEPARTURE_BOARD_WIDE`]) each row's stops or note go under its
/// destination, the mark and the track at its end, and the status is said only to a screen
/// reader. With nothing to leave, the board says so under its head. It takes no keys: each row is
/// one list item that says the whole departure.
///
/// A departure's [`tone`](Departure::tone) draws its time, mark, word and note in `warning-ink` or
/// `critical-ink`, the critical mark breathing with the live pulse (still with motion off), and
/// gives an on-time departure the mark too; its [`status_word`](Departure::status_word) takes the
/// board's word's place. With [`fit`](DepartureBoard::fit) the board fills the height it is given
/// and draws only the rows that fit it, then a line in muted-foreground saying how many more,
/// counting [`more`](DepartureBoard::more), the rows the app did not send.
pub struct DepartureBoard<'a> {
    id: Id,
    departures: &'a [Departure],
    subtitle: Option<String>,
    clock: Option<String>,
    show_via: bool,
    size: DepartureBoardSize,
    fit: bool,
    more: usize,
    words: DepartureBoardWords,
}

impl<'a> DepartureBoard<'a> {
    /// A board keyed by `id` showing `departures` in the order given.
    pub fn new(id: impl egui::AsIdSalt, departures: &'a [Departure]) -> Self {
        Self {
            id: Id::unique(id),
            departures,
            subtitle: None,
            clock: None,
            show_via: true,
            size: DepartureBoardSize::Md,
            fit: false,
            more: 0,
            words: DepartureBoardWords::default(),
        }
    }

    /// A second title beside the first, lighter, such as the same word in another language.
    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// The time, at the head's end.
    pub fn clock(mut self, clock: impl Into<String>) -> Self {
        self.clock = Some(clock.into());
        self
    }

    /// Whether the stops are shown; a troubled departure's note takes their place either way.
    pub fn show_via(mut self, show: bool) -> Self {
        self.show_via = show;
        self
    }

    pub fn size(mut self, size: DepartureBoardSize) -> Self {
        self.size = size;
        self
    }

    /// Fills the height it is given and draws only the rows that fit it, the last line saying how
    /// many more there are, as a board on a wall that never scrolls.
    pub fn fit(mut self, fit: bool) -> Self {
        self.fit = fit;
        self
    }

    /// Departures the app leaves out beyond those given, counted in the last line.
    pub fn more(mut self, more: usize) -> Self {
        self.more = more;
        self
    }

    pub fn words(mut self, words: DepartureBoardWords) -> Self {
        self.words = words;
        self
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let t = tokens(ui.ctx());
        let m = self.size.measures();
        let paint = |piece: &str| t.paint(&format!("departure-board.base.rest.{piece}"));
        let card = paint("container").and_then(|p| p.ground).unwrap_or(t.color("card"));
        let ink = paint("container")
            .and_then(|p| p.ink)
            .unwrap_or(t.color("card-foreground"));
        let head_ground = paint("head").and_then(|p| p.ground).unwrap_or(t.color("primary"));
        let head_ink = paint("head")
            .and_then(|p| p.ink)
            .unwrap_or(t.color("primary-foreground"));
        let rule = paint("row").and_then(|p| p.rule).unwrap_or(t.color("border"));
        let warning_ink = paint("status").and_then(|p| p.ink).unwrap_or(t.color("warning-ink"));
        let mark_ground = paint("mark").and_then(|p| p.ground).unwrap_or(t.color("warning-ink"));
        let mark_ink = paint("mark").and_then(|p| p.ink).unwrap_or(t.color("background"));
        let critical_ink = t
            .paint("departure-board.base.critical.status")
            .and_then(|p| p.ink)
            .unwrap_or(t.color("critical-ink"));
        let critical_mark = t.paint("departure-board.base.critical.mark");
        let critical_mark_ground = critical_mark.and_then(|p| p.ground).unwrap_or(t.color("critical-ink"));
        let critical_mark_ink = critical_mark.and_then(|p| p.ink).unwrap_or(t.color("background"));
        let more_ink = paint("more").and_then(|p| p.ink).unwrap_or(t.color("muted-foreground"));
        // a row's own ink: its tone's, else the status's warning
        let tone_ink = |tone: Option<DepartureTone>| match tone {
            Some(DepartureTone::Critical) => critical_ink,
            _ => warning_ink,
        };
        let muted = paint("via").and_then(|p| p.ink).unwrap_or(t.color("muted-foreground"));
        let empty_ink = paint("empty")
            .and_then(|p| p.ink)
            .unwrap_or(t.color("muted-foreground"));

        let width = ui.available_width();
        let wide = width >= DEPARTURE_BOARD_WIDE;
        let pad = if width >= ROOMY { 16.0 } else { 12.0 };
        let plain = |color| Ink {
            color,
            tabular: false,
            struck: false,
        };
        let figures = |color| Ink {
            color,
            tabular: true,
            struck: false,
        };
        let semibold = t.weight(Weight::Semibold);
        let time_face = Face::of(&t, m.time);
        let mut destination_face = Face::of(&t, m.destination);
        if let Some(weight) = m.destination_weight {
            destination_face = destination_face.weight(t.weight(weight));
        }
        let word_face = Face::of(&t, m.destination).weight(semibold);
        let track_face = time_face.weight(semibold);
        let aside_face = Face::of(&t, m.aside);

        // every row's pieces first, to size the columns they share
        let rows: Vec<Row> = self
            .departures
            .iter()
            .map(|departure| {
                let late = departure.late();
                let own = tone_ink(departure.tone);
                let time_ink = Ink {
                    color: if late {
                        muted
                    } else if departure.tone.is_some() {
                        own
                    } else {
                        ink
                    },
                    tabular: true,
                    struck: late,
                };
                let said = self.words.status(departure);
                let aside = match (&departure.note, departure.status) {
                    (Some(note), status) if status != DepartureStatus::OnTime || departure.tone.is_some() => {
                        Some((note.clone(), own))
                    }
                    _ if self.show_via && !departure.via.is_empty() => Some((self.words.stops(&departure.via), muted)),
                    _ => None,
                };
                let track_ink = if departure.status == DepartureStatus::Changed {
                    own
                } else {
                    ink
                };
                Row {
                    departure,
                    time: galley(ui, time_face.tight(), &departure.time, time_ink, None),
                    expected: departure
                        .expected
                        .as_ref()
                        .filter(|_| late)
                        .map(|expected| galley(ui, time_face.tight(), expected, figures(own), None)),
                    badge: departure.line.as_ref().map(|line| {
                        let mut badge = LineBadge::new(&line.code).size(m.badge);
                        if let Some(hue) = line.hue {
                            badge = badge.hue(hue);
                        }
                        if let Some(name) = &line.name {
                            badge = badge.name(name);
                        }
                        let size = badge.size_in(ui);
                        (badge, size)
                    }),
                    word: said
                        .as_ref()
                        .filter(|_| wide)
                        .map(|said| galley(ui, word_face, said, plain(own), None)),
                    said,
                    mark: departure.status.mark_with(departure.tone),
                    track: departure
                        .track
                        .as_ref()
                        .map(|track| galley(ui, track_face, track, figures(track_ink), None)),
                    aside,
                    own,
                    operator: departure.operator.clone().map(|operator| {
                        operator.into_galley(
                            ui,
                            Some(egui::TextWrapMode::Extend),
                            f32::INFINITY,
                            TextRole::Help.font(&t),
                        )
                    }),
                }
            })
            .collect();

        // with fit, only the rows that fit the height given under the head, then the line saying
        // how many more; each row's height as it will be laid out, its text one line each
        let more_line = Face::of(&t, m.aside).line_height + 2.0 * MORE_PAD_Y + 1.0;
        let mut rows = rows;
        let room = ui.available_height();
        let fitted = self.fit && room.is_finite();
        if fitted || self.more > 0 {
            let head_h = [
                Some(Face::of(&t, m.head).line_height),
                self.clock.as_ref().map(|_| Face::of(&t, m.clock).line_height),
                wide.then(|| Face::of(&t, m.track_head).line_height),
            ]
            .into_iter()
            .flatten()
            .fold(0.0, f32::max)
                + 2.0 * HEAD_PAD_Y;
            let mut bottom = 0.0;
            let bottoms: Vec<f32> = rows
                .iter()
                .enumerate()
                .map(|(i, row)| {
                    let aside = row.aside.as_ref().map_or(0.0, |_| aside_face.line_height);
                    let content = [
                        row.time.size().y + row.expected.as_ref().map_or(0.0, |g| g.size().y),
                        row.badge.as_ref().map_or(0.0, |(_, s)| s.y),
                        destination_face.line_height + if wide { 0.0 } else { aside },
                        row.word.as_ref().map_or(0.0, |g| g.size().y),
                        if row.mark.is_some() { m.mark } else { 0.0 },
                        row.track.as_ref().map_or(0.0, |g| g.size().y),
                        if wide { aside } else { 0.0 },
                        row.operator.as_ref().map_or(0.0, |g| g.size().y),
                    ]
                    .into_iter()
                    .fold(0.0, f32::max);
                    let border = if i > 0 { 1.0 } else { 0.0 };
                    bottom += (content + 2.0 * m.row_pad + border).max(m.row_least);
                    bottom
                })
                .collect();
            let room = if fitted { room - head_h } else { f32::INFINITY };
            rows.truncate(rows_that_fit(&bottoms, room, more_line, self.more));
        }
        let hidden = self.departures.len() - rows.len() + self.more;

        let track_head = wide.then(|| galley(ui, Face::of(&t, m.track_head), &self.words.track, plain(head_ink), None));
        let clock = self.clock.as_ref().map(|clock| {
            galley(
                ui,
                Face::of(&t, m.clock).weight(semibold),
                clock,
                figures(head_ink),
                None,
            )
        });

        // the columns: time, badge, destination, status, then track, stops and operator once wide
        let fold = |f: &dyn Fn(&Row) -> f32| rows.iter().map(f).fold(0.0_f32, f32::max);
        let time_w = fold(&|r| r.time.size().x.max(r.expected.as_ref().map_or(0.0, |e| e.size().x)));
        let badge_w = fold(&|r| r.badge.as_ref().map_or(0.0, |(_, size)| size.x));
        let track_w = |r: &Row| r.track.as_ref().map_or(0.0, |g| g.size().x);
        let mut columns = Columns {
            x: [0.0; 7],
            w: [0.0; 7],
        };
        columns.w[0] = time_w;
        columns.w[1] = badge_w;
        let count = if wide { 7 } else { 4 };
        if wide {
            columns.w[3] = fold(&|r| {
                let word = r.word.as_ref().map_or(0.0, |g| g.size().x);
                let mark = if r.mark.is_some() { m.mark } else { 0.0 };
                let between = if word > 0.0 && mark > 0.0 { MARK_GAP } else { 0.0 };
                word + between + mark
            });
            columns.w[4] = fold(&track_w)
                .max(TRACK_LEAST)
                .max(track_head.as_ref().map_or(0.0, |g| g.size().x));
            columns.w[6] = fold(&|r| r.operator.as_ref().map_or(0.0, |g| g.size().x));
        } else {
            columns.w[3] = fold(&|r| {
                let mark = if r.mark.is_some() { m.mark } else { 0.0 };
                let track = track_w(r);
                let between = if track > 0.0 && mark > 0.0 { MARK_GAP } else { 0.0 };
                mark + between + track
            })
            // the clock stands over the status column alone
            .max(clock.as_ref().map_or(0.0, |g| g.size().x));
        }
        let fixed: f32 = (0..count).filter(|&i| i != 2 && i != 5).map(|i| columns.w[i]).sum();
        let left = (width - 2.0 * pad - fixed - GAP * (count - 1) as f32).max(0.0);
        if wide {
            columns.w[2] = left / 2.2;
            columns.w[5] = left * 1.2 / 2.2;
        } else {
            columns.w[2] = left;
        }
        let mut x = pad;
        for i in 0..count {
            columns.x[i] = x;
            x += columns.w[i] + GAP;
        }
        let span = |from: usize, to: usize| columns.x[to] + columns.w[to] - columns.x[from];

        // the head
        let title_w = span(0, if wide { 3 } else { 2 });
        let title = {
            let face = Face::of(&t, m.head);
            let mut job = egui::text::LayoutJob::default();
            let format = |weight: f32, color: Color32| {
                let mut format = egui::TextFormat {
                    font_id: egui::FontId::proportional(face.size),
                    color,
                    line_height: Some(face.line_height),
                    extra_letter_spacing: face.tracking * face.size,
                    ..Default::default()
                };
                format.coords.push("wght", weight);
                format
            };
            job.append(&self.words.title, 0.0, format(semibold, head_ink));
            if let Some(subtitle) = &self.subtitle {
                // opacity-80 on the head's ink
                job.append(subtitle, SUBTITLE_GAP, format(NORMAL, head_ink.gamma_multiply(0.8)));
            }
            job.wrap.max_width = title_w;
            job.wrap.max_rows = 1;
            job.wrap.break_anywhere = true;
            ui.fonts_mut(|f| f.layout_job(job))
        };
        let head_content = [
            Some(title.size().y),
            clock.as_ref().map(|g| g.size().y),
            track_head.as_ref().map(|g| g.size().y),
        ]
        .into_iter()
        .flatten()
        .fold(0.0, f32::max);
        let head_h = head_content + 2.0 * HEAD_PAD_Y;

        // each row's height: its tallest piece between its padding, or the size's least
        let aside_galley = |row: &Row, width: f32| {
            row.aside
                .as_ref()
                .map(|(text, color)| galley(ui, aside_face, text, plain(*color), Some(width)))
        };
        let destination_galley = |row: &Row| {
            let cancelled = row.departure.status == DepartureStatus::Cancelled;
            let ink = Ink {
                color: if cancelled { muted } else { ink },
                tabular: false,
                struck: cancelled,
            };
            galley(
                ui,
                destination_face,
                &row.departure.destination,
                ink,
                Some(columns.w[2]),
            )
        };
        struct Laid {
            destination: Arc<Galley>,
            aside: Option<Arc<Galley>>,
            height: f32,
        }
        let laid: Vec<Laid> = rows
            .iter()
            .enumerate()
            .map(|(i, row)| {
                let destination = destination_galley(row);
                let aside = aside_galley(row, if wide { columns.w[5] } else { columns.w[2] });
                let time_h = row.time.size().y + row.expected.as_ref().map_or(0.0, |g| g.size().y);
                let destination_h = destination.size().y
                    + if wide {
                        0.0
                    } else {
                        aside.as_ref().map_or(0.0, |g| g.size().y)
                    };
                let mark_h = if row.mark.is_some() { m.mark } else { 0.0 };
                let content = [
                    time_h,
                    row.badge.as_ref().map_or(0.0, |(_, s)| s.y),
                    destination_h,
                    row.word.as_ref().map_or(0.0, |g| g.size().y),
                    mark_h,
                    row.track.as_ref().map_or(0.0, |g| g.size().y),
                    if wide {
                        aside.as_ref().map_or(0.0, |g| g.size().y)
                    } else {
                        0.0
                    },
                    row.operator.as_ref().map_or(0.0, |g| g.size().y),
                ]
                .into_iter()
                .fold(0.0, f32::max);
                let border = if i > 0 { 1.0 } else { 0.0 };
                Laid {
                    destination,
                    aside,
                    height: (content + 2.0 * m.row_pad + border).max(m.row_least),
                }
            })
            .collect();
        let empty = self.departures.is_empty().then(|| {
            galley(
                ui,
                Face::of(&t, TextRole::Body),
                &self.words.empty,
                plain(empty_ink),
                Some(width - 2.0 * pad),
            )
        });
        let more = (empty.is_none() && hidden > 0).then(|| {
            galley(
                ui,
                aside_face,
                &self.words.more(hidden),
                plain(more_ink),
                Some(width - 2.0 * pad),
            )
        });
        let body_h = match &empty {
            Some(g) => g.size().y + 2.0 * EMPTY_PAD_Y,
            None => {
                laid.iter().map(|l| l.height).sum::<f32>()
                    + more.as_ref().map_or(0.0, |g| {
                        g.size().y + 2.0 * MORE_PAD_Y + if rows.is_empty() { 0.0 } else { 1.0 }
                    })
            }
        };
        // fitted, the board fills the height it is given
        let height = if fitted { room } else { head_h + body_h };

        let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
        let surface = t.radius("surface");
        let mut board = ui.new_child(UiBuilder::new().id_salt(self.id).max_rect(rect));
        let title_said = match &self.subtitle {
            Some(subtitle) => format!("{} {subtitle}", self.words.title),
            None => self.words.title.clone(),
        };
        node(&board, egui::accesskit::Role::Region, &title_said, rect);
        let painter = board.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
        painter.rect_filled(rect, surface, card);
        let head = Rect::from_min_size(rect.min, vec2(width, head_h));
        painter.rect_filled(
            head,
            CornerRadius {
                nw: surface.nw,
                ne: surface.ne,
                sw: 0,
                se: 0,
            },
            head_ground,
        );
        let centered = |g: &Galley, top: f32, height: f32| top + (height - g.size().y) / 2.0;
        let at = |x: f32| rect.left() + x;
        let title_at = pos2(at(columns.x[0]), centered(&title, head.top(), head_h));
        say(
            &board,
            ("title", 0),
            Rect::from_min_size(title_at, title.size()),
            egui::Role::Heading,
            &title_said,
        );
        painter.galley(title_at, title, head_ink);
        if let Some(g) = track_head {
            let center = at(columns.x[4]) + columns.w[4] / 2.0;
            let place = pos2(center - g.size().x / 2.0, centered(&g, head.top(), head_h));
            say(
                &board,
                ("track", 0),
                Rect::from_min_size(place, g.size()),
                egui::Role::Label,
                &self.words.track,
            );
            painter.galley(place, g, head_ink);
        }
        if let (Some(g), Some(said)) = (clock, &self.clock) {
            let place = pos2(rect.right() - pad - g.size().x, centered(&g, head.top(), head_h));
            say(
                &board,
                ("clock", 0),
                Rect::from_min_size(place, g.size()),
                egui::Role::Label,
                said,
            );
            painter.galley(place, g, head_ink);
        }

        if let Some(g) = empty {
            let place = pos2(rect.center().x - g.size().x / 2.0, head.bottom() + EMPTY_PAD_Y);
            say(
                &board,
                ("empty", 0),
                Rect::from_min_size(place, g.size()),
                egui::Role::Label,
                &self.words.empty,
            );
            painter.galley(place, g, empty_ink);
            return response;
        }

        let list = Rect::from_min_max(pos2(rect.left(), head.bottom()), rect.max);
        let rows_ui = board.new_child(UiBuilder::new().id_salt("rows").max_rect(list));
        node(&rows_ui, egui::accesskit::Role::List, &self.words.title, list);
        let mut top = head.bottom();
        for (i, (row, laid)) in rows.into_iter().zip(laid).enumerate() {
            let row_rect = Rect::from_min_size(pos2(rect.left(), top), vec2(width, laid.height));
            top += laid.height;
            let border = if i > 0 { 1.0 } else { 0.0 };
            if i > 0 {
                painter.hline(row_rect.x_range(), row_rect.top() + 0.5, Stroke::new(1.0, rule));
            }
            // the content box: under the rule, inside the padding
            let inner_top = row_rect.top() + border + m.row_pad;
            let inner_h = row_rect.height() - border - 2.0 * m.row_pad;
            let middle = |h: f32| inner_top + (inner_h - h) / 2.0;

            // the time, a late one's planned time over its new one
            let time_h = row.time.size().y + row.expected.as_ref().map_or(0.0, |g| g.size().y);
            let mut y = middle(time_h);
            let time_size = row.time.size();
            painter.galley(pos2(at(columns.x[0]), y), row.time.clone(), ink);
            y += time_size.y;
            if let Some(g) = &row.expected {
                painter.galley(pos2(at(columns.x[0]), y), g.clone(), row.own);
            }

            let badge_rect = row
                .badge
                .as_ref()
                .map(|(badge, size)| badge.paint_at(&rows_ui, pos2(at(columns.x[1]), middle(size.y))));

            // the destination, and in a narrow room the stops or note under it
            let under = if wide { None } else { laid.aside.as_ref() };
            let stack = laid.destination.size().y + under.map_or(0.0, |g| g.size().y);
            let y = middle(stack);
            let destination_h = laid.destination.size().y;
            painter.galley(pos2(at(columns.x[2]), y), laid.destination.clone(), ink);
            if let Some(g) = under {
                painter.galley(pos2(at(columns.x[2]), y + destination_h), g.clone(), ink);
            }

            // the status column, from its end: wide the word then the mark, narrow the mark then the track
            let mut end = at(columns.x[3] + columns.w[3]);
            if !wide && let Some(g) = &row.track {
                painter.galley(pos2(end - g.size().x, middle(g.size().y)), g.clone(), ink);
                end -= g.size().x + MARK_GAP;
            }
            if let Some(icon) = row.mark {
                let center = pos2(end - m.mark / 2.0, inner_top + inner_h / 2.0);
                // a critical mark in critical-ink, breathing with the live pulse (still with motion off)
                let (ground, glyph) = match row.departure.tone {
                    Some(DepartureTone::Critical) => {
                        let pulse = super::freshness::live_pulse(&board);
                        (
                            critical_mark_ground.gamma_multiply(pulse),
                            critical_mark_ink.gamma_multiply(pulse),
                        )
                    }
                    _ => (mark_ground, mark_ink),
                };
                painter.circle_filled(center, m.mark / 2.0, ground);
                icons::paint(&painter, center, icon, m.icon, glyph);
                end -= m.mark + MARK_GAP;
            }
            if let Some(g) = &row.word {
                painter.galley(pos2(end - g.size().x, middle(g.size().y)), g.clone(), row.own);
            }

            if wide {
                if let Some(g) = &row.track {
                    let center = at(columns.x[4]) + columns.w[4] / 2.0;
                    painter.galley(pos2(center - g.size().x / 2.0, middle(g.size().y)), g.clone(), ink);
                }
                if let Some(g) = &laid.aside {
                    painter.galley(pos2(at(columns.x[5]), middle(g.size().y)), g.clone(), ink);
                }
                if let Some(g) = &row.operator {
                    let end = at(columns.x[6] + columns.w[6]);
                    painter.galley(pos2(end - g.size().x, middle(g.size().y)), g.clone(), ink);
                }
            }

            let said = row_said(&row);
            let response = say(&rows_ui, ("row", i), row_rect, egui::Role::ListItem, &said);
            // the line's name on hover over its badge, as the badge shows it standing alone
            if let (Some(rect), Some(name)) = (badge_rect, row.departure.line.as_ref().and_then(|l| l.name.as_ref()))
                && response.hovered()
                && rows_ui.rect_contains_pointer(rect)
            {
                response.on_hover_text(name);
            }
        }
        // the line saying how many more, a rule over it after the rows
        if let Some(g) = more {
            let border = if top > head.bottom() { 1.0 } else { 0.0 };
            let line = Rect::from_min_size(
                pos2(rect.left(), top),
                vec2(width, g.size().y + 2.0 * MORE_PAD_Y + border),
            );
            if border > 0.0 {
                painter.hline(line.x_range(), line.top() + 0.5, Stroke::new(1.0, rule));
            }
            say(
                &rows_ui,
                ("more", 0),
                line,
                egui::Role::ListItem,
                &self.words.more(hidden),
            );
            painter.galley(pos2(rect.left() + pad, line.top() + border + MORE_PAD_Y), g, more_ink);
        }
        response
    }
}

/// What a row says to a screen reader, in the order sokkel-ui's row reads: the time (a late one's
/// planned time, then its new one), the line, the destination, the track, the stops or note, the
/// operator, and the status.
fn row_said(row: &Row) -> String {
    let departure = row.departure;
    let mut parts = vec![departure.time.clone()];
    if departure.late()
        && let Some(expected) = &departure.expected
    {
        parts.push(expected.clone());
    }
    if let Some((badge, _)) = &row.badge {
        parts.push(badge.said());
    }
    parts.push(departure.destination.clone());
    if let Some(track) = &departure.track {
        parts.push(track.clone());
    }
    if let Some((aside, _)) = &row.aside {
        parts.push(aside.clone());
    }
    if let Some(operator) = &departure.operator {
        parts.push(operator.text().to_owned());
    }
    if let Some(said) = &row.said {
        parts.push(said.clone());
    }
    parts.join(", ")
}

/// A node for a screen reader over `rect`, holding what `ui` draws after it.
fn node(ui: &Ui, role: egui::accesskit::Role, label: &str, rect: Rect) {
    ui.ctx().accesskit_node_builder(ui.unique_id(), |node| {
        node.set_role(role);
        node.set_label(label.to_owned());
        node.set_bounds(egui::accesskit::Rect {
            x0: rect.min.x.into(),
            y0: rect.min.y.into(),
            x1: rect.max.x.into(),
            y1: rect.max.y.into(),
        });
    });
}

/// A piece a screen reader reads as `role` with `label`, over `rect`.
fn say(ui: &Ui, salt: (&str, usize), rect: Rect, role: egui::Role, label: &str) -> Response {
    let response = ui.interact(rect, ui.unique_id().with(salt), Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(role, true, label));
    response
}
