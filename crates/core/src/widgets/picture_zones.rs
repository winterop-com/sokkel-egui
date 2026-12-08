//! The parts of a picture a finder watches, drawn over it, after sokkel-ui's `PictureZones`: regions
//! as tinted shapes and tripwires as lines, each in its tone with its name at its first point; a
//! press picks one, the picked one's corners drag, and new zones are drawn point by point.

use egui::{
    Color32, CursorIcon, Id, Key, Mesh, Modifiers, Painter, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Ui,
    WidgetInfo, pos2, vec2,
};

use crate::{Tokens, Weight, tokens};

/// A point of a picture, in shares of its width and height from its top left corner.
pub type PicturePoint = [f32; 2];

/// What a zone is: a closed shape (three points or more), or a tripwire (two or more) that
/// something crossing raises.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ZoneKind {
    #[default]
    Region,
    Line,
}

/// How a zone stands out: the primary color, or a warning or critical tone for one that raises alerts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ZoneTone {
    #[default]
    Primary,
    Warning,
    Critical,
}

impl ZoneTone {
    fn token(self) -> &'static str {
        match self {
            Self::Primary => "primary",
            Self::Warning => "warning",
            Self::Critical => "critical",
        }
    }
}

/// A part of a picture a finder watches.
#[derive(Clone, Debug, PartialEq)]
pub struct PictureZone {
    pub id: String,
    pub name: String,
    pub kind: ZoneKind,
    pub points: Vec<PicturePoint>,
    pub tone: ZoneTone,
}

impl PictureZone {
    pub fn new(id: impl Into<String>, name: impl Into<String>, kind: ZoneKind, points: Vec<PicturePoint>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            kind,
            points,
            tone: ZoneTone::Primary,
        }
    }

    pub fn tone(mut self, tone: ZoneTone) -> Self {
        self.tone = tone;
        self
    }
}

/// The words the layer says. `{zone}` and `{place}` stand for a zone's name and a corner's place.
#[derive(Clone, Debug)]
pub struct PictureZonesWords {
    /// What the layer is called to a screen reader.
    pub zones: String,
    /// A corner's handle.
    pub point: String,
    /// What drawing asks of the viewer.
    pub drawing: String,
}

impl Default for PictureZonesWords {
    fn default() -> Self {
        Self {
            zones: "Zones".into(),
            point: "Point {place} of {zone}".into(),
            drawing: "Click to add points, then press Enter to finish".into(),
        }
    }
}

/// What the viewer did with the zones this frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PictureZonesResponse {
    /// A zone was pressed: `Some(Some(id))` picks it, `Some(None)` lets the picked one go.
    pub select: Option<Option<String>>,
    /// A corner of the picked zone moved (`onZonesChange`): every zone, the moved one changed.
    pub zones_change: Option<Vec<PictureZone>>,
    /// A zone was drawn, with enough points: three for a region, two for a line.
    pub drawn: Option<Vec<PicturePoint>>,
    /// Drawing was given up.
    pub cancelled: bool,
}

/// How far an arrow key moves a corner, as a share of the picture; Shift moves five times as far.
const NUDGE: f32 = 0.01;

/// The parts of a picture a finder watches: each region filled in its tone at 12 percent and
/// stroked 2 wide, each line 2 wide dashed 6 and 4, the picked one heavier (25 percent, 3 wide,
/// solid), each with its name over its first point. With `selectable` a press on a zone picks it;
/// with `editable` the picked zone's corners are handles to drag or move with the arrow keys; with
/// `draw` each press adds a point of a new zone, and Enter or a double press finishes it.
///
/// `show` lays it over the rect the picture is drawn in; `paint` draws it alone, as inside a
/// `VideoPlayer`'s picture, where it moves with the view.
pub struct PictureZones<'a> {
    id_salt: Id,
    zones: &'a [PictureZone],
    selected: Option<&'a str>,
    selectable: bool,
    editable: bool,
    draw: Option<ZoneKind>,
    words: PictureZonesWords,
}

impl<'a> PictureZones<'a> {
    pub fn new(id_salt: impl egui::AsIdSalt, zones: &'a [PictureZone]) -> Self {
        Self {
            id_salt: Id::unique(id_salt),
            zones,
            selected: None,
            selectable: false,
            editable: false,
            draw: None,
            words: PictureZonesWords::default(),
        }
    }

    /// The zone picked.
    pub fn selected(mut self, selected: Option<&'a str>) -> Self {
        self.selected = selected;
        self
    }

