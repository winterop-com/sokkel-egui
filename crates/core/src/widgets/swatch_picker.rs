//! One of a few pictures to choose, after sokkel-ui's `SwatchPicker`.

use std::sync::Arc;

use egui::{Id, Key, Modifiers, Painter, Rect, Response, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

use crate::{Tokens, Weight, tokens};

/// How wide a swatch picker's tiles are at least, and its names' text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SwatchSize {
    /// 64 wide, names in `text-2xs`.
    Sm,
    /// 88 wide, names in `text-xs`.
    #[default]
    Md,
    /// 128 wide, names in `text-xs`.
    Lg,
}

impl SwatchSize {
    fn least(self) -> f32 {
        match self {
            SwatchSize::Sm => 64.0,
            SwatchSize::Md => 88.0,
            SwatchSize::Lg => 128.0,
        }
    }

    fn text(self) -> &'static str {
        match self {
            SwatchSize::Sm => "2xs",
            SwatchSize::Md | SwatchSize::Lg => "xs",
        }
    }
}

/// What paints a swatch's picture into its box, with the tokens it is drawn in.
pub type PaintSwatch = Arc<dyn Fn(&Painter, Rect, &Tokens) + Send + Sync>;

/// A swatch's picture.
#[derive(Clone)]
pub enum SwatchPicture {
    /// An image, as egui loads one (an address, a texture, bytes), covering its box.
    Image(egui::ImageSource<'static>),
    /// Painted by the app into its box, such as a gradient or a drawn preview.
    Paint(PaintSwatch),
}

impl std::fmt::Debug for SwatchPicture {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SwatchPicture::Image(_) => f.write_str("Image"),
            SwatchPicture::Paint(_) => f.write_str("Paint"),
        }
    }
}

/// One picture to choose: its value, its name and its picture.
#[derive(Clone, Debug)]
pub struct SwatchOption {
    pub value: String,
    pub label: String,
    pub picture: SwatchPicture,
}

impl SwatchOption {
    pub fn new(value: impl Into<String>, label: impl Into<String>, picture: SwatchPicture) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            picture,
        }
    }

    /// A swatch whose picture the app paints into its box.
    pub fn painted(
        value: impl Into<String>,
        label: impl Into<String>,
        paint: impl Fn(&Painter, Rect, &Tokens) + Send + Sync + 'static,
    ) -> Self {
        Self::new(value, label, SwatchPicture::Paint(Arc::new(paint)))
    }
}

/// The gap between tiles.
const GRID_GAP: f32 = 6.0;
/// A tile's padding, and the gap between its picture and its name.
const PAD: f32 = 4.0;

/// One of a few pictures to choose, such as a sky, a basemap or a backdrop, as sokkel-ui's
/// `SwatchPicker`: a tile each, its picture (4 by 3, corners `radius-mini`, a 1 ring of the
/// foreground at 15%) over its name on one line in the muted ink, as many to a row as the room
/// holds at the size's least width (64, 88, 128), sharing the row's rest evenly, 6 apart. The
/// chosen picture is ringed 2 in `primary` and its name in the foreground at 500; a tile under the
/// pointer is washed in `hover`.
///
/// It is a radio group: Tab reaches the chosen tile (the first when none is), the arrow keys move
/// to the next or the one before and choose it, wrapping, and Tab again leaves the group.
#[must_use = "show it with `.show(ui)`"]
pub struct SwatchPicker<'a> {
    id: Id,
    chosen: &'a mut Option<String>,
    options: &'a [SwatchOption],
    size: SwatchSize,
    columns: Option<usize>,
    label: Option<String>,
    enabled: bool,
}

impl<'a> SwatchPicker<'a> {
    pub fn new(
        id: impl std::hash::Hash + std::fmt::Debug,
        chosen: &'a mut Option<String>,
        options: &'a [SwatchOption],
    ) -> Self {
        Self {
            id: Id::unique(("sokkel-swatch-picker", id)),
            chosen,
            options,
            size: SwatchSize::Md,
            columns: None,
            label: None,
            enabled: true,
        }
    }

    /// How wide a tile is at least: `Md` (88) by default.
    pub fn size(mut self, size: SwatchSize) -> Self {
        self.size = size;
        self
    }

    /// So many tiles to a row whatever the room, as a gallery three to a row.
    pub fn columns(mut self, columns: usize) -> Self {
        self.columns = Some(columns.max(1));
        self
    }

