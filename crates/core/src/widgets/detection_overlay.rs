//! What a finder sees in a video, drawn over the picture, after sokkel-ui's `DetectionOverlay`: each
//! detection's box at the moment shown, with a tag saying what it is and how sure the finder was,
//! in its affiliation's track color.

use egui::epaint::PathStroke;
use egui::{
    Color32, CursorIcon, Id, Painter, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Ui, WidgetInfo, pos2, vec2,
};

use crate::detections::{Detection, DetectionBox, DetectionTiming, detection_at, detection_trail};
use crate::{Tokens, Weight, tokens};

/// How a detection is drawn: its whole outline; only its four corners, which hide less of what is
/// inside; or a dot at its center, for a crowd too dense for outlines.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DetectionLook {
    #[default]
    Box,
    Brackets,
    Marker,
}

/// The words the overlay says.
#[derive(Clone, Debug)]
pub struct DetectionOverlayWords {
    /// What the layer is called to a screen reader.
    pub detections: String,
    /// A detection's name when it has no label.
    pub detection: String,
}

impl Default for DetectionOverlayWords {
    fn default() -> Self {
        Self {
            detections: "Detections".into(),
            detection: "Detection".into(),
        }
    }
}

/// What a press on the overlay asked: `Some(Some(id))` selects that detection, `Some(None)` lets the
/// selected one go.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DetectionOverlayResponse {
    pub select: Option<Option<String>>,
}

/// What a finder sees in a video, drawn over the picture: each detection's box at `time`, its tag
/// at its top edge saying what it is and how sure the finder was, in its affiliation's track color
/// (`primary` without one). The app finds the detections and hands them in as samples; the overlay
/// never looks at the picture. With `selectable` each mark is a button, so a list or a map beside the
/// video can follow the same one.
///
/// `show` lays it over the rect the picture is drawn in and takes presses on the marks only;
/// `paint` draws it alone, as inside a `VideoPlayer`'s picture.
pub struct DetectionOverlay<'a> {
    id_salt: Id,
    detections: &'a [Detection],
    time: f64,
    offset: f64,
    timing: DetectionTiming,
    trail: f64,
    look: DetectionLook,
    ids: bool,
    format: Option<Box<dyn Fn(f32) -> String + 'a>>,
    selected: Option<&'a str>,
    selectable: bool,
    words: DetectionOverlayWords,
}

impl<'a> DetectionOverlay<'a> {
    pub fn new(id_salt: impl egui::AsIdSalt, detections: &'a [Detection]) -> Self {
        Self {
            id_salt: Id::unique(id_salt),
            detections,
            time: 0.0,
            offset: 0.0,
            timing: DetectionTiming::default(),
            trail: 0.0,
            look: DetectionLook::Box,
            ids: false,
            format: None,
            selected: None,
            selectable: false,
            words: DetectionOverlayWords::default(),
        }
    }

    /// The moment drawn, in seconds of the video.
    pub fn time(mut self, time: f64) -> Self {
        self.time = time;
        self
    }

    /// Seconds added to the time before the samples are read, for detections timed against another
    /// stream than the one shown.
    pub fn offset(mut self, offset: f64) -> Self {
        self.offset = offset;
        self
    }

    /// How long a box stays after its last sample, in seconds (0.5).
    pub fn hold(mut self, hold: f64) -> Self {
        self.timing.hold = hold;
        self
    }

    /// The longest gap between two samples a box glides across, in seconds (1); across a longer one
    /// it holds and then goes.
    pub fn gap(mut self, gap: f64) -> Self {
        self.timing.gap = gap;
        self
    }

    /// Seconds of each path drawn behind it; none at 0.
    pub fn trail(mut self, seconds: f64) -> Self {
        self.trail = seconds;
        self
    }

    pub fn look(mut self, look: DetectionLook) -> Self {
        self.look = look;
        self
    }

    /// Each tag also says the detection's id after its label.
    pub fn ids(mut self, ids: bool) -> Self {
        self.ids = ids;
        self
    }

    /// Writes a confidence; a whole percent by default.
    pub fn format(mut self, format: impl Fn(f32) -> String + 'a) -> Self {
        self.format = Some(Box::new(format));
        self
    }

    /// The detection drawn as selected; the rest step back.
    pub fn selected(mut self, selected: Option<&'a str>) -> Self {
        self.selected = selected;
        self
    }

    /// Makes each mark a button: a press selects it, and a press on the selected one lets it go.
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    pub fn words(mut self, words: DetectionOverlayWords) -> Self {
        self.words = words;
        self
    }

