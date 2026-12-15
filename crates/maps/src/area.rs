//! A tool to draw an area on a map and adjust it by hand, after sokkel-ui-maps' `MapArea`.

use egui::{CornerRadius, CursorIcon, Key, Modifiers, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Ui, vec2};
use sokkel_egui::{Catalog, Icon, IconButton, tokens};

use crate::geodesy::{arc, destination, distance};
use crate::tools::{control_button, over_map};
use crate::{MapCorner, MapView};

/// What a new area is drawn as.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MapAreaShape {
    /// A box dragged out corner to corner.
    #[default]
    Box,
    /// A circle dragged out from its center.
    Circle,
}

/// An area drawn on the map, as its outline's positions and its bounding box. Positions are
/// `(lat, lon)`, as the map's are.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawnArea {
    pub shape: MapAreaShape,
    /// West, south, east and north, in degrees.
    pub bounds: [f64; 4],
    /// Its outline, closed: a box's four corners from the southwest, a circle's ring.
    pub positions: Vec<(f64, f64)>,
    /// A box's middle, or a circle's center.
    pub center: (f64, f64),
    /// A circle's reach from its center across the ground, in meters.
    pub radius: Option<f64>,
}

/// A handle a drawn area is adjusted by: a box's corners and middle, a circle's middle and edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AreaHandle {
    Northwest,
    Northeast,
    Southeast,
    Southwest,
    /// The middle, which moves the whole area.
    Move,
    /// A circle's edge, due east of its center, which sets how far it reaches.
    Radius,
}

/// How many steps a circle's outline takes.
const CIRCLE_STEPS: usize = 64;

impl DrawnArea {
    /// The box with two opposite corners (`(lat, lon)`), whichever two they are.
    pub fn boxed(one: (f64, f64), other: (f64, f64)) -> Self {
        let (west, east) = (one.1.min(other.1), one.1.max(other.1));
        let (south, north) = (one.0.min(other.0), one.0.max(other.0));
        Self {
            shape: MapAreaShape::Box,
            bounds: [west, south, east, north],
            positions: vec![
                (south, west),
                (south, east),
                (north, east),
                (north, west),
                (south, west),
            ],
            center: ((south + north) / 2.0, (west + east) / 2.0),
            radius: None,
        }
    }

    /// The circle round a center, `radius` meters across the ground to its edge, its outline closed.
    pub fn circle(center: (f64, f64), radius: f64) -> Self {
        let positions = arc(center, radius, 0.0, 360.0, CIRCLE_STEPS);
        let bounds = [
            positions.iter().map(|p| p.1).fold(f64::INFINITY, f64::min),
            positions.iter().map(|p| p.0).fold(f64::INFINITY, f64::min),
            positions.iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max),
            positions.iter().map(|p| p.0).fold(f64::NEG_INFINITY, f64::max),
        ];
        Self {
            shape: MapAreaShape::Circle,
            bounds,
            positions,
            center,
            radius: Some(radius),
        }
    }

    /// An area of a shape from where a drag started to where it is: a box corner to corner, a
    /// circle from its center.
    pub fn drawn(shape: MapAreaShape, from: (f64, f64), to: (f64, f64)) -> Self {
        match shape {
            MapAreaShape::Box => Self::boxed(from, to),
            MapAreaShape::Circle => Self::circle(from, distance(from, to)),
        }
    }

    /// The handles it is adjusted by, and where each stands.
    pub fn handles(&self) -> Vec<(AreaHandle, (f64, f64))> {
        if self.shape == MapAreaShape::Circle {
            return vec![
                (AreaHandle::Move, self.center),
                (
                    AreaHandle::Radius,
                    destination(self.center, 90.0, self.radius.unwrap_or(0.0)),
                ),
            ];
        }
        let [west, south, east, north] = self.bounds;
        vec![
            (AreaHandle::Northwest, (north, west)),
            (AreaHandle::Northeast, (north, east)),
            (AreaHandle::Southeast, (south, east)),
            (AreaHandle::Southwest, (south, west)),
            (AreaHandle::Move, self.center),
        ]
    }

    /// The area with a handle taken to a position: a corner moves its two edges (past the opposite
    /// corner the box turns over), the middle moves the whole area, and a circle's edge sets its
    /// radius.
    pub fn moved(&self, handle: AreaHandle, to: (f64, f64)) -> Self {
        let [west, south, east, north] = self.bounds;
        match (handle, self.shape) {
            (AreaHandle::Move, MapAreaShape::Circle) => Self::circle(to, self.radius.unwrap_or(0.0)),
            (AreaHandle::Move, MapAreaShape::Box) => {
                let (dy, dx) = (to.0 - self.center.0, to.1 - self.center.1);
                Self::boxed((south + dy, west + dx), (north + dy, east + dx))
            }
            (_, MapAreaShape::Circle) => Self::circle(self.center, distance(self.center, to)),
            (AreaHandle::Northwest, _) => Self::boxed((south, east), to),
            (AreaHandle::Northeast, _) => Self::boxed((south, west), to),
            (AreaHandle::Southeast, _) => Self::boxed((north, west), to),
            (AreaHandle::Southwest | AreaHandle::Radius, _) => Self::boxed((north, east), to),
        }
    }
}

