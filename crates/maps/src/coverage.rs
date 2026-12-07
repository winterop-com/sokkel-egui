//! What sensors cover, after sokkel-ui-maps' `CoverageLayer`: cones fading out with distance,
//! range rings written with their distances, and a radar's beam turning round each cone.

use egui::{Color32, CornerRadius, Mesh, Pos2, Rect, Shape, Stroke, pos2, vec2};
use sokkel_egui::{Tokens, tabular_job};

use crate::geodesy::{DistanceUnit, arc, destination, ring_distance};
use crate::layer::{LayerFrame, MapLayer, id_phase};
use crate::tone::{MapTone, ToneColors};

/// What a sensor covers: a wedge from where it stands, turned to its bearing, as wide as its width
/// and as long as its range.
#[derive(Clone, Debug, PartialEq)]
pub struct SensorCone {
    /// Unique among the layer's cones; where its beam starts in the turn is drawn from it.
    pub id: String,
    pub lat: f64,
    pub lon: f64,
    /// How far it reaches, in meters.
    pub range: f64,
    /// Which way the wedge's middle points, in degrees clockwise from north.
    pub bearing: f64,
    /// How wide the wedge opens, in degrees; 360 is the whole circle.
    pub width: f64,
    pub tone: MapTone,
}

impl SensorCone {
    /// A whole disc `range` meters round a sensor at `lat`, `lon`, plain.
    pub fn new(id: impl Into<String>, lat: f64, lon: f64, range: f64) -> Self {
        Self {
            id: id.into(),
            lat,
            lon,
            range,
            bearing: 0.0,
            width: 360.0,
            tone: MapTone::Plain,
        }
    }

    /// A wedge `width` degrees wide, its middle on `bearing`.
    pub fn wedge(mut self, bearing: f64, width: f64) -> Self {
        self.bearing = bearing;
        self.width = width;
        self
    }

    pub fn tone(mut self, tone: MapTone) -> Self {
        self.tone = tone;
        self
    }

    fn width(&self) -> f64 {
        self.width.clamp(0.0, 360.0)
    }

    fn readable(&self) -> bool {
        readable(self.lat, self.lon) && self.range > 0.0
    }
}

/// Circles at given distances round a position, each written with its distance.
#[derive(Clone, Debug, PartialEq)]
pub struct RangeRings {
    pub id: String,
    pub lat: f64,
    pub lon: f64,
    /// The distances, in meters.
    pub distances: Vec<f64>,
    pub tone: MapTone,
    /// The bearing each ring's distance is written at, in degrees clockwise from north.
    pub label_bearing: f64,
}

impl RangeRings {
    /// Rings at `distances` meters round `lat`, `lon`, plain, written at north.
    pub fn new(id: impl Into<String>, lat: f64, lon: f64, distances: impl IntoIterator<Item = f64>) -> Self {
        Self {
            id: id.into(),
            lat,
            lon,
            distances: distances.into_iter().collect(),
            tone: MapTone::Plain,
            label_bearing: 0.0,
        }
    }

    pub fn tone(mut self, tone: MapTone) -> Self {
        self.tone = tone;
        self
    }

    /// Each ring's distance written where this bearing meets it.
    pub fn label_bearing(mut self, bearing: f64) -> Self {
        self.label_bearing = bearing;
        self
    }
}

fn readable(lat: f64, lon: f64) -> bool {
    lat.is_finite() && lon.is_finite() && lat.abs() <= 90.0
}

/// A radar's beam turning round each cone: how long a turn takes, and how far behind it its glow
/// fades.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CoverageSweep {
    /// How long one turn takes, in milliseconds.
    pub period: f64,
    /// How wide the fading glow behind the beam's edge is, in degrees.
    pub trail: f64,
}

impl Default for CoverageSweep {
    /// A turn every four seconds, its glow a quarter turn behind.
    fn default() -> Self {
        Self {
            period: 4000.0,
            trail: 90.0,
        }
    }
}

