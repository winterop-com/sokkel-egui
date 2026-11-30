//! Where things were seen over a video, as a playback bar marked with them, after sokkel-ui's
//! `DetectionTimeline`: the spans that call for a look on a lane of their own, a lane per kind of
//! thing, a playhead at the moment shown and the time along the foot.

use egui::{
    Color32, CursorIcon, Id, Rect, RichText, Sense, Stroke, StrokeKind, Ui, WidgetInfo, WidgetText, pos2, vec2,
};

use super::media_controls::format_time;
use crate::detections::{DetectionSpan, TrackAffiliation, detection_color};
use crate::{TextRole, Weight, tokens};

/// A stretch on the timeline: a detection's span, and whether it calls for a look.
#[derive(Clone, Debug, PartialEq)]
pub struct TimelineSpan {
    pub id: String,
    pub label: Option<String>,
    pub affiliation: Option<TrackAffiliation>,
    pub start: f64,
    pub end: f64,
    /// It calls for a look: drawn in the critical color, on the alerts' lane.
    pub alert: bool,
}

impl From<DetectionSpan> for TimelineSpan {
    fn from(span: DetectionSpan) -> Self {
        Self {
            id: span.id,
            label: span.label,
            affiliation: span.affiliation,
            start: span.start,
            end: span.end,
            alert: false,
        }
    }
}

/// The words the timeline says. `{name}` and `{time}` stand for a span's name and its start.
#[derive(Clone, Debug)]
pub struct DetectionTimelineWords {
    /// What the timeline is called to a screen reader.
    pub timeline: String,
    /// The lane of the spans that call for a look.
    pub alerts: String,
    /// A span as a button that seeks to its start.
    pub seek: String,
}

impl Default for DetectionTimelineWords {
    fn default() -> Self {
        Self {
            timeline: "Detections over time".into(),
            alerts: "Alerts".into(),
            seek: "Go to {name} at {time}".into(),
        }
    }
}

/// The steps the axis counts in, in seconds: about six ticks on one a reader counts in.
const STEPS: [f64; 13] = [
    1.0, 2.0, 5.0, 10.0, 15.0, 30.0, 60.0, 120.0, 300.0, 600.0, 900.0, 1800.0, 3600.0,
];

/// Where things were seen over a video: a lane of the spans that call for a look (in `critical`)
/// when any does, then a lane per label (each span in its affiliation's track color, `primary`
/// without one), a playhead at `time`, and the time along the foot. With `seekable` a press on a
/// span goes to its start and a press elsewhere on a lane to that moment, so the timeline drives
/// the player above it. `labels` picks which kinds get lanes, and in what order.
pub struct DetectionTimeline<'a> {
    id_salt: Id,
    spans: &'a [TimelineSpan],
    duration: f64,
    time: Option<f64>,
    seekable: bool,
    labels: Option<&'a [&'a str]>,
    words: DetectionTimelineWords,
}

struct Lane<'s> {
    name: String,
    spans: Vec<&'s TimelineSpan>,
    alert: bool,
}

impl<'a> DetectionTimeline<'a> {
    pub fn new(id_salt: impl egui::AsIdSalt, spans: &'a [TimelineSpan], duration: f64) -> Self {
        Self {
            id_salt: Id::unique(id_salt),
            spans,
            duration,
            time: None,
            seekable: false,
            labels: None,
            words: DetectionTimelineWords::default(),
        }
    }

    /// The playhead, in seconds.
    pub fn time(mut self, time: Option<f64>) -> Self {
        self.time = time;
        self
    }

    /// Makes spans buttons that seek to their start, and a press on a lane seek to that moment.
    pub fn seekable(mut self, seekable: bool) -> Self {
        self.seekable = seekable;
        self
    }

