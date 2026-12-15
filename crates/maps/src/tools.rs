//! The parts that stand in a map's corners and tools over it, after sokkel-ui-maps' `MapCompass`,
//! `MapCoordinates` and `MapRuler`: each is drawn after [`MapView::show`], in the map's layer and in
//! the scheme the map wears, and takes its place in a corner under what stands there already.

use std::sync::Arc;

use egui::{Color32, Pos2, Rect, RectAlign, Sense, Shape, Stroke, StrokeKind, Ui, UiBuilder, pos2, vec2};
use sokkel_egui::{Icon, IconButton, Tokens, tokens};
use walkers::{MercatorProjection, Projector, lat_lon};

use crate::coordinates::{CoordinateFormat, Hemispheres, format_coordinates, scale_bar};
use crate::geodesy::{DistanceUnit, bearing, distance, format_bearing, format_distance, great_circle};
use crate::{MapCorner, MapView};

/// Whether the corner is on the map's left side.
fn on_left(corner: MapCorner) -> bool {
    matches!(corner, MapCorner::TopLeft | MapCorner::BottomLeft)
}

/// The side a button's tooltip opens to: away from its corner.
fn tip_side(corner: MapCorner) -> RectAlign {
    if on_left(corner) {
        RectAlign::RIGHT
    } else {
        RectAlign::LEFT
    }
}

impl MapView {
    fn projector(&self) -> Projector<'static> {
        Projector::new(self.room, &MercatorProjection, &self.memory, self.home)
    }

    /// Where a position (`(lat, lon)`) stands on the map as drawn on the last frame.
    pub fn project(&self, (lat, lon): (f64, f64)) -> Pos2 {
        self.projector().project(lat_lon(lat, lon)).to_pos2()
    }

    /// The position (`(lat, lon)`) at a point on the map as drawn on the last frame.
    pub fn unproject(&self, at: Pos2) -> (f64, f64) {
        let at = self.projector().unproject(at.to_vec2());
        (at.y(), at.x())
    }

    /// The position under the pointer, while it is over the map.
    pub fn pointer(&self) -> Option<(f64, f64)> {
        self.pointer.map(|at| self.unproject(at))
    }

    /// How far the map is turned from north, in degrees. The map draws north up and does not turn,
    /// so it is 0.
    pub fn bearing(&self) -> f64 {
        0.0
    }
}

/// Draw `part` over the map: in its layer (a full screen map's too) and in the scheme it wears.
pub(crate) fn over_map<R>(ui: &mut Ui, map: &mut MapView, part: impl FnOnce(&mut Ui, &mut MapView) -> R) -> R {
    let mut layered = ui.new_child(UiBuilder::new().layer_id(map.layer()).max_rect(map.room()));
    if map.dark_ground() {
        let theme = tokens(ui.ctx()).theme.clone();
        sokkel_egui::scope(&mut layered, &theme, Some(true), |ui| part(ui, map))
    } else {
        part(&mut layered, map)
    }
}

/// One of the map's buttons in a corner, as the web's `ControlButton`: `control-sm` square,
/// outlined on the card, its name in a tooltip opening away from the corner.
pub(crate) fn control_button(ui: &mut Ui, map: &mut MapView, corner: MapCorner, button: IconButton) -> egui::Response {
    let t = tokens(ui.ctx());
    // a finger tall on a phone, as the button is
    let side = if sokkel_egui::is_phone(ui.ctx()) {
        t.density("control-sm").max(t.length("spacing-finger"))
    } else {
        t.density("control-sm")
    };
    let rect = map.corner_place(corner, vec2(side, side));
    let mut inside = ui.new_child(UiBuilder::new().max_rect(rect));
    inside.add(button.on_card().tip(tip_side(corner)))
}

/// A word that says something of one argument, such as a bearing.
pub type SayOne = Arc<dyn Fn(&str) -> String + Send + Sync>;

/// A word that says something of two arguments, such as a distance and a bearing.
pub type SayTwo = Arc<dyn Fn(&str, &str) -> String + Send + Sync>;