/// How much of its tone a cone's nearest band carries.
pub const CONE_FILL: f32 = 0.28;
/// How fast a cone fades: each band's share of [`CONE_FILL`] is its nearness raised to this.
pub const CONE_FADE: f32 = 1.6;
/// How many degrees the sweep's bright leading edge spans.
pub const SWEEP_EDGE: f64 = 1.2;
/// Where the beam holds when motion is reduced, as a share of its turn.
const STILL_PHASE: f64 = 0.3;
/// How many degrees each step of a swept fan turns, and how many rings it is cut into.
const SWEEP_STEP: f64 = 2.0;
const SWEEP_RINGS: usize = 6;
/// How many positions an arc of a cone is drawn with per degree, the fewest, and a whole circle's.
const PER_DEGREE: f64 = 1.0 / 4.0;
const FEWEST: usize = 4;
const CIRCLE: usize = 72;

/// What sensors cover, under the tracks: each cone a wedge from where its sensor stands, turned to
/// its bearing and opened to its width (360 a whole disc), in its tone, fading out with distance
/// over `bands` bands to its range, inside a faint edge; and range rings, dashed circles at given
/// distances round a position, each written with its distance. With `sweep`, a radar's beam turns
/// round each cone, a bright edge with a glow fading behind it, held three tenths of the way round
/// where motion is reduced. It answers no pointer. Give it to [`MapView::show_with`](crate::MapView::show_with).
#[derive(Clone, Debug)]
pub struct CoverageLayer {
    pub cones: Vec<SensorCone>,
    pub rings: Vec<RangeRings>,
    /// How many bands a cone fades out over.
    pub bands: usize,
    /// The unit the rings' distances are written in; meters below a kilometer.
    pub unit: DistanceUnit,
    /// Writes each ring's distance on it.
    pub labels: bool,
    pub colors: ToneColors,
    /// How opaque the whole layer is, from 0 to 1.
    pub opacity: f32,
    pub visible: bool,
    pub sweep: Option<CoverageSweep>,
}

impl Default for CoverageLayer {
    fn default() -> Self {
        Self {
            cones: Vec::new(),
            rings: Vec::new(),
            bands: 6,
            unit: DistanceUnit::Km,
            labels: true,
            colors: ToneColors::default(),
            opacity: 1.0,
            visible: true,
            sweep: None,
        }
    }
}

