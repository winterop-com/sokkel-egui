//! Areas on a map, after sokkel-ui-maps' `ZoneLayer` and sokkel-design's `zone-layer`.

use egui::epaint::Mesh;
use egui::{Color32, Pos2, Rect, Shape, Stroke, pos2};

use crate::hatch_lines;
use crate::layer::{LabelRank, LayerFrame, MapLayer};
use crate::tone::{MapTone, ToneColors};
use crate::track::{label_chip, small_galley};

/// How a zone's inside is drawn: a light wash of its tone, diagonal lines in it, or nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ZoneFill {
    #[default]
    Solid,
    Hatched,
    None,
}

/// How a zone's edge is drawn: a line, or a dashed line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ZoneEdge {
    #[default]
    Solid,
    Dashed,
}

/// One area on the map, as the web's `Zone`: a restricted water, a patrol box, an exercise area.
#[derive(Clone, Debug, PartialEq)]
pub struct Zone {
    /// Unique among the layer's zones; what the map's selection names.
    pub id: String,
    /// Its polygons, each its outline first and then its holes, as latitude and longitude, as a
    /// [`Marker`](crate::Marker)'s position.
    pub polygons: Vec<Vec<Vec<(f64, f64)>>>,
    pub tone: MapTone,
    /// How its inside and its edge are drawn, in place of the layer's.
    pub fill: Option<ZoneFill>,
    pub edge: Option<ZoneEdge>,
    /// Written at its middle.
    pub label: Option<String>,
}

impl Zone {
    /// A zone inside one outline of positions (latitude, longitude), closed or not.
    pub fn new(id: impl Into<String>, outline: impl IntoIterator<Item = (f64, f64)>) -> Self {
        Self::polygons(id, vec![vec![outline.into_iter().collect()]])
    }

    /// A zone of polygons, each its outline and then its holes, as a GeoJSON multipolygon.
    pub fn polygons(id: impl Into<String>, polygons: Vec<Vec<Vec<(f64, f64)>>>) -> Self {
        Self {
            id: id.into(),
            polygons,
            tone: MapTone::Plain,
            fill: None,
            edge: None,
            label: None,
        }
    }

    /// A zone from a GeoJSON polygon or multipolygon geometry (its positions longitude first, as
    /// GeoJSON writes them); none for any other.
    pub fn from_geojson(id: impl Into<String>, geometry: &serde_json::Value) -> Option<Self> {
        let ring = |value: &serde_json::Value| -> Option<Vec<(f64, f64)>> {
            value
                .as_array()?
                .iter()
                .map(|p| Some((p.get(1)?.as_f64()?, p.get(0)?.as_f64()?)))
                .collect()
        };
        let polygon = |value: &serde_json::Value| -> Option<Vec<Vec<(f64, f64)>>> {
            value.as_array()?.iter().map(ring).collect()
        };
        let coordinates = &geometry["coordinates"];
        let polygons = match geometry["type"].as_str()? {
            "Polygon" => vec![polygon(coordinates)?],
            "MultiPolygon" => coordinates.as_array()?.iter().map(polygon).collect::<Option<_>>()?,
            _ => return None,
        };
        Some(Self::polygons(id, polygons))
    }

    pub fn tone(mut self, tone: MapTone) -> Self {
        self.tone = tone;
        self
    }

    pub fn fill(mut self, fill: ZoneFill) -> Self {
        self.fill = Some(fill);
        self
    }

    pub fn edge(mut self, edge: ZoneEdge) -> Self {
        self.edge = Some(edge);
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Its polygons as it can draw them: each ring of at least three positions it can read, open,
    /// a polygon whose outline cannot be read left out.
    fn readable(&self) -> Vec<Vec<Vec<(f64, f64)>>> {
        let ring = |ring: &Vec<(f64, f64)>| -> Option<Vec<(f64, f64)>> {
            let mut read: Vec<(f64, f64)> = ring
                .iter()
                .copied()
                .filter(|(lat, lon)| lon.is_finite() && lat.is_finite() && lat.abs() <= 90.0)
                .collect();
            if read.len() > 1 && read.first() == read.last() {
                read.pop();
            }
            (read.len() >= 3).then_some(read)
        };
        self.polygons
            .iter()
            .filter_map(|rings| rings.iter().map(ring).collect::<Option<Vec<_>>>())
            .filter(|rings| !rings.is_empty())
            .collect()
    }

    /// Where its label stands: the middle of its outline's area, or of its largest part's.
    pub fn center(&self) -> Option<(f64, f64)> {
        self.readable()
            .iter()
            .map(|rings| centroid(&rings[0]))
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, center)| center)
    }
}