/// The words a compass says.
#[derive(Clone)]
pub struct MapCompassWords {
    /// The button's name: what a press does, and the bearing the map is turned to.
    pub reset_north: SayOne,
}

impl Default for MapCompassWords {
    fn default() -> Self {
        Self {
            reset_north: Arc::new(|bearing| format!("Reset to north (bearing {bearing})")),
        }
    }
}

impl std::fmt::Debug for MapCompassWords {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MapCompassWords").finish_non_exhaustive()
    }
}

/// A compass among the map's buttons, after sokkel-ui-maps' `MapCompass`: its needle, filled and
/// stroked in `critical`, points north as the map is turned, and a press turns the map back to
/// north. The map draws north up and does not turn, so the needle stays up.
#[derive(Clone, Debug)]
pub struct MapCompass {
    corner: MapCorner,
    words: MapCompassWords,
}

impl Default for MapCompass {
    fn default() -> Self {
        Self {
            corner: MapCorner::TopRight,
            words: MapCompassWords::default(),
        }
    }
}

impl MapCompass {
    pub fn new() -> Self {
        Self::default()
    }

    /// The corner it stands in; the top right, under the map's own controls, by default.
    pub fn corner(mut self, corner: MapCorner) -> Self {
        self.corner = corner;
        self
    }

    pub fn words(mut self, words: MapCompassWords) -> Self {
        self.words = words;
        self
    }

    /// Draws the compass in its corner, after the map has been drawn this frame.
    pub fn show(self, ui: &mut Ui, map: &mut MapView) -> egui::Response {
        let turned = map.bearing();
        let label = (self.words.reset_north)(&format_bearing(turned));
        over_map(ui, map, |ui, map| {
            let needle = tokens(ui.ctx()).color("critical");
            let button = IconButton::new(Icon::Navigation2, label)
                .paint_glyph(move |painter, center, size, _| paint_needle(painter, center, size, -turned, needle));
            control_button(ui, map, self.corner, button)
        })
    }
}

/// Lucide's `navigation-2`, an arrow pointing up, `size` large and turned `degrees` clockwise,
/// filled and stroked in `color`.
fn paint_needle(painter: &egui::Painter, center: Pos2, size: f32, degrees: f64, color: Color32) {
    let scale = size / 24.0;
    let (sin, cos) = (degrees.to_radians() as f32).sin_cos();
    let at = |x: f32, y: f32| {
        let (dx, dy) = ((x - 12.0) * scale, (y - 12.0) * scale);
        center + vec2(dx * cos - dy * sin, dx * sin + dy * cos)
    };
    let (tip, right, notch, left) = (at(12.0, 2.0), at(19.0, 21.0), at(12.0, 17.0), at(5.0, 21.0));
    painter.add(Shape::convex_polygon(vec![tip, right, notch], color, Stroke::NONE));
    painter.add(Shape::convex_polygon(vec![tip, notch, left], color, Stroke::NONE));
    painter.add(Shape::closed_line(
        vec![tip, right, notch, left],
        Stroke::new(2.0 * scale, color),
    ));
}

/// The words a coordinate readout says.
#[derive(Clone)]
pub struct MapCoordinatesWords {
    /// What the readout is, for a screen reader.
    pub label: String,
    /// Said in place of a position while the pointer is off the map.
    pub offscreen: String,
    /// The letters of the hemispheres a position is written with.
    pub hemispheres: Hemispheres,
}

impl Default for MapCoordinatesWords {
    fn default() -> Self {
        Self {
            label: "Cursor position".into(),
            offscreen: "Offscreen".into(),
            hemispheres: Hemispheres::default(),
        }
    }
}

impl std::fmt::Debug for MapCoordinatesWords {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MapCoordinatesWords")
            .field("label", &self.label)
            .field("offscreen", &self.offscreen)
            .field("hemispheres", &self.hemispheres)
            .finish()
    }
}

/// What writes a position (`(lat, lon)`) in a reference system of the app's own.
type WritePosition = Box<dyn Fn((f64, f64)) -> String>;