impl CoverageLayer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn cones(mut self, cones: impl IntoIterator<Item = SensorCone>) -> Self {
        self.cones = cones.into_iter().collect();
        self
    }

    pub fn rings(mut self, rings: impl IntoIterator<Item = RangeRings>) -> Self {
        self.rings = rings.into_iter().collect();
        self
    }

    pub fn bands(mut self, bands: usize) -> Self {
        self.bands = bands;
        self
    }

    pub fn unit(mut self, unit: DistanceUnit) -> Self {
        self.unit = unit;
        self
    }

    pub fn labels(mut self, labels: bool) -> Self {
        self.labels = labels;
        self
    }

    /// `tone` drawn in `color` in place of its token.
    pub fn color(mut self, tone: MapTone, color: Color32) -> Self {
        self.colors = self.colors.with(tone, color);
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

    /// A radar's beam turning round each cone.
    pub fn sweep(mut self, sweep: CoverageSweep) -> Self {
        self.sweep = Some(sweep);
        self
    }

    /// Each ring's distance as written, and where on the earth it is written, `(lat, lon)`.
    pub fn ring_labels(&self) -> Vec<(String, (f64, f64))> {
        self.rings
            .iter()
            .filter(|rings| readable(rings.lat, rings.lon))
            .flat_map(|rings| {
                rings.distances.iter().filter(|m| **m > 0.0).map(|meters| {
                    (
                        ring_distance(*meters, self.unit),
                        destination((rings.lat, rings.lon), rings.label_bearing, *meters),
                    )
                })
            })
            .collect()
    }

    fn tone_color(&self, t: &Tokens, tone: MapTone) -> Color32 {
        self.colors.color(t, tone)
    }

    /// A cone's bands, from the sensor out, each a ring of triangles in its share of the fill.
    fn paint_cone(&self, frame: &LayerFrame<'_>, cone: &SensorCone, mesh: &mut Mesh) {
        let color = self.tone_color(frame.tokens, cone.tone);
        let center = (cone.lat, cone.lon);
        let width = cone.width();
        if width <= 0.0 {
            return;
        }
        let (from, to, steps) = if width >= 360.0 {
            (0.0, 360.0, CIRCLE)
        } else {
            (
                cone.bearing - width / 2.0,
                cone.bearing + width / 2.0,
                FEWEST.max((width * PER_DEGREE).ceil() as usize),
            )
        };
        let count = self.bands.max(1);
        let middle = frame.at(center);
        let ring = |meters: f64| -> Vec<Pos2> {
            arc(center, meters, from, to, steps)
                .into_iter()
                .map(|at| frame.at(at))
                .collect()
        };
        let mut inner: Option<Vec<Pos2>> = None;
        for band in 0..count {
            let outer = ring(cone.range * (band + 1) as f64 / count as f64);
            let fade = 1.0 - band as f32 / count as f32;
            let fill = color.gamma_multiply(CONE_FILL * fade.powf(CONE_FADE) * self.opacity);
            match &inner {
                None => {
                    let first = mesh.vertices.len() as u32;
                    mesh.colored_vertex(middle, fill);
                    for at in &outer {
                        mesh.colored_vertex(*at, fill);
                    }
                    for index in 0..steps as u32 {
                        mesh.add_triangle(first, first + 1 + index, first + 2 + index);
                    }
                }
                Some(inside) => strip(mesh, inside, &outer, fill),
            }
            inner = Some(outer);
        }
    }

    /// A cone's edge: round the wedge from the sensor and back, or round the disc.
    fn cone_edge(&self, frame: &LayerFrame<'_>, cone: &SensorCone) -> Option<Shape> {
        let width = cone.width();
        if width <= 0.0 {
            return None;
        }
        let center = (cone.lat, cone.lon);
        let stroke = Stroke::new(
            1.0,
            self.tone_color(frame.tokens, cone.tone)
                .gamma_multiply(0.55 * self.opacity),
        );
        if width >= 360.0 {
            let points = arc(center, cone.range, 0.0, 360.0, CIRCLE)
                .into_iter()
                .take(CIRCLE)
                .map(|at| frame.at(at))
                .collect();
            return Some(Shape::closed_line(points, stroke));
        }
        let steps = FEWEST.max((width * PER_DEGREE).ceil() as usize);
        let mut points = vec![frame.at(center)];
        points.extend(
            arc(
                center,
                cone.range,
                cone.bearing - width / 2.0,
                cone.bearing + width / 2.0,
                steps,
            )
            .into_iter()
            .map(|at| frame.at(at)),
        );
        Some(Shape::closed_line(points, stroke))
    }

    /// The beam over a cone: a fan lit by how little it trails the beam, brightest on the leading
    /// edge and fading over the trail, and dimmer toward the range.
    fn paint_sweep(
        &self,
        frame: &LayerFrame<'_>,
        cone: &SensorCone,
        sweep: CoverageSweep,
        phase: f64,
        mesh: &mut Mesh,
    ) {
        let width = cone.width();
        if width <= 0.0 {
            return;
        }
        let disc = width >= 360.0;
        let from = if disc { 0.0 } else { cone.bearing - width / 2.0 };
        let trail = sweep.trail.max(1.0);
        let cycle = if disc { 360.0 } else { width + trail };
        let reached = (phase + id_phase(&cone.id)).fract() * cycle;
        let center = (cone.lat, cone.lon);
        let color = self.tone_color(frame.tokens, cone.tone);
        let dark = if frame.tokens.dark { 1.0 } else { 0.0 };
        // how lit an angle `behind` the beam is, and its color
        let lit = |behind: f64, share: f64| -> Color32 {
            let glow = (1.0 - behind / trail).clamp(0.0, 1.0).powf(1.6);
            let edge = (1.0 - behind / SWEEP_EDGE).clamp(0.0, 1.0);
            let alpha = ((0.6 * glow + 0.7 * edge) * (1.0 - 0.45 * share) * f64::from(self.opacity)).min(1.0);
            let ink = mix_white(color, (0.5 * edge * dark) as f32);
            ink.gamma_multiply(alpha as f32)
        };
        // the angles lit: from the beam back over the trail, within the cone; the leading edge's
        // own angle too, so it stays sharp
        let lead = reached.min(if disc { f64::INFINITY } else { width });
        let back = (reached - trail).max(if disc { f64::NEG_INFINITY } else { 0.0 });
        if lead <= back {
            return;
        }
        let mut angles = vec![lead];
        let edge = reached - SWEEP_EDGE;
        if edge < lead && edge > back {
            angles.push(edge);
        }
        let mut angle = (reached / SWEEP_STEP).floor() * SWEEP_STEP;
        if angle >= edge {
            angle -= SWEEP_STEP;
        }
        while angle > back {
            if angle < lead {
                angles.push(angle);
            }
            angle -= SWEEP_STEP;
        }
        angles.push(back);
        let middle = frame.at(center);
        let first = mesh.vertices.len() as u32;
        for at in &angles {
            let behind = reached - at;
            mesh.colored_vertex(middle, lit(behind, 0.0));
            for ring in 1..=SWEEP_RINGS {
                let share = ring as f64 / SWEEP_RINGS as f64;
                let point = destination(center, from + at, cone.range * share);
                mesh.colored_vertex(frame.at_near(point, cone.lon), lit(behind, share));
            }
        }
        let row = (SWEEP_RINGS + 1) as u32;
        for step in 0..angles.len().saturating_sub(1) as u32 {
            for ring in 0..SWEEP_RINGS as u32 {
                let (a, b) = (first + step * row + ring, first + (step + 1) * row + ring);
                mesh.add_triangle(a, b, b + 1);
                mesh.add_triangle(a, b + 1, a + 1);
            }
        }
    }
}

