//! A camera's recorded half hour played back, as the web's `pages/Review.tsx`: its picture at the
//! moment the review stands at with the finder's boxes, a way back and on and to play it at one,
//! four or sixteen times, where each thing was seen over the stretch (the alerted ones on the
//! alerts' lane), and each sighting as a tile that goes to its moment.

use std::collections::HashMap;

use eframe::egui::{Sense, Ui, vec2};
use sokkel_egui::{
    Button, ButtonSize, ButtonVariant, Detection, DetectionGallery, DetectionOverlay, DetectionTimeline, Empty, Gap,
    Icon, PageHeader, Segmented, Sighting, Stack, TextRole, TimelineSpan, TransportButton, cut_corners, tokens,
};

use sokkel_egui::detections::{DetectionTiming, detection_at, detection_spans};

use crate::data::{KEPT, Watch};
use crate::format::{format_clock, format_offset};
use crate::sim::picture::paint_picture;
use crate::sim::world::{Label, View, camera_of, detections_between};

/// The speeds the review plays at.
pub const SPEEDS: [f64; 3] = [1.0, 4.0, 16.0];

/// How the review's boxes are held and glided, as the web's `{ hold: 1, gap: 2 }`.
const TIMING: DetectionTiming = DetectionTiming { hold: 1.0, gap: 2.0 };

/// What the review holds between frames, as the web's stores: the moment it stands at by camera,
/// whether it plays and how fast, and what the finder saw over the stretch shown, kept while the
/// camera, its view and the stretch stay the same.
#[derive(Clone, Debug)]
pub struct Reviewing {
    /// The moment the review stands at, in scene seconds, by camera.
    pub at: HashMap<String, f64>,
    pub playing: bool,
    /// The speed, by its index in `SPEEDS`.
    pub speed: usize,
    /// The app's clock, in milliseconds, when playing last stepped.
    pub last: Option<i64>,
    seen: Option<Seen>,
}

impl Default for Reviewing {
    fn default() -> Self {
        Self {
            at: HashMap::new(),
            playing: false,
            speed: 1,
            last: None,
            seen: None,
        }
    }
}

#[derive(Clone, Debug)]
struct Seen {
    camera: String,
    view: View,
    from: f64,
    to: f64,
    detections: Vec<(Detection, Label)>,
}

/// The stretch a camera's review covers, from and to in scene seconds: the last whole minute back
/// to the kept half hour or to when recording began; `None` while it is not recording.
pub fn stretch(watch: &Watch, id: &str) -> Option<(f64, f64)> {
    let since = watch.cameras.seen_get(id)?.recording_since?;
    let minute = (watch.now() / 60.0).floor() * 60.0;
    Some(((minute - KEPT).max(since), minute))
}

impl Reviewing {
    /// Opens a camera's review at a moment, as the web's `reviewCamera` sets it before going.
    pub fn open_at(&mut self, camera: &str, at: f64) {
        self.at.insert(camera.to_owned(), at);
    }

    /// Where the review of a camera stands: the moment set, five minutes before the end when none
    /// is, kept inside the stretch.
    pub fn shown(&self, id: &str, from: f64, to: f64) -> f64 {
        self.at.get(id).copied().unwrap_or(to - 300.0).max(from).min(to)
    }

    fn set(&mut self, id: &str, t: f64, from: f64, to: f64) {
        self.at.insert(id.to_owned(), t.max(from).min(to));
    }

    /// Plays the review on by the time passed on the app's clock at its speed, stopping at the
    /// end; whether it still plays.
    pub fn step(&mut self, watch: &Watch, id: &str, now: i64) -> bool {
        if !self.playing {
            self.last = None;
            return false;
        }
        let Some((from, to)) = stretch(watch, id) else {
            self.playing = false;
            self.last = None;
            return false;
        };
        let last = self.last.replace(now).unwrap_or(now);
        let next = self.shown(id, from, to) + (now - last) as f64 / 1000.0 * SPEEDS[self.speed];
        if next >= to {
            self.set(id, to, from, to);
            self.playing = false;
            self.last = None;
            return false;
        }
        self.set(id, next, from, to);
        true
    }

    /// Leaving the review stops it, so it does not play on unseen.
    pub fn leave(&mut self) {
        self.playing = false;
        self.last = None;
    }

    fn seen(&mut self, id: &str, view: View, from: f64, to: f64) -> &[(Detection, Label)] {
        let kept = self
            .seen
            .as_ref()
            .is_some_and(|seen| seen.camera == id && seen.view == view && seen.from == from && seen.to == to);
        if !kept {
            let detections = detections_between(id, view, from, to, 1.0)
                .iter()
                .map(|found| (found.detection(), found.label))
                .collect();
            self.seen = Some(Seen {
                camera: id.to_owned(),
                view,
                from,
                to,
                detections,
            });
        }
        self.seen.as_ref().map_or(&[], |seen| seen.detections.as_slice())
    }
}

/// What the review asks of the app.
#[derive(Default)]
pub struct ReviewAsked {
    /// Back to the camera live.
    pub live: bool,
}