/// The longest a scale bar is drawn.
const SCALE_WIDTH: f64 = 96.0;
/// The least width of the position, so it does not jump as its figures change.
const POSITION_WIDTH: f32 = 176.0;

/// Where the pointer is on the map, after sokkel-ui-maps' `MapCoordinates`: latitude first with
/// each hemisphere's letter (`60.3913° N, 5.3221° E`), or Offscreen while it is off the map, after
/// a scale bar of a round length that follows the zoom. A chip in its corner, the bottom left by
/// default: `card` at 95%, padded 8 across and 4 down, its parts 12 apart, `text.xs` in tabular
/// figures, with the surface's elevation and a 1 ring of the foreground at 10%.
pub struct MapCoordinates {
    corner: MapCorner,
    format: CoordinateFormat,
    format_position: Option<WritePosition>,
    scale: bool,
    unit: DistanceUnit,
    words: MapCoordinatesWords,
}

impl Default for MapCoordinates {
    fn default() -> Self {
        Self {
            corner: MapCorner::BottomLeft,
            format: CoordinateFormat::Decimal,
            format_position: None,
            scale: true,
            unit: DistanceUnit::Km,
            words: MapCoordinatesWords::default(),
        }
    }
}

impl MapCoordinates {
    pub fn new() -> Self {
        Self::default()
    }

    /// The corner it stands in; the bottom left by default.
    pub fn corner(mut self, corner: MapCorner) -> Self {
        self.corner = corner;
        self
    }

    /// Decimal degrees (the default), or degrees, minutes and seconds.
    pub fn format(mut self, format: CoordinateFormat) -> Self {
        self.format = format;
        self
    }

    /// Writes the position (`(lat, lon)`) in place of the format, for a reference system the map
    /// does not know.
    pub fn format_position(mut self, write: impl Fn((f64, f64)) -> String + 'static) -> Self {
        self.format_position = Some(Box::new(write));
        self
    }

    /// Whether it draws the scale bar; it does by default.
    pub fn scale(mut self, scale: bool) -> Self {
        self.scale = scale;
        self
    }

    /// The scale bar's unit; kilometers by default, and meters below a kilometer.
    pub fn unit(mut self, unit: DistanceUnit) -> Self {
        self.unit = unit;
        self
    }

    pub fn words(mut self, words: MapCoordinatesWords) -> Self {
        self.words = words;
        self
    }

    /// The scale bar for the map as drawn: the distance across 100 at its middle, along the great
    /// circle.
    fn bar(&self, map: &MapView) -> Option<(f32, String)> {
        let middle = map.room().center();
        let left = map.unproject(middle - vec2(50.0, 0.0));
        let right = map.unproject(middle + vec2(50.0, 0.0));
        scale_bar(distance(left, right), 100.0, self.unit, SCALE_WIDTH)
    }

