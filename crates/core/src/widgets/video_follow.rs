//! Keeps a video's view on one detection, after sokkel-ui's `VideoFollow`, as `MapFollow` keeps a
//! map on one track: the player comes in on the part of the picture around it, and a banner in its
//! corner says what is followed, or that the finder has lost it, with a button that lets it go.

use egui::{Context, Frame, Id, Margin, RichText, Sense, Ui, vec2};

use super::{IconButton, PictureRegion};
use crate::detections::{Detection, DetectionBox, DetectionTiming, detection_at};
use crate::{Icon, Weight, icons, tokens};

/// The words the banner says. `{name}` stands for the detection's label and id.
#[derive(Clone, Debug)]
pub struct VideoFollowWords {
    /// While the view follows a detection.
    pub following: String,
    /// While the finder has lost it, the view held where it was last seen.
    pub lost: String,
    /// The button that lets it go.
    pub release: String,
}

impl Default for VideoFollowWords {
    fn default() -> Self {
        Self {
            following: "Following {name}".into(),
            lost: "Lost {name}".into(),
            release: "Stop following".into(),
        }
    }
}

/// The smallest share of the picture the view comes in to.
const CLOSEST: f32 = 0.2;

/// The part of the picture a view holds around a box: `room` times its larger side (never less than
/// a fifth of the picture, never more than the whole), centered on it and kept inside the picture.
pub fn follow_region(found: &DetectionBox, room: f32) -> PictureRegion {
    let size = (found.w.max(found.h) * room).clamp(CLOSEST, 1.0);
    let inside = |middle: f32| (middle - size / 2.0).max(0.0).min(1.0 - size);
    PictureRegion {
        x: inside(found.x + found.w / 2.0),
        y: inside(found.y + found.h / 2.0),
        w: size,
        h: size,
    }
}

/// Keeps a video's view on one detection: hand [`VideoFollow::view`] to the player's `view`, and
/// show the banner in its `overlay`. The view comes in to the part of the picture around the
/// detection and moves with it; while the finder has lost it the view holds where it was last seen
/// and the banner says so. Let go (the banner's button), the app drops the follow and the player
/// shows the whole picture again.
pub struct VideoFollow<'a> {
    id_salt: Id,
    detection: &'a Detection,
    room: f32,
    time: f64,
    offset: f64,
    timing: DetectionTiming,
    words: VideoFollowWords,
}

impl<'a> VideoFollow<'a> {
    pub fn new(id_salt: impl egui::AsIdSalt, detection: &'a Detection) -> Self {
        Self {
            id_salt: Id::unique(id_salt),
            detection,
            room: 3.0,
            time: 0.0,
            offset: 0.0,
            timing: DetectionTiming::default(),
            words: VideoFollowWords::default(),
        }
    }

    /// How many of the detection's own sizes the view holds around it (3); the view is never closer
    /// than a fifth of the picture.
    pub fn room(mut self, room: f32) -> Self {
        self.room = room;
        self
    }

    /// The moment followed, in seconds of the video.
    pub fn time(mut self, time: f64) -> Self {
        self.time = time;
        self
    }

    /// Seconds added to the time before the samples are read, as the overlay's `offset`.
    pub fn offset(mut self, offset: f64) -> Self {
        self.offset = offset;
        self
    }

    /// How long it counts as seen after its last sample, in seconds, as the overlay's `hold`.
    pub fn hold(mut self, hold: f64) -> Self {
        self.timing.hold = hold;
        self
    }

    /// The longest gap between two samples it glides across, in seconds, as the overlay's `gap`.
    pub fn gap(mut self, gap: f64) -> Self {
        self.timing.gap = gap;
        self
    }

    pub fn words(mut self, words: VideoFollowWords) -> Self {
        self.words = words;
        self
    }

    fn found(&self) -> Option<DetectionBox> {
        detection_at(self.detection, self.time + self.offset, self.timing)
    }

    fn held(&self) -> Id {
        self.id_salt.with(("held", self.detection.id.as_str()))
    }

    /// The part of the picture the player shows: around the detection where it is, or held where
    /// it was last seen while it is lost; `None` before it was ever seen.
    pub fn view(&self, ctx: &Context) -> Option<PictureRegion> {
        match self.found() {
            Some(found) => {
                let region = follow_region(&found, self.room);
                ctx.data_mut(|d| d.insert_temp(self.held(), region));
                Some(region)
            }
            None => ctx.data(|d| d.get_temp(self.held())),
        }
    }

    /// The banner, in the player's top corner: a crosshair in the detection's color (at half
    /// strength while it is lost), Following or Lost and its name, and the button that lets it go.
    /// True when it was let go.
    pub fn show(&self, ui: &mut Ui) -> bool {
        let t = tokens(ui.ctx());
        let lost = self.found().is_none();
        let name = match &self.detection.label {
            Some(label) => format!("{label} {}", self.detection.id),
            None => self.detection.id.clone(),
        };
        let said = if lost { &self.words.lost } else { &self.words.following }.replace("{name}", &name);
        let ink = t.color("terminal-foreground");
        let mut released = false;
        let spec = t.text("xs");
        Frame::NONE
            .fill(t.color_at("terminal", 0.8))
            .corner_radius(t.radius("control"))
            .inner_margin(Margin {
                left: 8,
                right: 2,
                top: 2,
                bottom: 2,
            })
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                ui.horizontal(|ui| {
                    let (mark, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
                    let color = self.detection.color(&t);
                    icons::paint(
                        ui.painter(),
                        mark.center(),
                        Icon::Crosshair,
                        14.0,
                        if lost { color.gamma_multiply(0.5) } else { color },
                    );
                    // the name gives way to the button, cut with an ellipsis
                    let room = (ui.available_width() - t.density("control-xs") - 6.0).max(0.0);
                    ui.scope(|ui| {
                        ui.set_max_width(room);
                        ui.add(
                            egui::Label::new(
                                RichText::new(said)
                                    .size(spec.size)
                                    .line_height(Some(spec.line_height))
                                    .variation("wght", t.weight(Weight::Medium))
                                    .color(ink),
                            )
                            .truncate(),
                        );
                    });
                    released = ui
                        .add(IconButton::new(Icon::X, &self.words.release).xs().on_picture(true))
                        .clicked();
                });
            });
        released
    }
}
