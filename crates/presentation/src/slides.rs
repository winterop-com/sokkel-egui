//! The slide layouts, after sokkel-ui's presentation package: a free slide, a title, a statement or
//! a big number, a quote, numbered steps, a comparison and a picture with a lower third. Each is
//! laid out on the stage's canvas (`slide-look.ts`'s sizes, on 1024 by 576) and drawn at the
//! stage's scale, so it keeps its share of the slide at any size.

use std::sync::Arc;

use egui::accesskit::AriaCurrent;
use egui::{Color32, Galley, Id, Painter, Pos2, Rect, Role, TextureId, Ui, UiBuilder, Vec2, pos2, vec2};
use sokkel_egui::{Catalog, Icon, Tokens, Weight, icons, tokens};

use crate::kicker::{Kicker, VideoOverlaySize, VideoOverlayTone};
use crate::lower_third::LowerThird;
use crate::stage::{
    Piece, SlideView, Words, eased, galley_rect, ink, place, radius_at, read, read_heading, reading_in, reveal_time,
};

/// A slide's headline setting: `text.display` at 700 in the stage's ink, balanced.
fn headline_words(t: &Tokens, part: &str) -> Words {
    Words::scale(
        t,
        "display",
        ink(
            t,
            &format!("{part}.base.rest.headline"),
            Piece::Ink,
            "terminal-foreground",
        ),
    )
    .weight(t.weight(Weight::Bold))
    .balance()
}

/// A muted line under a headline: `text.page` in `terminal-muted`.
fn subtitle_words(t: &Tokens, key: &str) -> Words {
    Words::scale(t, "page", ink(t, key, Piece::Ink, "terminal-muted"))
}

/// The kicker and the headline at the top of a slide, 8 apart, from `frame`'s top: where they end.
/// A screen reader reads the kicker as a line and the headline as a heading, as the web's `h2`.
fn header(ui: &Ui, view: &SlideView, kicker: Option<&str>, headline: Option<&str>, frame: Rect) -> f32 {
    let t = tokens(ui.ctx());
    let scale = view.canvas.scale;
    let painter = ui.painter();
    let id = ui.scope_id().with("slide-header");
    let mut y = frame.top();
    if let Some(kicker) = kicker {
        let galley = Kicker::new(kicker).galley(ui, scale, frame.width());
        let height = galley.size().y;
        let at = pos2(frame.left(), y);
        read(
            ui,
            view,
            id.with("kicker"),
            galley_rect(&galley, at),
            Role::Label,
            kicker,
        );
        painter.galley(at, galley, Color32::PLACEHOLDER);
        y += height;
    }
    if let Some(headline) = headline {
        if kicker.is_some() {
            y += view.canvas.px(8.0);
        }
        // every layout's headline reads the free slide's paint, the one sokkel-design resolves
        let galley = headline_words(&t, "slide").lay(ui, headline, scale, frame.width());
        let height = galley.size().y;
        let at = pos2(frame.left(), y);
        read_heading(ui, view, id.with("headline"), galley_rect(&galley, at), headline, 2);
        painter.galley(at, galley, Color32::PLACEHOLDER);
        y += height;
    }
    y
}

/// What a line says to a screen reader: its words, and the heading's level when it is one.
struct Said {
    words: String,
    heading: Option<usize>,
}

impl Said {
    fn line(words: &str) -> Option<Self> {
        Some(Self {
            words: words.to_owned(),
            heading: None,
        })
    }

    fn heading(words: &str, level: usize) -> Option<Self> {
        Some(Self {
            words: words.to_owned(),
            heading: Some(level),
        })
    }
}

/// A column of laid-out lines, `gap` apart, each with what it says to a screen reader.
struct Column {
    lines: Vec<(Arc<Galley>, Option<Said>)>,
    gaps: Vec<f32>,
}

impl Column {
    fn new() -> Self {
        Self {
            lines: Vec::new(),
            gaps: Vec::new(),
        }
    }

    /// A line after the last, `gap` below it (no gap before the first), saying `said`.
    fn push(&mut self, galley: Arc<Galley>, gap: f32, said: Option<Said>) {
        self.gaps.push(if self.lines.is_empty() { 0.0 } else { gap });
        self.lines.push((galley, said));
    }

    fn height(&self) -> f32 {
        self.lines.iter().map(|(g, _)| g.size().y).sum::<f32>() + self.gaps.iter().sum::<f32>()
    }