/// The words an area tool says.
#[derive(Clone, Debug)]
pub struct MapAreaWords {
    /// The button that starts drawing an area.
    pub draw: String,
    /// A box's corner handles, by where they stand.
    pub northwest: String,
    pub northeast: String,
    pub southeast: String,
    pub southwest: String,
    /// The handle in the middle, which moves the whole area.
    pub move_area: String,
    /// A circle's handle on its edge, which sets how far it reaches.
    pub radius: String,
}

impl Default for MapAreaWords {
    fn default() -> Self {
        Self {
            draw: "Draw an area".into(),
            northwest: "Northwest corner".into(),
            northeast: "Northeast corner".into(),
            southeast: "Southeast corner".into(),
            southwest: "Southwest corner".into(),
            move_area: "Move the area".into(),
            radius: "Radius".into(),
        }
    }
}

impl MapAreaWords {
    /// The words as the catalog holds them (`mapArea.*`), English where it has none.
    pub fn from_catalog(catalog: &Catalog) -> Self {
        let english = Self::default();
        let word = |key: &str, english: &str| catalog.word(&format!("mapArea.{key}"), english);
        Self {
            draw: word("draw", &english.draw),
            northwest: word("northwest", &english.northwest),
            northeast: word("northeast", &english.northeast),
            southeast: word("southeast", &english.southeast),
            southwest: word("southwest", &english.southwest),
            move_area: word("move", &english.move_area),
            radius: word("radius", &english.radius),
        }
    }

    /// The name of a handle.
    pub fn handle(&self, handle: AreaHandle) -> &str {
        match handle {
            AreaHandle::Northwest => &self.northwest,
            AreaHandle::Northeast => &self.northeast,
            AreaHandle::Southeast => &self.southeast,
            AreaHandle::Southwest => &self.southwest,
            AreaHandle::Move => &self.move_area,
            AreaHandle::Radius => &self.radius,
        }
    }
}

/// What an area tool did this frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapAreaResponse {
    /// Drawing turned on or off: by its button, an area drawn, or Escape, as the web's
    /// `onActiveChange`.
    pub toggled: bool,
    /// An area drawn or adjusted (`Some(Some(..))`), or cleared (`Some(None)`), as the web's
    /// `onAreaChange`.
    pub changed: Option<Option<DrawnArea>>,
}

/// How far a drag must go before it draws an area, in points; a shorter one is a press.
const LEAST: f32 = 4.0;
/// How far an arrow key moves a handle, in points, and with Shift.
const NUDGE: f32 = 4.0;
const NUDGE_FAR: f32 = 24.0;
/// A handle's side.
const HANDLE: f32 = 14.0;

/// A handle held by the pointer: which, the area as it was taken, and where the pointer took it.
#[derive(Clone, Debug)]
struct Held {
    handle: AreaHandle,
    area: DrawnArea,
    from: (f64, f64),
}

impl Held {
    /// The area with the handle followed to `to`; the middle moves it by how far the pointer moved,
    /// wherever on the handle it was taken.
    fn adjusted(&self, to: (f64, f64)) -> DrawnArea {
        let to = if self.handle == AreaHandle::Move {
            (
                self.area.center.0 + to.0 - self.from.0,
                self.area.center.1 + to.1 - self.from.1,
            )
        } else {
            to
        };
        self.area.moved(self.handle, to)
    }
}