/// A color moved toward white by `share`.
pub(crate) fn mix_white(color: Color32, share: f32) -> Color32 {
    let to = |c: u8| (f32::from(c) + (255.0 - f32::from(c)) * share).round() as u8;
    Color32::from_rgba_premultiplied(to(color.r()), to(color.g()), to(color.b()), color.a())
}

/// Triangles between two arcs of as many points, in one color.
fn strip(mesh: &mut Mesh, inner: &[Pos2], outer: &[Pos2], fill: Color32) {
    let first = mesh.vertices.len() as u32;
    for (a, b) in inner.iter().zip(outer) {
        mesh.colored_vertex(*a, fill);
        mesh.colored_vertex(*b, fill);
    }
    for index in 0..inner.len().min(outer.len()).saturating_sub(1) as u32 {
        let (i, o) = (first + index * 2, first + index * 2 + 1);
        mesh.add_triangle(i, o, o + 2);
        mesh.add_triangle(i, o + 2, i + 2);
    }
}

impl MapLayer for CoverageLayer {
    fn paint(&mut self, frame: &LayerFrame<'_>) -> Option<String> {
        if !self.visible {
            return None;
        }
        let t = frame.tokens;
        let mut mesh = Mesh::default();
        for cone in self.cones.iter().filter(|cone| cone.readable()) {
            self.paint_cone(frame, cone, &mut mesh);
        }
        frame.painter.add(Shape::mesh(mesh));
        for cone in self.cones.iter().filter(|cone| cone.readable()) {
            if let Some(edge) = self.cone_edge(frame, cone) {
                frame.painter.add(edge);
            }
        }
        for rings in self.rings.iter().filter(|rings| readable(rings.lat, rings.lon)) {
            let stroke = Stroke::new(1.0, self.tone_color(t, rings.tone).gamma_multiply(0.7 * self.opacity));
            for meters in rings.distances.iter().filter(|m| **m > 0.0) {
                let points: Vec<Pos2> = arc((rings.lat, rings.lon), *meters, 0.0, 360.0, CIRCLE)
                    .into_iter()
                    .map(|at| frame.at(at))
                    .collect();
                frame.painter.extend(Shape::dashed_line(&points, stroke, 2.0, 2.0));
            }
        }
        if let Some(sweep) = self.sweep {
            let still = frame.still();
            let turn = sweep.period.max(1.0) / 1000.0;
            let phase = if still {
                STILL_PHASE
            } else {
                frame.time().rem_euclid(turn) / turn
            };
            let mut beam = Mesh::default();
            for cone in self.cones.iter().filter(|cone| cone.readable()) {
                self.paint_sweep(frame, cone, sweep, phase, &mut beam);
            }
            frame.painter.add(Shape::mesh(beam));
            if !still {
                frame.keep_moving();
            }
        }
        None
    }

