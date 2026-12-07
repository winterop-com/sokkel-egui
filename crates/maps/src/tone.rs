//! The colors overlays on a map are drawn in, after sokkel-ui-maps' `tone`.

use egui::Color32;
use sokkel_egui::{Tokens, TrackAffiliation};

/// The color an overlay on a map is drawn in: a track affiliation's, so a sensor's cover or a link
/// reads as the side it belongs to, or `Plain` for what belongs to no side.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MapTone {
    Friend,
    Hostile,
    Neutral,
    Unknown,
    Pending,
    #[default]
    Plain,
}

impl MapTone {
    /// Every tone, in the order a legend lists them.
    pub const ALL: [MapTone; 6] = [
        Self::Friend,
        Self::Hostile,
        Self::Neutral,
        Self::Unknown,
        Self::Pending,
        Self::Plain,
    ];

    /// The color token it is drawn in: the affiliations' tokens, and the muted foreground for plain.
    pub fn token(self) -> &'static str {
        match self {
            Self::Friend => TrackAffiliation::Friend.token(),
            Self::Hostile => TrackAffiliation::Hostile.token(),
            Self::Neutral => TrackAffiliation::Neutral.token(),
            Self::Unknown => TrackAffiliation::Unknown.token(),
            Self::Pending => TrackAffiliation::Pending.token(),
            Self::Plain => "muted-foreground",
        }
    }
}

impl From<TrackAffiliation> for MapTone {
    fn from(affiliation: TrackAffiliation) -> Self {
        match affiliation {
            TrackAffiliation::Friend => Self::Friend,
            TrackAffiliation::Hostile => Self::Hostile,
            TrackAffiliation::Neutral => Self::Neutral,
            TrackAffiliation::Unknown => Self::Unknown,
            TrackAffiliation::Pending => Self::Pending,
        }
    }
}

/// Colors for some tones in place of their tokens, as a layer's `colors`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ToneColors(Vec<(MapTone, Color32)>);

impl ToneColors {
    /// `tone` drawn in `color`.
    pub fn with(mut self, tone: MapTone, color: Color32) -> Self {
        self.0.retain(|(one, _)| *one != tone);
        self.0.push((tone, color));
        self
    }

    /// The color `tone` is drawn in: its own here, else its token's.
    pub fn color(&self, t: &Tokens, tone: MapTone) -> Color32 {
        self.0
            .iter()
            .find(|(one, _)| *one == tone)
            .map_or_else(|| t.color(tone.token()), |(_, color)| *color)
    }
}