/// A tool to draw an area on the map and then adjust it by hand, in the selection's ink, after
/// sokkel-ui-maps' `MapArea`; keep one per map between frames. While it is drawing (its button, or
/// `active`), a drag on the map draws a box from corner to corner or a circle out from its center,
/// the map holding still meanwhile and the pointer a crosshair; Enter, while nothing else has the
/// keyboard, draws one in the middle of the view; Escape stops. Drawing an area ends drawing. Once
/// drawn, handles adjust it: a box's corners move its edges and its middle moves it whole, a
/// circle's center moves it and the handle on its edge sets its radius. Each handle is dragged, or
/// focused and moved with the arrow keys (4 a press, 24 with Shift), and Delete or Backspace on one
/// clears the area. The area is drawn washed in `map-selection` at 12%, its edge 2 wide in
/// `map-selection` over a 4 wide casing in `card` at 80%.
#[derive(Clone, Debug, Default)]
pub struct MapArea {
    /// Whether the map is drawing a new area; an app that holds it from its own toolbar sets it.
    pub active: bool,
    /// The area drawn, if any; an app that holds it sets it.
    pub area: Option<DrawnArea>,
    shape: MapAreaShape,
    corner: Option<MapCorner>,
    hide_button: bool,
    words: Option<MapAreaWords>,
    /// The area as a drag shows it before it is let go of.
    draft: Option<DrawnArea>,
    /// Where a drag drawing an area began, on the screen and on the map.
    from: Option<(Pos2, (f64, f64))>,
    held: Option<Held>,
}

impl MapArea {
    pub fn new() -> Self {
        Self::default()
    }

    /// What a new area is drawn as: a box by default, or a circle.
    pub fn shape(mut self, shape: MapAreaShape) -> Self {
        self.shape = shape;
        self
    }

    /// Whether it opens drawing.
    pub fn default_active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// The area it opens on.
    pub fn default_area(mut self, area: Option<DrawnArea>) -> Self {
        self.area = area;
        self
    }

    /// The corner its button stands in; the top right, under the map's own controls, by default.
    pub fn corner(mut self, corner: MapCorner) -> Self {
        self.corner = Some(corner);
        self
    }

    /// Whether it draws its button; off for an app that starts drawing from its own toolbar.
    pub fn button(mut self, button: bool) -> Self {
        self.hide_button = !button;
        self
    }

    pub fn words(mut self, words: MapAreaWords) -> Self {
        self.words = Some(words);
        self
    }

    /// The area as it is drawn now: a drag's draft, or the area.
    pub fn shown(&self) -> Option<&DrawnArea> {
        self.draft.as_ref().or(self.area.as_ref())
    }

    /// Draws its button, the area and its handles, after the map has been drawn this frame; takes
    /// the map's presses and holds it still while drawing.
    pub fn show(&mut self, ui: &mut Ui, map: &mut MapView) -> MapAreaResponse {
        let mut answer = MapAreaResponse::default();
        let words = self
            .words
            .clone()
            .unwrap_or_else(|| MapAreaWords::from_catalog(&Catalog::of(ui.ctx())));
        let corner = self.corner.unwrap_or(MapCorner::TopRight);
        if !self.hide_button {
            let icon = match self.shape {
                MapAreaShape::Box => Icon::SquareDashed,
                MapAreaShape::Circle => Icon::CircleDashed,
            };
            let button = IconButton::new(icon, &words.draw).pressed(self.active);
            if over_map(ui, map, |ui, map| control_button(ui, map, corner, button)).clicked() {
                self.active = !self.active;
                answer.toggled = true;
            }
        }
        if self.active {
            self.draw_new(ui, map, &mut answer);
        } else {
            self.from = None;
        }
        if let Some(shown) = self.shown().cloned() {
            over_map(ui, map, |ui, map| paint_area(ui, map, &shown));
        }
        if !self.active {
            self.adjust(ui, map, &words, &mut answer);
        }
        answer
    }

