//! What every recording camera's finder saw in the last half hour, as the web's
//! `pages/Sightings.tsx`: newest first, narrowed to one kind, each a tile; a tile pressed opens
//! what is known of it, the tags people put on it, and Review at its moment.

use eframe::egui::Ui;
use sokkel_egui::detections::{DetectionBox, DetectionTiming, detection_at, detection_spans};
use sokkel_egui::{
    Button, ButtonSize, ButtonVariant, Card, Columns, DescriptionList, DetectionGallery, DetectionGalleryMin, Empty,
    Gap, Icon, PageHeader, Segmented, Sighting, Stack, TagsField, toolbar,
};

use crate::data::{KEPT, TAG_SUGGESTIONS, Watch};
use crate::format::{format_ago, format_clock};
use crate::sim::picture::paint_picture;
use crate::sim::world::{Label, View, camera_of, detections_between};

/// How the sightings' boxes are held and glided, as the review's.
const TIMING: DetectionTiming = DetectionTiming { hold: 1.0, gap: 2.0 };

/// The most tiles listed at once.
const LISTED: usize = 120;

/// One passage the finder saw, on one camera.
#[derive(Clone, Debug)]
pub struct Seen {
    /// The camera and the detection: `harbor-gate/p2-418`.
    pub id: String,
    pub camera: String,
    pub detection: String,
    pub label: Label,
    pub start: f64,
    pub end: f64,
    pub middle: f64,
    pub view: View,
    pub found: Option<DetectionBox>,
}

/// What the sightings hold between frames, as the web's stores: the kind shown (all first, then
/// each label), the sighting picked, and what was seen, kept while the recording cameras, their
/// views and the minute stay the same.
#[derive(Clone, Debug, Default)]
pub struct Looked {
    pub shown: usize,
    pub picked: Option<String>,
    kept: Option<(Vec<Recording>, f64, Vec<Seen>)>,
}

/// A recording camera as what it saw is kept by: its id, since when it records, and its view.
type Recording = (String, Option<f64>, View);

/// What the sightings ask of the app.
#[derive(Default)]
pub struct SightingsAsked {
    /// A camera's review at a moment.
    pub review: Option<(String, f64)>,
    /// A sighting's tags as they now stand.
    pub tags: Option<(String, Vec<String>)>,
}

impl Looked {
    /// What every recording camera saw over its kept half hour, newest first.
    pub fn seen(&mut self, watch: &Watch) -> &[Seen] {
        let minute = (watch.now() / 60.0).floor() * 60.0;
        let recording: Vec<Recording> = watch
            .cameras
            .seen()
            .iter()
            .filter(|row| row.recording_since.is_some())
            .map(|row| (row.id.clone(), row.recording_since, watch.view_of(&row.id)))
            .collect();
        let kept = self
            .kept
            .as_ref()
            .is_some_and(|(key, at, _)| *key == recording && *at == minute);
        if !kept {
            let mut out = Vec::new();
            for (id, since, view) in &recording {
                let from = (minute - KEPT).max(since.unwrap_or(minute));
                let found = detections_between(id, *view, from, minute, 1.0);
                let detections: Vec<_> = found.iter().map(|one| one.detection()).collect();
                for span in detection_spans(&detections, TIMING) {
                    let Some(index) = detections.iter().position(|one| one.id == span.id) else {
                        continue;
                    };
                    let middle = ((span.start + span.end) / 2.0).round();
                    out.push(Seen {
                        id: format!("{id}/{}", span.id),
                        camera: id.clone(),
                        detection: span.id.clone(),
                        label: found[index].label,
                        start: span.start,
                        end: span.end,
                        middle,
                        view: *view,
                        found: detection_at(&detections[index], middle, TIMING),
                    });
                }
            }
            out.sort_by(|a, b| b.start.total_cmp(&a.start));
            self.kept = Some((recording, minute, out));
        }
        self.kept.as_ref().map_or(&[], |(_, _, seen)| seen.as_slice())
    }
}