    /// What the choice is called, for a screen reader.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Off, as the web's `disabled`: at `disabled-opacity`, taking no press or key.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Draws the tiles in the room given; the response is the group's, marked changed when a
    /// picture is chosen.
    pub fn show(self, ui: &mut Ui) -> Response {
        let t = tokens(ui.ctx());
        let enabled = self.enabled && ui.is_enabled();
        let count = self.options.len();
        let room = ui.available_width().max(1.0);
        let least = self.size.least();
        let columns = self
            .columns
            .unwrap_or_else(|| (((room + GRID_GAP) / (least + GRID_GAP)).floor() as usize).max(1));
        let tile_width = ((room - GRID_GAP * (columns as f32 - 1.0)) / columns as f32).max(1.0);
        let spec = t.text(self.size.text());
        let picture_width = tile_width - PAD * 2.0;
        let picture_height = picture_width * 3.0 / 4.0;
        let tile_height = PAD + picture_height + PAD + spec.line_height + PAD;
        let rows = count.div_ceil(columns).max(1);
        let height = rows as f32 * tile_height + (rows as f32 - 1.0) * GRID_GAP;
        let (rect, mut group) = ui.allocate_exact_size(vec2(room, height), Sense::hover());
        let label = self.label.clone().unwrap_or_default();
        group.widget_info(|| egui::WidgetInfo::labeled(egui::Role::RadioGroup, enabled, &label));
        let painter = ui.painter_at(rect.expand(4.0));
        let opacity = if enabled { 1.0 } else { super::DISABLED };
        let mut painter = painter;
        painter.set_opacity(opacity);
        let chosen_at = self
            .chosen
            .as_ref()
            .and_then(|value| self.options.iter().position(|o| &o.value == value));
        // the one tile Tab reaches: the chosen one, or the first
        let stop = chosen_at.unwrap_or(0);
        let mut next: Option<usize> = None;
        let mut focus_to: Option<usize> = None;
        for (index, option) in self.options.iter().enumerate() {
            let (row, column) = (index / columns, index % columns);
            let tile = Rect::from_min_size(
                pos2(
                    rect.left() + column as f32 * (tile_width + GRID_GAP),
                    rect.top() + row as f32 * (tile_height + GRID_GAP),
                ),
                vec2(tile_width, tile_height),
            );
            let sense = if !enabled {
                Sense::hover()
            } else if index == stop {
                Sense::click()
            } else {
                Sense::CLICK
            };
            let id = self.id.with(index);
            let response = ui.interact(tile, id, sense);
            let on = chosen_at == Some(index);
            response.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, enabled, on, &option.label));
            if enabled && response.hovered() {
                painter.rect_filled(tile, t.radius("md"), t.color("hover"));
            }
            if enabled && response.clicked() && !on {
                next = Some(index);
            }
            // the picture, 4 by 3 within the padding, its ring outside it
            let picture = Rect::from_min_size(tile.min + vec2(PAD, PAD), vec2(picture_width, picture_height));
            let mini = t.radius("mini");
            match &option.picture {
                SwatchPicture::Image(source) => {
                    egui::Image::new(source.clone())
                        .corner_radius(mini)
                        .fit_to_exact_size(picture.size())
                        .maintain_aspect_ratio(false)
                        .tint(egui::Color32::WHITE.gamma_multiply(opacity))
                        .paint_at(ui, picture);
                }
                SwatchPicture::Paint(paint) => {
                    let clipped = painter.with_clip_rect(picture.intersect(painter.clip_rect()));
                    paint(&clipped, picture, &t);
                }
            }
            let (ring, width) = if on {
                (t.color("primary"), 2.0)
            } else {
                (t.color_at("foreground", 0.15), 1.0)
            };
            painter.rect_stroke(picture, mini, Stroke::new(width, ring), StrokeKind::Outside);
            // the name on one line, cut with an ellipsis
            let mut format = egui::TextFormat {
                font_id: egui::FontId::proportional(spec.size),
                line_height: Some(spec.line_height),
                color: t.color(if on { "foreground" } else { "muted-foreground" }),
                ..Default::default()
            };
            format
                .coords
                .push("wght", if on { t.weight(Weight::Medium) } else { spec.weight });
            let mut job = egui::text::LayoutJob::single_section(option.label.clone(), format);
            job.wrap = egui::text::TextWrapping::truncate_at_width(picture_width);
            let galley = ui.fonts_mut(|f| f.layout_job(job));
            painter.galley(
                pos2(picture.left(), picture.bottom() + PAD),
                galley,
                egui::Color32::PLACEHOLDER,
            );
            if response.has_focus() {
                let width = t.length("focus-ring-width");
                painter.rect_stroke(
                    tile,
                    t.radius("md"),
                    Stroke::new(width, t.color("ring")),
                    StrokeKind::Outside,
                );
                ui.memory_mut(|m| {
                    m.set_focus_lock_filter(
                        id,
                        egui::EventFilter {
                            horizontal_arrows: true,
                            vertical_arrows: true,
                            ..Default::default()
                        },
                    )
                });
                // the arrows move and choose, wrapping
                let step = ui.input_mut(|i| {
                    let none = Modifiers::NONE;
                    let ahead = i.consume_key(none, Key::ArrowRight) | i.consume_key(none, Key::ArrowDown);
                    let back = i.consume_key(none, Key::ArrowLeft) | i.consume_key(none, Key::ArrowUp);
                    let space = i.consume_key(none, Key::Space);
                    (ahead, back, space)
                });
                match step {
                    (true, _, _) if count > 0 => {
                        let to = (index + 1) % count;
                        next = Some(to);
                        focus_to = Some(to);
                    }
                    (_, true, _) if count > 0 => {
                        let to = (index + count - 1) % count;
                        next = Some(to);
                        focus_to = Some(to);
                    }
                    (_, _, true) if !on => next = Some(index),
                    _ => {}
                }
            }
        }
        if let Some(index) = next.filter(|_| enabled) {
            *self.chosen = Some(self.options[index].value.clone());
            group.mark_changed();
        }
        if let Some(index) = focus_to {
            ui.memory_mut(|m| m.request_focus(self.id.with(index)));
        }
        group
    }
}