    /// Paint the lines from `top` down, each starting at `left` of `width` (or centered on it), and
    /// give each to a screen reader in that order, as `id` with its place.
    fn paint(self, ui: &Ui, view: &SlideView, id: Id, left: f32, top: f32, width: f32) {
        let painter = ui.painter();
        let mut y = top;
        for (index, ((galley, said), gap)) in self.lines.into_iter().zip(self.gaps).enumerate() {
            y += gap;
            let height = galley.size().y;
            let at = place(&galley, left, y, width);
            if let Some(said) = said {
                let rect = galley_rect(&galley, at);
                match said.heading {
                    Some(level) => read_heading(ui, view, id.with(index), rect, &said.words, level),
                    None => {
                        read(ui, view, id.with(index), rect, Role::Label, &said.words);
                    }
                }
            }
            painter.galley(at, galley, Color32::PLACEHOLDER);
            y += height;
        }
    }
}

/// The app's drawing in a free slide's body: the body's `Ui` (its max rect the body) and the view.
type Body<'a> = Box<dyn FnOnce(&mut Ui, &SlideView) + 'a>;

/// A free slide, after sokkel-ui's `Slide`: its kicker and headline at the top, as every layout
/// draws them, and the app's own drawing in the rest of the slide, 32 under them, such as a chart
/// sized to the room it is given.
#[must_use = "show it with `.show(ui, view)`"]
pub struct Slide<'a> {
    kicker: Option<String>,
    headline: Option<String>,
    body: Option<Body<'a>>,
}

impl Default for Slide<'_> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> Slide<'a> {
    pub fn new() -> Self {
        Self {
            kicker: None,
            headline: None,
            body: None,
        }
    }

    pub fn kicker(mut self, kicker: impl Into<String>) -> Self {
        self.kicker = Some(kicker.into());
        self
    }

    pub fn headline(mut self, headline: impl Into<String>) -> Self {
        self.headline = Some(headline.into());
        self
    }

    /// What fills the slide under its headline. The body's `Ui` spans the room left on the screen
    /// (its max rect); the view's scale says how large the slide is drawn, for sizes on the canvas.
    pub fn body(mut self, body: impl FnOnce(&mut Ui, &SlideView) + 'a) -> Self {
        self.body = Some(Box::new(body));
        self
    }

    pub fn show(self, ui: &mut Ui, view: &SlideView) {
        let frame = view.canvas.frame();
        let headed = self.kicker.is_some() || self.headline.is_some();
        let mut top = frame.top();
        if headed {
            top = header(ui, view, self.kicker.as_deref(), self.headline.as_deref(), frame) + view.canvas.px(32.0);
        }
        if let Some(body) = self.body {
            let rect = Rect::from_min_max(pos2(frame.left(), top), frame.max);
            let mut child = ui.new_child(UiBuilder::new().id_salt("slide-body").max_rect(rect));
            child.set_clip_rect(rect.intersect(ui.clip_rect()));
            body(&mut child, view);
        }
    }
}

/// The slide a talk or a section opens with, after sokkel-ui's `TitleSlide`: a kicker, a headline
/// half again the display size, and a muted subtitle at most four fifths wide, 16 apart, set from
/// the start edge and centered down the slide.
#[must_use = "show it with `.show(ui, view)`"]
pub struct TitleSlide {
    headline: String,
    kicker: Option<String>,
    subtitle: Option<String>,
}

impl TitleSlide {
    pub fn new(headline: impl Into<String>) -> Self {
        Self {
            headline: headline.into(),
            kicker: None,
            subtitle: None,
        }
    }

    pub fn kicker(mut self, kicker: impl Into<String>) -> Self {
        self.kicker = Some(kicker.into());
        self
    }

    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn show(self, ui: &mut Ui, view: &SlideView) {
        let t = tokens(ui.ctx());
        let scale = view.canvas.scale;
        let frame = view.canvas.frame();
        let gap = view.canvas.px(16.0);
        let mut column = Column::new();
        if let Some(kicker) = &self.kicker {
            column.push(
                Kicker::new(kicker).galley(ui, scale, frame.width()),
                gap,
                Said::line(kicker),
            );
        }
        let display = t.text("display").size;
        let title = headline_words(&t, "title-slide").sized(display * 1.5, 1.25);
        column.push(
            title.lay(ui, &self.headline, scale, frame.width()),
            gap,
            Said::heading(&self.headline, 2),
        );
        if let Some(subtitle) = &self.subtitle {
            let words = subtitle_words(&t, "title-slide.base.rest.subtitle");
            column.push(
                words.lay(ui, subtitle, scale, frame.width() * 0.8),
                gap,
                Said::line(subtitle),
            );
        }
        let top = frame.center().y - column.height() / 2.0;
        let id = ui.scope_id().with("title-slide");
        column.paint(ui, view, id, frame.left(), top, frame.width());
    }
}