    /// Draws the readout in its corner, after the map has been drawn this frame.
    pub fn show(self, ui: &mut Ui, map: &mut MapView) -> egui::Response {
        let bar = if self.scale { self.bar(map) } else { None };
        let text = match map.pointer() {
            None => None,
            Some(at) => Some(match &self.format_position {
                Some(write) => write(at),
                None => format_coordinates(at, self.format, &self.words.hemispheres),
            }),
        };
        over_map(ui, map, |ui, map| {
            let t = tokens(ui.ctx());
            let ink = if text.is_some() {
                t.color("card-foreground")
            } else {
                t.color("muted-foreground")
            };
            let said = text.unwrap_or_else(|| self.words.offscreen.clone());
            let position = figures(ui, &t, "xs", None, &said, ink);
            let scale =
                bar.map(|(width, words)| (width, figures(ui, &t, "2xs", None, &words, t.color("muted-foreground"))));
            // the scale's words, set solid (`leading-none`), 2 over a bar 4 tall
            let small = t.text("2xs").size;
            let scale_size = scale
                .as_ref()
                .map(|(width, words)| vec2(width.max(words.size().x), small + 2.0 + 4.0));
            let line = t.text("xs").line_height;
            let inner_height = scale_size.map_or(line, |s| s.y.max(line));
            let position_width = position.size().x.max(POSITION_WIDTH);
            let width = 8.0 + scale_size.map_or(0.0, |s| s.x + 12.0) + position_width + 8.0;
            let chip = map.corner_place(self.corner, vec2(width, 4.0 + inner_height + 4.0));
            let radius = t.radius("control");
            let painter = ui.painter();
            painter.add(t.shadow("elevation-surface").as_shape(chip, radius));
            painter.rect(
                chip,
                radius,
                t.color_at("card", 0.95),
                Stroke::new(1.0, t.color_at("foreground", 0.10)),
                StrokeKind::Outside,
            );
            let mut x = chip.left() + 8.0;
            if let (Some((bar_width, words)), Some(size)) = (scale, scale_size) {
                let top = chip.center().y - size.y / 2.0;
                let words_top = top + (small - words.size().y) / 2.0;
                painter.galley(pos2(x, words_top), words, Color32::PLACEHOLDER);
                let foot = top + size.y - 0.5;
                let rule = Stroke::new(1.0, t.color_at("foreground", 0.70));
                let (start, end) = (x + 0.5, x + bar_width - 0.5);
                painter.add(Shape::line(
                    vec![
                        pos2(start, foot - 4.0),
                        pos2(start, foot),
                        pos2(end, foot),
                        pos2(end, foot - 4.0),
                    ],
                    rule,
                ));
                x += size.x + 12.0;
            }
            painter.galley(
                pos2(x, chip.center().y - position.size().y / 2.0),
                position,
                Color32::PLACEHOLDER,
            );
            let response = ui.interact(chip, ui.scope_id().with("map-coordinates"), Sense::hover());
            let label = self.words.label;
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Group, true, &label));
            let output = ui.interact(
                Rect::from_min_size(pos2(x, chip.top()), vec2(position_width, chip.height())),
                ui.scope_id().with("map-coordinates-position"),
                Sense::hover(),
            );
            output.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &said));
            response
        })
    }
}

/// Text in a text role's size (and `weight` on the face's axis, or the role's own) with its figures
/// all as wide, as `tabular-nums` sets them, laid out.
fn figures(ui: &Ui, t: &Tokens, role: &str, weight: Option<f32>, text: &str, color: Color32) -> Arc<egui::Galley> {
    let spec = t.text(role);
    let mut format = egui::TextFormat {
        font_id: egui::FontId::proportional(spec.size),
        color,
        line_height: Some(spec.line_height),
        ..Default::default()
    };
    format.coords.push("wght", weight.unwrap_or(spec.weight));
    let job = sokkel_egui::tabular_job(ui.ctx(), text, format);
    ui.fonts_mut(|f| f.layout_job(job))
}

/// The words a ruler says.
#[derive(Clone)]
pub struct MapRulerWords {
    /// The button that turns the ruler on and off.
    pub measure: String,
    /// The measurement as its chip says it: the distance, then the bearing from the first point.
    pub measured: SayTwo,
}

impl Default for MapRulerWords {
    fn default() -> Self {
        Self {
            measure: "Measure a distance".into(),
            measured: Arc::new(|distance, bearing| format!("{distance} · {bearing}")),
        }
    }
}

impl std::fmt::Debug for MapRulerWords {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MapRulerWords")
            .field("measure", &self.measure)
            .finish_non_exhaustive()
    }
}

/// What a ruler measured: its two ends (`(lat, lon)`), the distance between them in meters along
/// the great circle, and the bearing from the first in degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measurement {
    pub from: (f64, f64),
    pub to: (f64, f64),
    pub meters: f64,
    pub bearing: f64,
}

impl Measurement {
    /// The measurement between two positions.
    pub fn between(from: (f64, f64), to: (f64, f64)) -> Self {
        Self {
            from,
            to,
            meters: distance(from, to),
            bearing: bearing(from, to),
        }
    }
}

/// What a ruler did this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MapRulerResponse {
    /// Turned on or off by its button or Escape, as the web's `onActiveChange`.
    pub toggled: bool,
    /// A measurement finished (`Some(Some(..))`) or cleared (`Some(None)`), as the web's `onMeasure`.
    pub measured: Option<Option<Measurement>>,
}