    /// While drawing: a drag on the map draws an area, Enter draws one in the middle of the view,
    /// Escape stops.
    fn draw_new(&mut self, ui: &mut Ui, map: &mut MapView, answer: &mut MapAreaResponse) {
        map.taking = true;
        map.holding = true;
        if map.pointer.is_some() || self.from.is_some() {
            ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
        }
        // a press on the map starts a drag; it draws once it has gone LEAST
        if self.from.is_none()
            && let Some(origin) = map.down
        {
            self.from = Some((origin, map.unproject(origin)));
        }
        if let Some((origin, at)) = self.from {
            let (down, pointer) = ui.input(|i| (i.pointer.primary_down(), i.pointer.latest_pos()));
            if let Some(pointer) = pointer
                && (self.draft.is_some() || pointer.distance(origin) >= LEAST)
            {
                self.draft = Some(DrawnArea::drawn(self.shape, at, map.unproject(pointer)));
            }
            if !down {
                self.from = None;
                if let Some(drawn) = self.draft.take() {
                    self.area = Some(drawn.clone());
                    answer.changed = Some(Some(drawn));
                    self.active = false;
                    answer.toggled = true;
                    return;
                }
            }
        }
        // the keys, while nothing else has the keyboard
        let free = ui.memory(|m| m.focused().is_none());
        if !free {
            return;
        }
        if ui.input(|i| i.key_pressed(Key::Escape)) {
            self.from = None;
            self.draft = None;
            self.active = false;
            answer.toggled = true;
        } else if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
            let room = map.room();
            let middle = room.center();
            let reach = room.width().min(room.height()) / 4.0;
            let center = map.unproject(middle);
            let corner = map.unproject(middle + vec2(reach, reach));
            let drawn = match self.shape {
                MapAreaShape::Box => DrawnArea::boxed(center, corner),
                MapAreaShape::Circle => DrawnArea::circle(center, distance(center, (center.0, corner.1))),
            };
            self.area = Some(drawn.clone());
            answer.changed = Some(Some(drawn));
            self.active = false;
            answer.toggled = true;
        }
    }

    /// The handles over a drawn area: dragged, or focused and moved by the arrow keys.
    fn adjust(&mut self, ui: &mut Ui, map: &mut MapView, words: &MapAreaWords, answer: &mut MapAreaResponse) {
        let Some(current) = self.area.clone() else {
            self.held = None;
            self.draft = None;
            return;
        };
        let shown = self.draft.clone().unwrap_or_else(|| current.clone());
        let handles = shown.handles();
        over_map(ui, map, |ui, map| {
            let t = tokens(ui.ctx());
            let room = map.room();
            for (handle, at) in handles {
                let center = map.project(at);
                if !room.expand(HANDLE).contains(center) {
                    continue;
                }
                let place = Rect::from_center_size(center, vec2(HANDLE, HANDLE));
                let id = ui.scope_id().with(("map-area-handle", handle));
                let response = ui.interact(place, id, Sense::click_and_drag());
                response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, words.handle(handle)));
                let round = matches!(handle, AreaHandle::Move | AreaHandle::Radius);
                let corners = if round {
                    CornerRadius::same((HANDLE / 2.0) as u8)
                } else {
                    t.radius("mini")
                };
                let painter = ui.painter_at(room.expand(HANDLE));
                painter.add(t.shadow("elevation-surface").as_shape(place, corners));
                painter.rect(
                    place,
                    corners,
                    t.color("card"),
                    Stroke::new(2.0, t.color("map-selection")),
                    StrokeKind::Inside,
                );
                if response.has_focus() {
                    painter.rect_stroke(
                        place,
                        corners,
                        Stroke::new(3.0, t.color_at("ring", 0.5)),
                        StrokeKind::Outside,
                    );
                }
                if response.hovered() || response.dragged() {
                    ui.ctx().set_cursor_icon(match handle {
                        AreaHandle::Move => CursorIcon::Move,
                        AreaHandle::Radius => CursorIcon::ResizeHorizontal,
                        AreaHandle::Northwest | AreaHandle::Southeast => CursorIcon::ResizeNwSe,
                        AreaHandle::Northeast | AreaHandle::Southwest => CursorIcon::ResizeNeSw,
                    });
                }
                // a press focuses the handle; a drag on it moves the area with it, handed over
                // when it is let go of
                if response.is_pointer_button_down_on() && !response.has_focus() {
                    response.request_focus();
                }
                if response.drag_started() {
                    let from = ui
                        .input(|i| i.pointer.press_origin())
                        .map_or(at, |origin| map.unproject(origin));
                    self.held = Some(Held {
                        handle,
                        area: current.clone(),
                        from,
                    });
                }
                if let Some(held) = self.held.as_ref().filter(|held| held.handle == handle) {
                    let pointer = ui.input(|i| i.pointer.latest_pos());
                    let next = pointer.map(|pointer| held.adjusted(map.unproject(pointer)));
                    if response.drag_stopped() || !response.dragged() {
                        self.held = None;
                        self.draft = None;
                        if let Some(next) = next.filter(|next| next.positions != current.positions) {
                            self.area = Some(next.clone());
                            answer.changed = Some(Some(next));
                        }
                    } else {
                        self.draft = next;
                    }
                }
                if response.has_focus() {
                    self.keys(ui, map, response.id, handle, at, &current, answer);
                }
            }
        });
    }

    /// A focused handle's keys: the arrows move it, Delete and Backspace clear the area.
    #[allow(clippy::too_many_arguments)]
    fn keys(
        &mut self,
        ui: &mut Ui,
        map: &MapView,
        id: egui::Id,
        handle: AreaHandle,
        at: (f64, f64),
        current: &DrawnArea,
        answer: &mut MapAreaResponse,
    ) {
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
        let (way, clear) = ui.input_mut(|i| {
            let mut way = vec2(0.0, 0.0);
            // Shift first: a plain arrow's match takes a shifted one too
            for (modifiers, step) in [(Modifiers::SHIFT, NUDGE_FAR), (Modifiers::NONE, NUDGE)] {
                for (key, by) in [
                    (Key::ArrowLeft, vec2(-1.0, 0.0)),
                    (Key::ArrowRight, vec2(1.0, 0.0)),
                    (Key::ArrowUp, vec2(0.0, -1.0)),
                    (Key::ArrowDown, vec2(0.0, 1.0)),
                ] {
                    if i.consume_key(modifiers, key) {
                        way += by * step;
                    }
                }
            }
            let clear = i.consume_key(Modifiers::NONE, Key::Delete) | i.consume_key(Modifiers::NONE, Key::Backspace);
            (way, clear)
        });
        if clear {
            self.area = None;
            self.draft = None;
            self.held = None;
            answer.changed = Some(None);
            return;
        }
        if way == vec2(0.0, 0.0) {
            return;
        }
        let to = map.unproject(map.project(at) + way);
        let to = if handle == AreaHandle::Move {
            (current.center.0 + to.0 - at.0, current.center.1 + to.1 - at.1)
        } else {
            to
        };
        let next = current.moved(handle, to);
        self.area = Some(next.clone());
        answer.changed = Some(Some(next));
    }
}

