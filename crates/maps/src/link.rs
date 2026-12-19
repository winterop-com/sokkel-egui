//! Lines between two positions, after sokkel-ui-maps' `LinkLayer`: in their tones over a casing,
//! straight on the map or along the great circle, with measures midway, arcs and a flow of light.

use std::sync::Arc;

use egui::{Color32, Mesh, Pos2, Rect, Shape, Stroke, StrokeKind, pos2, vec2};
use sokkel_egui::{TextRole, Tokens, tabular_job};

use crate::coverage::mix_white;
use crate::geodesy::{
    DistanceUnit, bearing, distance, format_bearing, format_distance, great_circle, rhumb_bearing, rhumb_distance,
    rhumb_middle, run_on,
};
use crate::layer::{LabelRank, LayerFrame, MapLayer, id_phase};
use crate::tone::{MapTone, ToneColors};

/// How a link runs: straight on the map (the rhumb line), or along the great circle, the shortest
/// way over the earth.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LinkPath {
    Straight,
    #[default]
    GreatCircle,
}

/// One line between two positions: a track to its objective, a home to a remote host. Its path,
/// dash and measure are the layer's unless it says.
#[derive(Clone, Debug, PartialEq)]
pub struct MapLink {
    /// Unique among the layer's links; what the map's selection names.
    pub id: String,
    /// Where it starts, `(lat, lon)`.
    pub from: (f64, f64),
    /// Where it ends, `(lat, lon)`.
    pub to: (f64, f64),
    pub tone: MapTone,
    pub path: Option<LinkPath>,
    pub dashed: Option<bool>,
    pub measure: Option<bool>,
    /// How busy it is, from 0 to 1, which the flow reads; half unless given.
    pub rate: f32,
}

impl MapLink {
    /// A plain link from `from` to `to`, each `(lat, lon)`.
    pub fn new(id: impl Into<String>, from: (f64, f64), to: (f64, f64)) -> Self {
        Self {
            id: id.into(),
            from,
            to,
            tone: MapTone::Plain,
            path: None,
            dashed: None,
            measure: None,
            rate: 0.5,
        }
    }

    pub fn tone(mut self, tone: MapTone) -> Self {
        self.tone = tone;
        self
    }

    pub fn path(mut self, path: LinkPath) -> Self {
        self.path = Some(path);
        self
    }

    pub fn dashed(mut self, dashed: bool) -> Self {
        self.dashed = Some(dashed);
        self
    }

    /// Shows its distance and bearing midway.
    pub fn measure(mut self, measure: bool) -> Self {
        self.measure = Some(measure);
        self
    }

    pub fn rate(mut self, rate: f32) -> Self {
        self.rate = rate.clamp(0.0, 1.0);
        self
    }
}

/// How a link's measure is said from its distance and its bearing.
pub type SayMeasured = Arc<dyn Fn(&str, &str) -> String + Send + Sync>;

/// The words a link layer says.
#[derive(Clone)]
pub struct LinkWords {
    /// A link's measure as its chip says it: the distance, then the bearing from where it starts.
    pub measured: SayMeasured,
}

impl Default for LinkWords {
    fn default() -> Self {
        Self {
            measured: Arc::new(|distance, bearing| format!("{distance} · {bearing}")),
        }
    }
}

impl std::fmt::Debug for LinkWords {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LinkWords").finish_non_exhaustive()
    }
}

/// How far apart the positions of a great-circle link are drawn at most, in meters, and the most a
/// link is drawn with.
const STEP: f64 = 50_000.0;
const MOST_STEPS: usize = 64;
/// How high an arc rises at its middle, as a share of the link's length on the map, as `arc(true)`.
pub const ARC_HEIGHT: f64 = 0.2;
/// The fewest steps an arc is drawn in.
const ARC_STEPS: usize = 32;
/// How much wider than its line a link's flow strip is.
pub const FLOW_WIDTH: f32 = 3.0;
/// How much of the layer's opacity a line keeps under a flow, unless under the pointer or selected.
pub const FLOW_LINE: f32 = 0.3;
/// The moment the flow holds at where motion is reduced, in seconds.
const STILL_TIME: f64 = 1.2;
/// How far from a link the pointer still finds it.
const TOLERANCE: f32 = 4.0;
/// How far the chip's foot stands above the link's middle.
const CHIP_LIFT: f32 = 8.0;
/// How long each piece of a link's flow is drawn, in points.
const FLOW_PIECE: f32 = 3.0;

