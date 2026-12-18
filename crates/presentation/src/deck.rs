//! A slide deck, after sokkel-ui's `Deck`: one set of slides for a talk someone gives and for an
//! explainer that plays to a narration. Its stops, cues and captions are the web's `Deck.shared.ts`.

use egui::accesskit::Live;
use egui::{
    Align, Color32, CornerRadius, Event, EventFilter, Id, Key, Layout, Modifiers, Rect, Response, Role, ScrollArea,
    Sense, Shape, Stroke, StrokeKind, Ui, UiBuilder, Vec2, ViewportBuilder, ViewportCommand, ViewportId, WidgetInfo,
    pos2, vec2,
};
use sokkel_egui::captions::{CaptionStyle, caption_text_size, paint_cue};
use sokkel_egui::words::say;
use sokkel_egui::{Catalog, Icon, IconButton, TextRole, Weight, format_time, tokens};

use crate::stage::{CANVAS_HEIGHT, CANVAS_WIDTH, Piece, SlideView, Stage, ink, reveal_time};

/// The words a deck says.
#[derive(Clone, Debug)]
pub struct DeckWords {
    /// What a screen reader calls the deck (`deck.deck`).
    pub deck: String,
    /// What a screen reader calls each slide (`deck.slide`).
    pub slide: String,
    pub previous: String,
    pub next: String,
    pub fullscreen: String,
    pub exit_fullscreen: String,
    /// The button that shows the presenter's view (`deck.presenter`).
    pub presenter: String,
    /// The button that goes back to the slide alone (`deck.audience`).
    pub audience: String,
    pub captions: String,
    /// The presenter view's head over the notes.
    pub notes: String,
    /// In the notes' place for a slide with none.
    pub no_notes: String,
    /// The presenter view's head over the next slide.
    pub next_slide: String,
    /// In the next slide's place on the last stop.
    pub end: String,
    /// The label before the time the talk has run.
    pub elapsed: String,
    /// Where the deck stands: `Slide {number} of {count}`.
    pub slide_of: String,
    /// Where a slide of several steps stands: `Step {number} of {count}`.
    pub step_of: String,
}

impl Default for DeckWords {
    fn default() -> Self {
        Self {
            deck: "Slides".into(),
            slide: "Slide".into(),
            previous: "Previous".into(),
            next: "Next".into(),
            fullscreen: "Fullscreen".into(),
            exit_fullscreen: "Exit fullscreen".into(),
            presenter: "Presenter view".into(),
            audience: "Audience view".into(),
            captions: "Captions".into(),
            notes: "Notes".into(),
            no_notes: "No notes".into(),
            next_slide: "Next slide".into(),
            end: "End of the deck".into(),
            elapsed: "Elapsed".into(),
            slide_of: "Slide {number} of {count}".into(),
            step_of: "Step {number} of {count}".into(),
        }
    }
}

impl DeckWords {
    /// The words under their message ids (`deck.*`) in `catalog`, English where it lacks them.
    pub fn from_catalog(catalog: &Catalog) -> Self {
        let e = Self::default();
        let w = |id: &str, english: &str| catalog.word(&format!("deck.{id}"), english);
        Self {
            deck: w("deck", &e.deck),
            slide: w("slide", &e.slide),
            previous: w("previous", &e.previous),
            next: w("next", &e.next),
            fullscreen: w("fullscreen", &e.fullscreen),
            exit_fullscreen: w("exitFullscreen", &e.exit_fullscreen),
            presenter: w("presenter", &e.presenter),
            audience: w("audience", &e.audience),
            captions: w("captions", &e.captions),
            notes: w("notes", &e.notes),
            no_notes: w("noNotes", &e.no_notes),
            next_slide: w("nextSlide", &e.next_slide),
            end: w("end", &e.end),
            elapsed: w("elapsed", &e.elapsed),
            slide_of: w("slideOf", &e.slide_of),
            step_of: w("stepOf", &e.step_of),
        }
    }

    /// `Slide 3 of 8`.
    pub fn slide_of(&self, number: usize, count: usize) -> String {
        say(
            &self.slide_of,
            &[("number", &number.to_string()), ("count", &count.to_string())],
        )
    }

    /// `Step 2 of 4`.
    pub fn step_of(&self, number: usize, count: usize) -> String {
        say(
            &self.step_of,
            &[("number", &number.to_string()), ("count", &count.to_string())],
        )
    }
}

/// One slide of a deck: what the deck needs to know of it. The app draws its content.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeckSlide {
    /// How many steps it reveals one by one, 1 by default: a steps slide takes as many as it has items.
    pub steps: usize,
    /// The speaker's notes, shown in the presenter view.
    pub notes: Option<String>,
    /// What it is called, said with its number to a screen reader: "Slide 3 of 10: The plan".
    pub title: Option<String>,
}

impl DeckSlide {
    pub fn new() -> Self {
        Self {
            steps: 1,
            notes: None,
            title: None,
        }
    }

    pub fn steps(mut self, steps: usize) -> Self {
        self.steps = steps;
        self
    }

    pub fn notes(mut self, notes: impl Into<String>) -> Self {
        self.notes = Some(notes.into());
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }
}

/// One stop of a deck: a slide, from 0, at one of its steps, from 0.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DeckStop {
    pub slide: usize,
    pub step: usize,
}