/// One thing said large, after sokkel-ui's `StatementSlide`: a statement at the display size, or a
/// big number in the accent at two and a half times it with the statement under it at the stat
/// size, a muted detail under them, all centered on the slide, 16 apart.
#[must_use = "show it with `.show(ui, view)`"]
pub struct StatementSlide {
    statement: String,
    figure: Option<String>,
    kicker: Option<String>,
    detail: Option<String>,
}

impl StatementSlide {
    pub fn new(statement: impl Into<String>) -> Self {
        Self {
            statement: statement.into(),
            figure: None,
            kicker: None,
            detail: None,
        }
    }

    /// A big number over the statement, such as 99.8%: the statement then says what it counts.
    pub fn figure(mut self, figure: impl Into<String>) -> Self {
        self.figure = Some(figure.into());
        self
    }

    pub fn kicker(mut self, kicker: impl Into<String>) -> Self {
        self.kicker = Some(kicker.into());
        self
    }

    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn show(self, ui: &mut Ui, view: &SlideView) {
        let t = tokens(ui.ctx());
        let scale = view.canvas.scale;
        let frame = view.canvas.frame();
        let width = frame.width();
        let gap = view.canvas.px(16.0);
        let mut column = Column::new();
        if let Some(kicker) = &self.kicker {
            let words = Words::kicker(&t, VideoOverlayTone::Primary.ink(&t, "kicker")).center();
            column.push(words.lay(ui, kicker, scale, width), gap, Said::line(kicker));
        }
        let foreground = ink(
            &t,
            "statement-slide.base.rest.statement",
            Piece::Ink,
            "terminal-foreground",
        );
        let statement = if let Some(figure) = &self.figure {
            let display = t.text("display").size;
            let words = Words::scale(
                &t,
                "display",
                ink(&t, "statement-slide.base.rest.figure", Piece::Ink, "terminal-accent"),
            )
            .sized(display * 2.5, 1.0)
            .weight(t.weight(Weight::Bold))
            .tabular()
            .center();
            column.push(words.lay(ui, figure, scale, width), gap, Said::line(figure));
            Words::scale(&t, "stat", foreground).weight(t.weight(Weight::Semibold))
        } else {
            Words::scale(&t, "display", foreground).weight(t.weight(Weight::Bold))
        };
        column.push(
            statement
                .balance()
                .center()
                .lay(ui, &self.statement, scale, width * 0.8),
            gap,
            Said::line(&self.statement),
        );
        if let Some(detail) = &self.detail {
            let words = subtitle_words(&t, "statement-slide.base.rest.detail").center();
            column.push(words.lay(ui, detail, scale, width * 0.75), gap, Said::line(detail));
        }
        let top = frame.center().y - column.height() / 2.0;
        let id = ui.scope_id().with("statement-slide");
        column.paint(ui, view, id, frame.left(), top, width);
    }
}

/// A quotation on its own slide, after sokkel-ui's `QuoteSlide`: a large opening mark in the
/// accent, the words at the display size over most of the slide's width, and who said it under
/// them, the name strong and the role muted; centered down the slide, 20 apart.
#[must_use = "show it with `.show(ui, view)`"]
pub struct QuoteSlide {
    quote: String,
    name: Option<String>,
    role: Option<String>,
    kicker: Option<String>,
}