/// The review page.
pub fn review(ui: &mut Ui, watch: &Watch, reviewing: &mut Reviewing, id: &str) -> ReviewAsked {
    let mut asked = ReviewAsked::default();
    let Some(spec) = camera_of(id) else {
        return asked;
    };
    let Some((from, to)) = stretch(watch, id) else {
        Empty::new("Not recording")
            .description(format!(
                "{} keeps nothing to review. Record it from its page.",
                spec.name
            ))
            .show(ui, |_| {});
        return asked;
    };
    let view = watch.view_of(id);
    let shown = reviewing.shown(id, from, to);
    let options = watch.settings;
    let alerted: Vec<&str> = watch
        .alerts
        .seen()
        .iter()
        .filter(|alert| alert.camera == id)
        .map(|alert| alert.detection.as_str())
        .collect();
    let seen = reviewing.seen(id, view, from, to).to_vec();
    let detections: Vec<Detection> = seen.iter().map(|(detection, _)| detection.clone()).collect();
    let spans: Vec<TimelineSpan> = detection_spans(&detections, TIMING)
        .into_iter()
        .map(|span| {
            let alert = alerted.contains(&span.id.as_str());
            TimelineSpan {
                start: span.start - from,
                end: span.end - from,
                alert,
                ..span.into()
            }
        })
        .collect();
    let mut moments = Vec::new();
    let sightings: Vec<Sighting> = spans
        .iter()
        .rev()
        .filter_map(|span| {
            let (detection, label) = seen.iter().find(|(one, _)| one.id == span.id)?;
            let middle = from + (span.start + span.end) / 2.0;
            let found = detection_at(detection, middle, TIMING);
            moments.push(middle.round());
            let mut sighting = Sighting::new(&span.id, format_clock(from + span.start))
                .label(label.words().to_lowercase())
                .place(spec.name)
                .alert(span.alert);
            if let Some(found) = found {
                if let Some(confidence) = found.confidence {
                    sighting = sighting.confidence(confidence);
                }
                sighting = sighting.found(found);
            }
            Some(sighting)
        })
        .collect();

    Stack::new(Gap::Section).show(ui, |ui| {
        let _ = PageHeader::new(format!("{} review", spec.name))
            .count(format!("{} to {}", format_clock(from), format_clock(to)))
            .show(ui, |ui| {
                let live = Button::new("Live")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .icon(Icon::Radio);
                if ui.add(live).clicked() {
                    asked.live = true;
                }
            });

        let t = tokens(ui.ctx());
        let width = ui.available_width();
        let (picture, response) = ui.allocate_exact_size(vec2(width, width * 9.0 / 16.0), Sense::hover());
        let painter = ui.painter_at(picture);
        painter.rect_filled(picture, t.radius("surface"), t.color("terminal"));
        paint_picture(&painter, picture, spec, view, shown);
        DetectionOverlay::new(("review-boxes", id), &detections)
            .time(shown)
            .hold(TIMING.hold)
            .gap(TIMING.gap)
            .look(options.look)
            .trail(options.trail.seconds())
            .ids(options.ids)
            .paint(&painter, picture);
        cut_corners(&painter, picture, t.radius("surface"), t.color("background"));
        let said = format!("{} at {}", spec.name, format_clock(shown));
        response.widget_info(|| eframe::egui::WidgetInfo::labeled(eframe::egui::Role::Image, true, &said));

        let mut to_set = None;
        ui.horizontal_wrapped(|ui| {
            if ui
                .add(TransportButton::new(Icon::SkipBack, "Back 10 seconds"))
                .clicked()
            {
                to_set = Some(shown - 10.0);
            }
            let (icon, said) = if reviewing.playing {
                (Icon::Pause, "Pause")
            } else {
                (Icon::Play, "Play")
            };
            if ui.add(TransportButton::new(icon, said)).clicked() {
                reviewing.playing = !reviewing.playing;
                reviewing.last = None;
            }
            if ui
                .add(TransportButton::new(Icon::SkipForward, "On 10 seconds"))
                .clicked()
            {
                to_set = Some(shown + 10.0);
            }
            let place = format!(
                "{} \u{b7} {} of {}",
                format_clock(shown),
                format_offset(shown - from),
                format_offset(to - from)
            );
            ui.label(TextRole::Body.rich(&t, place).color(t.color("muted-foreground")));
            ui.add(Segmented::new(&mut reviewing.speed, ["1\u{d7}", "4\u{d7}", "16\u{d7}"]));
        });
        if let Some(seconds) = DetectionTimeline::new(("review-timeline", id), &spans, to - from)
            .time(Some(shown - from))
            .seekable(true)
            .show(ui)
        {
            to_set = Some(from + seconds);
        }
        if sightings.is_empty() {
            ui.label(
                TextRole::Body
                    .rich(&t, "Nothing was seen in this stretch.")
                    .color(t.color("muted-foreground")),
            );
        } else {
            let selected = spans
                .iter()
                .find(|span| shown - from >= span.start && shown - from <= span.end)
                .map(|span| span.id.as_str());
            let picked = DetectionGallery::new(("review-sightings", id), &sightings)
                .selectable(true)
                .selected(selected)
                .show(ui, |drawn, sighting| {
                    // a tile out of sight is not painted
                    if !drawn.painter.clip_rect().is_positive() {
                        return;
                    }
                    let at = sightings
                        .iter()
                        .position(|one| std::ptr::eq(one, sighting))
                        .map_or(shown, |index| moments[index]);
                    paint_picture(drawn.painter, drawn.frame, spec, view, at);
                });
            if let Some(picked) = picked
                && let Some(span) = spans.iter().find(|span| span.id == picked)
            {
                to_set = Some(from + span.start);
            }
        }
        if let Some(t) = to_set {
            reviewing.set(id, t, from, to);
        }
    });
    asked
}