impl DeckStop {
    pub fn new(slide: usize, step: usize) -> Self {
        Self { slide, step }
    }
}

/// Which of a deck's views is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DeckView {
    /// The slide alone.
    #[default]
    Audience,
    /// The slide, the next one, the notes and the time.
    Presenter,
}

/// A moment of a narration that moves the deck: from `start`, in seconds, the deck shows `slide`
/// at `step` until the next cue's start.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DeckCue {
    pub start: f64,
    pub slide: usize,
    pub step: usize,
}

impl DeckCue {
    pub fn new(start: f64, slide: usize, step: usize) -> Self {
        Self { start, slide, step }
    }
}

/// One caption of a narration: its words, shown from `start` up to, not into, `end`, in seconds.
#[derive(Clone, Debug, PartialEq)]
pub struct DeckCaption {
    pub start: f64,
    pub end: f64,
    pub text: String,
}

impl DeckCaption {
    pub fn new(start: f64, end: f64, text: impl Into<String>) -> Self {
        Self {
            start,
            end,
            text: text.into(),
        }
    }
}

/// How many steps a slide has, at least one.
pub fn step_count(steps: usize) -> usize {
    steps.max(1)
}

/// Every stop of a deck in order, a slide's steps one after another.
pub fn deck_stops(slides: &[DeckSlide]) -> Vec<DeckStop> {
    slides
        .iter()
        .enumerate()
        .flat_map(|(slide, one)| (0..step_count(one.steps)).map(move |step| DeckStop { slide, step }))
        .collect()
}

/// The stop `slide` at `step` falls on, each held within the deck.
pub fn clamp_stop(slides: &[DeckSlide], slide: usize, step: usize) -> DeckStop {
    if slides.is_empty() {
        return DeckStop::default();
    }
    let slide = slide.min(slides.len() - 1);
    DeckStop {
        slide,
        step: step.min(step_count(slides[slide].steps) - 1),
    }
}

/// Where a stop stands among a deck's stops, from 0.
pub fn stop_index(slides: &[DeckSlide], stop: DeckStop) -> usize {
    slides
        .iter()
        .take(stop.slide)
        .map(|one| step_count(one.steps))
        .sum::<usize>()
        + stop.step
}

/// The stop `by` stops on from `stop` (back when negative), held at the first and the last.
pub fn move_stop(slides: &[DeckSlide], stop: DeckStop, by: i64) -> DeckStop {
    let stops = deck_stops(slides);
    if stops.is_empty() {
        return DeckStop::default();
    }
    let at = (stop_index(slides, stop) as i64 + by).clamp(0, stops.len() as i64 - 1);
    stops[at as usize]
}

/// The cue in force at `position`: the last started by then, or none before the first.
pub fn cue_at(cues: &[DeckCue], position: f64) -> Option<usize> {
    cues.iter()
        .take_while(|cue| cue.start <= position)
        .count()
        .checked_sub(1)
}

/// The caption shown at `position`, or none between captions.
pub fn caption_at(captions: &[DeckCaption], position: f64) -> Option<&DeckCaption> {
    captions
        .iter()
        .find(|caption| caption.start <= position && position < caption.end)
}

/// Where a seek lands to go `by` cues on from the one in force at `position` (back when negative),
/// held at the first and the last; none with no cues.
pub fn cue_seek(cues: &[DeckCue], position: f64, by: i64) -> Option<f64> {
    if cues.is_empty() {
        return None;
    }
    let at = cue_at(cues, position).map_or(-1, |at| at as i64);
    Some(cues[(at + by).clamp(0, cues.len() as i64 - 1) as usize].start)
}

/// What a key does in a deck.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeckKeyAction {
    Next,
    Previous,
    First,
    Last,
    Fullscreen,
    Presenter,
    Captions,
}

/// The action of a key pressed with `modifiers`, as the web's `deckKeyAction`: none for a press
/// with Ctrl, Alt or the command key, or for a key the deck leaves alone.
pub fn deck_key_action(key: Key, modifiers: Modifiers) -> Option<DeckKeyAction> {
    if modifiers.ctrl || modifiers.alt || modifiers.mac_cmd || modifiers.command {
        return None;
    }
    Some(match key {
        Key::ArrowRight | Key::ArrowDown | Key::PageDown => DeckKeyAction::Next,
        Key::Space if modifiers.shift => DeckKeyAction::Previous,
        Key::Space => DeckKeyAction::Next,
        Key::ArrowLeft | Key::ArrowUp | Key::PageUp => DeckKeyAction::Previous,
        Key::Home => DeckKeyAction::First,
        Key::End => DeckKeyAction::Last,
        Key::F => DeckKeyAction::Fullscreen,
        Key::P => DeckKeyAction::Presenter,
        Key::C => DeckKeyAction::Captions,
        _ => return None,
    })
}

/// What a deck answers with.
pub struct DeckResponse {
    /// The stage's response: the deck's stop for the focus and its keys.
    pub response: Response,
    /// The stop shown.
    pub stop: DeckStop,
    /// The slide it moved to on this frame, by a key, a button or a cue.
    pub slide_changed: Option<usize>,
    /// The step it moved to on this frame; a new slide starts at 0.
    pub step_changed: Option<usize>,
    /// The view it switched to on this frame.
    pub view_changed: Option<DeckView>,
    /// Timed, where a key or a button asks the app to seek its narration, in seconds.
    pub seek: Option<f64>,
    /// Asked to go in (true) or out of full screen, by F or the button: the app gives the deck its
    /// whole window and says so with [`Deck::fullscreen`].
    pub fullscreen: Option<bool>,
    /// The captions turned on (true) or off by C or the button: the app keeps it in the viewer's
    /// caption settings and says so with [`Deck::captions_on`].
    pub captions: Option<bool>,
    /// Whether the deck took the keys on this frame (it or one of its buttons has the focus).
    pub keys: bool,
}