impl QuoteSlide {
    /// What was said, without quotation marks: the slide draws its own.
    pub fn new(quote: impl Into<String>) -> Self {
        Self {
            quote: quote.into(),
            name: None,
            role: None,
            kicker: None,
        }
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// What they are, or where they said it, muted after the name.
    pub fn role(mut self, role: impl Into<String>) -> Self {
        self.role = Some(role.into());
        self
    }

    pub fn kicker(mut self, kicker: impl Into<String>) -> Self {
        self.kicker = Some(kicker.into());
        self
    }

    pub fn show(self, ui: &mut Ui, view: &SlideView) {
        let t = tokens(ui.ctx());
        let canvas = view.canvas;
        let scale = canvas.scale;
        let frame = canvas.frame();
        let width = frame.width();
        let gap = canvas.px(20.0);
        let display = t.text("display").size;
        let kicker = self
            .kicker
            .as_ref()
            .map(|kicker| Kicker::new(kicker).galley(ui, scale, width));
        let accent = ink(&t, "quote-slide.base.rest.mark", Piece::Ink, "terminal-accent");
        let mark = Words::scale(&t, "display", accent)
            .sized(display * 2.5, 1.0)
            .weight(t.weight(Weight::Bold))
            .lay(ui, "\u{201c}", scale, width);
        // the mark's box is 1.25 × the display size, and the words sit 16 into the gap under it
        let mark_box = canvas.px(display * 1.25);
        let quote = Words::scale(
            &t,
            "display",
            ink(&t, "quote-slide.base.rest.quote", Piece::Ink, "terminal-foreground"),
        )
        .weight(t.weight(Weight::Semibold))
        .balance()
        .lay(ui, &self.quote, scale, width * 5.0 / 6.0);
        let credit = (self.name.is_some() || self.role.is_some()).then(|| {
            let mut job = egui::text::LayoutJob::default();
            if let Some(name) = &self.name {
                let words = Words::scale(
                    &t,
                    "page",
                    ink(&t, "quote-slide.base.rest.quote", Piece::Ink, "terminal-foreground"),
                )
                .weight(t.weight(Weight::Bold));
                let mut format = egui::TextFormat {
                    font_id: egui::FontId::proportional(words.size * scale),
                    line_height: Some(words.line * scale),
                    color: words.ink,
                    ..Default::default()
                };
                format.coords.push("wght", words.weight);
                job.append(name, 0.0, format);
            }
            if let Some(role) = &self.role {
                let spec = t.text("base");
                let format = egui::TextFormat {
                    font_id: egui::FontId::proportional(spec.size * scale),
                    line_height: Some(t.text("page").line_height * scale),
                    color: ink(&t, "quote-slide.base.rest.credit", Piece::Ink, "terminal-muted"),
                    ..Default::default()
                };
                let space = if self.name.is_some() { canvas.px(12.0) } else { 0.0 };
                job.append(role, space, format);
            }
            job.wrap.max_width = width;
            ui.fonts_mut(|f| f.layout_job(job))
        });
        let mut height = mark_box + gap - canvas.px(16.0) + quote.size().y;
        if let Some(kicker) = &kicker {
            height += kicker.size().y + gap;
        }
        if let Some(credit) = &credit {
            height += gap + credit.size().y;
        }
        let mut y = frame.center().y - height / 2.0;
        // a screen reader reads a figure, as the web's: the kicker, the quote and who said it, the
        // mark drawn for the eye alone
        let id = ui.scope_id().with("quote-slide");
        let whole = Rect::from_min_size(pos2(frame.left(), y), vec2(width, height));
        let figure = read(ui, view, id, whole, Role::Figure, "");
        let inside = reading_in(ui, figure, "quote-figure");
        let painter = ui.painter();
        if let Some(galley) = kicker {
            let h = galley.size().y;
            let at = pos2(frame.left(), y);
            if let Some(words) = &self.kicker {
                read(
                    &inside,
                    view,
                    id.with("kicker"),
                    galley_rect(&galley, at),
                    Role::Label,
                    words,
                );
            }
            painter.galley(at, galley, Color32::PLACEHOLDER);
            y += h + gap;
        }
        painter.galley(pos2(frame.left(), y), mark, Color32::PLACEHOLDER);
        y += mark_box + gap - canvas.px(16.0);
        let h = quote.size().y;
        let at = pos2(frame.left(), y);
        let rect = galley_rect(&quote, at);
        let block = read(&inside, view, id.with("quote"), rect, Role::Blockquote, "");
        let mut inside = inside;
        let words = reading_in(&mut inside, block, "quote-words");
        read(&words, view, id.with("words"), rect, Role::Label, &self.quote);
        painter.galley(at, quote, Color32::PLACEHOLDER);
        y += h;
        if let Some(credit) = credit {
            let at = pos2(frame.left(), y + gap);
            let rect = galley_rect(&credit, at);
            let caption = read(&inside, view, id.with("credit"), rect, Role::FigureCaption, "");
            let credited = reading_in(&mut inside, caption, "quote-credit");
            for (key, said) in [("name", &self.name), ("role", &self.role)] {
                if let Some(said) = said {
                    read(&credited, view, id.with(key), rect, Role::Label, said);
                }
            }
            painter.galley(at, credit, Color32::PLACEHOLDER);
        }
    }
}

/// How a steps slide draws the steps after the current one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StepsLater {
    /// Dimmed to 40% in their places.
    #[default]
    Dimmed,
    /// Hidden in their places, so the list does not move as they come in.
    Hidden,
}

/// Where a step stands against the current one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepState {
    Done,
    Current,
    Later,
}

/// Each of `count` steps' state with step `current` (from 0) the current one, or every one done
/// when there is none, as the web's `stepStates`.
pub fn step_states(count: usize, current: Option<usize>) -> Vec<StepState> {
    (0..count)
        .map(|index| match current {
            None => StepState::Done,
            Some(current) if index < current => StepState::Done,
            Some(current) if index == current => StepState::Current,
            Some(_) => StepState::Later,
        })
        .collect()
}