/// A ring's area in square degrees and its centroid, by the shoelace formula; the mean of its
/// positions when it has no area.
fn centroid(ring: &[(f64, f64)]) -> (f64, (f64, f64)) {
    let n = ring.len();
    let (mut twice, mut x, mut y) = (0.0, 0.0, 0.0);
    for i in 0..n {
        let ((x0, y0), (x1, y1)) = (ring[i], ring[(i + 1) % n]);
        let cross = x0 * y1 - x1 * y0;
        twice += cross;
        x += (x0 + x1) * cross;
        y += (y0 + y1) * cross;
    }
    if twice.abs() < 1e-12 {
        let (sx, sy) = ring
            .iter()
            .fold((0.0, 0.0), |(sx, sy), (lon, lat)| (sx + lon, sy + lat));
        return (0.0, (sx / n as f64, sy / n as f64));
    }
    ((twice / 2.0).abs(), (x / (3.0 * twice), y / (3.0 * twice)))
}

/// Areas on the map, as sokkel-ui-maps' `ZoneLayer`: each in its tone (a track affiliation's
/// color, or plain), its inside a light wash of the tone, diagonal lines in it or nothing, inside a
/// solid or a dashed edge, and its label written at its middle unless it would cover another
/// zone's (the selected zone's is placed first, and always). The zone under the pointer deepens;
/// the selected one (the map's `selected`, picked by a press) is edged in the selection color over
/// a halo in the card. With `glow`, a soft line in each zone's tone stands just outside its edge.
///
/// Hand it to [`MapView::show_with`](crate::MapView::show_with) before the layers drawn over it;
/// a press inside a zone makes it the map's selection.
#[derive(Clone, Debug)]
pub struct ZoneLayer {
    /// How each zone's inside and edge are drawn unless the zone says.
    pub fill: ZoneFill,
    pub edge: ZoneEdge,
    pub labels: bool,
    /// Colors for the tones in place of their tokens.
    pub colors: ToneColors,
    /// How opaque the whole layer is, from 0 to 1.
    pub opacity: f32,
    pub visible: bool,
    pub interactive: bool,
    pub glow: bool,
    /// The zones it draws.
    pub zones: Vec<Zone>,
    /// The labels to write over the markers, and where each zone's card stands, on the last frame.
    over: Vec<Shape>,
    places: Vec<(String, Pos2)>,
}

impl Default for ZoneLayer {
    fn default() -> Self {
        Self::new()
    }
}

/// How much of its tone a solid zone's inside carries at rest, under the pointer and selected; and
/// a hatched one's lines.
const SOLID: [f32; 3] = [0.18, 0.24, 0.3];
const HATCHED: [f32; 3] = [0.7, 0.95, 1.0];

impl ZoneLayer {
    pub fn new() -> Self {
        Self {
            fill: ZoneFill::Solid,
            edge: ZoneEdge::Solid,
            labels: true,
            colors: ToneColors::default(),
            opacity: 1.0,
            visible: true,
            interactive: true,
            glow: false,
            zones: Vec::new(),
            over: Vec::new(),
            places: Vec::new(),
        }
    }

    pub fn fill(mut self, fill: ZoneFill) -> Self {
        self.fill = fill;
        self
    }

    pub fn edge(mut self, edge: ZoneEdge) -> Self {
        self.edge = edge;
        self
    }

    pub fn labels(mut self, labels: bool) -> Self {
        self.labels = labels;
        self
    }

    pub fn color(mut self, tone: MapTone, color: Color32) -> Self {
        self.colors = self.colors.with(tone, color);
        self
    }

    pub fn zones(mut self, zones: impl Into<Vec<Zone>>) -> Self {
        self.zones = zones.into();
        self
    }

    pub fn opacity(mut self, opacity: f32) -> Self {
        self.opacity = opacity.clamp(0.0, 1.0);
        self
    }

    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    pub fn interactive(mut self, interactive: bool) -> Self {
        self.interactive = interactive;
        self
    }

    pub fn glow(mut self, glow: bool) -> Self {
        self.glow = glow;
        self
    }