type Foot<'a> = Box<dyn FnOnce(&mut Ui) + 'a>;

/// A slide deck, after sokkel-ui's `Deck`: each slide laid out on a 16:9 stage at one size and
/// scaled to the room the deck has, dark in either scheme; a progress line along the stage's foot;
/// and the controls under it (previous, next, the counter, and at the end captions, the presenter
/// view and full screen). The app draws each slide's content when the deck asks for it, at the
/// step the deck stands at ([`SlideView`]).
///
/// Driven live, it goes on a step or a slide at a key (the arrows, Page Up and Page Down, Space and
/// Shift+Space, Home, End), switches to the presenter's view with P (the slide, the next stop, the
/// notes and the time from the app's clock), asks for full screen with F and turns the captions
/// off and on with C. Timed (`timed`), the cue in force at the app's position sets the slide and
/// step, the keys and buttons ask the app to seek to another cue, and the captions at the position
/// are drawn at the stage's foot in the viewer's caption settings, which a lower third keeps above.
#[must_use = "show it with `.show(ui, ...)`"]
pub struct Deck<'a> {
    id: Id,
    slides: &'a [DeckSlide],
    stop: Option<&'a mut DeckStop>,
    default_stop: DeckStop,
    view: Option<&'a mut DeckView>,
    default_view: DeckView,
    timed: Option<(&'a [DeckCue], f64)>,
    seekable: bool,
    captions: &'a [DeckCaption],
    caption_style: CaptionStyle,
    captions_on: bool,
    elapsed: Option<f64>,
    progress: bool,
    controls: bool,
    fill: bool,
    fullscreen: bool,
    foot: Option<Foot<'a>>,
    words: Option<DeckWords>,
    presenter_window: bool,
}

/// How the app draws slide `index` at the view it is given.
type DrawSlide<'s> = dyn FnMut(&mut Ui, &SlideView, usize) + 's;

/// The presenter's own window as first opened: as wide and tall as the web's popup.
const PRESENTER_WINDOW: [f32; 2] = [1120.0, 720.0];

impl<'a> Deck<'a> {
    pub fn new(id_salt: impl std::hash::Hash + std::fmt::Debug, slides: &'a [DeckSlide]) -> Self {
        Self {
            id: Id::unique(id_salt),
            slides,
            stop: None,
            default_stop: DeckStop::default(),
            view: None,
            default_view: DeckView::Audience,
            timed: None,
            seekable: true,
            captions: &[],
            caption_style: sokkel_egui::captions::CAPTION_STYLE,
            captions_on: true,
            elapsed: None,
            progress: true,
            controls: true,
            fill: false,
            fullscreen: false,
            foot: None,
            words: None,
            presenter_window: false,
        }
    }

    /// The stop shown, held by the app: the deck moves it and answers each change.
    pub fn stop(mut self, stop: &'a mut DeckStop) -> Self {
        self.stop = Some(stop);
        self
    }

    /// The stop shown first when the deck holds it.
    pub fn default_stop(mut self, stop: DeckStop) -> Self {
        self.default_stop = stop;
        self
    }

    /// The view, held by the app.
    pub fn view(mut self, view: &'a mut DeckView) -> Self {
        self.view = Some(view);
        self
    }

    /// The view shown first when the deck holds it.
    pub fn default_view(mut self, view: DeckView) -> Self {
        self.default_view = view;
        self
    }

    /// Timed playback: the cues, in order of their start, and where the narration is, in seconds,
    /// from the app's clock or media.
    pub fn timed(mut self, cues: &'a [DeckCue], position: f64) -> Self {
        self.timed = Some((cues, position));
        self
    }

    /// Whether a timed deck's keys and buttons ask for a seek (true by default); off, they do nothing.
    pub fn seekable(mut self, seekable: bool) -> Self {
        self.seekable = seekable;
        self
    }

    /// The narration's captions, and how the viewer chose to see them (as a video player's).
    pub fn captions(mut self, captions: &'a [DeckCaption], style: CaptionStyle) -> Self {
        self.captions = captions;
        self.caption_style = style;
        self
    }

    /// Whether the captions are on (the default), kept in the viewer's caption settings by the app.
    pub fn captions_on(mut self, on: bool) -> Self {
        self.captions_on = on;
        self
    }

    /// The seconds since the talk began, from the app's clock, for the presenter view.
    pub fn elapsed(mut self, seconds: f64) -> Self {
        self.elapsed = Some(seconds);
        self
    }

    /// Whether the progress line shows along the stage's foot (true by default).
    pub fn progress(mut self, progress: bool) -> Self {
        self.progress = progress;
        self
    }

    /// Whether the controls show under the stage (true by default). The keys work either way.
    pub fn controls(mut self, controls: bool) -> Self {
        self.controls = controls;
        self
    }