/// More steps than this and a steps slide draws them a size down, so up to seven still fit.
pub const ROOMY_STEPS: usize = 4;

/// Numbered steps revealed one by one, after sokkel-ui's `StepsSlide`: each step's number in a
/// square tile and its words large beside it, the current step's tile in the accent and the others
/// raised, the steps done in full and those to come dimmed or hidden in their places. In a deck it
/// follows the slide's step; outside one, or without `step`, every step shows. The list is centered
/// in the rest of the slide, under the header.
#[must_use = "show it with `.show(ui, view)`"]
pub struct StepsSlide {
    items: Vec<String>,
    kicker: Option<String>,
    headline: Option<String>,
    step: Option<usize>,
    later: StepsLater,
}

impl StepsSlide {
    pub fn new(items: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            items: items.into_iter().map(Into::into).collect(),
            kicker: None,
            headline: None,
            step: None,
            later: StepsLater::Dimmed,
        }
    }

    pub fn kicker(mut self, kicker: impl Into<String>) -> Self {
        self.kicker = Some(kicker.into());
        self
    }

    pub fn headline(mut self, headline: impl Into<String>) -> Self {
        self.headline = Some(headline.into());
        self
    }

    /// The current step, from 0, in place of the deck's step for the slide.
    pub fn step(mut self, step: usize) -> Self {
        self.step = Some(step);
        self
    }

    pub fn later(mut self, later: StepsLater) -> Self {
        self.later = later;
        self
    }

    pub fn show(self, ui: &mut Ui, view: &SlideView) {
        let t = tokens(ui.ctx());
        let canvas = view.canvas;
        let scale = canvas.scale;
        let frame = canvas.frame();
        let mut top = frame.top();
        if self.kicker.is_some() || self.headline.is_some() {
            top = header(ui, view, self.kicker.as_deref(), self.headline.as_deref(), frame) + canvas.px(32.0);
        }
        let states = step_states(self.items.len(), self.step.or(view.step));
        let roomy = self.items.len() <= ROOMY_STEPS;
        let (tile, number, gap, between, text) = if roomy {
            (56.0, "page", 24.0, 16.0, "stat")
        } else {
            (44.0, "base", 20.0, 12.0, "page")
        };
        let tile = canvas.px(tile);
        let seconds = reveal_time(ui, &t);
        let id = ui.scope_id().with("steps-slide");
        let rest = t.paint("steps-slide.base.rest.tile");
        let current = t.paint("steps-slide.base.current.tile");
        let raised = rest
            .as_ref()
            .and_then(|p| p.ground)
            .unwrap_or_else(|| t.color_at("terminal-foreground", 0.1));
        let raised_ink = rest
            .and_then(|p| p.ink)
            .unwrap_or_else(|| t.color("terminal-foreground"));
        let accent = current
            .as_ref()
            .and_then(|p| p.ground)
            .unwrap_or_else(|| t.color("terminal-accent"));
        let accent_ink = current.and_then(|p| p.ink).unwrap_or_else(|| t.color("terminal"));
        let text_ink = ink(&t, "steps-slide.base.rest.text", Piece::Ink, "terminal-foreground");
        let radius = radius_at(&t, "surface", scale);
        let words_width = (frame.width() - tile - canvas.px(gap)).max(1.0);
        let laid: Vec<Arc<Galley>> = self
            .items
            .iter()
            .map(|item| {
                Words::scale(&t, text, text_ink)
                    .weight(t.weight(Weight::Semibold))
                    .lay(ui, item, scale, words_width)
            })
            .collect();
        // a screen reader reads an ordered list, as the web's: each step its words (the tile's
        // number is the list's own), the current one marked as the current step, and those to come
        // hidden in their places left out
        let rows: f32 = laid.iter().map(|words| words.size().y.max(tile)).sum();
        let list_height = rows + canvas.px(between) * laid.len().saturating_sub(1) as f32;
        // the list centered in the rest of the slide, as the web's flex-1 justify-center; one too
        // tall for it starts at the top
        let top = top + ((frame.bottom() - top - list_height) / 2.0).max(0.0);
        let list_rect = Rect::from_min_size(pos2(frame.left(), top), vec2(frame.width(), list_height));
        let list = read(ui, view, id.with("list"), list_rect, Role::List, "");
        let items = reading_in(ui, list, "steps-slide-list");
        let mut y = top;
        for (index, ((item, state), words)) in self.items.iter().zip(states).zip(laid).enumerate() {
            let row = words.size().y.max(tile);
            if !(state == StepState::Later && self.later == StepsLater::Hidden) {
                let rect = Rect::from_min_size(pos2(frame.left(), y), vec2(frame.width(), row));
                let said = read(&items, view, id.with(("item", index)), rect, Role::ListItem, item);
                if let Some(said) = said
                    && state == StepState::Current
                {
                    ui.ctx()
                        .accesskit_node_builder(said, |node| node.set_aria_current(AriaCurrent::Step));
                }
            }
            let faded = match self.later {
                StepsLater::Dimmed => 0.4,
                StepsLater::Hidden => 0.0,
            };
            let later = eased(ui, id.with(("later", index)), state == StepState::Later, seconds);
            let shown = 1.0 - later * (1.0 - faded);
            let lit = eased(ui, id.with(("current", index)), state == StepState::Current, seconds);
            if shown > 0.0 {
                let mut painter = ui.painter().clone();
                painter.multiply_opacity(shown);
                let square = Rect::from_min_size(pos2(frame.left(), y + (row - tile) / 2.0), Vec2::splat(tile));
                painter.rect_filled(square, radius, mix(raised, accent, lit));
                let figure = Words::scale(&t, number, mix(raised_ink, accent_ink, lit))
                    .weight(t.weight(Weight::Bold))
                    .tabular()
                    .lay(ui, &(index + 1).to_string(), scale, tile);
                painter.galley(square.center() - figure.size() / 2.0, figure, Color32::PLACEHOLDER);
                let at = pos2(square.right() + canvas.px(gap), y + (row - words.size().y) / 2.0);
                painter.galley(at, words, Color32::PLACEHOLDER);
            }
            y += row + canvas.px(between);
        }
    }
}