    fn paint_over(&mut self, frame: &LayerFrame<'_>) {
        if !self.visible || !self.labels {
            return;
        }
        let t = frame.tokens;
        let spec = t.text("2xs");
        let format = egui::TextFormat {
            font_id: egui::FontId::new(spec.size, egui::FontFamily::Proportional),
            line_height: Some(spec.line_height),
            color: t.color("muted-foreground"),
            ..Default::default()
        };
        let room = frame.rect();
        let corners = CornerRadius::same(t.length("radius-mini").floor() as u8);
        for (text, at) in self.ring_labels() {
            let point = frame.at(at);
            if !room.contains(point) {
                continue;
            }
            let job = tabular_job(frame.ui.ctx(), &text, format.clone());
            let galley = frame.painter.layout_job(job);
            // leading-tight: the line as tall as the text's size and a quarter
            let size = vec2(galley.size().x + 8.0, (spec.size * 1.25).round());
            let chip = Rect::from_center_size(point, size);
            frame.painter.rect_filled(chip, corners, t.color_at("card", 0.8));
            frame.painter.galley(
                pos2(chip.left() + 4.0, chip.center().y - galley.size().y / 2.0),
                galley,
                t.color("muted-foreground"),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_ring_is_written_at_its_bearing() {
        let layer = CoverageLayer::new()
            .rings([RangeRings::new("harbor", 60.4, 5.27, [20_000.0, 40_000.0, 0.0]).label_bearing(90.0)]);
        let labels = layer.ring_labels();
        assert_eq!(labels.len(), 2);
        assert_eq!(labels[0].0, "20 km");
        assert_eq!(labels[1].0, "40 km");
        let (lat, lon) = labels[0].1;
        assert!((lat - 60.4).abs() < 0.01 && lon > 5.27);
        let nautical =
            CoverageLayer::new()
                .unit(DistanceUnit::Nmi)
                .rings([RangeRings::new("harbor", 60.4, 5.27, [4_630.0])]);
        assert_eq!(nautical.ring_labels()[0].0, "2.5 NM");
    }

    #[test]
    fn a_cone_is_a_wedge_or_a_disc() {
        let cone = SensorCone::new("radar", 60.0, 5.0, 90_000.0).wedge(270.0, 140.0);
        assert_eq!(cone.width(), 140.0);
        assert_eq!(
            SensorCone::new("radar", 60.0, 5.0, 1.0).wedge(0.0, 400.0).width(),
            360.0
        );
        assert!(!SensorCone::new("far", 91.0, 5.0, 1.0).readable());
        assert!(!SensorCone::new("none", 60.0, 5.0, 0.0).readable());
    }

    #[test]
    fn white_is_mixed_in_by_its_share() {
        assert_eq!(
            mix_white(Color32::from_rgb(0, 100, 200), 0.5),
            Color32::from_rgb(128, 178, 228)
        );
        assert_eq!(mix_white(Color32::BLACK, 0.0), Color32::BLACK);
    }
}