    /// Whether the stage fills the height the deck is given, the slide letterboxed in it.
    pub fn fill(mut self, fill: bool) -> Self {
        self.fill = fill;
        self
    }

    /// Whether the app has given the deck the whole window: the stage alone for the audience, a
    /// press on it going on and one on its start third back.
    pub fn fullscreen(mut self, fullscreen: bool) -> Self {
        self.fullscreen = fullscreen;
        self
    }

    /// Drawn under the controls, in full screen too: a narration's player.
    pub fn foot(mut self, foot: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.foot = Some(Box::new(foot));
        self
    }

    pub fn words(mut self, words: DeckWords) -> Self {
        self.words = Some(words);
        self
    }

    /// Whether the presenter view opens in a native window of its own beside the app's, as the
    /// web's `presenterWindow` (false by default): P or the presenter view's button opens it, and
    /// the deck in the app shows the slide alone for the audience. The window draws the same deck
    /// (the slide, the step, the captions, the notes and the time are the same in both), titled
    /// with `words.presenter`; the deck's keys work in either window, F there puts that window in
    /// full screen, and P, the button or closing the window go back to the audience view. The deck
    /// not drawn closes it. Where egui has no second window (`Context::embed_viewports`, as on the
    /// web), the presenter view shows in the deck as without this.
    pub fn presenter_window(mut self, on: bool) -> Self {
        self.presenter_window = on;
        self
    }

    /// The deck, the app drawing each slide's content (and any overlay over it) with `slide`, given
    /// the view on the stage and the slide's index. A slide drawn for the presenter's next stop
    /// has `view.preview` set.
    pub fn show(mut self, ui: &mut Ui, mut slide: impl FnMut(&mut Ui, &SlideView, usize)) -> DeckResponse {
        let t = tokens(ui.ctx());
        let words = self
            .words
            .clone()
            .unwrap_or_else(|| DeckWords::from_catalog(&Catalog::of(ui.ctx())));
        let id = self.id;
        let slides = self.slides;
        let held_stop: DeckStop = ui.data(|d| d.get_temp(id.with("stop"))).unwrap_or(self.default_stop);
        let held_view: DeckView = ui.data(|d| d.get_temp(id.with("view"))).unwrap_or(self.default_view);
        let given = self.stop.as_deref().copied().unwrap_or(held_stop);
        let view = self.view.as_deref().copied().unwrap_or(held_view);
        let timed = self.timed;
        let cue = timed.and_then(|(cues, position)| cue_at(cues, position).map(|at| cues[at]));
        let stop = match (timed, cue) {
            (Some(_), Some(cue)) => clamp_stop(slides, cue.slide, cue.step),
            (Some(_), None) => clamp_stop(slides, 0, 0),
            (None, _) => clamp_stop(slides, given.slide, given.step),
        };
        let stop_count: usize = slides.iter().map(|one| step_count(one.steps)).sum();
        let at = stop_index(slides, stop);
        let last = at + 1 >= stop_count;
        let next = move_stop(slides, stop, 1);
        let steps = slides.get(stop.slide).map_or(1, |one| step_count(one.steps));
        let position = timed.map_or(0.0, |(_, position)| position);
        let captioned = !self.captions.is_empty();
        let captions_on = captioned && self.captions_on;
        let caption = captions_on
            .then(|| caption_at(self.captions, position))
            .flatten()
            .map(|caption| caption.text.clone());
        let can_move = timed.is_none() || self.seekable;

        let where_ = words.slide_of(stop.slide + 1, slides.len());
        let mut spoken = match slides.get(stop.slide).and_then(|one| one.title.as_ref()) {
            Some(title) => format!("{where_}: {title}"),
            None => where_.clone(),
        };
        if steps > 1 {
            spoken = format!("{spoken}. {}", words.step_of(stop.step + 1, steps));
        }

        // the presenter's own window, where egui opens one: the deck in the app then shows the
        // slide alone for the audience
        let windowed = self.presenter_window && view == DeckView::Presenter && !ui.ctx().embed_viewports();
        let page_view = if windowed { DeckView::Audience } else { view };
        let full_audience = self.fullscreen && page_view == DeckView::Audience;
        let shown_controls = self.controls && !full_audience;
        let control = t.density("control-sm");
        let gap = if full_audience { 0.0 } else { 8.0 };
        let foot_height: f32 = ui.data(|d| d.get_temp(id.with("foot"))).unwrap_or(0.0);
        let width = ui.available_width();
        let room = ui.available_rect_before_wrap();
        // a screen reader hears where the deck stands as it moves, whatever moved it (a key, a
        // button, a cue): a polite live region saying it, as the web's, drawn for no eye
        let live = ui.interact(
            Rect::from_min_size(room.min, Vec2::ZERO),
            id.with("spoken"),
            Sense::hover(),
        );
        live.widget_info(|| WidgetInfo::labeled(Role::Label, true, &spoken));
        ui.ctx()
            .accesskit_node_builder(live.id, |node| node.set_live(Live::Polite));
        if self.fullscreen {
            let ground = if full_audience {
                ink(&t, "deck.base.rest.stage", Piece::Ground, "terminal")
            } else {
                t.color("background")
            };
            ui.painter().rect_filled(room, 0.0, ground);
        }
        let below = if shown_controls { control + gap } else { 0.0 }
            + if self.foot.is_some() { foot_height + gap } else { 0.0 };
        let filled = self.fill || self.fullscreen;

        let mut out = DeckResponse {
            response: ui.response(),
            stop,
            slide_changed: None,
            step_changed: None,
            view_changed: None,
            seek: None,
            fullscreen: None,
            captions: None,
            keys: false,
        };
        let mut actions: Vec<DeckKeyAction> = Vec::new();
        let mut control_ids: Vec<Id> = Vec::new();
        let mut back_or_on: Option<i64> = None;
        let progress = if stop_count <= 1 {
            1.0
        } else {
            at as f32 / (stop_count - 1) as f32
        };
        let progress = ui
            .ctx()
            .animate_value_with_time(id.with("progress"), progress, reveal_time(ui, &t));

        // the main stage: its box, then the slide on it with the overlays, the caption and the line
        // `stage_id` is the stage's stop, the deck's own in the app
        let draw_stage =
            |ui: &mut Ui, rect: Rect, rounded: bool, stage_id: Id, slide: &mut DrawSlide<'_>| -> Response {
                let response = ui.interact(rect, stage_id, Sense::click());
                let caption_size = |scale: f32| caption_text_size(&t, &self.caption_style, CANVAS_WIDTH * scale);
                let held = if captions_on {
                    let scale = (rect.width() / CANVAS_WIDTH).min(rect.height() / CANVAS_HEIGHT);
                    let size = caption_size(scale.max(f32::EPSILON)) / scale.max(f32::EPSILON);
                    (CANVAS_WIDTH * 0.025).max(16.0) + 2.0 * 1.35 * size
                } else {
                    0.0
                };
                let mut stage = Stage::new(stage_id.with("stage"))
                    .rounded(rounded)
                    .step(stop.step, steps)
                    .held(held)
                    .label(spoken.clone());
                stage = stage.height(rect.height());
                let _ = stage.show_at(ui, rect, response.clone(), |ui, view| {
                    if !slides.is_empty() {
                        slide(ui, view, stop.slide);
                    }
                    let canvas = view.canvas;
                    let painter = ui.painter().clone();
                    if let Some(text) = caption.as_deref().filter(|text| !text.is_empty()) {
                        let t = tokens(ui.ctx());
                        let size = caption_text_size(&t, &self.caption_style, canvas.rect.width());
                        let bottom = canvas.rect.bottom() - canvas.px((CANVAS_WIDTH * 0.025).max(16.0));
                        let _ = paint_cue(
                            &painter,
                            &t,
                            &self.caption_style,
                            text,
                            size,
                            canvas.rect.center().x,
                            bottom,
                            canvas.rect.width() * 0.85 - canvas.px(32.0),
                        );
                    }
                    if self.progress {
                        let t = tokens(ui.ctx());
                        let line = Rect::from_min_max(
                            pos2(canvas.rect.left(), canvas.rect.bottom() - canvas.px(4.0)),
                            canvas.rect.max,
                        );
                        painter.rect_filled(
                            line,
                            0.0,
                            ink(&t, "deck.base.rest.progress", Piece::Ground, "terminal-muted"),
                        );
                        let filled = Rect::from_min_size(line.min, vec2(line.width() * progress, line.height()));
                        painter.rect_filled(
                            filled,
                            0.0,
                            ink(&t, "deck.base.rest.progress", Piece::Mark, "terminal-accent"),
                        );
                    }
                });
                response
            };