/// How many steps the ruler's great circle is drawn in.
const RULER_STEPS: usize = 48;
/// How far the chip's foot stands above the line's middle.
const CHIP_LIFT: f32 = 8.0;

/// A ruler over the map, after sokkel-ui-maps' `MapRuler`; keep one per map between frames. While
/// it is on, a press on the map sets its first point, the line follows the pointer to where a
/// second press sets the other, and a chip over the line's middle says the distance along the great
/// circle and the bearing from the first point (`57.7 km · 308°`). A third press starts again, and
/// Escape clears it, or with nothing measured turns it off. Presses measure rather than choose a
/// marker while it is on, and the pointer is a crosshair. Its button stands among the map's own.
#[derive(Clone, Debug)]
pub struct MapRuler {
    /// Whether the ruler is on; an app that holds it from its own toolbar sets it.
    pub active: bool,
    /// The first point, once set.
    pub from: Option<(f64, f64)>,
    /// The second point, once set.
    pub to: Option<(f64, f64)>,
    unit: DistanceUnit,
    corner: MapCorner,
    hide_button: bool,
    words: MapRulerWords,
}

impl Default for MapRuler {
    fn default() -> Self {
        Self {
            active: false,
            from: None,
            to: None,
            unit: DistanceUnit::Km,
            corner: MapCorner::TopRight,
            hide_button: false,
            words: MapRulerWords::default(),
        }
    }
}

impl MapRuler {
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether it opens on.
    pub fn default_active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// The two points (`(lat, lon)`) it opens measuring between, while it is on.
    pub fn default_points(mut self, from: (f64, f64), to: (f64, f64)) -> Self {
        self.from = Some(from);
        self.to = Some(to);
        self
    }

    /// The unit the distance is written in: kilometers (whole meters under one) by default, miles
    /// or nautical miles.
    pub fn unit(mut self, unit: DistanceUnit) -> Self {
        self.unit = unit;
        self
    }

    /// The corner its button stands in; the top right, under the map's own controls, by default.
    pub fn corner(mut self, corner: MapCorner) -> Self {
        self.corner = corner;
        self
    }

    /// Whether it draws its button; off for an app that turns it on from its own toolbar.
    pub fn button(mut self, button: bool) -> Self {
        self.hide_button = !button;
        self
    }

    pub fn words(mut self, words: MapRulerWords) -> Self {
        self.words = words;
        self
    }

    /// What it measures now: between its points, or from the first to the pointer.
    pub fn measurement(&self, map: &MapView) -> Option<Measurement> {
        let from = self.from?;
        let to = self.to.or_else(|| map.pointer())?;
        Some(Measurement::between(from, to))
    }

    /// Draws its button, and while it is on the line and its chip, after the map has been drawn
    /// this frame; takes the map's presses while it is on.
    pub fn show(&mut self, ui: &mut Ui, map: &mut MapView) -> MapRulerResponse {
        let mut answer = MapRulerResponse::default();
        if !self.hide_button {
            let button = IconButton::new(Icon::Ruler, &self.words.measure).pressed(self.active);
            let corner = self.corner;
            if over_map(ui, map, |ui, map| control_button(ui, map, corner, button)).clicked() {
                self.active = !self.active;
                answer.toggled = true;
            }
        }
        if !self.active {
            self.from = None;
            self.to = None;
            return answer;
        }
        map.taking = true;
        if map.pointer.is_some() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
        }
        if let Some(at) = map.press.map(|at| map.unproject(at)) {
            match (self.from, self.to) {
                (Some(from), None) => {
                    self.to = Some(at);
                    answer.measured = Some(Some(Measurement::between(from, at)));
                }
                _ => {
                    self.from = Some(at);
                    self.to = None;
                    answer.measured = Some(None);
                }
            }
        }
        // Escape, while nothing else has the keyboard
        let free = ui.memory(|m| m.focused().is_none());
        if free && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            if self.from.is_none() {
                self.active = false;
                answer.toggled = true;
            }
            self.from = None;
            self.to = None;
            answer.measured = Some(None);
            return answer;
        }
        let Some(shown) = self.measurement(map) else {
            return answer;
        };
        let words = &self.words;
        let unit = self.unit;
        over_map(ui, map, |ui, map| draw_ruler(ui, map, &shown, unit, words));
        answer
    }
}