/// The sightings page.
pub fn sightings(ui: &mut Ui, watch: &Watch, looked: &mut Looked) -> SightingsAsked {
    let mut asked = SightingsAsked::default();
    let seen = looked.seen(watch).to_vec();
    let kinds: Vec<Option<Label>> = std::iter::once(None).chain(Label::ALL.map(Some)).collect();
    let kind = kinds[looked.shown.min(kinds.len() - 1)];
    let alerted: Vec<String> = watch
        .alerts
        .seen()
        .iter()
        .map(|alert| format!("{}/{}", alert.camera, alert.detection))
        .collect();
    let listed: Vec<&Seen> = seen
        .iter()
        .filter(|one| kind.is_none_or(|kind| one.label == kind))
        .collect();
    let tiles: Vec<Sighting> = listed
        .iter()
        .take(LISTED)
        .map(|one| {
            let mut sighting = Sighting::new(&one.id, format_clock(one.start))
                .label(one.label.words().to_lowercase())
                .alert(alerted.contains(&one.id));
            if let Some(spec) = camera_of(&one.camera) {
                sighting = sighting.place(spec.name);
            }
            if let Some(found) = one.found {
                if let Some(confidence) = found.confidence {
                    sighting = sighting.confidence(confidence);
                }
                sighting = sighting.found(found);
            }
            sighting
        })
        .collect();
    let picked = looked
        .picked
        .as_ref()
        .and_then(|id| seen.iter().find(|one| &one.id == id));

    Stack::new(Gap::Section).show(ui, |ui| {
        let _ = PageHeader::new("Sightings")
            .count(format!("{} in the last half hour", listed.len()))
            .show(ui, |_| {});
        let counts = kinds.iter().map(|kind| {
            Some(
                seen.iter()
                    .filter(|one| kind.is_none_or(|kind| one.label == kind))
                    .count(),
            )
        });
        let labels = kinds
            .iter()
            .map(|kind| kind.map_or("All".to_owned(), |kind| format!("{}s", kind.words())));
        let shown = &mut looked.shown;
        toolbar(
            ui,
            |ui| {
                ui.add(Segmented::new(shown, labels).counts(counts));
            },
            |_| {},
        );
        if let Some(one) = picked {
            let mut tags = watch
                .marks
                .seen_get(&one.id)
                .map(|mark| mark.tags.clone())
                .unwrap_or_default();
            let mut close = false;
            Card::new().small(true).show(ui, |ui| {
                Columns::new(2).min(256.0).gap(12.0).show(ui, 2, |ui, column, _| {
                    if column == 0 {
                        DescriptionList::new()
                            .small(true)
                            .text("Seen", one.label.words())
                            .text(
                                "Camera",
                                camera_of(&one.camera).map_or(one.camera.as_str(), |spec| spec.name),
                            )
                            .text(
                                "When",
                                format!("{}, {}", format_clock(one.start), format_ago(one.start, watch.now())),
                            )
                            .numeric("For", format!("{} seconds", (one.end - one.start).round()))
                            .code("Detection", &one.detection)
                            .show(ui);
                        return;
                    }
                    Stack::new(Gap::Sm).show(ui, |ui| {
                        let lower = |text: &str| text.trim().to_lowercase();
                        if TagsField::new("Tags")
                            .suggestions(&TAG_SUGGESTIONS)
                            .max(6)
                            .normalize(&lower)
                            .show(ui, &mut tags)
                        {
                            asked.tags = Some((one.id.clone(), tags.clone()));
                        }
                        ui.horizontal(|ui| {
                            let review = Button::new("Review")
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Sm)
                                .icon(Icon::History);
                            if ui.add(review).clicked() {
                                asked.review = Some((one.camera.clone(), one.start));
                            }
                            let shut = Button::new("Close").variant(ButtonVariant::Ghost).size(ButtonSize::Sm);
                            if ui.add(shut).clicked() {
                                close = true;
                            }
                        });
                    });
                });
            });
            if close {
                looked.picked = None;
            }
        }
        if tiles.is_empty() {
            Empty::new("Nothing seen")
                .description("No recording camera saw anything of this kind in the last half hour.")
                .show(ui, |_| {});
            return;
        }
        let chosen = looked.picked.clone();
        let pressed = DetectionGallery::new("sightings", &tiles)
            .selectable(true)
            .selected(chosen.as_deref())
            .min(DetectionGalleryMin::Sm)
            .show(ui, |drawn, sighting| {
                // a tile out of sight is not painted
                if !drawn.painter.clip_rect().is_positive() {
                    return;
                }
                let Some(one) = listed.iter().find(|one| one.id == sighting.id) else {
                    return;
                };
                if let Some(spec) = camera_of(&one.camera) {
                    paint_picture(drawn.painter, drawn.frame, spec, one.view, one.middle);
                }
            });
        if let Some(id) = pressed {
            looked.picked = (chosen.as_deref() != Some(id.as_str())).then_some(id);
        }
    });
    asked
}