        // the presenter view in `room`: the stage at two thirds and the aside beside it from 768,
        // under it narrower; filling the room (the notes then scrolling, `below` kept for what
        // goes under it) or as tall as it needs
        let presenter_view = |ui: &mut Ui,
                              room: Rect,
                              (filled, below, rounded): (bool, f32, bool),
                              stage_id: Id,
                              slide: &mut DrawSlide<'_>|
         -> Response {
            let width = room.width();
            let presenter_wide = width >= 768.0;
            let column = if presenter_wide {
                (width - 16.0) * 2.0 / 3.0
            } else {
                width
            };
            let aside_width = if presenter_wide { (width - 16.0) / 3.0 } else { width };
            let stage_height = column * CANVAS_HEIGHT / CANVAS_WIDTH;
            let top = ui.cursor().top();
            let stage_rect = Rect::from_min_size(pos2(room.left(), top), vec2(column, stage_height));
            let aside_min = if presenter_wide {
                pos2(room.left() + column + 16.0, top)
            } else {
                pos2(room.left(), top + stage_height + 16.0)
            };
            let aside_height = if filled {
                (room.bottom() - below - aside_min.y).max(160.0)
            } else {
                f32::INFINITY
            };
            let aside_rect = Rect::from_min_size(aside_min, vec2(aside_width, aside_height));
            let response = draw_stage(ui, stage_rect, rounded, stage_id, slide);
            let mut aside = ui.new_child(
                UiBuilder::new()
                    .id_salt(stage_id.with("aside"))
                    .max_rect(aside_rect)
                    .layout(Layout::top_down(Align::Min)),
            );
            self.presenter_aside(&mut aside, &words, stop, next, last, steps, &where_, filled, slide);
            let bottom = aside.min_rect().bottom().max(stage_rect.bottom());
            ui.allocate_rect(
                Rect::from_min_max(pos2(room.left(), top), pos2(room.right(), bottom)),
                Sense::hover(),
            );
            response
        };

