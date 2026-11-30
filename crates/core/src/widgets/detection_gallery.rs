//! Each time something was seen, as a tile cropped from its frame around what was found, after
//! sokkel-ui's `DetectionGallery`: how sure the finder was, what it is, where and when.

use egui::{
    Color32, CursorIcon, Id, Painter, Rect, RichText, Sense, Stroke, StrokeKind, Ui, WidgetInfo, WidgetText, pos2, vec2,
};

use crate::detections::{DetectionBox, TrackAffiliation, crop_around, detection_color};
use crate::{TextRole, Tokens, Weight, tokens};

/// One time something was seen.
#[derive(Clone, Debug, PartialEq)]
pub struct Sighting {
    pub id: String,
    /// What was seen, such as person or vehicle.
    pub label: Option<String>,
    pub affiliation: Option<TrackAffiliation>,
    /// Where it was seen, such as the camera's name.
    pub place: Option<String>,
    /// When it was seen, as the app writes it.
    pub when: String,
    /// The detection's box in the frame, in shares of it; the tile shows a square around it.
    /// Without it, the whole frame.
    pub found: Option<DetectionBox>,
    /// The frame's width for each unit of its height; 16:9 by default.
    pub aspect: f32,
    /// How sure the finder was, from 0 to 1.
    pub confidence: Option<f32>,
    /// It calls for a look: its crop ringed in the critical color.
    pub alert: bool,
}

impl Sighting {
    pub fn new(id: impl Into<String>, when: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: None,
            affiliation: None,
            place: None,
            when: when.into(),
            found: None,
            aspect: 16.0 / 9.0,
            confidence: None,
            alert: false,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn affiliation(mut self, affiliation: Option<TrackAffiliation>) -> Self {
        self.affiliation = affiliation;
        self
    }

    pub fn place(mut self, place: impl Into<String>) -> Self {
        self.place = Some(place.into());
        self
    }

    pub fn found(mut self, found: DetectionBox) -> Self {
        self.found = Some(found);
        self
    }

    pub fn aspect(mut self, aspect: f32) -> Self {
        self.aspect = aspect;
        self
    }

    pub fn confidence(mut self, confidence: f32) -> Self {
        self.confidence = Some(confidence);
        self
    }

    pub fn alert(mut self, alert: bool) -> Self {
        self.alert = alert;
        self
    }
}

/// The narrowest a tile gets: 120, 160 or 224.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DetectionGalleryMin {
    #[default]
    Xs,
    Sm,
    Md,
}

/// The words the gallery says. `{name}` and `{when}` stand for a sighting's name and its time.
#[derive(Clone, Debug)]
pub struct DetectionGalleryWords {
    /// A tile as a button that picks its sighting.
    pub open: String,
}

impl Default for DetectionGalleryWords {
    fn default() -> Self {
        Self {
            open: "Go to {name} at {when}".into(),
        }
    }
}

/// How a tile's frame is drawn: the sighting, where the whole frame stands so the square around
/// its box fills the crop (painted clipped to the crop), and whether the pointer rests on the
/// tile, for its preview to play.
pub struct SightingFrame<'p> {
    pub painter: &'p Painter,
    pub frame: Rect,
    pub hovered: bool,
}

/// Each time something was seen, as a tile: a square cropped from its frame around what was found
/// (1.4 times its larger side, kept inside the frame), how sure the finder was at its top end, a
/// dot in its affiliation's track color and what it is, then where and when. As many columns as
/// fit with no tile narrower than `min`, 8 apart. With `selectable` each tile is a button that
/// picks its sighting; the chosen one stands on primary at 10 percent, ringed in primary.
pub struct DetectionGallery<'a> {
    id_salt: Id,
    sightings: &'a [Sighting],
    selected: Option<&'a str>,
    selectable: bool,
    format: Option<Box<dyn Fn(f32) -> String + 'a>>,
    min: DetectionGalleryMin,
    words: DetectionGalleryWords,
}

impl<'a> DetectionGallery<'a> {
    pub fn new(id_salt: impl egui::AsIdSalt, sightings: &'a [Sighting]) -> Self {
        Self {
            id_salt: Id::unique(id_salt),
            sightings,
            selected: None,
            selectable: false,
            format: None,
            min: DetectionGalleryMin::Xs,
            words: DetectionGalleryWords::default(),
        }
    }

    /// The sighting drawn as chosen.
    pub fn selected(mut self, selected: Option<&'a str>) -> Self {
        self.selected = selected;
        self
    }