    /// Everything under the map's routes and markers; the zone under the pointer.
    fn draw(&mut self, frame: &LayerFrame<'_>) -> Option<String> {
        self.over.clear();
        self.places.clear();
        if !self.visible {
            return None;
        }
        let ctx = frame.ui.ctx().clone();
        let t = frame.tokens;
        let zones = &self.zones;
        let room = frame.rect();
        let selected = frame.selected.map(str::to_owned);
        let at = |position: (f64, f64)| frame.at(position);

        // each zone's rings on the screen, the first of each polygon its outline
        let drawn: Vec<(&Zone, Vec<Vec<Vec<Pos2>>>)> = zones
            .iter()
            .map(|zone| {
                let polygons = zone
                    .readable()
                    .into_iter()
                    .map(|rings| {
                        rings
                            .into_iter()
                            .map(|ring| ring.into_iter().map(at).collect())
                            .collect()
                    })
                    .collect();
                (zone, polygons)
            })
            .filter(|(_, polygons): &(_, Vec<Vec<Vec<Pos2>>>)| !polygons.is_empty())
            .collect();

        // the zone under the pointer: the last drawn that holds it or whose edge it is on
        let hovered = if self.interactive {
            frame
                .pointer
                .filter(|p| room.contains(*p))
                .and_then(|pos| {
                    drawn.iter().rev().find(|(_, polygons)| {
                        polygons
                            .iter()
                            .any(|rings| holds(rings, pos) || near_edge(rings, pos, 2.0))
                    })
                })
                .map(|(zone, _)| zone.id.clone())
        } else {
            None
        };
        let state = |zone: &Zone| -> usize {
            if selected.as_deref() == Some(zone.id.as_str()) {
                2
            } else if hovered.as_deref() == Some(zone.id.as_str()) {
                1
            } else {
                0
            }
        };
        let opacity = self.opacity;
        let mut shapes: Vec<Shape> = Vec::new();
        // the insides: a wash, then the hatching
        for (zone, polygons) in &drawn {
            let tone = self.colors.color(t, zone.tone);
            let fill = zone.fill.unwrap_or(self.fill);
            for rings in polygons {
                match fill {
                    ZoneFill::Solid => {
                        shapes.push(scan_fill(
                            rings,
                            tone.gamma_multiply(SOLID[state(zone)] * opacity),
                            room,
                        ));
                    }
                    ZoneFill::Hatched => {
                        let stroke = Stroke::new(1.0, tone.gamma_multiply(HATCHED[state(zone)] * opacity));
                        for line in hatch_lines(rings, 6.0) {
                            shapes.push(Shape::line_segment(line, stroke));
                        }
                    }
                    ZoneFill::None => {}
                }
            }
        }
        // the glow, just outside each edge
        if self.glow {
            for (zone, polygons) in &drawn {
                let tone = self.colors.color(t, zone.tone);
                for rings in polygons {
                    for (i, ring) in rings.iter().enumerate() {
                        // outward from the zone: away from its outline, into its holes
                        let outside = outset(ring, 5.0, i == 0);
                        // a line 10 wide blurred over 8, as maplibre's: lines from 18 wide down
                        // to 2, faint each, so it is strongest along its middle
                        for step in 0..9 {
                            let width = 18.0 - 2.0 * step as f32;
                            shapes.push(Shape::closed_line(
                                outside.clone(),
                                Stroke::new(width, tone.gamma_multiply(0.55 * 0.12 * opacity)),
                            ));
                        }
                    }
                }
            }
        }
        // the edges, the selected zone's over a halo in the card
        let selection = t.color("map-selection");
        for (zone, polygons) in &drawn {
            let state = state(zone);
            let color = if state == 2 {
                selection
            } else {
                self.colors.color(t, zone.tone)
            }
            .gamma_multiply(opacity);
            let width = [1.5, 2.0, 2.5][state];
            let dashed = zone.edge.unwrap_or(self.edge) == ZoneEdge::Dashed;
            for ring in polygons.iter().flatten() {
                if state == 2 {
                    shapes.push(Shape::closed_line(
                        ring.clone(),
                        Stroke::new(5.0, t.color("card").gamma_multiply(opacity)),
                    ));
                }
                if dashed {
                    // maplibre's dash, 3 line widths on 2
                    let mut path = ring.clone();
                    path.push(ring[0]);
                    shapes.extend(Shape::dashed_line(
                        &path,
                        Stroke::new(width, color),
                        3.0 * width,
                        2.0 * width,
                    ));
                } else {
                    shapes.push(Shape::closed_line(ring.clone(), Stroke::new(width, color)));
                }
            }
        }
        // the labels at the zones' middles, the selected one's first, each where it is clear
        if self.labels {
            let mut named: Vec<(&Zone, Pos2)> = drawn
                .iter()
                .filter(|(zone, _)| zone.label.as_deref().is_some_and(|l| !l.is_empty()))
                .filter_map(|(zone, _)| Some((*zone, at(zone.center()?))))
                .collect();
            named.sort_by_key(|(zone, _)| selected.as_deref() != Some(zone.id.as_str()));
            // clear of the tracks' names, as the web's label registry ranks them
            let others = frame.labels.taken_before(LabelRank::Zone);
            let mut taken: Vec<Rect> = Vec::new();
            for (zone, point) in named {
                let chosen = selected.as_deref() == Some(zone.id.as_str());
                let text = zone.label.as_deref().unwrap_or_default();
                let galley = small_galley(&ctx, t, text, true, t.color("foreground"), false);
                let size = galley.size() + egui::vec2(8.0, 0.0);
                let chip = Rect::from_center_size(point, egui::vec2(size.x, size.y.max(16.0)));
                if !chosen && taken.iter().chain(&others).any(|other| other.intersects(chip)) {
                    continue;
                }
                taken.push(chip);
                self.over.extend(label_chip(t, galley, point, true, chosen));
            }
            frame.labels.take(LabelRank::Zone, taken);
        }
        // where each zone's card stands, so the map keeps its selection and a popup finds it
        self.places = drawn
            .iter()
            .map(|(zone, polygons)| (zone.id.clone(), zone.center().map_or(polygons[0][0][0], at)))
            .collect();
        frame.painter.extend(shapes);
        hovered
    }
}