        let main_response;
        if page_view == DeckView::Presenter {
            main_response = presenter_view(ui, room, (filled, below, !self.fullscreen), id, &mut slide);
        } else {
            let height = if filled {
                (room.bottom() - ui.cursor().top() - below).max(0.0)
            } else {
                width * CANVAS_HEIGHT / CANVAS_WIDTH
            };
            let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
            main_response = draw_stage(ui, rect, !self.fullscreen, id, &mut slide);
            if full_audience && main_response.clicked() {
                let share = main_response
                    .interact_pointer_pos()
                    .map_or(1.0, |pos| (pos.x - rect.left()) / rect.width().max(1.0));
                back_or_on = Some(if share < 1.0 / 3.0 { -1 } else { 1 });
            }
        }
        if main_response.clicked() {
            main_response.request_focus();
        }
        // the deck's own keys stay with it while it has the focus, rather than moving the focus on
        if main_response.has_focus() {
            ui.memory_mut(|m| {
                m.set_focus_lock_filter(
                    id,
                    EventFilter {
                        horizontal_arrows: true,
                        vertical_arrows: true,
                        ..Default::default()
                    },
                )
            });
        }
        // the focus ring round the stage, as the web rings the deck
        if main_response.has_focus() && !self.fullscreen {
            ui.painter().rect_stroke(
                main_response.rect.expand(2.0),
                CornerRadius::from(t.radius("surface").nw.saturating_add(2)),
                Stroke::new(2.0, t.color("ring")),
                StrokeKind::Outside,
            );
        }