    /// Makes each tile a button that picks its sighting.
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    /// Writes a confidence; a whole percent by default.
    pub fn format(mut self, format: impl Fn(f32) -> String + 'a) -> Self {
        self.format = Some(Box::new(format));
        self
    }

    pub fn min(mut self, min: DetectionGalleryMin) -> Self {
        self.min = min;
        self
    }

    pub fn words(mut self, words: DetectionGalleryWords) -> Self {
        self.words = words;
        self
    }

    /// Lays the tiles out in the room's width, `frame` painting each sighting's frame; the id of
    /// the sighting picked, when one was.
    pub fn show(self, ui: &mut Ui, mut frame: impl FnMut(SightingFrame<'_>, &Sighting)) -> Option<String> {
        let t = tokens(ui.ctx());
        let id = ui.make_persistent_id(self.id_salt);
        let gap = 8.0;
        let min: f32 = match self.min {
            DetectionGalleryMin::Xs => 120.0,
            DetectionGalleryMin::Sm => 160.0,
            DetectionGalleryMin::Md => 224.0,
        };
        let room = ui.available_width();
        let columns = (((room + gap) / (min.min(room) + gap)).floor() as usize).max(1);
        let width = (room - gap * (columns - 1) as f32) / columns as f32;
        let badge = TextRole::Badge.line_height(&t);
        let tiny = t.text("2xs").line_height;
        let crop_side = width - 8.0;
        let height = 4.0 + crop_side + 6.0 + badge + 6.0 + tiny + 4.0;
        let rows = self.sightings.len().div_ceil(columns);
        let total = if rows == 0 {
            0.0
        } else {
            rows as f32 * (height + gap) - gap
        };
        let (area, _) = ui.allocate_exact_size(vec2(room, total), Sense::hover());

        let mut picked = None;
        for (index, sighting) in self.sightings.iter().enumerate() {
            let min = area.min
                + vec2(
                    (index % columns) as f32 * (width + gap),
                    (index / columns) as f32 * (height + gap),
                );
            let tile = Rect::from_min_size(min, vec2(width, height));
            let name = sighting.label.clone().unwrap_or_else(|| sighting.id.clone());
            let is_selected = self.selected == Some(sighting.id.as_str());
            let sense = if self.selectable {
                Sense::click()
            } else {
                Sense::hover()
            };
            let press = ui.interact(tile, id.with(&sighting.id), sense);
            if self.selectable {
                let said = self
                    .words
                    .open
                    .replace("{name}", &name)
                    .replace("{when}", &sighting.when);
                press.widget_info(|| WidgetInfo::selected(egui::Role::Button, true, is_selected, &said));
                if press.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if press.clicked() {
                    picked = Some(sighting.id.clone());
                }
            }
            let painter = ui.painter();
            let radius = t.radius("surface");
            if is_selected {
                painter.rect_filled(tile, radius, t.color_at("primary", 0.1));
                painter.rect_stroke(tile, radius, Stroke::new(1.0, t.color("primary")), StrokeKind::Outside);
            } else if self.selectable && press.hovered() {
                painter.rect_filled(tile, radius, t.color("hover"));
            }
            // the focus ring stands past the chosen one's 1 wide ring, not over it
            if press.has_focus() {
                painter.rect_stroke(
                    tile.expand(1.0),
                    radius,
                    Stroke::new(t.length("focus-ring-width"), t.color_at("ring", 0.5)),
                    StrokeKind::Outside,
                );
            }
            self.paint_tile(ui, &t, tile, crop_side, sighting, &name, press.hovered(), &mut frame);
        }
        picked
    }

    #[allow(clippy::too_many_arguments)]
    fn paint_tile(
        &self,
        ui: &Ui,
        t: &Tokens,
        tile: Rect,
        side: f32,
        sighting: &Sighting,
        name: &str,
        hovered: bool,
        frame: &mut impl FnMut(SightingFrame<'_>, &Sighting),
    ) {
        let painter = ui.painter();
        let ink = t.color("terminal-foreground");
        // the crop: the frame drawn so the square around the box fills it
        let square = Rect::from_min_size(tile.min + vec2(4.0, 4.0), vec2(side, side));
        let radius = t.radius("control");
        painter.rect_filled(square, radius, t.color("terminal"));
        let crop = match &sighting.found {
            Some(found) => crop_around(found, sighting.aspect, 1.4),
            None => DetectionBox {
                x: 0.0,
                y: 0.0,
                w: 1.0,
                h: 1.0,
                confidence: None,
            },
        };
        let size = vec2(side / crop.w, side / crop.h);
        let whole = Rect::from_min_size(square.min - vec2(crop.x * size.x, crop.y * size.y), size);
        let clipped = painter.with_clip_rect(square.intersect(painter.clip_rect()));
        frame(
            SightingFrame {
                painter: &clipped,
                frame: whole,
                hovered,
            },
            sighting,
        );
        super::video_player::cut_corners(painter, square, radius, under(t, self.selected == Some(&sighting.id)));
        if sighting.alert {
            painter.rect_stroke(
                square,
                radius,
                Stroke::new(2.0, t.color("critical")),
                StrokeKind::Outside,
            );
        }

        // how sure the finder was, over the crop's top end
        if let Some(value) = sighting.confidence {
            let said = match &self.format {
                Some(format) => format(value),
                None => format!("{}%", (value * 100.0).round()),
            };
            let spec = t.text("2xs");
            let mut format = egui::TextFormat {
                font_id: egui::FontId::proportional(spec.size),
                color: ink,
                line_height: Some(spec.line_height),
                ..Default::default()
            };
            format.coords.push("wght", t.weight(Weight::Medium));
            let job = crate::tabular_job(ui.ctx(), &said, format);
            let figure = ui.fonts_mut(|fonts| fonts.layout_job(job));
            let chip = Rect::from_min_size(
                pos2(square.right() - 4.0 - figure.size().x - 8.0, square.top() + 4.0),
                vec2(figure.size().x + 8.0, spec.line_height),
            );
            painter.rect_filled(chip, t.radius("mini"), t.color_at("terminal", 0.75));
            painter.galley(pos2(chip.left() + 4.0, chip.top()), figure, Color32::PLACEHOLDER);
        }

        // what it is, then where and when, each cut with an ellipsis
        let line = square.bottom() + 6.0;
        let badge = TextRole::Badge.line_height(t);
        painter.circle_filled(
            pos2(tile.left() + 4.0 + 2.0 + 3.0, line + badge / 2.0),
            3.0,
            detection_color(t, sighting.affiliation),
        );
        let named = cut(
            ui,
            TextRole::Badge.rich(t, name).color(t.color("foreground")),
            side - 4.0 - 6.0 - 6.0,
        );
        painter.galley(
            pos2(tile.left() + 4.0 + 2.0 + 6.0 + 6.0, line),
            named,
            Color32::PLACEHOLDER,
        );
        let place = [sighting.place.as_deref(), Some(sighting.when.as_str())]
            .into_iter()
            .flatten()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(" \u{b7} ");
        let spec = t.text("2xs");
        let placed = cut(
            ui,
            RichText::new(place)
                .size(spec.size)
                .line_height(Some(spec.line_height))
                .color(t.color("muted-foreground")),
            side - 4.0,
        );
        painter.galley(
            pos2(tile.left() + 4.0 + 2.0, line + badge + 6.0),
            placed,
            Color32::PLACEHOLDER,
        );
    }
}

/// The ground under a crop's corners: the chosen tile's wash over the page, or the page.
fn under(t: &Tokens, selected: bool) -> Color32 {
    let page = t.color("background");
    if selected {
        let wash = t.color_at("primary", 0.1);
        // the wash laid over the page, as it is drawn
        let over = |a: u8, b: u8| {
            let share = f32::from(wash.a()) / 255.0;
            (f32::from(a) + (f32::from(b) - f32::from(a)) * share).round() as u8
        };
        let [r, g, b, _] = wash.to_srgba_unmultiplied();
        let [pr, pg, pb, _] = page.to_srgba_unmultiplied();
        Color32::from_rgb(over(pr, r), over(pg, g), over(pb, b))
    } else {
        page
    }
}

/// Text on one line, cut with an ellipsis past `width`.
fn cut(ui: &Ui, text: RichText, width: f32) -> std::sync::Arc<egui::Galley> {
    let mut job =
        (*WidgetText::from(text).into_layout_job(ui.style(), egui::FontSelection::Default, egui::Align::Min)).clone();
    job.wrap.max_width = width.max(0.0);
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    job.wrap.overflow_character = Some('\u{2026}');
    ui.fonts_mut(|fonts| fonts.layout_job(job))
}