/// The ruler's line along the great circle with its two ends, and its chip over the middle.
fn draw_ruler(ui: &mut Ui, map: &MapView, shown: &Measurement, unit: DistanceUnit, words: &MapRulerWords) {
    let t = tokens(ui.ctx());
    let painter = ui.painter_at(map.room());
    let points: Vec<Pos2> = great_circle(shown.from, shown.to, RULER_STEPS)
        .into_iter()
        .map(|at| map.project(at))
        .collect();
    let ink = t.color("foreground");
    let card = t.color("card");
    painter.add(Shape::line(points.clone(), Stroke::new(4.0, t.color_at("card", 0.80))));
    // dashed 3 on 2 times the line's width, as the web's `line-dasharray`
    painter.extend(Shape::dashed_line(
        &points,
        Stroke::new(1.75, ink),
        3.0 * 1.75,
        2.0 * 1.75,
    ));
    for end in [points[0], points[points.len() - 1]] {
        painter.circle_filled(end, 3.5 + 1.5, card);
        painter.circle_filled(end, 3.5, ink);
    }
    let middle = map.project(great_circle(shown.from, shown.to, 2)[1]).round();
    let said = (words.measured)(&format_distance(shown.meters, unit), &format_bearing(shown.bearing));
    let galley = figures(ui, &t, "xs", Some(450.0), &said, ink);
    let size = galley.size() + vec2(12.0, 4.0);
    let corner = pos2(middle.x - size.x / 2.0, middle.y - CHIP_LIFT - size.y);
    let chip = Rect::from_min_size(pos2(corner.x.round(), corner.y.round()), size);
    let radius = t.radius("control");
    painter.add(t.shadow("elevation-surface").as_shape(chip, radius));
    painter.rect(
        chip,
        radius,
        card,
        Stroke::new(1.0, t.color_at("foreground", 0.10)),
        StrokeKind::Outside,
    );
    painter.galley(chip.min + vec2(6.0, 2.0), galley, Color32::PLACEHOLDER);
    let response = ui.interact(chip, ui.scope_id().with("map-ruler-chip"), Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &said));
}

/// A button among the map's controls that shows or hides one layer, after sokkel-ui-maps'
/// `MapLayerToggle`: the layer's icon on the controls' card ground and shadow, pressed (the accent
/// ground and a primary edge) while the layer is shown, so its state reads at a glance over any
/// basemap, the layer's name its tooltip and its name for a screen reader, which hears it pressed
/// or not. The app holds whether the layer is shown and hands the same to the layer; for many
/// layers with their opacity, a layer list is the panel.
pub struct MapLayerToggle<'a> {
    label: String,
    icon: Icon,
    visible: &'a mut bool,
    corner: MapCorner,
}

impl<'a> MapLayerToggle<'a> {
    /// A toggle for the layer named `label`, drawn with `icon`, showing it while `visible`.
    pub fn new(label: impl Into<String>, icon: Icon, visible: &'a mut bool) -> Self {
        Self {
            label: label.into(),
            icon,
            visible,
            corner: MapCorner::TopRight,
        }
    }

    /// The corner it stands in; the top right, under the map's own controls, by default.
    pub fn corner(mut self, corner: MapCorner) -> Self {
        self.corner = corner;
        self
    }

    /// Draws the button in its corner, after the map has been drawn this frame; a press turns the
    /// layer on or off, and the response is marked changed.
    pub fn show(self, ui: &mut Ui, map: &mut MapView) -> egui::Response {
        let button = IconButton::new(self.icon, &self.label).pressed(*self.visible);
        let corner = self.corner;
        let mut response = over_map(ui, map, |ui, map| control_button(ui, map, corner, button));
        if response.clicked() {
            *self.visible = !*self.visible;
            response.mark_changed();
        }
        response
    }
}
