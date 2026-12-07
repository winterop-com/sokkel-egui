//! What a tracked thing is, as a map draws it, after sokkel-ui's `TrackGlyph` and sokkel-design's
//! `track-glyph`.

use egui::{Color32, Mesh, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, Widget, pos2, vec2};

use super::ground;
use crate::TrackAffiliation;
use crate::tokens;

/// What a track is, which picks its glyph, as sokkel-ui's `TrackKind`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TrackKind {
    Vessel,
    Aircraft,
    Vehicle,
    Sensor,
    Satellite,
    Other,
}

impl TrackKind {
    /// Every kind, in the order a filter lists them.
    pub const ALL: [Self; 6] = [
        Self::Vessel,
        Self::Aircraft,
        Self::Vehicle,
        Self::Sensor,
        Self::Satellite,
        Self::Other,
    ];

    /// The kind's outline pointing north, as the points of a polygon in a 48 square: sokkel-ui's
    /// `TRACK_OUTLINES`. A sensor has none; it is a ring around a dot.
    pub fn outline(self) -> &'static [[f32; 2]] {
        match self {
            // a hull: a pointed bow, straight sides and a narrower stern
            Self::Vessel => &[
                [24.0, 4.0],
                [35.0, 17.0],
                [35.0, 37.0],
                [30.0, 44.0],
                [18.0, 44.0],
                [13.0, 37.0],
                [13.0, 17.0],
            ],
            // an arrowhead with a notched tail
            Self::Aircraft => &[[24.0, 4.0], [41.0, 43.0], [24.0, 34.0], [7.0, 43.0]],
            // a box with a point on its front
            Self::Vehicle => &[
                [24.0, 5.0],
                [31.0, 13.0],
                [36.0, 13.0],
                [36.0, 43.0],
                [12.0, 43.0],
                [12.0, 13.0],
                [17.0, 13.0],
            ],
            // a body with a pointed nose between two solar panels, each on a short arm
            Self::Satellite => &[
                [24.0, 4.0],
                [29.0, 11.0],
                [29.0, 22.0],
                [34.0, 22.0],
                [34.0, 16.0],
                [46.0, 16.0],
                [46.0, 32.0],
                [34.0, 32.0],
                [34.0, 26.0],
                [29.0, 26.0],
                [29.0, 40.0],
                [19.0, 40.0],
                [19.0, 26.0],
                [14.0, 26.0],
                [14.0, 32.0],
                [2.0, 32.0],
                [2.0, 16.0],
                [14.0, 16.0],
                [14.0, 22.0],
                [19.0, 22.0],
                [19.0, 11.0],
            ],
            // a plain triangle
            Self::Other => &[[24.0, 6.0], [40.0, 41.0], [8.0, 41.0]],
            Self::Sensor => &[],
        }
    }
}

/// How big a glyph is: 14 beside small text, 16 in a line of text, 20 leading a card.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TrackGlyphSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl TrackGlyphSize {
    /// The square's side.
    pub fn side(self) -> f32 {
        match self {
            Self::Sm => 14.0,
            Self::Md => 16.0,
            Self::Lg => 20.0,
        }
    }
}

/// The names of the affiliations and the kinds, English by default, as sokkel-ui's
/// `TrackNameWords` (`trackNames.*`).
#[derive(Clone, Debug)]
pub struct TrackNameWords {
    pub friend: String,
    pub hostile: String,
    pub neutral: String,
    pub unknown: String,
    pub pending: String,
    pub vessel: String,
    pub aircraft: String,
    pub vehicle: String,
    pub sensor: String,
    pub satellite: String,
    pub other: String,
}

impl Default for TrackNameWords {
    fn default() -> Self {
        Self {
            friend: "Friend".into(),
            hostile: "Hostile".into(),
            neutral: "Neutral".into(),
            unknown: "Unknown".into(),
            pending: "Pending".into(),
            vessel: "Vessel".into(),
            aircraft: "Aircraft".into(),
            vehicle: "Vehicle".into(),
            sensor: "Sensor".into(),
            satellite: "Satellite".into(),
            other: "Other".into(),
        }
    }
}