    /// The detections shown at the moment, each with its box.
    fn shown(&self) -> Vec<(&'a Detection, DetectionBox)> {
        let now = self.time + self.offset;
        self.detections
            .iter()
            .filter_map(|detection| detection_at(detection, now, self.timing).map(|found| (detection, found)))
            .collect()
    }

    /// Draws it over `picture` alone, taking no presses.
    pub fn paint(&self, painter: &Painter, picture: Rect) {
        let t = tokens(painter.ctx());
        let painter = painter.with_clip_rect(picture.intersect(painter.clip_rect()));
        let shown = self.shown();
        self.paint_trails(&painter, &t, picture, &shown);
        for (detection, found) in &shown {
            self.paint_mark(&painter, &t, picture, detection, found, false);
        }
    }

    /// Lays it over `picture`, the rect the picture is drawn in: the marks take presses when
    /// selectable, the rest of the layer none.
    pub fn show(self, ui: &mut Ui, picture: Rect) -> DetectionOverlayResponse {
        let t = tokens(ui.ctx());
        let id = ui.make_persistent_id(self.id_salt);
        let mut out = DetectionOverlayResponse::default();
        // the layer is named but takes no presses, so the picture under it keeps them
        let layer = ui.interact(picture, id, Sense::hover());
        layer.widget_info(|| WidgetInfo::labeled(egui::Role::Group, true, &self.words.detections));
        let painter = ui.painter_at(picture);
        let shown = self.shown();
        self.paint_trails(&painter, &t, picture, &shown);
        for (detection, found) in &shown {
            let mut focused = false;
            if self.selectable {
                let rect = box_rect(picture, found);
                let mark = ui.interact(rect, id.with(&detection.id), Sense::click());
                let is_selected = self.selected == Some(detection.id.as_str());
                let name = format!(
                    "{} {}",
                    detection.label.as_deref().unwrap_or(&self.words.detection),
                    detection.id
                );
                mark.widget_info(|| WidgetInfo::selected(egui::Role::Button, true, is_selected, &name));
                if mark.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if mark.clicked() {
                    out.select = Some(if is_selected { None } else { Some(detection.id.clone()) });
                }
                focused = mark.has_focus();
            }
            self.paint_mark(&painter, &t, picture, detection, found, focused);
        }
        out
    }

    fn steps_back(&self, detection: &Detection) -> bool {
        self.selected.is_some_and(|selected| selected != detection.id)
    }

    /// Each path behind it: 2 wide through the centers it passed, in its color at 60 percent (25
    /// while another is selected). Its ends and joins are egui's own: a dot under a line seen
    /// through would show darker where they overlap.
    fn paint_trails(&self, painter: &Painter, t: &Tokens, picture: Rect, shown: &[(&Detection, DetectionBox)]) {
        if self.trail <= 0.0 {
            return;
        }
        let now = self.time + self.offset;
        for (detection, _) in shown {
            let points: Vec<Pos2> = detection_trail(detection, now, self.trail, self.timing)
                .into_iter()
                .map(|(x, y)| at(picture, x, y))
                .collect();
            if points.len() < 2 {
                continue;
            }
            let share = if self.steps_back(detection) { 0.25 } else { 0.6 };
            let color = detection.color(t).gamma_multiply(share);
            painter.add(Shape::line(points, PathStroke::new(2.0, color)));
        }
    }