impl MapLayer for ZoneLayer {
    fn paint(&mut self, frame: &LayerFrame<'_>) -> Option<String> {
        self.draw(frame)
    }

    fn paint_over(&mut self, frame: &LayerFrame<'_>) {
        frame.painter.extend(std::mem::take(&mut self.over));
    }

    fn holds(&self, id: &str) -> bool {
        self.zones.iter().any(|zone| zone.id == id)
    }

    fn places(&self) -> Vec<(String, Pos2)> {
        self.places.clone()
    }
}

/// Whether `rings` hold `point`, even-odd, so a hole does not.
fn holds(rings: &[Vec<Pos2>], point: Pos2) -> bool {
    let mut inside = false;
    for ring in rings {
        let n = ring.len();
        for i in 0..n {
            let (a, b) = (ring[i], ring[(i + 1) % n]);
            if (a.y > point.y) != (b.y > point.y) && point.x < (b.x - a.x) * (point.y - a.y) / (b.y - a.y) + a.x {
                inside = !inside;
            }
        }
    }
    inside
}

/// Whether `point` is within `reach` of any of the rings' edges.
fn near_edge(rings: &[Vec<Pos2>], point: Pos2, reach: f32) -> bool {
    rings.iter().any(|ring| {
        (0..ring.len()).any(|i| {
            let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
            let along = b - a;
            let share = ((point - a).dot(along) / along.length_sq().max(1e-6)).clamp(0.0, 1.0);
            (a + along * share).distance(point) <= reach
        })
    })
}

/// The inside of `rings`, even-odd, as one mesh of rows a point tall, within `clip`: a wash with
/// no seams between its rows, holes and all.
fn scan_fill(rings: &[Vec<Pos2>], color: Color32, clip: Rect) -> Shape {
    let mut mesh = Mesh::default();
    let points = rings.iter().flatten();
    let (top, bottom) = points.fold((f32::INFINITY, f32::NEG_INFINITY), |(top, bottom), p| {
        (top.min(p.y), bottom.max(p.y))
    });
    let (top, bottom) = (top.max(clip.top()).floor(), bottom.min(clip.bottom()).ceil());
    let mut y = top;
    while y < bottom {
        let middle = y + 0.5;
        let mut crossings: Vec<f32> = Vec::new();
        for ring in rings {
            let n = ring.len();
            for i in 0..n {
                let (a, b) = (ring[i], ring[(i + 1) % n]);
                if (a.y > middle) != (b.y > middle) {
                    crossings.push(a.x + (middle - a.y) / (b.y - a.y) * (b.x - a.x));
                }
            }
        }
        crossings.sort_by(f32::total_cmp);
        for [from, to] in crossings.as_chunks::<2>().0 {
            let (from, to) = (from.max(clip.left()), to.min(clip.right()));
            if to > from {
                mesh.add_colored_rect(Rect::from_min_max(pos2(from, y), pos2(to, y + 1.0)), color);
            }
        }
        y += 1.0;
    }
    Shape::mesh(mesh)
}