impl TrackNameWords {
    pub fn affiliation(&self, affiliation: TrackAffiliation) -> &str {
        match affiliation {
            TrackAffiliation::Friend => &self.friend,
            TrackAffiliation::Hostile => &self.hostile,
            TrackAffiliation::Neutral => &self.neutral,
            TrackAffiliation::Unknown => &self.unknown,
            TrackAffiliation::Pending => &self.pending,
        }
    }

    pub fn kind(&self, kind: TrackKind) -> &str {
        match kind {
            TrackKind::Vessel => &self.vessel,
            TrackKind::Aircraft => &self.aircraft,
            TrackKind::Vehicle => &self.vehicle,
            TrackKind::Sensor => &self.sensor,
            TrackKind::Satellite => &self.satellite,
            TrackKind::Other => &self.other,
        }
    }

    /// A track named by its affiliation and kind ("Hostile vessel"), or its kind alone.
    pub fn name(&self, kind: TrackKind, affiliation: Option<TrackAffiliation>) -> String {
        match affiliation {
            Some(a) => format!("{} {}", self.affiliation(a), self.kind(kind).to_lowercase()),
            None => self.kind(kind).to_owned(),
        }
    }
}

#[derive(Clone, Debug)]
enum Label {
    Text(String),
    Named,
}

/// What a track is, as the map draws it: its kind's shape (a hull, an arrowhead, a box with a
/// point, a ring round a dot for a sensor, a body between two panels for a satellite, a triangle
/// for anything else) filled in its affiliation's color and turned to its heading, so a list, a
/// card and a task's line show a track as the map shows it. Without a label it is decoration, for
/// one beside words that already say it; with one it is an image of that name.
#[derive(Clone, Debug)]
#[must_use = "add it with `ui.add(...)`"]
pub struct TrackGlyph {
    kind: TrackKind,
    affiliation: Option<TrackAffiliation>,
    heading: Option<f32>,
    size: TrackGlyphSize,
    label: Option<Label>,
    words: TrackNameWords,
}

impl TrackGlyph {
    pub fn new(kind: TrackKind) -> Self {
        Self {
            kind,
            affiliation: None,
            heading: None,
            size: TrackGlyphSize::Md,
            label: None,
            words: TrackNameWords::default(),
        }
    }

    /// Paints it in the affiliation's token; the ink around it without one.
    pub fn affiliation(mut self, affiliation: TrackAffiliation) -> Self {
        self.affiliation = Some(affiliation);
        self
    }

    /// Which way it points, in degrees clockwise from north; north without one. A sensor never
    /// turns.
    pub fn heading(mut self, degrees: f32) -> Self {
        self.heading = Some(degrees);
        self
    }

    pub fn size(mut self, size: TrackGlyphSize) -> Self {
        self.size = size;
        self
    }

    /// Names the glyph as an image ("Hostile vessel").
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(Label::Text(label.into()));
        self
    }

    /// Names the glyph as an image by its affiliation and kind in the words, as sokkel-ui's
    /// `label` set to true.
    pub fn named(mut self) -> Self {
        self.label = Some(Label::Named);
        self
    }

    pub fn words(mut self, words: TrackNameWords) -> Self {
        self.words = words;
        self
    }

    /// The square's side at its size.
    pub fn side(&self) -> f32 {
        self.size.side()
    }

    /// What a screen reader says for it; none when it is decoration.
    pub fn said(&self) -> Option<String> {
        match &self.label {
            Some(Label::Text(text)) if !text.is_empty() => Some(text.clone()),
            Some(Label::Text(_)) | None => None,
            Some(Label::Named) => Some(self.words.name(self.kind, self.affiliation)),
        }
    }

    /// The color it is filled in: its affiliation's token, or `ink` without one.
    pub fn color(&self, ui_ctx: &egui::Context, ink: Color32) -> Color32 {
        let t = tokens(ui_ctx);
        match self.affiliation {
            Some(TrackAffiliation::Friend) => ground(&t, "track-glyph.base.rest.shape", "track-friend"),
            Some(a) => t.color(a.token()),
            None => ink,
        }
    }

    /// Paint it in the square of its size centered on `center`, without a node of its own, as a
    /// line of a card draws it: `ink` is the color around it, used without an affiliation.
    pub fn paint(&self, painter: &Painter, center: Pos2, ink: Color32) {
        let color = self.color(painter.ctx(), ink);
        self.kind.paint(painter, center, self.side(), self.heading, color, None);
    }
}