fn readable(position: (f64, f64)) -> bool {
    position.0.is_finite() && position.1.is_finite() && position.0.abs() <= 90.0
}

/// What a link measures, in meters and degrees, and where its middle is: along the great circle,
/// or along the straight line on the map.
pub fn link_measure(from: (f64, f64), to: (f64, f64), path: LinkPath) -> (f64, f64, (f64, f64)) {
    match path {
        LinkPath::Straight => (
            rhumb_distance(from, to),
            rhumb_bearing(from, to),
            rhumb_middle(from, to),
        ),
        LinkPath::GreatCircle => (distance(from, to), bearing(from, to), great_circle(from, to, 2)[1]),
    }
}

/// The positions a link is drawn through: its two ends when straight, or enough of its great
/// circle that it curves smoothly.
pub fn link_line(from: (f64, f64), to: (f64, f64), path: LinkPath) -> Vec<(f64, f64)> {
    if path == LinkPath::Straight {
        return vec![from, to];
    }
    let steps = ((distance(from, to) / STEP).ceil() as usize).clamp(1, MOST_STEPS);
    if steps == 1 {
        vec![from, to]
    } else {
        great_circle(from, to, steps)
    }
}

/// How far north a latitude stands on a Mercator map, in degrees of longitude, and back.
fn stretched(lat: f64) -> f64 {
    (std::f64::consts::FRAC_PI_4 + lat.clamp(-85.0, 85.0).to_radians() / 2.0)
        .tan()
        .ln()
        .to_degrees()
}

fn unstretched(y: f64) -> f64 {
    (2.0 * y.to_radians().exp().atan() - std::f64::consts::FRAC_PI_2)
        .to_degrees()
        .clamp(-85.0, 85.0)
}

/// A line lifted into an arc: each position moved off the line between its ends, on the map, by
/// `height` of that line's length at the middle and less toward the ends (a half sine), to the
/// north side of it, or to its west where it runs due north or south.
pub fn arc_line(line: &[(f64, f64)], height: f64) -> Vec<(f64, f64)> {
    if line.len() < 2 || height == 0.0 {
        return line.to_vec();
    }
    let points: Vec<(f64, f64)> = line.iter().map(|(lat, lon)| (*lon, stretched(*lat))).collect();
    let ((x0, y0), (x1, y1)) = (points[0], points[points.len() - 1]);
    let chord = (x1 - x0).hypot(y1 - y0);
    if chord == 0.0 {
        return line.to_vec();
    }
    let (mut nx, mut ny) = (-(y1 - y0) / chord, (x1 - x0) / chord);
    if ny < 0.0 || (ny == 0.0 && nx > 0.0) {
        (nx, ny) = (-nx, -ny);
    }
    let mut along = vec![0.0];
    for pair in points.windows(2) {
        along.push(along[along.len() - 1] + (pair[1].0 - pair[0].0).hypot(pair[1].1 - pair[0].1));
    }
    let total = match along[along.len() - 1] {
        0.0 => 1.0,
        total => total,
    };
    points
        .iter()
        .zip(&along)
        .map(|((x, y), at)| {
            let lift = height * chord * (std::f64::consts::PI * at / total).sin();
            (unstretched(y + ny * lift), x + nx * lift)
        })
        .collect()
}

/// The positions an arced link is lifted from: enough of its great circle, or of its straight line
/// on the map.
fn arc_base(from: (f64, f64), to: (f64, f64), path: LinkPath) -> Vec<(f64, f64)> {
    if path == LinkPath::GreatCircle {
        let steps = ARC_STEPS.max(link_line(from, to, LinkPath::GreatCircle).len() - 1);
        return great_circle(from, to, steps);
    }
    let (y0, y1) = (stretched(from.0), stretched(to.0));
    // the short way round, its longitudes running on past 180 rather than back through 0
    let across = run_on(0.0, to.1 - from.1);
    (0..=ARC_STEPS)
        .map(|index| {
            let f = index as f64 / ARC_STEPS as f64;
            (unstretched(y0 + (y1 - y0) * f), from.1 + across * f)
        })
        .collect()
}

/// A link made ready to draw.
#[derive(Clone, Debug)]
struct Prepared {
    id: String,
    line: Vec<(f64, f64)>,
    tone: MapTone,
    dashed: bool,
    rate: f32,
    /// The words of its measure, and where its chip stands, `(lat, lon)`.
    measure: Option<(String, (f64, f64))>,
}

