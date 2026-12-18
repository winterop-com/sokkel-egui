//! The parts of a picture a finder watches, drawn over it, after sokkel-ui's `PictureZones`: regions
//! as tinted shapes and tripwires as lines, each in its tone with its name at its first point; a
//! press picks one, the picked one's corners drag, and new zones are drawn point by point.

use egui::accesskit::Live;
use egui::{
    Color32, CursorIcon, Id, Key, Mesh, Modifiers, Painter, Pos2, Rect, Role, Sense, Shape, Stroke, StrokeKind, Ui,
    UiBuilder, WidgetInfo, pos2, vec2,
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

/// The words the layer says. `{zone}` and `{place}` stand for a zone's name and a corner's place,
/// `{across}` and `{down}` for where the drawing cursor stands in whole percent of the picture.
#[derive(Clone, Debug)]
pub struct PictureZonesWords {
    /// What the layer is called to a screen reader, and the zones' names as a list.
    pub zones: String,
    /// A corner's handle.
    pub point: String,
    /// What drawing asks of the viewer.
    pub drawing: String,
    /// Where the drawing cursor stands, said as it moves.
    pub cursor: String,
    /// Said once Enter places a point at the cursor, by its place in the zone drawn.
    pub placed: String,
}

impl Default for PictureZonesWords {
    fn default() -> Self {
        Self {
            zones: "Zones".into(),
            point: "Point {place} of {zone}".into(),
            drawing: "Click or press Enter to add points; Enter on the last point finishes".into(),
            cursor: "Cursor at {across}% across, {down}% down".into(),
            placed: "Point {place} placed".into(),
        }
    }
}

impl PictureZonesWords {
    fn cursor_at(&self, [x, y]: PicturePoint) -> String {
        self.cursor
            .replace("{across}", &((x * 100.0).round() as i32).to_string())
            .replace("{down}", &((y * 100.0).round() as i32).to_string())
    }

    fn placed(&self, place: usize) -> String {
        self.placed.replace("{place}", &place.to_string())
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

/// How far an arrow key moves a corner or the drawing cursor, as a share of the picture; Shift
/// moves five times as far.
const NUDGE: f32 = 0.01;

/// Where the drawing cursor starts: the middle of the picture.
const MIDDLE: PicturePoint = [0.5, 0.5];

/// Points nearer than this, as a share of the picture, are one: a double press is two presses at
/// one point.
const SAME: f32 = 0.005;

/// What drawing holds between frames: the points placed, the cursor, what was last said, and the
/// kind being drawn, so a new drawing starts afresh.
#[derive(Clone, Debug)]
struct Drawing {
    kind: ZoneKind,
    drawn: Vec<PicturePoint>,
    cursor: PicturePoint,
    said: String,
}

/// The parts of a picture a finder watches: each region filled in its tone at 12 percent and
/// stroked 2 wide, each line 2 wide dashed 6 and 4, the picked one heavier (25 percent, 3 wide,
/// solid), each with its name over its first point. With `selectable` a press on a zone picks it,
/// and the zones' names are a list of one tab stop that the arrows, Home and End move through and
/// Enter or Space picks from; with `editable` the picked zone's corners are handles to drag or move
/// with the arrow keys; with `draw` each press adds a point of a new zone, or the arrows move a
/// cursor (its place said) and Enter places a point at it, and a double press or Enter at the last
/// point finishes it, Escape giving it up.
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

        // the zones' names as a list of one tab stop: on the zone the keys last reached, else the
        // picked one, else the first; the arrows, Home and End move along it, Enter or Space picks
        if self.selectable && self.draw.is_none() && !self.zones.is_empty() {
            let focused_key = id.with("focused");
            let last: Option<String> = ui.data(|d| d.get_temp(focused_key));
            let ids: Vec<Id> = self.zones.iter().map(|zone| id.with(("name", &zone.id))).collect();
            let place_of = |key: Option<&str>| key.and_then(|key| self.zones.iter().position(|zone| zone.id == key));
            let current = place_of(last.as_deref())
                .or_else(|| place_of(self.selected))
                .unwrap_or(0);
            let list = ui.new_child(
                UiBuilder::new()
                    .max_rect(picture)
                    .id_salt(id.with("list"))
                    .accessibility_role(Role::ListBox)
                    .accessibility_label(self.words.zones.clone()),
            );
            let mut move_to = None;
            for (index, zone) in self.zones.iter().enumerate() {
                let Some((ground, _)) = name_chip(&painter, &t, zone, picture) else {
                    continue;
                };
                let sense = if index == current { Sense::click() } else { Sense::CLICK };
                let name = list.interact(ground, ids[index], sense);
                let picked = self.selected == Some(zone.id.as_str());
                name.widget_info(|| WidgetInfo::labeled(Role::ListBoxOption, true, &zone.name));
                // an option is chosen, as the web's `aria-selected`, not pressed
                ui.ctx()
                    .accesskit_node_builder(name.id, |node| node.set_selected(picked));
                if name.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if name.clicked() {
                    out.select = Some(if picked { None } else { Some(zone.id.clone()) });
                }
                if !name.has_focus() {
                    continue;
                }
                ui.data_mut(|d| d.insert_temp(focused_key, zone.id.clone()));
                ui.memory_mut(|m| {
                    m.set_focus_lock_filter(
                        name.id,
                        egui::EventFilter {
                            horizontal_arrows: true,
                            vertical_arrows: true,
                            ..Default::default()
                        },
                    );
                });
                let last_place = self.zones.len() - 1;
                let to = ui.input_mut(|i| {
                    let mut to = None;
                    for (key, place) in [
                        (Key::ArrowDown, (index + 1).min(last_place)),
                        (Key::ArrowRight, (index + 1).min(last_place)),
                        (Key::ArrowUp, index.saturating_sub(1)),
                        (Key::ArrowLeft, index.saturating_sub(1)),
                        (Key::Home, 0),
                        (Key::End, last_place),
                    ] {
                        if i.consume_key(Modifiers::NONE, key) {
                            to = Some(place);
                        }
                    }
                    to
                });
                if let Some(to) = to.filter(|&to| to != index) {
                    move_to = Some(to);
                }
                painter.rect_stroke(
                    ground,
                    t.radius("mini"),
                    Stroke::new(t.length("focus-ring-width"), t.color("ring")),
                    StrokeKind::Outside,
                );
            }
            // the focus moves once every name has stood: the one it goes to is the stop from the
            // next frame
            if let Some(to) = move_to {
                ui.data_mut(|d| d.insert_temp(focused_key, self.zones[to].id.clone()));
                ui.memory_mut(|m| m.request_focus(ids[to]));
            }
        }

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

        // drawing: a layer over the whole picture, each press a point, or the arrows moving a
        // cursor and Enter placing a point at it, what the keys did said in a live region
        let held = id.with("drawn");
        if let Some(kind) = self.draw {
            // a new drawing starts afresh, its cursor in the middle
            let mut drawing: Drawing = ui
                .data(|d| d.get_temp::<Drawing>(held))
                .filter(|drawing| drawing.kind == kind)
                .unwrap_or(Drawing {
                    kind,
                    drawn: Vec::new(),
                    cursor: MIDDLE,
                    said: String::new(),
                });
            let press = ui.interact(picture, id.with("draw"), Sense::click());
            press.widget_info(|| WidgetInfo::labeled(Role::Application, true, &self.words.drawing));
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
                let point = point_at(pointer);
                drawing.drawn.push(point);
                drawing.cursor = point;
            }
            if press.has_focus() {
                ui.memory_mut(|m| {
                    m.set_focus_lock_filter(
                        press.id,
                        egui::EventFilter {
                            horizontal_arrows: true,
                            vertical_arrows: true,
                            escape: true,
                            ..Default::default()
                        },
                    );
                });
                let (moved, enter, escape) = ui.input_mut(|i| {
                    let mut moved = [0.0, 0.0];
                    // Shift first: a key with Shift held also matches a plain binding
                    for (modifiers, step) in [(Modifiers::SHIFT, NUDGE * 5.0), (Modifiers::NONE, NUDGE)] {
                        for (key, [x, y]) in [
                            (Key::ArrowLeft, [-1.0, 0.0]),
                            (Key::ArrowRight, [1.0, 0.0]),
                            (Key::ArrowUp, [0.0, -1.0]),
                            (Key::ArrowDown, [0.0, 1.0]),
                        ] {
                            if i.consume_key(modifiers, key) {
                                moved[0] += x * step;
                                moved[1] += y * step;
                            }
                        }
                    }
                    (
                        moved,
                        i.consume_key(Modifiers::NONE, Key::Enter),
                        i.consume_key(Modifiers::NONE, Key::Escape),
                    )
                });
                if moved != [0.0, 0.0] {
                    let [x, y] = drawing.cursor;
                    drawing.cursor = [clamp(x + moved[0]), clamp(y + moved[1])];
                    drawing.said = self.words.cursor_at(drawing.cursor);
                }
                if enter {
                    // Enter where the last point stands finishes, as a double press does;
                    // elsewhere it places a point
                    if drawing.drawn.last().is_some_and(|last| same(*last, drawing.cursor)) {
                        finish = true;
                    } else {
                        drawing.drawn.push(drawing.cursor);
                        drawing.said = self.words.placed(drawing.drawn.len());
                    }
                }
                if escape {
                    drawing.drawn.clear();
                    out.cancelled = true;
                }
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
                for point in drawing.drawn.drain(..) {
                    if kept.last().is_none_or(|last| !same(point, *last)) {
                        kept.push(point);
                    }
                }
                let enough = if kind == ZoneKind::Region { 3 } else { 2 };
                if kept.len() >= enough {
                    out.drawn = Some(kept);
                }
            }
            if drawing.drawn.len() > 1 {
                let points: Vec<Pos2> = drawing.drawn.iter().map(|point| at(picture, *point)).collect();
                painter.extend(Shape::dashed_line(
                    &points,
                    Stroke::new(2.0, t.color("primary")),
                    4.0,
                    3.0,
                ));
            }
            for point in &drawing.drawn {
                painter.circle_filled(at(picture, *point), 4.0, t.color("primary"));
            }
            // the cursor: a ring in primary edged in the terminal ground
            let cursor = at(picture, drawing.cursor);
            painter.circle_stroke(cursor, 9.0, Stroke::new(2.0, t.color("terminal")));
            painter.circle_stroke(cursor, 7.0, Stroke::new(2.0, t.color("primary")));
            let hint = chip(&painter, &t, &self.words.drawing, None);
            let size = vec2(hint.size().x + 12.0, hint.size().y + 4.0);
            let ground = Rect::from_min_size(pos2(picture.left() + 8.0, picture.bottom() - 8.0 - size.y), size);
            painter.rect_filled(ground, t.radius("mini"), t.color_at("terminal", 0.8));
            painter.galley(ground.min + vec2(6.0, 2.0), hint, Color32::PLACEHOLDER);
            // what the keys did, said politely
            let live = ui.interact(
                Rect::from_min_size(picture.min, vec2(0.0, 0.0)),
                id.with("said"),
                Sense::hover(),
            );
            live.widget_info(|| WidgetInfo::labeled(Role::Label, true, &drawing.said));
            ui.ctx()
                .accesskit_node_builder(live.id, |node| node.set_live(Live::Polite));
            ui.data_mut(|d| d.insert_temp(held, drawing));
        } else {
            ui.data_mut(|d| d.remove::<Drawing>(held));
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
            let Some((ground, name)) = name_chip(painter, t, zone, picture) else {
                continue;
            };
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

/// A zone's name over its first point: the ground it stands on and its words.
fn name_chip(
    painter: &Painter,
    t: &Tokens,
    zone: &PictureZone,
    picture: Rect,
) -> Option<(Rect, std::sync::Arc<egui::Galley>)> {
    let first = zone.points.first()?;
    let name = chip(painter, t, &zone.name, Some(Weight::Medium));
    let size = vec2(name.size().x + 8.0, name.size().y);
    let anchor = at(picture, *first);
    Some((Rect::from_min_size(pos2(anchor.x, anchor.y - 4.0 - size.y), size), name))
}

/// Whether two points are one, as a double press puts two.
fn same(a: PicturePoint, b: PicturePoint) -> bool {
    (a[0] - b[0]).hypot(a[1] - b[1]) <= SAME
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