impl Widget for TrackGlyph {
    fn ui(self, ui: &mut Ui) -> Response {
        let side = self.side();
        let (rect, response) = ui.allocate_exact_size(vec2(side, side), Sense::hover());
        if ui.is_rect_visible(rect) {
            let ink = tokens(ui.ctx()).color("foreground");
            self.paint(ui.painter(), rect.center(), ink);
        }
        if let Some(said) = self.said() {
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, &said));
        }
        response
    }
}

impl TrackKind {
    /// Paint the kind's shape in the square `side` across centered on `center`, turned `heading`
    /// degrees clockwise (never a sensor) and filled in `color`, as the glyph and a map's track
    /// layer draw it; with `halo`, ringed that wide in its color first, as the map's symbols are.
    pub fn paint(
        self,
        painter: &Painter,
        center: Pos2,
        side: f32,
        heading: Option<f32>,
        color: Color32,
        halo: Option<Stroke>,
    ) {
        let hair = 0.6 / painter.ctx().pixels_per_point();
        for shape in self.shapes(center, side, heading, color, halo, hair) {
            painter.add(shape);
        }
    }

    /// The shapes [`TrackKind::paint`] paints, for a painter of one's own: `hair` is the width of
    /// the edge that smooths a polygon's fill, 0.6 of a pixel in points.
    pub fn shapes(
        self,
        center: Pos2,
        side: f32,
        heading: Option<f32>,
        color: Color32,
        halo: Option<Stroke>,
        hair: f32,
    ) -> Vec<Shape> {
        let rect = Rect::from_center_size(center, vec2(side, side));
        let mut shapes = Vec::new();
        if let Some(halo) = halo {
            shape_halo(&mut shapes, rect, self, heading, halo, hair);
        }
        shape_of(&mut shapes, rect, self, heading, color, hair);
        shapes
    }
}

/// The kind's shape turned as `shape_of` turns it, as points on the screen.
fn turned_outline(rect: Rect, kind: TrackKind, heading: Option<f32>) -> Vec<Pos2> {
    let scale = rect.width() / 48.0;
    let at = |x: f32, y: f32| pos2(rect.left() + x * scale, rect.top() + y * scale);
    let turn = heading.filter(|h| h.is_finite()).unwrap_or(0.0).to_radians();
    let (sin, cos) = turn.sin_cos();
    kind.outline()
        .iter()
        .map(|&[x, y]| {
            let (dx, dy) = (x - 24.0, y - 24.0);
            // with y down, this turns clockwise on the screen, as SVG's rotate does
            at(24.0 + dx * cos - dy * sin, 24.0 + dx * sin + dy * cos)
        })
        .collect()
}

/// A ring `halo.width` wide round the kind's shape, in the halo's color, under its fill.
fn shape_halo(shapes: &mut Vec<Shape>, rect: Rect, kind: TrackKind, heading: Option<f32>, halo: Stroke, hair: f32) {
    let scale = rect.width() / 48.0;
    if kind == TrackKind::Sensor {
        let center = rect.center();
        shapes.push(Shape::circle_stroke(
            center,
            14.0 * scale,
            Stroke::new(5.0 * scale + 2.0 * halo.width, halo.color),
        ));
        shapes.push(Shape::circle_filled(center, 4.5 * scale + halo.width, halo.color));
        return;
    }
    let points = turned_outline(rect, kind, heading);
    fill_polygon(shapes, &points, halo.color, hair);
    shapes.push(Shape::closed_line(points, Stroke::new(2.0 * halo.width, halo.color)));
}

