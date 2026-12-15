//! The small line over a slide's headline, after sokkel-ui's `Kicker`, and the tones and sizes the
//! titles drawn over a picture share (`LowerThird.shared.ts`).

use std::sync::Arc;

use egui::{Galley, Response, Sense, Ui, vec2};
use sokkel_egui::{Tokens, tokens};

use crate::stage::{Piece, SlideView, Words, ink};

/// The accent a title over a picture is drawn in: the theme's own on the terminal ground, or plain,
/// worrying or bad news. Each ink reads at 4.5:1 on the terminal ground in every theme.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum VideoOverlayTone {
    #[default]
    Primary,
    Neutral,
    Warning,
    Critical,
}

impl VideoOverlayTone {
    /// The tones in order.
    pub const ALL: [Self; 4] = [Self::Primary, Self::Neutral, Self::Warning, Self::Critical];

    /// The tone's name in the contract.
    pub fn key(self) -> &'static str {
        match self {
            Self::Primary => "primary",
            Self::Neutral => "neutral",
            Self::Warning => "warning",
            Self::Critical => "critical",
        }
    }

    /// The tone's mark (a bar, a segment) on the terminal ground.
    pub(crate) fn mark(self, t: &Tokens, part: &str) -> egui::Color32 {
        let or = match self {
            Self::Primary => "terminal-accent",
            Self::Neutral => "terminal-muted",
            Self::Warning => "terminal-warning",
            Self::Critical => "terminal-critical",
        };
        ink(t, &format!("{part}.{}.rest.container", self.key()), Piece::Mark, or)
    }

    /// The tone's ink (a kicker, a title) on the terminal ground.
    pub(crate) fn ink(self, t: &Tokens, part: &str) -> egui::Color32 {
        let or = match self {
            Self::Primary => "terminal-accent",
            Self::Neutral => "terminal-foreground",
            Self::Warning => "terminal-warning",
            Self::Critical => "terminal-critical",
        };
        ink(t, &format!("{part}.{}.rest.container", self.key()), Piece::Ink, or)
    }
}

/// How large a title over a picture is drawn; each size steps up the type scale as the picture grows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum VideoOverlaySize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl VideoOverlaySize {
    pub const ALL: [Self; 3] = [Self::Sm, Self::Md, Self::Lg];
}

/// The small line over a slide's headline, as a broadcast sets it: `text.base` at 600, in capitals,
/// letter-spaced as the eyebrow role is, in the tone's ink (the accent by default). Every slide
/// layout draws its kicker with it; a free slide's content can too.
#[must_use = "show it with `.show(ui, view)`"]
pub struct Kicker {
    words: String,
    tone: VideoOverlayTone,
}

impl Kicker {
    pub fn new(words: impl Into<String>) -> Self {
        Self {
            words: words.into(),
            tone: VideoOverlayTone::Primary,
        }
    }

    pub fn tone(mut self, tone: VideoOverlayTone) -> Self {
        self.tone = tone;
        self
    }

    /// The line laid out at `scale` within `width` on the screen.
    pub(crate) fn galley(&self, ui: &Ui, scale: f32, width: f32) -> Arc<Galley> {
        let t = tokens(ui.ctx());
        Words::kicker(&t, self.tone.ink(&t, "kicker")).lay(ui, &self.words, scale, width)
    }

    /// The line at the next place in `ui`, at the size the stage's scale gives it.
    pub fn show(self, ui: &mut Ui, view: &SlideView) -> Response {
        let galley = self.galley(ui, view.canvas.scale, ui.available_width());
        let (rect, response) = ui.allocate_exact_size(vec2(galley.size().x, galley.size().y), Sense::hover());
        let words = self.words.clone();
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &words));
        ui.painter().galley(rect.min, galley, egui::Color32::PLACEHOLDER);
        response
    }
}
