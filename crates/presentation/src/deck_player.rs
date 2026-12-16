//! A deck played to a narration, after sokkel-ui's `DeckPlayer`. egui plays no sound: the app plays
//! the narration, and the player keeps its clock, follows its cues and tells the app when to play,
//! pause and seek.

use egui::{Key, Modifiers, Sense, Ui};
use sokkel_egui::{Catalog, PlayButton, Position, tokens};

use crate::deck::{Deck, DeckCue, DeckResponse};
use crate::stage::SlideView;

/// The words a deck player says.
#[derive(Clone, Debug)]
pub struct DeckPlayerWords {
    /// What the narration's player is called (`deckPlayer.narration`).
    pub narration: String,
}

impl Default for DeckPlayerWords {
    fn default() -> Self {
        Self {
            narration: "Narration".into(),
        }
    }
}

impl DeckPlayerWords {
    /// The words under their message ids in `catalog`, English where it lacks them.
    pub fn from_catalog(catalog: &Catalog) -> Self {
        let english = Self::default();
        Self {
            narration: catalog.word("deckPlayer.narration", &english.narration),
        }
    }
}

/// What a deck player answers with.
pub struct DeckPlayerResponse {
    /// The deck's answer: its stop and the slides and steps the cues moved it to.
    pub deck: DeckResponse,
    /// The narration started (true) or stopped on this frame, by the play button, `K`, or its end:
    /// the app starts or pauses its sound.
    pub playing: Option<bool>,
    /// Where the narration was moved to on this frame, by a key, a button or the scrubber: the app
    /// seeks its sound there. The position is already there.
    pub seek: Option<f64>,
}

/// A deck played to a narration, after sokkel-ui's `DeckPlayer`: the deck, timed by its cues at the
/// narration's position, with the narration's player as a card under it (play and pause, the
/// waveform or the slider to seek, the time). The app plays the sound: the player keeps the
/// position moving while it plays, by the frame's time, and stops at the end; the app may set the
/// position from its sound's own clock every frame instead. A key or a deck button seeks to another
/// cue, and `K` plays and pauses while the deck has the focus.
#[must_use = "show it with `.show(ui, ...)`"]
pub struct DeckPlayer<'a> {
    deck: Deck<'a>,
    cues: &'a [DeckCue],
    position: &'a mut f64,
    playing: &'a mut bool,
    duration: f64,
    waveform: Option<&'a [f32]>,
    words: Option<DeckPlayerWords>,
}

impl<'a> DeckPlayer<'a> {
    /// The `deck` played to a narration `duration` seconds long, moved by `cues`, at `position`,
    /// playing while `playing` holds.
    pub fn new(deck: Deck<'a>, cues: &'a [DeckCue], position: &'a mut f64, playing: &'a mut bool) -> Self {
        Self {
            deck,
            cues,
            position,
            playing,
            duration: 0.0,
            waveform: None,
            words: None,
        }
    }

    /// The narration's length in seconds.
    pub fn duration(mut self, seconds: f64) -> Self {
        self.duration = seconds;
        self
    }

    /// The narration's levels from start to end, each from 0 to 1, drawn as its scrubber.
    pub fn waveform(mut self, levels: &'a [f32]) -> Self {
        self.waveform = Some(levels);
        self
    }

    pub fn words(mut self, words: DeckPlayerWords) -> Self {
        self.words = Some(words);
        self
    }

    pub fn show(self, ui: &mut Ui, slide: impl FnMut(&mut Ui, &SlideView, usize)) -> DeckPlayerResponse {
        let words = self
            .words
            .clone()
            .unwrap_or_else(|| DeckPlayerWords::from_catalog(&Catalog::of(ui.ctx())));
        let duration = self.duration.max(0.0);
        let position = self.position;
        let playing = self.playing;
        let mut told_playing = None;
        // the narration's clock, while it plays: on by the frame's time, stopped at its end
        if *playing {
            let dt = f64::from(ui.input(|i| i.stable_dt).min(0.1));
            *position = (*position + dt).min(duration);
            if *position >= duration {
                *playing = false;
                told_playing = Some(false);
            } else {
                ui.ctx().request_repaint();
            }
        }
        let at = *position;
        let mut toggled = false;
        let mut scrubbed = None;
        let label = words.narration.clone();
        let waveform = self.waveform;
        let is_playing = *playing;
        let deck = self.deck.timed(self.cues, at).seekable(true).foot(|ui| {
            let t = tokens(ui.ctx());
            // the card: rounded by radius-surface, bordered, on the card ground, as AudioPlayer's
            let frame = egui::Frame::new()
                .fill(t.color("card"))
                .stroke(egui::Stroke::new(1.0, t.color("border")))
                .corner_radius(t.radius("surface"))
                .inner_margin(egui::Margin {
                    left: 4,
                    right: 12,
                    top: 4,
                    bottom: 4,
                });
            let card = frame.show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    if ui.add(PlayButton::new(is_playing)).clicked() {
                        toggled = true;
                    }
                    let mut slider =
                        Position::new(("deck-narration", label.as_str()), at, duration, &label).height(24.0);
                    if let Some(levels) = waveform {
                        slider = slider.waveform(levels);
                    }
                    let answer = slider.show(ui);
                    if let Some(seconds) = answer.seek {
                        scrubbed = Some(seconds);
                    }
                });
            });
            let response = card.response.interact(Sense::hover());
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Group, true, &label));
        });
        let deck = deck.show(ui, slide);
        if deck.keys && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::K)) {
            toggled = true;
        }
        let mut seek = deck.seek.or(scrubbed);
        if let Some(seconds) = seek.as_mut() {
            *seconds = seconds.clamp(0.0, duration);
            *position = *seconds;
        }
        if toggled {
            // playing again from the end starts over
            if !*playing && *position >= duration {
                *position = 0.0;
                seek = Some(0.0);
            }
            *playing = !*playing;
            told_playing = Some(*playing);
            ui.ctx().request_repaint();
        }
        DeckPlayerResponse {
            deck,
            playing: told_playing,
            seek,
        }
    }
}