/// Lines between two positions, each in its tone over a casing in the card: straight on the map or
/// along the great circle, solid or dashed, and with `measure` a chip midway saying the distance
/// and the bearing from where it starts, as the ruler's does, unless it would cover another link's
/// chip (the selected link's is placed first, and always). The link under the pointer thickens; a
/// press selects it as the map's selection, drawn in `map-selection`. With `arc` the links curve
/// off the line between their ends; with `flow`, light runs along each from its start to its end,
/// faster, more often and brighter the busier it is, held where it stands 1.2 seconds in where
/// motion is reduced. Give it to [`MapView::show_with`](crate::MapView::show_with).
#[derive(Clone, Debug)]
pub struct LinkLayer {
    pub links: Vec<MapLink>,
    /// How each link runs unless the link says.
    pub path: LinkPath,
    /// Dashes each link unless the link says.
    pub dashed: bool,
    /// Shows each link's distance and bearing midway unless the link says.
    pub measure: bool,
    /// The unit a measure's distance is written in; whole meters under a kilometer.
    pub unit: DistanceUnit,
    /// The width of a link.
    pub width: f32,
    pub colors: ToneColors,
    /// How opaque the whole layer is, from 0 to 1.
    pub opacity: f32,
    pub visible: bool,
    /// Whether links answer the pointer and presses.
    pub interactive: bool,
    pub words: LinkWords,
    /// How high each link is lifted into an arc at its middle, as a share of its length on the
    /// map; 0 a plain line.
    pub arc: f64,
    pub flow: bool,
    /// The links made ready, and what they were made from.
    prepared: Option<(Vec<MapLink>, LinkKey, Vec<Prepared>)>,
}

/// What the prepared links hang on besides the links.
#[derive(Clone, Copy, Debug, PartialEq)]
struct LinkKey(LinkPath, bool, bool, DistanceUnit, f64);

impl Default for LinkLayer {
    fn default() -> Self {
        Self {
            links: Vec::new(),
            path: LinkPath::GreatCircle,
            dashed: false,
            measure: false,
            unit: DistanceUnit::Km,
            width: 1.5,
            colors: ToneColors::default(),
            opacity: 1.0,
            visible: true,
            interactive: true,
            words: LinkWords::default(),
            arc: 0.0,
            flow: false,
            prepared: None,
        }
    }
}

impl LinkLayer {
    pub fn new(links: impl IntoIterator<Item = MapLink>) -> Self {
        Self {
            links: links.into_iter().collect(),
            ..Self::default()
        }
    }

    pub fn path(mut self, path: LinkPath) -> Self {
        self.path = path;
        self
    }

    pub fn dashed(mut self, dashed: bool) -> Self {
        self.dashed = dashed;
        self
    }

    pub fn measure(mut self, measure: bool) -> Self {
        self.measure = measure;
        self
    }