/// A ring moved `by` points off itself: outward when `grow`, inward otherwise, each corner along
/// the mean of its two edges' normals.
fn outset(ring: &[Pos2], by: f32, grow: bool) -> Vec<Pos2> {
    let n = ring.len();
    // on the screen, y down: a ring whose shoelace sum is positive runs clockwise
    let twice: f32 = (0..n)
        .map(|i| {
            let (a, b) = (ring[i], ring[(i + 1) % n]);
            a.x * b.y - b.x * a.y
        })
        .sum();
    let clockwise = twice > 0.0;
    // the left normal of an edge points out of a clockwise ring on the screen
    let sign = if clockwise == grow { 1.0 } else { -1.0 };
    let normal = |a: Pos2, b: Pos2| {
        let d = (b - a).normalized();
        egui::vec2(d.y, -d.x) * sign
    };
    (0..n)
        .map(|i| {
            let (before, here, after) = (ring[(i + n - 1) % n], ring[i], ring[(i + 1) % n]);
            let mean = (normal(before, here) + normal(here, after)).normalized();
            here + mean * by
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_label_stands_at_the_largest_parts_middle() {
        let zone = Zone::polygons(
            "z",
            vec![
                vec![vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]],
                vec![vec![
                    (10.0, 10.0),
                    (14.0, 10.0),
                    (14.0, 14.0),
                    (10.0, 14.0),
                    (10.0, 10.0),
                ]],
            ],
        );
        let (lon, lat) = zone.center().expect("a middle");
        assert!((lon - 12.0).abs() < 1e-9 && (lat - 12.0).abs() < 1e-9);
    }

    #[test]
    fn a_ring_it_cannot_read_leaves_its_polygon_out() {
        let zone = Zone::polygons(
            "z",
            vec![
                vec![vec![(0.0, 0.0), (1.0, 0.0)]],
                vec![vec![(0.0, 0.0), (1.0, 0.0), (1.0, f64::NAN), (1.0, 1.0)]],
            ],
        );
        assert_eq!(zone.readable().len(), 1);
    }

    #[test]
    fn a_hole_is_not_held() {
        let outer = vec![pos2(0.0, 0.0), pos2(10.0, 0.0), pos2(10.0, 10.0), pos2(0.0, 10.0)];
        let hole = vec![pos2(3.0, 3.0), pos2(7.0, 3.0), pos2(7.0, 7.0), pos2(3.0, 7.0)];
        let rings = vec![outer, hole];
        assert!(holds(&rings, pos2(1.0, 1.0)));
        assert!(!holds(&rings, pos2(5.0, 5.0)));
        assert!(near_edge(&rings, pos2(5.0, 2.0), 1.5));
    }

    #[test]
    fn the_glow_stands_outside_the_edge() {
        let square = vec![pos2(0.0, 0.0), pos2(10.0, 0.0), pos2(10.0, 10.0), pos2(0.0, 10.0)];
        let out = outset(&square, 1.0, true);
        assert!(out[0].x < 0.0 && out[0].y < 0.0);
        let backwards: Vec<Pos2> = square.iter().rev().copied().collect();
        let out = outset(&backwards, 1.0, true);
        assert!(out.iter().all(|p| p.x < 0.0 || p.x > 10.0 || p.y < 0.0 || p.y > 10.0));
        let inside = outset(&square, 1.0, false);
        assert!(inside[0].x > 0.0 && inside[0].y > 0.0);
    }

    #[test]
    fn a_geojson_polygon_with_a_hole_is_read() {
        let geometry = serde_json::json!({
            "type": "Polygon",
            "coordinates": [[[0, 0], [4, 0], [4, 4], [0, 4], [0, 0]], [[1, 1], [2, 1], [2, 2], [1, 1]]]
        });
        let zone = Zone::from_geojson("z", &geometry).expect("a zone");
        assert_eq!(zone.readable()[0].len(), 2);
        assert!(Zone::from_geojson("p", &serde_json::json!({"type": "Point", "coordinates": [0, 0]})).is_none());
    }
}