    /// Makes each zone pressable: a press picks it, or lets the picked one go.
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    /// Makes the picked zone's corners handles to drag or move with the arrow keys.
    pub fn editable(mut self, editable: bool) -> Self {
        self.editable = editable;
        self
    }

    /// Draws a new zone of this kind, point by point.
    pub fn draw(mut self, kind: Option<ZoneKind>) -> Self {
        self.draw = kind;
        self
    }

    pub fn words(mut self, words: PictureZonesWords) -> Self {
        self.words = words;
        self
    }

    /// Draws the zones over `picture` alone, taking no presses.
    pub fn paint(&self, painter: &Painter, picture: Rect) {
        let t = tokens(painter.ctx());
        let painter = painter.with_clip_rect(picture.intersect(painter.clip_rect()));
        self.paint_zones(&painter, &t, picture);
    }

    /// Lays the zones over `picture`, the rect the picture is drawn in.
    pub fn show(self, ui: &mut Ui, picture: Rect) -> PictureZonesResponse {
        let t = tokens(ui.ctx());
        let id = ui.make_persistent_id(self.id_salt);
        let mut out = PictureZonesResponse::default();
        let layer = ui.interact(picture, id, Sense::hover());
        layer.widget_info(|| WidgetInfo::labeled(egui::Role::Group, true, &self.words.zones));
        let painter = ui.painter_at(picture);
        let point_at = |at: Pos2| -> PicturePoint {
            [
                clamp((at.x - picture.left()) / picture.width()),
                clamp((at.y - picture.top()) / picture.height()),
            ]
        };

        // a press on a zone picks it, read from the pointer so the picture under the layer keeps
        // its own presses
        if self.selectable && self.draw.is_none() {
            let pressed = ui.input(|i| i.pointer.primary_clicked().then(|| i.pointer.interact_pos()).flatten());
            let hovered = ui.ctx().pointer_hover_pos();
            if let Some(at) = hovered.filter(|at| picture.contains(*at))
                && self.zone_at(picture, at).is_some()
            {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if let Some(at) = pressed.filter(|at| picture.contains(*at))
                && let Some(zone) = self.zone_at(picture, at)
            {
                out.select = Some(if self.selected == Some(zone.id.as_str()) {
                    None
                } else {
                    Some(zone.id.clone())
                });
            }
        }

        self.paint_zones(&painter, &t, picture);

        // the picked zone's corners as handles
        if self.editable
            && self.draw.is_none()
            && let Some(zone) = self.zones.iter().find(|zone| Some(zone.id.as_str()) == self.selected)
        {
            for (index, [x, y]) in zone.points.iter().copied().enumerate() {
                let center = at(picture, [x, y]);
                let handle = Rect::from_center_size(center, vec2(12.0, 12.0));
                let press = ui.interact(handle, id.with(("handle", &zone.id, index)), Sense::click_and_drag());
                let said = self
                    .words
                    .point
                    .replace("{zone}", &zone.name)
                    .replace("{place}", &(index + 1).to_string());
                press.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, &said));
                if press.hovered() || press.dragged() {
                    ui.ctx().set_cursor_icon(CursorIcon::Move);
                }
                let mut to = None;
                if press.dragged()
                    && let Some(pointer) = press.interact_pointer_pos()
                {
                    to = Some(point_at(pointer));
                }
                if press.has_focus() {
                    // Shift first: a key with Shift held also matches a plain binding
                    let step = if ui.input(|i| i.modifiers.shift) {
                        NUDGE * 5.0
                    } else {
                        NUDGE
                    };
                    let mut moved = [0.0, 0.0];
                    ui.input_mut(|i| {
                        for modifiers in [Modifiers::SHIFT, Modifiers::NONE] {
                            if i.consume_key(modifiers, Key::ArrowLeft) {
                                moved[0] -= step;
                            }
                            if i.consume_key(modifiers, Key::ArrowRight) {
                                moved[0] += step;
                            }
                            if i.consume_key(modifiers, Key::ArrowUp) {
                                moved[1] -= step;
                            }
                            if i.consume_key(modifiers, Key::ArrowDown) {
                                moved[1] += step;
                            }
                        }
                    });
                    if moved != [0.0, 0.0] {
                        to = Some([clamp(x + moved[0]), clamp(y + moved[1])]);
                    }
                }
                if let Some(to) = to {
                    out.zones_change = Some(self.moved(&zone.id, index, to));
                }
                painter.circle_filled(center, 6.0, t.color("terminal"));
                painter.circle_filled(center, 4.0, t.color("terminal-foreground"));
                if press.has_focus() {
                    painter.circle_stroke(
                        center,
                        6.0 + t.length("focus-ring-width") / 2.0,
                        Stroke::new(t.length("focus-ring-width"), t.color_at("ring", 0.5)),
                    );
                }
            }
        }