    fn paint_mark(
        &self,
        painter: &Painter,
        t: &Tokens,
        picture: Rect,
        detection: &Detection,
        found: &DetectionBox,
        focused: bool,
    ) {
        let is_selected = self.selected == Some(detection.id.as_str());
        let share = if self.steps_back(detection) { 0.45 } else { 1.0 };
        let color = detection.color(t).gamma_multiply(share);
        let rect = box_rect(picture, found);
        let radius = t.radius("mini");
        let width = if is_selected { 3.0 } else { 2.0 };
        match self.look {
            DetectionLook::Box => {
                if is_selected {
                    painter.rect_filled(rect, radius, color.gamma_multiply(0.15));
                }
                painter.rect_stroke(rect, radius, Stroke::new(width, color), StrokeKind::Inside);
            }
            DetectionLook::Brackets => {
                if is_selected {
                    painter.rect_filled(rect, radius, color.gamma_multiply(0.15));
                }
                // each corner the box's own rounded outline, seen through a square 12 across (no
                // more than half the box)
                let side = vec2(12.0_f32.min(rect.width() / 2.0), 12.0_f32.min(rect.height() / 2.0));
                for corner in [
                    rect.left_top(),
                    rect.right_top(),
                    rect.left_bottom(),
                    rect.right_bottom(),
                ] {
                    let toward = pos2(
                        if corner.x == rect.left() {
                            corner.x + side.x
                        } else {
                            corner.x - side.x
                        },
                        if corner.y == rect.top() {
                            corner.y + side.y
                        } else {
                            corner.y - side.y
                        },
                    );
                    let through = Rect::from_two_pos(corner, toward).intersect(painter.clip_rect());
                    painter.with_clip_rect(through).rect_stroke(
                        rect,
                        radius,
                        Stroke::new(width, color),
                        StrokeKind::Inside,
                    );
                }
            }
            DetectionLook::Marker => {
                let center = rect.center();
                let (outer, ring) = if is_selected { (7.0, 2.0) } else { (5.0, 2.0) };
                painter.circle_filled(center, outer, t.color("terminal").gamma_multiply(share));
                painter.circle_filled(center, outer - ring, color);
                if is_selected {
                    painter.circle_stroke(center, outer + 1.0, Stroke::new(2.0, color.gamma_multiply(0.5)));
                }
            }
        }
        if focused {
            painter.rect_stroke(
                rect,
                radius,
                Stroke::new(t.length("focus-ring-width"), t.color_at("ring", 0.5)),
                StrokeKind::Outside,
            );
        }
        self.paint_tag(painter, t, rect, detection, found, color, share);
    }

    /// The tag: a dot 6 across in its color, then its label, its id with ids, and its confidence,
    /// 4 apart, at text.2xs 450 in terminal-foreground on terminal/80, padded 4 across. It stands
    /// outside above the box's top edge, inside at its top when the box touches the picture's top,
    /// and centered under the dot with look marker.
    #[allow(clippy::too_many_arguments)]
    fn paint_tag(
        &self,
        painter: &Painter,
        t: &Tokens,
        rect: Rect,
        detection: &Detection,
        found: &DetectionBox,
        color: Color32,
        share: f32,
    ) {
        let confidence = found.confidence.map(|value| match &self.format {
            Some(format) => format(value),
            None => format!("{}%", (value * 100.0).round()),
        });
        let words: Vec<&str> = [
            detection.label.as_deref(),
            self.ids.then_some(detection.id.as_str()),
            confidence.as_deref(),
        ]
        .into_iter()
        .flatten()
        .collect();
        if words.is_empty() {
            return;
        }
        let spec = t.text("2xs");
        let mut format = egui::TextFormat {
            font_id: egui::FontId::proportional(spec.size),
            color: t.color("terminal-foreground").gamma_multiply(share),
            line_height: Some(spec.line_height),
            ..Default::default()
        };
        format.coords.push("wght", t.weight(Weight::Medium));
        // the job is made before the fonts are taken, as making it reads them too
        let job = crate::tabular_job(painter.ctx(), &words.join(" "), format);
        let galley = painter.ctx().fonts_mut(|fonts| fonts.layout_job(job));
        let size = vec2(4.0 + 6.0 + 4.0 + galley.size().x + 4.0, spec.line_height);
        let min = match self.look {
            DetectionLook::Marker => pos2(rect.center().x - size.x / 2.0, rect.center().y + 10.0),
            _ if found.y < 0.06 => rect.left_top() + vec2(2.0, 2.0),
            _ => pos2(rect.left() - 2.0, rect.top() - 4.0 - size.y),
        };
        let tag = Rect::from_min_size(min, size);
        painter.rect_filled(tag, t.radius("mini"), t.color_at("terminal", 0.8 * share));
        painter.circle_filled(pos2(tag.left() + 4.0 + 3.0, tag.center().y), 3.0, color);
        painter.galley(
            pos2(tag.left() + 14.0, tag.center().y - galley.size().y / 2.0),
            galley,
            Color32::PLACEHOLDER,
        );
    }
}

/// A point given in shares of the picture.
fn at(picture: Rect, x: f32, y: f32) -> Pos2 {
    pos2(
        picture.left() + x * picture.width(),
        picture.top() + y * picture.height(),
    )
}

/// A box in shares of the picture as a rect on the screen, each share kept from 0 to 1.
fn box_rect(picture: Rect, found: &DetectionBox) -> Rect {
    let clamp = |value: f32| if value.is_finite() { value.clamp(0.0, 1.0) } else { 0.0 };
    Rect::from_min_size(
        at(picture, clamp(found.x), clamp(found.y)),
        vec2(clamp(found.w) * picture.width(), clamp(found.h) * picture.height()),
    )
}