/// The area on the map: its inside washed in `map-selection` at 12%, its edge 2 wide in
/// `map-selection` over a 4 wide casing in `card` at 80%.
fn paint_area(ui: &mut Ui, map: &mut MapView, area: &DrawnArea) {
    let t = tokens(ui.ctx());
    let painter = ui.painter_at(map.room());
    let mut points: Vec<Pos2> = area.positions.iter().map(|at| map.project(*at)).collect();
    // the outline is closed by its last position; a shape closes itself
    if points.len() > 1 && points.first() == points.last() {
        points.pop();
    }
    if points.len() < 3 {
        return;
    }
    let ink = t.color("map-selection");
    painter.add(Shape::convex_polygon(
        points.clone(),
        t.color_at("map-selection", 0.12),
        Stroke::NONE,
    ));
    painter.add(Shape::closed_line(
        points.clone(),
        Stroke::new(4.0, t.color_at("card", 0.80)),
    ));
    painter.add(Shape::closed_line(points, Stroke::new(2.0, ink)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_box_turns_over_past_its_opposite_corner() {
        let area = DrawnArea::boxed((60.0, 5.0), (61.0, 6.0));
        assert_eq!(area.bounds, [5.0, 60.0, 6.0, 61.0]);
        assert_eq!(area.positions.len(), 5);
        assert_eq!(area.positions.first(), area.positions.last());
        // the northwest corner dragged past the southeast one
        let turned = area.moved(AreaHandle::Northwest, (59.0, 7.0));
        assert_eq!(turned.bounds, [6.0, 59.0, 7.0, 60.0]);
        let moved = area.moved(AreaHandle::Move, (61.5, 6.5));
        assert_eq!(moved.bounds, [6.0, 61.0, 7.0, 62.0]);
    }

    #[test]
    fn a_circle_reaches_its_edge_handle() {
        let area = DrawnArea::circle((60.0, 5.0), 1000.0);
        assert_eq!(area.positions.len(), CIRCLE_STEPS + 1);
        let handles = area.handles();
        assert_eq!(handles[0], (AreaHandle::Move, (60.0, 5.0)));
        assert!((distance((60.0, 5.0), handles[1].1) - 1000.0).abs() < 1e-6);
        let wider = area.moved(AreaHandle::Radius, destination((60.0, 5.0), 90.0, 2000.0));
        assert!((wider.radius.unwrap() - 2000.0).abs() < 1e-6);
    }
}