    pub fn unit(mut self, unit: DistanceUnit) -> Self {
        self.unit = unit;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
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

    pub fn interactive(mut self, interactive: bool) -> Self {
        self.interactive = interactive;
        self
    }

    pub fn words(mut self, words: LinkWords) -> Self {
        self.words = words;
        self
    }

    /// Lifts each link into an arc rising `height` of its length on the map at the middle
    /// ([`ARC_HEIGHT`] as the web's `arc` true).
    pub fn arc(mut self, height: f64) -> Self {
        self.arc = height.max(0.0);
        self
    }

    /// Light running along each link from its start to its end, by its rate.
    pub fn flow(mut self, flow: bool) -> Self {
        self.flow = flow;
        self
    }

    /// Each shown measure's words and where its chip stands, `(lat, lon)`, by link id.
    pub fn measures(&mut self) -> Vec<(String, String, (f64, f64))> {
        self.prepare();
        self.prepared.as_ref().map_or_else(Vec::new, |(_, _, links)| {
            links
                .iter()
                .filter_map(|link| link.measure.clone().map(|(text, at)| (link.id.clone(), text, at)))
                .collect()
        })
    }

    /// Each link's line, its arc and its measure, made again only when the links or how they are
    /// drawn change.
    fn prepare(&mut self) {
        let key = LinkKey(self.path, self.dashed, self.measure, self.unit, self.arc);
        if self
            .prepared
            .as_ref()
            .is_some_and(|(links, was, _)| *links == self.links && *was == key)
        {
            return;
        }
        let prepared = self
            .links
            .iter()
            .filter(|link| readable(link.from) && readable(link.to))
            .map(|link| {
                let way = link.path.unwrap_or(self.path);
                let line = if self.arc > 0.0 {
                    arc_line(&arc_base(link.from, link.to, way), self.arc)
                } else {
                    link_line(link.from, link.to, way)
                };
                let measure = link.measure.unwrap_or(self.measure).then(|| {
                    let (meters, heading, middle) = link_measure(link.from, link.to, way);
                    let at = if self.arc > 0.0 {
                        line[(line.len() - 1).div_ceil(2)]
                    } else {
                        middle
                    };
                    let text = (self.words.measured)(&format_distance(meters, self.unit), &format_bearing(heading));
                    (text, at)
                });
                Prepared {
                    id: link.id.clone(),
                    tone: link.tone,
                    dashed: link.dashed.unwrap_or(self.dashed),
                    rate: link.rate.clamp(0.0, 1.0),
                    measure,
                    line,
                }
            })
            .collect();
        self.prepared = Some((self.links.clone(), key, prepared));
    }
}

/// How far a point stands from a line through points.
fn distance_to(points: &[Pos2], at: Pos2) -> f32 {
    points
        .windows(2)
        .map(|pair| {
            let (a, b) = (pair[0], pair[1]);
            let along = b - a;
            let share = if along.length_sq() > 0.0 {
                ((at - a).dot(along) / along.length_sq()).clamp(0.0, 1.0)
            } else {
                0.0
            };
            (a + along * share).distance(at)
        })
        .fold(f32::INFINITY, f32::min)
}

/// A line with round ends, as the web's `line-cap: round`.
fn round_line(painter: &egui::Painter, points: &[Pos2], stroke: Stroke) {
    painter.add(Shape::line(points.to_vec(), stroke));
    if let (Some(first), Some(last)) = (points.first(), points.last()) {
        painter.circle_filled(*first, stroke.width / 2.0, stroke.color);
        painter.circle_filled(*last, stroke.width / 2.0, stroke.color);
    }
}

/// What every link's flow is drawn with on a frame: the strip's width, the clock, the scheme and
/// the layer's opacity.
#[derive(Clone, Copy)]
struct Flow {
    width: f32,
    time: f64,
    dark: bool,
    opacity: f32,
}

/// Light running along a link from its start to its end: comets, one to three by its rate and
/// faster the busier it is, each a bright head with a tail fading behind it, soft across.
fn flow_strip(mesh: &mut Mesh, points: &[Pos2], flow: &Flow, rate: f32, start: f64, color: Color32) {
    let Flow {
        width,
        time,
        dark,
        opacity,
    } = *flow;
    let mut along = vec![0.0f32];
    for pair in points.windows(2) {
        along.push(along[along.len() - 1] + pair[0].distance(pair[1]));
    }
    let total = along[along.len() - 1];
    if points.len() < 2 || total <= 0.0 {
        return;
    }
    let rate = f64::from(rate);
    let comets = 1.0 + (rate * 2.999).floor();
    let head = time * (0.06 + 0.3 * rate) * comets + start;
    let lit = |share: f32| -> Color32 {
        let behind = (head - f64::from(share) * comets).rem_euclid(1.0);
        let tail = (1.0 - behind / 0.5).clamp(0.0, 1.0);
        let glow = (tail * tail) as f32;
        let alpha = (glow * (0.45 + 0.55 * rate as f32) * opacity).min(1.0);
        let dark = if dark { 1.0 } else { 0.0 };
        mix_white(color, dark * 0.7 * glow * glow * glow).gamma_multiply(alpha)
    };
    let half = width / 2.0;
    for (index, pair) in points.windows(2).enumerate() {
        let (a, b) = (pair[0], pair[1]);
        let length = a.distance(b);
        if length <= 0.0 {
            continue;
        }
        let normal = (b - a).normalized().rot90() * half;
        let pieces = (length / FLOW_PIECE).ceil().max(1.0) as usize;
        let first = mesh.vertices.len() as u32;
        for piece in 0..=pieces {
            let f = piece as f32 / pieces as f32;
            let at = a + (b - a) * f;
            let color = lit((along[index] + length * f) / total);
            // soft across: full in the middle, nothing at the strip's sides
            mesh.colored_vertex(at - normal, Color32::TRANSPARENT);
            mesh.colored_vertex(at, color);
            mesh.colored_vertex(at + normal, Color32::TRANSPARENT);
        }
        for piece in 0..pieces as u32 {
            let (i, j) = (first + piece * 3, first + (piece + 1) * 3);
            for side in 0..2 {
                mesh.add_triangle(i + side, j + side, j + side + 1);
                mesh.add_triangle(i + side, j + side + 1, i + side + 1);
            }
        }
    }
}

impl LinkLayer {
    fn tone_color(&self, t: &Tokens, tone: MapTone) -> Color32 {
        self.colors.color(t, tone)
    }