        // the controls under the stage, their presses in `pressed` and their ids in `ids`; `full`
        // says whether the window they stand in is in full screen
        let bar = |ui: &mut Ui, full: bool, ids: &mut Vec<Id>, pressed: &mut Vec<DeckKeyAction>| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                let previous = ui.add(IconButton::new(Icon::ChevronLeft, &words.previous).enabled(can_move && at > 0));
                ids.push(previous.id);
                if previous.clicked() {
                    pressed.push(DeckKeyAction::Previous);
                }
                let forward = ui.add(IconButton::new(Icon::ChevronRight, &words.next).enabled(can_move && !last));
                ids.push(forward.id);
                if forward.clicked() {
                    pressed.push(DeckKeyAction::Next);
                }
                // the counter: the slide's number strong, then the count muted
                let sm = t.text("sm");
                let mut job = egui::text::LayoutJob::default();
                let mut format = egui::TextFormat {
                    font_id: sm.font(),
                    line_height: Some(sm.line_height),
                    color: t.color("foreground"),
                    ..Default::default()
                };
                format.coords.push("wght", t.weight(Weight::Medium));
                job.append(&(stop.slide + 1).to_string(), 4.0, format);
                let muted = egui::TextFormat {
                    font_id: sm.font(),
                    line_height: Some(sm.line_height),
                    color: t.color("muted-foreground"),
                    ..Default::default()
                };
                job.append(&format!(" / {}", slides.len()), 0.0, muted);
                ui.label(job);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let (icon, label) = if full {
                        (Icon::Minimize, &words.exit_fullscreen)
                    } else {
                        (Icon::Maximize, &words.fullscreen)
                    };
                    let full = ui.add(IconButton::new(icon, label));
                    ids.push(full.id);
                    if full.clicked() {
                        pressed.push(DeckKeyAction::Fullscreen);
                    }
                    let presenting = view == DeckView::Presenter;
                    let mut button = IconButton::new(
                        Icon::Presentation,
                        if presenting { &words.audience } else { &words.presenter },
                    )
                    .pressed(presenting);
                    if presenting {
                        button = button.ink(t.color("primary"));
                    }
                    let presenter = ui.add(button);
                    ids.push(presenter.id);
                    if presenter.clicked() {
                        pressed.push(DeckKeyAction::Presenter);
                    }
                    if captioned {
                        let mut button = IconButton::new(Icon::Captions, &words.captions).pressed(captions_on);
                        if captions_on {
                            button = button.ink(t.color("primary"));
                        }
                        let toggle = ui.add(button);
                        ids.push(toggle.id);
                        if toggle.clicked() {
                            pressed.push(DeckKeyAction::Captions);
                        }
                    }
                });
            });
        };
        if shown_controls {
            ui.add_space(gap - ui.spacing().item_spacing.y);
            bar(ui, self.fullscreen, &mut control_ids, &mut actions);
        }

        // the presenter's own window beside the app's, drawn now from the same deck: its keys and
        // presses land with the page's, F there putting that window in full screen, and closing it
        // going back to the audience view
        if windowed {
            let ctx = ui.ctx().clone();
            let builder = ViewportBuilder::default()
                .with_title(words.presenter.clone())
                .with_inner_size(PRESENTER_WINDOW);
            let mut asked: Vec<DeckKeyAction> = Vec::new();
            ctx.show_viewport_immediate(
                ViewportId::from_hash_of(id.with("presenter-window")),
                builder,
                |ui, _| {
                    let t = tokens(ui.ctx());
                    let whole = ui.max_rect();
                    ui.painter().rect_filled(whole, 0.0, t.color("background"));
                    let inner = whole.shrink(16.0);
                    let mut room = ui.new_child(
                        UiBuilder::new()
                            .id_salt(id.with("presenter-window-room"))
                            .max_rect(inner)
                            .layout(Layout::top_down(Align::Min)),
                    );
                    // a screen reader hears where the deck stands in this window too
                    let live = room.interact(
                        Rect::from_min_size(inner.min, Vec2::ZERO),
                        id.with("presenter-window-spoken"),
                        Sense::hover(),
                    );
                    live.widget_info(|| WidgetInfo::labeled(Role::Label, true, &spoken));
                    room.ctx()
                        .accesskit_node_builder(live.id, |node| node.set_live(Live::Polite));
                    let stage_id = id.with("presenter-window");
                    let stage = presenter_view(&mut room, inner, (true, control + 8.0, true), stage_id, &mut slide);
                    if stage.clicked() {
                        stage.request_focus();
                    }
                    let full = room.ctx().input(|i| i.viewport().fullscreen.unwrap_or(false));
                    let mut ids = Vec::new();
                    let mut pressed = Vec::new();
                    // the controls along the window's foot, 16 in from its edge, under the view
                    let foot = Rect::from_min_max(pos2(inner.left(), inner.bottom() - control), inner.max);
                    let mut foot = room.new_child(
                        UiBuilder::new()
                            .id_salt(id.with("presenter-window-controls"))
                            .max_rect(foot)
                            .layout(Layout::top_down(Align::Min)),
                    );
                    bar(&mut foot, full, &mut ids, &mut pressed);
                    // the window is the deck's alone, so its keys work wherever the focus is in it;
                    // Space on a focused button presses it
                    let on_button = room
                        .memory(|m| m.focused())
                        .is_some_and(|focused| ids.contains(&focused));
                    for event in room.input(|i| i.events.clone()) {
                        if let Event::Key {
                            key,
                            pressed: true,
                            modifiers,
                            ..
                        } = event
                        {
                            if key == Key::Space && on_button {
                                continue;
                            }
                            if let Some(action) = deck_key_action(key, modifiers) {
                                if action == DeckKeyAction::Captions && !captioned {
                                    continue;
                                }
                                room.input_mut(|i| i.consume_key(modifiers, key));
                                pressed.push(action);
                            }
                        }
                    }
                    for action in pressed {
                        if action == DeckKeyAction::Fullscreen {
                            room.ctx().send_viewport_cmd(ViewportCommand::Fullscreen(!full));
                        } else {
                            asked.push(action);
                        }
                    }
                    if room.ctx().input(|i| i.viewport().close_requested())
                        && !asked.contains(&DeckKeyAction::Presenter)
                    {
                        asked.push(DeckKeyAction::Presenter);
                    }
                },
            );
            actions.extend(asked);
        }
        // a press on a button keeps the keys with the deck, as the web's keys bubble up to it from its buttons
        if !actions.is_empty() && ui.memory(|m| m.focused().is_none()) {
            ui.memory_mut(|m| m.request_focus(id));
        }
        if let Some(foot) = self.foot.take() {
            ui.add_space(gap - ui.spacing().item_spacing.y);
            let top = ui.cursor().top();
            foot(ui);
            let height = ui.min_rect().bottom() - top;
            if (height - foot_height).abs() > 0.5 {
                ui.data_mut(|d| d.insert_temp(id.with("foot"), height));
                ui.ctx().request_repaint();
            }
        }

        // the keys, while the deck or one of its buttons has the focus
        let focused = ui.memory(|m| m.focused());
        let on_button = focused.is_some_and(|focused| control_ids.contains(&focused));
        let owned = focused == Some(id) || on_button;
        out.keys = owned;
        if owned {
            let events = ui.input(|i| i.events.clone());
            for event in events {
                if let Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } = event
                {
                    // Space on a focused button presses it; the arrows still move the deck
                    if key == Key::Space && on_button {
                        continue;
                    }
                    if let Some(action) = deck_key_action(key, modifiers) {
                        if action == DeckKeyAction::Captions && !captioned {
                            continue;
                        }
                        ui.input_mut(|i| i.consume_key(modifiers, key));
                        actions.push(action);
                    }
                }
            }
        }
        if let Some(by) = back_or_on {
            actions.push(if by < 0 {
                DeckKeyAction::Previous
            } else {
                DeckKeyAction::Next
            });
        }

        // what the presses and keys do
        let mut target = stop;
        for action in actions {
            match action {
                DeckKeyAction::Next | DeckKeyAction::Previous | DeckKeyAction::First | DeckKeyAction::Last => {
                    if let Some((cues, position)) = timed {
                        if !self.seekable {
                            continue;
                        }
                        out.seek = match action {
                            DeckKeyAction::Next => cue_seek(cues, position, 1),
                            DeckKeyAction::Previous => cue_seek(cues, position, -1),
                            DeckKeyAction::First => cues.first().map(|cue| cue.start),
                            _ => cues.last().map(|cue| cue.start),
                        };
                    } else {
                        target = match action {
                            DeckKeyAction::Next => move_stop(slides, target, 1),
                            DeckKeyAction::Previous => move_stop(slides, target, -1),
                            DeckKeyAction::First => DeckStop::default(),
                            _ => move_stop(slides, target, stop_count as i64),
                        };
                    }
                }
                DeckKeyAction::Fullscreen => out.fullscreen = Some(!self.fullscreen),
                DeckKeyAction::Presenter => {
                    let next = if view == DeckView::Presenter {
                        DeckView::Audience
                    } else {
                        DeckView::Presenter
                    };
                    out.view_changed = Some(next);
                    if let Some(held) = self.view.as_deref_mut() {
                        *held = next;
                    }
                    ui.data_mut(|d| d.insert_temp(id.with("view"), next));
                }
                DeckKeyAction::Captions => out.captions = Some(!captions_on),
            }
        }
        if timed.is_none() && target != stop {
            if let Some(held) = self.stop.as_deref_mut() {
                *held = target;
            }
            ui.data_mut(|d| d.insert_temp(id.with("stop"), target));
            out.stop = target;
            if target.slide != stop.slide {
                out.slide_changed = Some(target.slide);
            }
            out.step_changed = Some(target.step);
        }
        // a narration's cue moves the deck by itself: the app still hears each stop it moves to
        if timed.is_some() {
            let told: Option<DeckStop> = ui.data(|d| d.get_temp(id.with("told")));
            if told != Some(stop) {
                ui.data_mut(|d| d.insert_temp(id.with("told"), stop));
                if let Some(before) = told {
                    if before.slide != stop.slide {
                        out.slide_changed = Some(stop.slide);
                    }
                    out.step_changed = Some(stop.step);
                }
            }
            if let Some(held) = self.stop.as_deref_mut() {
                *held = stop;
            }
        }
        out.response = main_response;
        out
    }

    /// The presenter's aside: the next stop as a small stage (or the end of the deck), the notes in
    /// their own room (scrolling when the deck fills its room), and the facts at its foot.
    #[allow(clippy::too_many_arguments)]
    fn presenter_aside(
        &self,
        ui: &mut Ui,
        words: &DeckWords,
        stop: DeckStop,
        next: DeckStop,
        last: bool,
        steps: usize,
        where_: &str,
        bounded: bool,
        slide: &mut DrawSlide<'_>,
    ) {
        let t = tokens(ui.ctx());
        let eyebrow = |ui: &mut Ui, text: &str| {
            ui.label(
                TextRole::Eyebrow
                    .rich(&t, text.to_uppercase())
                    .color(t.color("muted-foreground")),
            );
        };
        ui.spacing_mut().item_spacing.y = 6.0;
        eyebrow(ui, &words.next_slide);
        let width = ui.available_width();
        let preview = vec2(width, width * CANVAS_HEIGHT / CANVAS_WIDTH);
        if last {
            let (rect, _) = ui.allocate_exact_size(preview, Sense::hover());
            dashed_box(ui, rect, t.color("border"));
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                &words.end,
                t.text("sm").font(),
                t.color("muted-foreground"),
            );
        } else {
            let steps_next = self.slides.get(next.slide).map_or(1, |one| step_count(one.steps));
            let _ = Stage::new(self.id.with("next"))
                .step(next.step, steps_next)
                .preview(true)
                .show(ui, |ui, view| slide(ui, view, next.slide));
        }
        ui.add_space(16.0 - 6.0);
        eyebrow(ui, &words.notes);
        let notes = |ui: &mut Ui| match self.slides.get(stop.slide).and_then(|one| one.notes.as_ref()) {
            Some(notes) => {
                ui.label(t.text("base").rich(notes).color(t.color("foreground")));
            }
            None => {
                ui.label(t.text("base").rich(&words.no_notes).color(t.color("muted-foreground")));
            }
        };
        if bounded {
            // the facts take the aside's foot, the notes the room between
            let facts_height = t.text("sm").line_height;
            let notes_height = (ui.available_height() - facts_height - 16.0).max(48.0);
            ui.allocate_ui(vec2(width, notes_height), |ui| {
                ui.set_min_height(notes_height);
                ScrollArea::vertical()
                    .id_salt(self.id.with("notes"))
                    .max_height(notes_height)
                    .auto_shrink([false, false])
                    .show(ui, notes);
            });
        } else {
            notes(ui);
        }
        ui.add_space(16.0 - 6.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 16.0;
            let sm = t.text("sm");
            ui.label(sm.rich(where_).color(t.color("foreground")));
            if steps > 1 {
                ui.label(
                    sm.rich(words.step_of(stop.step + 1, steps))
                        .color(t.color("muted-foreground")),
                );
            }
            if let Some(elapsed) = self.elapsed {
                let mut job = egui::text::LayoutJob::default();
                sm.rich(format!("{} ", words.elapsed))
                    .color(t.color("muted-foreground"))
                    .append_to(&mut job, ui.style(), egui::FontSelection::Default, Align::Center);
                sm.rich(format_time(elapsed))
                    .color(t.color("foreground"))
                    .variation("wght", t.weight(Weight::Medium))
                    .append_to(&mut job, ui.style(), egui::FontSelection::Default, Align::Center);
                ui.label(job);
            }
        });
    }
}

/// A box drawn in dashes, as the web's `border-dashed`, for the end of the deck in the next
/// slide's place.
fn dashed_box(ui: &Ui, rect: Rect, color: Color32) {
    let stroke = Stroke::new(1.0, color);
    let r = rect.shrink(0.5);
    for (from, to) in [
        (r.left_top(), r.right_top()),
        (r.right_top(), r.right_bottom()),
        (r.right_bottom(), r.left_bottom()),
        (r.left_bottom(), r.left_top()),
    ] {
        ui.painter().extend(Shape::dashed_line(&[from, to], stroke, 4.0, 3.0));
    }
}