/// A color part of the way from `from` to `to`.
fn mix(from: Color32, to: Color32, share: f32) -> Color32 {
    if share <= 0.0 {
        from
    } else if share >= 1.0 {
        to
    } else {
        from.lerp_to_gamma(to, share)
    }
}

/// The words a comparison slide says.
#[derive(Clone, Debug)]
pub struct ComparisonSlideWords {
    /// The label over the side before the change (`comparisonSlide.before`).
    pub before: String,
    /// The label over the side after it (`comparisonSlide.after`).
    pub after: String,
}

impl Default for ComparisonSlideWords {
    fn default() -> Self {
        Self {
            before: "Before".into(),
            after: "After".into(),
        }
    }
}

impl ComparisonSlideWords {
    /// The words under their message ids in `catalog`, English where it lacks them.
    pub fn from_catalog(catalog: &Catalog) -> Self {
        let english = Self::default();
        Self {
            before: catalog.word("comparisonSlide.before", &english.before),
            after: catalog.word("comparisonSlide.after", &english.after),
        }
    }
}

/// Before and after side by side, after sokkel-ui's `ComparisonSlide`: two raised panels, each a
/// label over the app's words, with an arrow in the accent between them, the after panel edged in
/// the accent down its start. In a deck slide of two steps the after panel and the arrow come in
/// at the second.
#[must_use = "show it with `.show(ui, view)`"]
pub struct ComparisonSlide {
    before: String,
    after: String,
    kicker: Option<String>,
    headline: Option<String>,
    revealed: Option<bool>,
    words: Option<ComparisonSlideWords>,
}

impl ComparisonSlide {
    pub fn new(before: impl Into<String>, after: impl Into<String>) -> Self {
        Self {
            before: before.into(),
            after: after.into(),
            kicker: None,
            headline: None,
            revealed: None,
            words: None,
        }
    }

    pub fn kicker(mut self, kicker: impl Into<String>) -> Self {
        self.kicker = Some(kicker.into());
        self
    }

    pub fn headline(mut self, headline: impl Into<String>) -> Self {
        self.headline = Some(headline.into());
        self
    }

    /// Whether the after panel shows, in place of the deck slide's step.
    pub fn revealed(mut self, revealed: bool) -> Self {
        self.revealed = Some(revealed);
        self
    }

    pub fn words(mut self, words: ComparisonSlideWords) -> Self {
        self.words = Some(words);
        self
    }

