//! sokkel-egui's presentation parts, the counterpart of `@winterop-com/sokkel-ui-presentation`: a
//! slide's 16:9 stage, always dark, its slide laid out on a canvas of 64 by 36 rem and scaled to
//! fit (`Stage`, `SlideView`); the slide layouts (`Slide`, `TitleSlide`, `StepsSlide`,
//! `StatementSlide`, `QuoteSlide`, `ComparisonSlide`, `PictureSlide`) with the `Kicker` over their
//! headlines; the titles drawn over a picture or a slide (`LowerThird`, `ChapterBadge`); and the
//! deck that shows them one by one, live or timed by a narration's cues (`Deck`, `DeckPlayer`).

pub mod chapter_badge;
pub mod deck;
pub mod deck_player;
pub mod kicker;
pub mod lower_third;
pub mod slides;
pub mod stage;

pub use chapter_badge::{ChapterBadge, ChapterBadgeWords, ChapterSegment, chapter_at, chapter_segments};
pub use deck::{
    Deck, DeckCaption, DeckCue, DeckKeyAction, DeckResponse, DeckSlide, DeckStop, DeckView, DeckWords, caption_at,
    clamp_stop, cue_at, cue_seek, deck_key_action, deck_stops, move_stop, step_count, stop_index,
};
pub use deck_player::{DeckPlayer, DeckPlayerResponse, DeckPlayerWords};
pub use kicker::{Kicker, VideoOverlaySize, VideoOverlayTone};
pub use lower_third::{LowerThird, LowerThirdResponse, in_span};
pub use slides::{
    ComparisonSlide, ComparisonSlideWords, PictureFit, PictureSlide, QuoteSlide, ROOMY_STEPS, Slide, StatementSlide,
    StepState, StepsLater, StepsSlide, TitleSlide, fit_picture, step_states,
};
pub use stage::{CANVAS_HEIGHT, CANVAS_WIDTH, SLIDE_PADDING, SlideCanvas, SlideView, Stage, StageResponse};

/// Every paint the presentation parts read, which sokkel-design resolves for every theme.
pub const PAINTS_READ: &[&str] = &[
    "deck.base.rest.stage",
    "deck.base.rest.progress",
    "kicker.primary.rest.container",
    "kicker.neutral.rest.container",
    "kicker.warning.rest.container",
    "kicker.critical.rest.container",
    "slide.base.rest.headline",
    "title-slide.base.rest.headline",
    "title-slide.base.rest.subtitle",
    "statement-slide.base.rest.figure",
    "statement-slide.base.rest.statement",
    "statement-slide.base.rest.detail",
    "quote-slide.base.rest.mark",
    "quote-slide.base.rest.quote",
    "quote-slide.base.rest.credit",
    "steps-slide.base.rest.tile",
    "steps-slide.base.current.tile",
    "steps-slide.base.rest.text",
    "comparison-slide.base.rest.panel",
    "comparison-slide.base.rest.arrow",
    "comparison-slide.base.rest.bar",
    "lower-third.primary.rest.container",
    "lower-third.neutral.rest.container",
    "lower-third.warning.rest.container",
    "lower-third.critical.rest.container",
    "lower-third.base.rest.headline",
    "chapter-badge.primary.rest.container",
    "chapter-badge.neutral.rest.container",
    "chapter-badge.warning.rest.container",
    "chapter-badge.critical.rest.container",
    "chapter-badge.base.rest.count",
    "chapter-badge.base.rest.segments",
];
