//! What the watch keeps between visits, as the web's `settings.ts`: how the finder's boxes are
//! drawn and how alerts are told.

use sokkel_egui::DetectionLook;

/// Seconds of each thing's path drawn behind it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Trail {
    Off,
    #[default]
    Two,
    Five,
}

impl Trail {
    pub const ALL: [Trail; 3] = [Trail::Off, Trail::Two, Trail::Five];

    pub fn seconds(self) -> f64 {
        match self {
            Trail::Off => 0.0,
            Trail::Two => 2.0,
            Trail::Five => 5.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub look: DetectionLook,
    pub trail: Trail,
    /// Whether each box's tag says its id.
    pub ids: bool,
    /// Whether the zones are drawn over a camera's picture.
    pub zones: bool,
    /// Whether a new critical alert is told in the corner, beside the bell.
    pub toasts: bool,
    /// Whether the tour has been seen.
    pub toured: bool,
}

pub const DEFAULT_SETTINGS: Settings = Settings {
    look: DetectionLook::Brackets,
    trail: Trail::Two,
    ids: false,
    zones: true,
    toasts: true,
    toured: false,
};

impl Default for Settings {
    fn default() -> Self {
        DEFAULT_SETTINGS
    }
}

/// A look as the web writes it.
pub fn look_key(look: DetectionLook) -> &'static str {
    match look {
        DetectionLook::Box => "box",
        DetectionLook::Brackets => "brackets",
        DetectionLook::Marker => "marker",
    }
}