/// The kind's shape in `rect`, its 48 square scaled to fit, turned `heading` degrees clockwise
/// about its center (never a sensor), filled in `color`.
fn shape_of(shapes: &mut Vec<Shape>, rect: Rect, kind: TrackKind, heading: Option<f32>, color: Color32, hair: f32) {
    let scale = rect.width() / 48.0;
    if kind == TrackKind::Sensor {
        let center = rect.center();
        shapes.push(Shape::circle_stroke(
            center,
            14.0 * scale,
            Stroke::new(5.0 * scale, color),
        ));
        shapes.push(Shape::circle_filled(center, 4.5 * scale, color));
        return;
    }
    let points = turned_outline(rect, kind, heading);
    fill_polygon(shapes, &points, color, hair);
}

/// Fill a simple polygon, convex or not: its triangles by ear clipping, its edge a hairline in the
/// same color so egui's feathering smooths it as it does a convex shape's.
fn fill_polygon(shapes: &mut Vec<Shape>, points: &[Pos2], color: Color32, hair: f32) {
    let mut mesh = Mesh::default();
    for p in points {
        mesh.colored_vertex(*p, color);
    }
    for [a, b, c] in triangulate(points) {
        mesh.add_triangle(a, b, c);
    }
    shapes.push(Shape::mesh(mesh));
    shapes.push(Shape::closed_line(points.to_vec(), Stroke::new(hair, color)));
}

/// A simple polygon's triangles by ear clipping, as indices into `points`.
fn triangulate(points: &[Pos2]) -> Vec<[u32; 3]> {
    let n = points.len();
    if n < 3 {
        return Vec::new();
    }
    let area: f32 = (0..n)
        .map(|i| {
            let (p, q) = (points[i], points[(i + 1) % n]);
            p.x * q.y - q.x * p.y
        })
        .sum();
    let sign = area.signum();
    let cross = |a: Pos2, b: Pos2, c: Pos2| (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
    let inside = |p: Pos2, a: Pos2, b: Pos2, c: Pos2| {
        let (d1, d2, d3) = (cross(a, b, p) * sign, cross(b, c, p) * sign, cross(c, a, p) * sign);
        d1 >= 0.0 && d2 >= 0.0 && d3 >= 0.0
    };
    let mut left: Vec<usize> = (0..n).collect();
    let mut triangles = Vec::with_capacity(n - 2);
    let mut guard = 0;
    while left.len() > 3 && guard < n * n {
        guard += 1;
        let m = left.len();
        let ear = (0..m).find(|&i| {
            let (a, b, c) = (left[(i + m - 1) % m], left[i], left[(i + 1) % m]);
            let (pa, pb, pc) = (points[a], points[b], points[c]);
            cross(pa, pb, pc) * sign > 0.0
                && !left
                    .iter()
                    .filter(|&&j| j != a && j != b && j != c)
                    .any(|&j| inside(points[j], pa, pb, pc))
        });
        let Some(i) = ear else { break };
        let (a, b, c) = (left[(i + m - 1) % m], left[i], left[(i + 1) % m]);
        triangles.push([a as u32, b as u32, c as u32]);
        left.remove(i);
    }
    if left.len() == 3 {
        triangles.push([left[0] as u32, left[1] as u32, left[2] as u32]);
    }
    triangles
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_outline_is_cut_into_its_triangles() {
        for kind in TrackKind::ALL {
            let points: Vec<Pos2> = kind.outline().iter().map(|&[x, y]| pos2(x, y)).collect();
            if points.is_empty() {
                continue;
            }
            assert_eq!(triangulate(&points).len(), points.len() - 2, "{kind:?}");
        }
    }
}
