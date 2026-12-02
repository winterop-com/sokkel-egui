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

/// The settings as kept between visits, a look and a trail as the web writes them.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct KeptSettings {
    pub look: String,
    pub trail: u8,
    pub ids: bool,
    pub zones: bool,
    pub toasts: bool,
}

impl Settings {
    /// What is kept of these settings between visits.
    pub fn kept(&self) -> KeptSettings {
        KeptSettings {
            look: look_key(self.look).to_owned(),
            trail: self.trail.seconds() as u8,
            ids: self.ids,
            zones: self.zones,
            toasts: self.toasts,
        }
    }

    /// These settings with what was kept, a look or trail not known left as it is.
    pub fn with(mut self, kept: &KeptSettings) -> Self {
        let looks = [DetectionLook::Box, DetectionLook::Brackets, DetectionLook::Marker];
        if let Some(look) = looks.into_iter().find(|look| look_key(*look) == kept.look) {
            self.look = look;
        }
        if let Some(trail) = Trail::ALL.into_iter().find(|trail| trail.seconds() as u8 == kept.trail) {
            self.trail = trail;
        }
        self.ids = kept.ids;
        self.zones = kept.zones;
        self.toasts = kept.toasts;
        self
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