    /// Which labels get lanes, in this order; every label seen, in the order first seen, without.
    pub fn labels(mut self, labels: &'a [&'a str]) -> Self {
        self.labels = Some(labels);
        self
    }

    pub fn words(mut self, words: DetectionTimelineWords) -> Self {
        self.words = words;
        self
    }

    fn lanes(&self) -> Vec<Lane<'a>> {
        let mut kinds: Vec<String> = match self.labels {
            Some(labels) => labels.iter().map(|label| (*label).to_owned()).collect(),
            None => Vec::new(),
        };
        if self.labels.is_none() {
            for span in self.spans {
                let kind = span.label.clone().unwrap_or_default();
                if !kinds.contains(&kind) {
                    kinds.push(kind);
                }
            }
        }
        let alerts: Vec<&TimelineSpan> = self.spans.iter().filter(|span| span.alert).collect();
        let mut lanes = Vec::new();
        if !alerts.is_empty() {
            lanes.push(Lane {
                name: self.words.alerts.clone(),
                spans: alerts,
                alert: true,
            });
        }
        for kind in kinds {
            let spans = self
                .spans
                .iter()
                .filter(|span| !span.alert && span.label.as_deref().unwrap_or("") == kind)
                .collect();
            lanes.push(Lane {
                name: kind,
                spans,
                alert: false,
            });
        }
        lanes
    }

    /// Draws it in the room's width; the second to seek to when a span or a lane was pressed.
    pub fn show(self, ui: &mut Ui) -> Option<f64> {
        let t = tokens(ui.ctx());
        let id = ui.make_persistent_id(self.id_salt);
        let length = if self.duration > 0.0 { self.duration } else { 1.0 };
        let share = |seconds: f64| (seconds / length).clamp(0.0, 1.0) as f32;
        let lanes = self.lanes();

        // the names' column as wide as its widest name, cut where the room is short
        let names: Vec<_> = lanes
            .iter()
            .map(|lane| {
                let (ink, weight) = if lane.alert {
                    (t.color("critical-ink"), Some(t.weight(Weight::Medium)))
                } else {
                    (t.color("muted-foreground"), None)
                };
                let mut text = TextRole::Body
                    .rich(&t, lane.name.clone())
                    .size(t.text("xs").size)
                    .line_height(Some(t.text("xs").line_height))
                    .color(ink);
                if let Some(weight) = weight {
                    text = text.variation("wght", weight);
                }
                text
            })
            .collect();
        let room = ui.available_width();
        let widest = names
            .iter()
            .map(|name| galley(ui, name.clone(), f32::INFINITY).size().x)
            .fold(0.0, f32::max)
            .min(room * 0.4);
        let gap = 12.0;
        let lane_height = 20.0;
        let axis_height = 16.0;
        let height = lanes.len() as f32 * (lane_height + 4.0) + axis_height;
        let (area, layer) = ui.allocate_exact_size(vec2(room, height), Sense::hover());
        layer.widget_info(|| WidgetInfo::labeled(egui::Role::Group, true, &self.words.timeline));
        let painter = ui.painter_at(area.expand(4.0));
        let track_left = area.left() + widest + gap;
        let track_width = (area.right() - track_left).max(1.0);
        let x_at = |seconds: f64| track_left + share(seconds) * track_width;

        let mut seek = None;
        for (index, (lane, name)) in lanes.iter().zip(names).enumerate() {
            let top = area.top() + index as f32 * (lane_height + 4.0);
            let track = Rect::from_min_size(pos2(track_left, top), vec2(track_width, lane_height));
            let label = galley(ui, name, widest);
            let at = pos2(area.left(), track.center().y - label.size().y / 2.0);
            // the name read as text, as the web's span is
            let named = ui.interact(
                Rect::from_min_size(at, label.size()),
                id.with(("name", index)),
                Sense::hover(),
            );
            named.widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, &lane.name));
            painter.galley(at, label, Color32::PLACEHOLDER);
            // a press on the lane away from its spans goes to that moment
            if self.seekable {
                let press = ui.interact(track, id.with(("lane", index)), Sense::click());
                if press.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if press.clicked()
                    && let Some(at) = press.interact_pointer_pos()
                {
                    seek = Some(f64::from((at.x - track.left()) / track.width()).clamp(0.0, 1.0) * length);
                }
            }
            painter.rect_filled(track, t.radius("mini"), t.color_at("muted", 0.6));
            for span in &lane.spans {
                let left = x_at(span.start);
                let width = (x_at(span.end) - left).max(4.0);
                let rect = Rect::from_min_size(pos2(left, track.top() + 4.0), vec2(width, lane_height - 8.0));
                let color = if lane.alert {
                    t.color("critical")
                } else {
                    detection_color(&t, span.affiliation)
                };
                let mut strength = 0.85;
                if self.seekable {
                    let named = match &span.label {
                        Some(label) => format!("{label} {}", span.id),
                        None => span.id.clone(),
                    };
                    let said = self
                        .words
                        .seek
                        .replace("{name}", &named)
                        .replace("{time}", &format_time(span.start));
                    let press = ui.interact(
                        rect,
                        id.with(("span", index, &span.id, span.start.to_bits())),
                        Sense::click(),
                    );
                    press.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, &said));
                    if press.hovered() {
                        strength = 1.0;
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    if press.has_focus() {
                        painter.rect_stroke(
                            rect,
                            t.radius("mini"),
                            Stroke::new(t.length("focus-ring-width"), t.color_at("ring", 0.5)),
                            StrokeKind::Outside,
                        );
                    }
                    if press.clicked() {
                        seek = Some(span.start);
                    }
                }
                painter.rect_filled(rect, t.radius("mini"), color.gamma_multiply(strength));
            }
            if let Some(time) = self.time {
                let x = x_at(time);
                painter.rect_filled(
                    Rect::from_min_max(pos2(x - 1.0, track.top() - 2.0), pos2(x + 1.0, track.bottom() + 2.0)),
                    1.0,
                    t.color("foreground"),
                );
            }
        }

        // the axis: about six ticks, the first at the start and the last held inside the end
        let step = STEPS
            .iter()
            .copied()
            .find(|step| length / step <= 6.0)
            .unwrap_or(3600.0);
        let top = area.top() + lanes.len() as f32 * (lane_height + 4.0);
        let tiny = t.text("2xs");
        let count = (length / step).floor() as usize;
        for index in 0..=count {
            let tick = index as f64 * step;
            let mut format = egui::TextFormat {
                font_id: egui::FontId::proportional(tiny.size),
                color: t.color("muted-foreground"),
                line_height: Some(tiny.line_height),
                ..Default::default()
            };
            format.coords.push("wght", t.text("2xs").weight);
            let job = crate::tabular_job(ui.ctx(), &format_time(tick), format);
            let figure = ui.fonts_mut(|fonts| fonts.layout_job(job));
            let x = x_at(tick);
            let left = if index == 0 {
                x
            } else if share(tick) > 0.97 {
                x - figure.size().x
            } else {
                x - figure.size().x / 2.0
            };
            painter.galley(pos2(left, top), figure, Color32::PLACEHOLDER);
        }
        seek
    }
}

/// Text on one line, cut with an ellipsis past `width`.
fn galley(ui: &Ui, text: RichText, width: f32) -> std::sync::Arc<egui::Galley> {
    let mut job =
        (*WidgetText::from(text).into_layout_job(ui.style(), egui::FontSelection::Default, egui::Align::Min)).clone();
    job.wrap.max_width = width;
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    job.wrap.overflow_character = Some('\u{2026}');
    ui.fonts_mut(|fonts| fonts.layout_job(job))
}