        // drawing: a layer over the whole picture, each press a point
        if let Some(kind) = self.draw {
            let held = id.with("drawn");
            let mut drawn: Vec<PicturePoint> = ui.data(|d| d.get_temp(held)).unwrap_or_default();
            let press = ui.interact(picture, id.with("draw"), Sense::click());
            press.widget_info(|| WidgetInfo::labeled(egui::Role::Canvas, true, &self.words.drawing));
            if press.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
            }
            let mut finish = false;
            if press.double_clicked() {
                finish = true;
            } else if press.clicked()
                && let Some(pointer) = press.interact_pointer_pos()
            {
                press.request_focus();
                drawn.push(point_at(pointer));
            }
            if press.has_focus() {
                ui.input_mut(|i| {
                    if i.consume_key(Modifiers::NONE, Key::Enter) {
                        finish = true;
                    }
                    if i.consume_key(Modifiers::NONE, Key::Escape) {
                        drawn.clear();
                        out.cancelled = true;
                    }
                });
                painter.rect_stroke(
                    picture,
                    0.0,
                    Stroke::new(t.length("focus-ring-width"), t.color_at("ring", 0.5)),
                    StrokeKind::Inside,
                );
            }
            if finish {
                // a double press is two presses too: points on top of the one before are dropped
                let mut kept: Vec<PicturePoint> = Vec::new();
                for point in drawn.drain(..) {
                    if kept
                        .last()
                        .is_none_or(|last| (point[0] - last[0]).hypot(point[1] - last[1]) > 0.005)
                    {
                        kept.push(point);
                    }
                }
                let enough = if kind == ZoneKind::Region { 3 } else { 2 };
                if kept.len() >= enough {
                    out.drawn = Some(kept);
                }
            }
            if drawn.len() > 1 {
                let points: Vec<Pos2> = drawn.iter().map(|point| at(picture, *point)).collect();
                painter.extend(Shape::dashed_line(
                    &points,
                    Stroke::new(2.0, t.color("primary")),
                    4.0,
                    3.0,
                ));
            }
            for point in &drawn {
                painter.circle_filled(at(picture, *point), 4.0, t.color("primary"));
            }
            let hint = chip(&painter, &t, &self.words.drawing, None);
            let size = vec2(hint.size().x + 12.0, hint.size().y + 4.0);
            let ground = Rect::from_min_size(pos2(picture.left() + 8.0, picture.bottom() - 8.0 - size.y), size);
            painter.rect_filled(ground, t.radius("mini"), t.color_at("terminal", 0.8));
            painter.galley(ground.min + vec2(6.0, 2.0), hint, Color32::PLACEHOLDER);
            ui.data_mut(|d| d.insert_temp(held, drawn));
        }
        out
    }

    /// Each zone in its tone, then each name over its first point.
    fn paint_zones(&self, painter: &Painter, t: &Tokens, picture: Rect) {
        for zone in self.zones {
            let color = t.color(zone.tone.token());
            let picked = self.selected == Some(zone.id.as_str());
            let width = if picked { 3.0 } else { 2.0 };
            let points: Vec<Pos2> = zone.points.iter().map(|point| at(picture, *point)).collect();
            match zone.kind {
                ZoneKind::Region => {
                    fill(painter, &points, color.gamma_multiply(if picked { 0.25 } else { 0.12 }));
                    painter.add(Shape::closed_line(points, Stroke::new(width, color)));
                }
                ZoneKind::Line if picked => {
                    painter.add(Shape::line(points, Stroke::new(width, color)));
                }
                ZoneKind::Line => {
                    painter.extend(Shape::dashed_line(&points, Stroke::new(width, color), 6.0, 4.0));
                }
            }
        }
        for zone in self.zones {
            let Some(first) = zone.points.first() else {
                continue;
            };
            let name = chip(painter, t, &zone.name, Some(Weight::Medium));
            let size = vec2(name.size().x + 8.0, name.size().y);
            let anchor = at(picture, *first);
            let ground = Rect::from_min_size(pos2(anchor.x, anchor.y - 4.0 - size.y), size);
            painter.rect_filled(ground, t.radius("mini"), t.color_at("terminal", 0.8));
            painter.galley(ground.min + vec2(4.0, 0.0), name, Color32::PLACEHOLDER);
        }
    }

    /// The zone under `at`: inside a region, or within 6 of a line; the last drawn first.
    fn zone_at(&self, picture: Rect, at_pos: Pos2) -> Option<&'a PictureZone> {
        self.zones.iter().rev().find(|zone| {
            let points: Vec<Pos2> = zone.points.iter().map(|point| at(picture, *point)).collect();
            match zone.kind {
                ZoneKind::Region => inside(&points, at_pos),
                ZoneKind::Line => points
                    .windows(2)
                    .any(|pair| distance_to_segment(at_pos, pair[0], pair[1]) <= 6.0),
            }
        })
    }

    fn moved(&self, zone: &str, index: usize, to: PicturePoint) -> Vec<PictureZone> {
        self.zones
            .iter()
            .map(|one| {
                let mut one = one.clone();
                if one.id == zone
                    && let Some(point) = one.points.get_mut(index)
                {
                    *point = to;
                }
                one
            })
            .collect()
    }
}