    pub fn show(self, ui: &mut Ui, view: &SlideView) {
        let t = tokens(ui.ctx());
        let words = self
            .words
            .clone()
            .unwrap_or_else(|| ComparisonSlideWords::from_catalog(&Catalog::of(ui.ctx())));
        let canvas = view.canvas;
        let scale = canvas.scale;
        let frame = canvas.frame();
        let mut top = frame.top();
        if self.kicker.is_some() || self.headline.is_some() {
            top = header(ui, view, self.kicker.as_deref(), self.headline.as_deref(), frame) + canvas.px(32.0);
        }
        let shown = self.revealed.unwrap_or_else(|| view.second_step_shown());
        let shown = eased(ui, ui.scope_id().with("comparison-after"), shown, reveal_time(ui, &t));
        let (gap, arrow, bar, pad) = (canvas.px(24.0), canvas.px(48.0), canvas.px(4.0), canvas.px(32.0));
        let panel = (frame.width() - arrow - 2.0 * gap) / 2.0;
        let accent = ink(&t, "comparison-slide.base.rest.arrow", Piece::Ink, "terminal-accent");
        let lay_side = |label: &str, label_ink: Color32, said: &str, inner: f32| {
            let label = Words::kicker(&t, label_ink).lay(ui, label, scale, inner);
            let said = Words::scale(
                &t,
                "stat",
                ink(
                    &t,
                    "comparison-slide.base.rest.panel",
                    Piece::Ink,
                    "terminal-foreground",
                ),
            )
            .weight(t.weight(Weight::Semibold))
            .balance()
            .lay(ui, said, scale, inner);
            (label, said)
        };
        let before = lay_side(
            &words.before,
            t.color("terminal-muted"),
            &self.before,
            panel - 2.0 * pad,
        );
        let after = lay_side(
            &words.after,
            VideoOverlayTone::Primary.ink(&t, "kicker"),
            &self.after,
            panel - 2.0 * pad - bar,
        );
        let side_height = |side: &(Arc<Galley>, Arc<Galley>)| side.0.size().y + canvas.px(16.0) + side.1.size().y;
        let height = side_height(&before).max(side_height(&after)) + 2.0 * pad;
        let room = frame.bottom() - top;
        let y = top + ((room - height) / 2.0).max(0.0);
        let ground = ink(&t, "comparison-slide.base.rest.panel", Piece::Ground, "terminal");
        let radius = radius_at(&t, "surface", scale);
        let before_rect = Rect::from_min_size(pos2(frame.left(), y), vec2(panel, height));
        let after_rect = Rect::from_min_size(pos2(frame.right() - panel, y), vec2(panel, height));
        // a screen reader reads each side as a section, as the web's: its label as a heading over
        // its words; the after side only once it shows, the arrow drawn for the eye alone
        let id = ui.scope_id().with("comparison-slide");
        let mut read_side =
            |key: &str, rect: Rect, inset: f32, label: &str, said: &str, side: &(Arc<Galley>, Arc<Galley>)| {
                let section = read(ui, view, id.with(key), rect, Role::Section, "");
                let inside = reading_in(ui, section, key);
                let left = rect.left() + inset + pad;
                let label_at = pos2(left, rect.top() + pad);
                let said_at = pos2(left, rect.top() + pad + side.0.size().y + canvas.px(16.0));
                read_heading(
                    &inside,
                    view,
                    id.with((key, "label")),
                    galley_rect(&side.0, label_at),
                    label,
                    3,
                );
                read(
                    &inside,
                    view,
                    id.with((key, "words")),
                    galley_rect(&side.1, said_at),
                    Role::Label,
                    said,
                );
            };
        read_side("before", before_rect, 0.0, &words.before, &self.before, &before);
        if self.revealed.unwrap_or_else(|| view.second_step_shown()) {
            read_side("after", after_rect, bar, &words.after, &self.after, &after);
        }
        let painter = ui.painter();
        let paint_side = |painter: &Painter, rect: Rect, side: (Arc<Galley>, Arc<Galley>), inset: f32| {
            painter.rect_filled(rect, radius, ground);
            let left = rect.left() + inset + pad;
            let label_height = side.0.size().y;
            painter.galley(pos2(left, rect.top() + pad), side.0, Color32::PLACEHOLDER);
            painter.galley(
                pos2(left, rect.top() + pad + label_height + canvas.px(16.0)),
                side.1,
                Color32::PLACEHOLDER,
            );
        };
        paint_side(painter, before_rect, before, 0.0);
        if shown > 0.0 {
            let mut faded = painter.clone();
            faded.multiply_opacity(shown);
            let middle = Pos2::new(before_rect.right() + gap + arrow / 2.0, before_rect.center().y);
            icons::paint(&faded, middle, Icon::ArrowRight, arrow, accent);
            paint_side(&faded, after_rect, after, bar);
            let mark = ink(&t, "comparison-slide.base.rest.bar", Piece::Mark, "terminal-accent");
            let edge = Rect::from_min_size(after_rect.min, vec2(bar, height));
            faded.rect_filled(
                edge,
                egui::CornerRadius {
                    nw: radius.nw,
                    sw: radius.sw,
                    ne: 0,
                    se: 0,
                },
                mark,
            );
        }
    }
}

/// How a picture slide fits its picture to the slide.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PictureFit {
    /// Covering the slide, cut at its edges.
    #[default]
    Cover,
    /// Whole inside it, on the terminal ground.
    Contain,
}