    /// Each link's line on the screen.
    fn screen_lines(&self, frame: &LayerFrame<'_>) -> Vec<Vec<Pos2>> {
        self.prepared.as_ref().map_or_else(Vec::new, |(_, _, links)| {
            links
                .iter()
                .map(|link| link.line.iter().map(|at| frame.at(*at)).collect())
                .collect()
        })
    }
}

impl MapLayer for LinkLayer {
    fn paint(&mut self, frame: &LayerFrame<'_>) -> Option<String> {
        if !self.visible {
            return None;
        }
        self.prepare();
        let t = frame.tokens;
        let lines = self.screen_lines(frame);
        let (_, _, links) = self.prepared.as_ref()?;
        let room = frame.rect();
        // the link under the pointer: the nearest within its width and the tolerance, the top one
        // (the last drawn) when they tie
        let hovered = frame.pointer.filter(|_| self.interactive).and_then(|pointer| {
            lines
                .iter()
                .enumerate()
                .map(|(index, points)| (index, distance_to(points, pointer)))
                .filter(|(_, away)| *away <= self.width / 2.0 + 0.75 + TOLERANCE)
                .min_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)))
                .map(|(index, _)| index)
        });
        let flow = self.flow;
        let casing = t.color_at("card", 0.8 * if flow { FLOW_LINE } else { 1.0 } * self.opacity);
        let in_view = |points: &[Pos2]| {
            let bounds = Rect::from_points(points).expand(self.width + 4.0);
            bounds.intersects(room)
        };
        for (index, (link, points)) in links.iter().zip(&lines).enumerate() {
            if !in_view(points) {
                continue;
            }
            let selected = frame.selected == Some(link.id.as_str());
            let hover = hovered == Some(index);
            let thick = self.width
                + if selected {
                    1.0
                } else if hover {
                    0.75
                } else {
                    0.0
                };
            round_line(frame.painter, points, Stroke::new(thick + 2.5, casing));
            let ink = if selected {
                t.color("map-selection")
            } else {
                self.tone_color(t, link.tone)
            };
            let shown = if flow && !selected && !hover {
                FLOW_LINE * self.opacity
            } else {
                self.opacity
            };
            let stroke = Stroke::new(thick, ink.gamma_multiply(shown));
            if link.dashed {
                // as the web's dash array of 3 and 2, in line widths
                frame
                    .painter
                    .extend(Shape::dashed_line(points, stroke, 3.0 * thick, 2.0 * thick));
            } else {
                round_line(frame.painter, points, stroke);
            }
        }
        if flow {
            let still = frame.still();
            let look = Flow {
                width: self.width + FLOW_WIDTH,
                time: if still { STILL_TIME } else { frame.time() },
                dark: t.dark,
                opacity: self.opacity,
            };
            let mut mesh = Mesh::default();
            for (link, points) in links.iter().zip(&lines) {
                if !in_view(points) {
                    continue;
                }
                flow_strip(
                    &mut mesh,
                    points,
                    &look,
                    link.rate,
                    id_phase(&link.id),
                    self.tone_color(t, link.tone),
                );
            }
            frame.painter.add(Shape::mesh(mesh));
            if !still {
                frame.keep_moving();
            }
        }
        hovered.map(|index| links[index].id.clone())
    }

    fn paint_over(&mut self, frame: &LayerFrame<'_>) {
        if !self.visible {
            return;
        }
        let Some((_, _, links)) = self.prepared.as_ref() else {
            return;
        };
        let t = frame.tokens;
        let room = frame.rect();
        let spec = t.text(TextRole::Badge.key());
        let mut format = egui::TextFormat {
            font_id: TextRole::Badge.font(t),
            line_height: Some(spec.line_height),
            color: t.color("foreground"),
            ..Default::default()
        };
        format.coords.push("wght", spec.weight);
        // the selected link's chip first, and always; the rest in order, each left out where it
        // would cover one placed before it, or a track's or a zone's name
        let mut order: Vec<&Prepared> = links.iter().filter(|link| link.measure.is_some()).collect();
        order.sort_by_key(|link| frame.selected != Some(link.id.as_str()));
        let others = frame.labels.taken_before(LabelRank::Link);
        let mut placed: Vec<Rect> = Vec::new();
        for link in order {
            let Some((text, at)) = &link.measure else {
                continue;
            };
            let middle = frame.at(*at);
            if !room.contains(middle) {
                continue;
            }
            let job = tabular_job(frame.ui.ctx(), text, format.clone());
            let galley = frame.painter.layout_job(job);
            let size = galley.size() + vec2(12.0, 4.0);
            let chip = Rect::from_min_size(pos2(middle.x - size.x / 2.0, middle.y - CHIP_LIFT - size.y), size);
            let first = frame.selected == Some(link.id.as_str());
            if !first && placed.iter().chain(&others).any(|other| other.intersects(chip)) {
                continue;
            }
            placed.push(chip);
            let corners = t.radius("control");
            frame.painter.add(t.shadow("elevation-surface").as_shape(chip, corners));
            frame.painter.rect(
                chip,
                corners,
                t.color("card"),
                Stroke::new(1.0, t.color_at("foreground", 0.1)),
                StrokeKind::Outside,
            );
            frame
                .painter
                .galley(chip.min + vec2(6.0, 2.0), galley, t.color("foreground"));
        }
        frame.labels.take(LabelRank::Link, placed);
    }

    fn holds(&self, id: &str) -> bool {
        self.interactive && self.visible && self.links.iter().any(|link| link.id == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_measure_says_the_distance_and_the_bearing() {
        let mut layer = LinkLayer::new([
            MapLink::new("north", (60.0, 5.0), (62.0, 5.1)).measure(true),
            MapLink::new("short", (60.0, 5.0), (60.0, 5.0076)).measure(true),
            MapLink::new("quiet", (60.0, 5.0), (61.0, 5.0)),
        ]);
        let measures = layer.measures();
        assert_eq!(measures.len(), 2);
        assert_eq!(measures[0].1, "222 km · 001°");
        assert_eq!(measures[1].1, "423 m · 090°");
        let words = LinkWords {
            measured: Arc::new(|distance, bearing| format!("{bearing} at {distance}")),
        };
        let mut layer = LinkLayer::new([MapLink::new("one", (60.0, 5.0), (61.0, 5.0))])
            .measure(true)
            .unit(DistanceUnit::Nmi)
            .words(words);
        assert_eq!(layer.measures()[0].1, "000° at 60.0 NM");
    }

    #[test]
    fn a_great_circle_link_is_drawn_in_steps_and_a_straight_one_by_its_ends() {
        let (from, to) = ((59.91, 10.75), (40.71, -74.0));
        assert_eq!(link_line(from, to, LinkPath::Straight).len(), 2);
        let line = link_line(from, to, LinkPath::GreatCircle);
        assert_eq!(line.len(), MOST_STEPS + 1);
        // the great circle from Europe to North America bows north of the straight line
        assert!(line[MOST_STEPS / 2].0 > rhumb_middle(from, to).0 + 3.0);
    }

    #[test]
    fn an_arc_rises_to_the_north_and_meets_its_ends() {
        let line = arc_line(&arc_base((0.0, 0.0), (0.0, 10.0), LinkPath::Straight), ARC_HEIGHT);
        assert_eq!(line.len(), ARC_STEPS + 1);
        assert!(line[0].0.abs() < 1e-9 && line[ARC_STEPS].0.abs() < 1e-9);
        assert!((line[ARC_STEPS / 2].0 - 2.0).abs() < 0.05);
        // due north, it bows west
        let up = arc_line(&arc_base((0.0, 0.0), (10.0, 0.0), LinkPath::Straight), ARC_HEIGHT);
        assert!(up[ARC_STEPS / 2].1 < 0.0);
    }

    #[test]
    fn the_pointer_finds_a_link_by_its_distance() {
        let line = [pos2(0.0, 0.0), pos2(100.0, 0.0)];
        assert_eq!(distance_to(&line, pos2(50.0, 3.0)), 3.0);
        assert_eq!(distance_to(&line, pos2(-4.0, 3.0)), 5.0);
    }
}