fn clamp(value: f32) -> f32 {
    if value.is_finite() { value.clamp(0.0, 1.0) } else { 0.0 }
}

/// A point given in shares of the picture.
fn at(picture: Rect, [x, y]: PicturePoint) -> Pos2 {
    pos2(
        picture.left() + x * picture.width(),
        picture.top() + y * picture.height(),
    )
}

/// Words at text.2xs in terminal-foreground, at `weight` (the role's own without).
fn chip(painter: &Painter, t: &Tokens, words: &str, weight: Option<Weight>) -> std::sync::Arc<egui::Galley> {
    let spec = t.text("2xs");
    let mut format = egui::TextFormat {
        font_id: egui::FontId::proportional(spec.size),
        color: t.color("terminal-foreground"),
        line_height: Some(spec.line_height),
        ..Default::default()
    };
    let wght = weight.map_or(spec.weight, |weight| t.weight(weight));
    format.coords.push("wght", wght);
    let mut job = egui::text::LayoutJob::default();
    job.append(words, 0.0, format);
    painter.ctx().fonts_mut(|fonts| fonts.layout_job(job))
}

/// Whether `point` is inside the closed shape through `points` (even-odd).
fn inside(points: &[Pos2], point: Pos2) -> bool {
    let mut within = false;
    let mut last = match points.last() {
        Some(last) => *last,
        None => return false,
    };
    for &here in points {
        if (here.y > point.y) != (last.y > point.y)
            && point.x < (last.x - here.x) * (point.y - here.y) / (last.y - here.y) + here.x
        {
            within = !within;
        }
        last = here;
    }
    within
}

fn distance_to_segment(point: Pos2, from: Pos2, to: Pos2) -> f32 {
    let along = to - from;
    let length = along.length_sq();
    if length == 0.0 {
        return point.distance(from);
    }
    let share = ((point - from).dot(along) / length).clamp(0.0, 1.0);
    point.distance(from + along * share)
}

/// Fills the closed shape through `points`, convex or not, by clipping off one ear at a time.
fn fill(painter: &Painter, points: &[Pos2], color: Color32) {
    if points.len() < 3 {
        return;
    }
    let mut mesh = Mesh::default();
    for point in points {
        mesh.colored_vertex(*point, color);
    }
    // wind the corners counterclockwise on the screen, so an ear turns the same way as the shape
    let area: f32 = points
        .iter()
        .zip(points.iter().cycle().skip(1))
        .map(|(a, b)| a.x * b.y - b.x * a.y)
        .sum();
    let mut left: Vec<usize> = (0..points.len()).collect();
    if area < 0.0 {
        left.reverse();
    }
    let turn = |a: Pos2, b: Pos2, c: Pos2| (b - a).x * (c - a).y - (b - a).y * (c - a).x;
    let mut guard = 0;
    while left.len() > 3 && guard < points.len() * points.len() {
        guard += 1;
        let count = left.len();
        let ear = (0..count).find(|&i| {
            let (a, b, c) = (
                points[left[(i + count - 1) % count]],
                points[left[i]],
                points[left[(i + 1) % count]],
            );
            turn(a, b, c) > 0.0
                && left.iter().all(|&other| {
                    let p = points[other];
                    p == a
                        || p == b
                        || p == c
                        || !(turn(a, b, p) >= 0.0 && turn(b, c, p) >= 0.0 && turn(c, a, p) >= 0.0)
                })
        });
        let Some(i) = ear else { break };
        mesh.add_triangle(
            left[(i + count - 1) % count] as u32,
            left[i] as u32,
            left[(i + 1) % count] as u32,
        );
        left.remove(i);
    }
    if left.len() == 3 {
        mesh.add_triangle(left[0] as u32, left[1] as u32, left[2] as u32);
    }
    painter.add(mesh);
}