/// Where a picture of `size` goes in `room` and the share of it shown, as CSS's `object-fit`.
pub fn fit_picture(room: Rect, size: Vec2, fit: PictureFit) -> (Rect, Rect) {
    let full = Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0));
    if size.x <= 0.0 || size.y <= 0.0 || room.width() <= 0.0 || room.height() <= 0.0 {
        return (room, full);
    }
    let picture = size.x / size.y;
    let slide = room.width() / room.height();
    match fit {
        PictureFit::Contain => {
            let scale = (room.width() / size.x).min(room.height() / size.y);
            (Rect::from_center_size(room.center(), size * scale), full)
        }
        PictureFit::Cover if picture > slide => {
            let share = slide / picture;
            let cut = (1.0 - share) / 2.0;
            (room, Rect::from_min_max(pos2(cut, 0.0), pos2(1.0 - cut, 1.0)))
        }
        PictureFit::Cover => {
            let share = picture / slide;
            let cut = (1.0 - share) / 2.0;
            (room, Rect::from_min_max(pos2(0.0, cut), pos2(1.0, 1.0 - cut)))
        }
    }
}

/// The app's drawing in a picture slide's place: the painter and the slide's rect.
type Picture<'a> = Box<dyn FnOnce(&Painter, Rect) + 'a>;

/// A picture filling the slide with a lower third on it, after sokkel-ui's `PictureSlide`: the
/// app's picture as a texture covering the slide (or fitting inside it), or the app's own drawing
/// in its place, and a lower third with the app's kicker and headline over its lower start corner,
/// from the slide's second step when it has two.
#[must_use = "show it with `.show(ui, view)`"]
pub struct PictureSlide<'a> {
    texture: Option<(TextureId, Vec2)>,
    picture: Option<Picture<'a>>,
    alt: String,
    fit: PictureFit,
    kicker: Option<String>,
    headline: Option<String>,
    tone: VideoOverlayTone,
    size: VideoOverlaySize,
    open: Option<bool>,
}

impl Default for PictureSlide<'_> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> PictureSlide<'a> {
    pub fn new() -> Self {
        Self {
            texture: None,
            picture: None,
            alt: String::new(),
            fit: PictureFit::Cover,
            kicker: None,
            headline: None,
            tone: VideoOverlayTone::Primary,
            size: VideoOverlaySize::Md,
            open: None,
        }
    }

    /// The picture: a texture the app loaded, and its size in pixels.
    pub fn texture(mut self, texture: TextureId, size: Vec2) -> Self {
        self.texture = Some((texture, size));
        self
    }

    /// The app's own drawing in the picture's place: a video's frame, a map, a drawing.
    pub fn picture(mut self, paint: impl FnOnce(&Painter, Rect) + 'a) -> Self {
        self.picture = Some(Box::new(paint));
        self
    }

    /// What the picture shows, for a screen reader; empty when the headline says it.
    pub fn alt(mut self, alt: impl Into<String>) -> Self {
        self.alt = alt.into();
        self
    }

    pub fn fit(mut self, fit: PictureFit) -> Self {
        self.fit = fit;
        self
    }

    pub fn kicker(mut self, kicker: impl Into<String>) -> Self {
        self.kicker = Some(kicker.into());
        self
    }

    /// The lower third's large line. Without it no lower third is drawn.
    pub fn headline(mut self, headline: impl Into<String>) -> Self {
        self.headline = Some(headline.into());
        self
    }

    pub fn tone(mut self, tone: VideoOverlayTone) -> Self {
        self.tone = tone;
        self
    }

    pub fn size(mut self, size: VideoOverlaySize) -> Self {
        self.size = size;
        self
    }

    /// Whether the lower third shows, in place of the deck slide's step.
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    pub fn show(self, ui: &mut Ui, view: &SlideView) {
        let room = view.canvas.rect;
        let painter = ui.painter_at(room);
        if let Some(paint) = self.picture {
            paint(&painter, room);
        } else if let Some((texture, size)) = self.texture {
            let (rect, uv) = fit_picture(room, size, self.fit);
            painter.image(texture, rect, uv, Color32::WHITE);
        }
        if !self.alt.is_empty() && !view.preview {
            let response = ui.interact(room, ui.scope_id().with("picture-slide"), egui::Sense::hover());
            let alt = self.alt.clone();
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, &alt));
        }
        if let Some(headline) = self.headline {
            let open = self.open.unwrap_or_else(|| view.second_step_shown());
            let mut third = LowerThird::new(headline).tone(self.tone).size(self.size).open(open);
            if let Some(kicker) = self.kicker {
                third = third.kicker(kicker);
            }
            let _ = third.show_on(ui, view);
        }
    }
}
