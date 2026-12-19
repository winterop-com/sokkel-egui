//! Moving things on a map, after sokkel-ui-maps' `TrackLayer` and sokkel-design's `track-layer`.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use egui::epaint::{Mesh, PathStroke};
use egui::{Color32, Galley, Pos2, Rect, Shape, Stroke, StrokeKind, pos2, vec2};
use sokkel_egui::{Tokens, TrackAffiliation, TrackKind, Weight};

use crate::geodesy::{EARTH_RADIUS, bearing, distance, run_on};
use crate::layer::{LabelRank, LayerFrame, MapLayer};
use crate::mix;

/// One moving thing on the map, as the web's `Track`.
#[derive(Clone, Debug, PartialEq)]
pub struct Track {
    /// Unique among the layer's tracks; what the map's selection names.
    pub id: String,
    /// Where it is now: latitude, longitude, as a [`Marker`](crate::Marker)'s.
    pub position: (f64, f64),
    /// Which way it is going, in degrees from north; drawn pointing north without one.
    pub heading: Option<f32>,
    /// How fast it goes over the ground, in meters a second: with a heading, the layer moves it
    /// on between reports.
    pub speed: Option<f64>,
    pub affiliation: TrackAffiliation,
    pub kind: TrackKind,
    /// Written beside the symbol.
    pub label: Option<String>,
    /// Where it has been, oldest first, as latitude and longitude.
    pub trail: Vec<(f64, f64)>,
    /// The band it falls in, such as an altitude band, which the layer's `bands` may color.
    pub band: Option<String>,
}

impl Track {
    /// A track at `position` (latitude, longitude).
    pub fn new(id: impl Into<String>, position: (f64, f64), affiliation: TrackAffiliation, kind: TrackKind) -> Self {
        Self {
            id: id.into(),
            position,
            heading: None,
            speed: None,
            affiliation,
            kind,
            label: None,
            trail: Vec::new(),
            band: None,
        }
    }

    pub fn heading(mut self, degrees: f32) -> Self {
        self.heading = Some(degrees);
        self
    }

    /// Meters a second over the ground.
    pub fn speed(mut self, meters_a_second: f64) -> Self {
        self.speed = Some(meters_a_second);
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Its past positions, oldest first, as latitude and longitude.
    pub fn trail(mut self, trail: impl IntoIterator<Item = (f64, f64)>) -> Self {
        self.trail = trail.into_iter().collect();
        self
    }

    pub fn band(mut self, band: impl Into<String>) -> Self {
        self.band = Some(band.into());
        self
    }
}

/// The light and the scaling a track layer draws beyond its symbols, each on by default.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TrackEffects {
    /// A soft glow under each symbol, in its color.
    pub glow: bool,
    /// A halo that breathes slowly around the selected track.
    pub halo: bool,
    /// A ring that spreads and fades where a track first appears.
    pub ripple: bool,
    /// A slow, strong pulse under each hostile track.
    pub pulse: bool,
    /// Trails that fade along their length; an even line without.
    pub fade: bool,
    /// Symbols a little smaller far out and a little larger close in.
    pub scale: bool,
}

impl TrackEffects {
    pub const ALL: Self = Self {
        glow: true,
        halo: true,
        ripple: true,
        pulse: true,
        fade: true,
        scale: true,
    };
    pub const NONE: Self = Self {
        glow: false,
        halo: false,
        ripple: false,
        pulse: false,
        fade: false,
        scale: false,
    };
}

impl Default for TrackEffects {
    fn default() -> Self {
        Self::ALL
    }
}

/// How nearby tracks gather into counted clusters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrackCluster {
    /// How near tracks gather, in points.
    pub radius: f32,
    /// The deepest zoom that clusters; closer in every track stands alone.
    pub max_zoom: f64,
}

impl Default for TrackCluster {
    fn default() -> Self {
        Self {
            radius: 40.0,
            max_zoom: 10.0,
        }
    }
}

/// How a layer moves its tracks between reports.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrackMotion {
    /// How long a track keeps going on its last report, in seconds.
    pub coast: f64,
    /// How long a moving track takes to settle onto a new report, in seconds.
    pub blend: f64,
}

impl Default for TrackMotion {
    fn default() -> Self {
        Self {
            coast: 60.0,
            blend: 1.0,
        }
    }
}

/// A track's course from one report: where the report put it, how it goes on from there, and how
/// far from that course it was drawn when the report came, which it sheds as it settles: the web's
/// `TrackCourse`, in seconds.
#[derive(Clone, Copy, Debug)]
struct Course {
    from: (f64, f64),
    bearing: f64,
    /// Meters a second on along `along`; 0 for a track that is not moved on.
    pace: f64,
    along: f64,
    ahead: f64,
    aside: f64,
    turned: f64,
    hold: bool,
    settle: f64,
}

/// Where a track is drawn at one moment.
#[derive(Clone, Copy, Debug)]
struct Drawn {
    lon: f64,
    lat: f64,
    heading: f64,
    /// Gone past where its report put it, on along its heading.
    past: bool,
    resting: bool,
}

/// One track as the layer holds it between frames.
#[derive(Clone, Debug)]
struct Mover {
    report: Track,
    course: Course,
    /// When its report came, and when it first appeared, on egui's clock.
    at: f64,
    born: f64,
    ripples: bool,
    drawn: Drawn,
}

/// Moving things on a map, as sokkel-ui-maps' `TrackLayer`: each track a symbol for its kind
/// turned to its heading, filled in its affiliation's color (or its band's) and ringed in the
/// card over a soft glow, its label beside it and its trail behind it fading into the past. A
/// track with a speed and a heading keeps moving between reports and settles onto each new one;
/// any other glides to where it is. The selected track (the map's `selected`) is ringed in the
/// selection color inside a halo that breathes, a new track appears in a ripple and a hostile one
/// pulses; with motion off (`Motion::Off`) nothing moves but to where it was reported. With
/// `cluster`, dense tracks gather into counted circles that zoom in when pressed.
///
/// Keep one per map between frames, hand it the tracks with [`TrackLayer::set_tracks`] and the map
/// with [`MapView::show_with`](crate::MapView::show_with); a press on a track makes it the map's
/// selection.
pub struct TrackLayer {
    pub trails: bool,
    pub labels: bool,
    /// The symbol's size, square; its size at zoom 6 with `effects.scale`.
    pub size: f32,
    /// Colors for the affiliations in place of their tokens.
    pub colors: Vec<(TrackAffiliation, Color32)>,
    /// Colors by band, in order: a track whose band is named is painted in its color, its trail
    /// too for the first eight.
    pub bands: Vec<(String, Color32)>,
    pub cluster: Option<TrackCluster>,
    /// How tracks are moved on between reports; `None` leaves each where it was reported.
    pub motion: Option<TrackMotion>,
    /// How long a track that is not moved on glides to a new report, in seconds; 0 at once.
    pub transition: f64,
    pub effects: TrackEffects,
    pub visible: bool,
    pub interactive: bool,
    /// The tracks as last reported.
    pub tracks: Vec<Track>,
    movers: HashMap<String, Mover>,
    started: Option<f64>,
    /// Where each track was drawn on the last frame, its labels and counts to draw over the
    /// markers, and the bounds a press on a cluster asks the map to look at.
    places: Vec<(String, Pos2)>,
    over: Vec<Shape>,
    zoom: Option<[f64; 4]>,
}

impl Default for TrackLayer {
    fn default() -> Self {
        Self::new()
    }
}

/// How much of the size a symbol is drawn at a zoom: 0.72 at 3 and out, 1 at 6, 1.25 at 11 and in.
pub fn track_scale(zoom: f64) -> f32 {
    const STOPS: [(f64, f32); 3] = [(3.0, 0.72), (6.0, 1.0), (11.0, 1.25)];
    if zoom <= STOPS[0].0 {
        return STOPS[0].1;
    }
    for pair in STOPS.windows(2) {
        let ((from, low), (to, high)) = (pair[0], pair[1]);
        if zoom <= to {
            return low + ((zoom - from) / (to - from)) as f32 * (high - low);
        }
    }
    STOPS[2].1
}

impl TrackLayer {
    pub fn new() -> Self {
        Self {
            trails: true,
            labels: true,
            size: 24.0,
            colors: Vec::new(),
            bands: Vec::new(),
            cluster: None,
            motion: Some(TrackMotion::default()),
            transition: 0.6,
            effects: TrackEffects::ALL,
            visible: true,
            interactive: true,
            tracks: Vec::new(),
            movers: HashMap::new(),
            started: None,
            places: Vec::new(),
            over: Vec::new(),
            zoom: None,
        }
    }

    /// The tracks as they are reported now: new ones appear, gone ones leave, and each changed one
    /// is set on its new course when the map next draws.
    pub fn set_tracks(&mut self, tracks: impl Into<Vec<Track>>) {
        self.tracks = tracks.into();
    }

    /// The bounds (`[west, south, east, north]`) a press on a cluster asked to look at, once:
    /// hand them to [`MapView::zoom_to`](crate::MapView::zoom_to).
    pub fn take_zoom(&mut self) -> Option<[f64; 4]> {
        self.zoom.take()
    }

    pub fn trails(mut self, trails: bool) -> Self {
        self.trails = trails;
        self
    }

    pub fn labels(mut self, labels: bool) -> Self {
        self.labels = labels;
        self
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn color(mut self, affiliation: TrackAffiliation, color: Color32) -> Self {
        self.colors.retain(|(a, _)| *a != affiliation);
        self.colors.push((affiliation, color));
        self
    }

    pub fn bands(mut self, bands: impl IntoIterator<Item = (impl Into<String>, Color32)>) -> Self {
        self.bands = bands.into_iter().map(|(band, color)| (band.into(), color)).collect();
        self
    }

    pub fn cluster(mut self, cluster: Option<TrackCluster>) -> Self {
        self.cluster = cluster;
        self
    }

    pub fn motion(mut self, motion: Option<TrackMotion>) -> Self {
        self.motion = motion;
        self
    }

    pub fn transition(mut self, seconds: f64) -> Self {
        self.transition = seconds;
        self
    }

    pub fn effects(mut self, effects: TrackEffects) -> Self {
        self.effects = effects;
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

    /// A track's color: its band's when the layer names it, its affiliation's otherwise.
    fn color_of(&self, t: &Tokens, track: &Track) -> Color32 {
        if let Some(band) = &track.band
            && let Some((_, color)) = self.bands.iter().find(|(name, _)| name == band)
        {
            return *color;
        }
        self.affiliation_color(t, track.affiliation)
    }

    fn affiliation_color(&self, t: &Tokens, affiliation: TrackAffiliation) -> Color32 {
        self.colors
            .iter()
            .find(|(a, _)| *a == affiliation)
            .map_or_else(|| t.color(affiliation.token()), |(_, color)| *color)
    }

    /// A trail's color: its band's among the first eight bands, its affiliation's otherwise.
    fn trail_color(&self, t: &Tokens, track: &Track) -> Color32 {
        let first_eight = track
            .band
            .as_ref()
            .and_then(|band| self.bands.iter().take(8).find(|(name, _)| name == band));
        first_eight.map_or_else(|| self.affiliation_color(t, track.affiliation), |(_, color)| *color)
    }

    /// Takes the tracks as they are reported now and moves each to where it is drawn at `now`:
    /// new ones appear, gone ones leave, and each changed one is set on its new course.
    fn report(&mut self, tracks: &[Track], now: f64, still: bool, hidden: bool) -> bool {
        let first = self.started.is_none();
        let started = *self.started.get_or_insert(now);
        let moving = self.motion.is_some() && !still;
        let motion = self.motion.unwrap_or_default();
        let pace = Pace {
            moving,
            coast: motion.coast,
            blend: if still { 0.0 } else { motion.blend },
            transition: if still { 0.0 } else { self.transition },
        };
        let mut seen = HashSet::new();
        for track in tracks {
            let (lat, lon) = track.position;
            if !lon.is_finite() || !lat.is_finite() || lat.abs() > 90.0 || !seen.insert(track.id.clone()) {
                continue;
            }
            match self.movers.get_mut(&track.id) {
                Some(mover) if mover.report == *track => {}
                Some(mover) => {
                    let was = Was {
                        lon: mover.drawn.lon,
                        lat: mover.drawn.lat,
                        heading: mover.report.heading.map(|_| mover.drawn.heading),
                        pace: mover.course.pace,
                    };
                    mover.course = plot_course(track, Some(was), pace);
                    mover.report = track.clone();
                    mover.at = now;
                }
                None => {
                    // none with motion reduced, nor while the window is out of sight
                    let ripples = !first && now > started && self.effects.ripple && !still && !hidden;
                    let course = plot_course(track, None, pace);
                    let drawn = follow(&course, 0.0, pace.coast);
                    self.movers.insert(
                        track.id.clone(),
                        Mover {
                            report: track.clone(),
                            course,
                            at: now,
                            born: now,
                            ripples,
                            drawn,
                        },
                    );
                }
            }
        }
        self.movers.retain(|id, _| seen.contains(id));
        let mut busy = false;
        for mover in self.movers.values_mut() {
            mover.drawn = follow(&mover.course, now - mover.at, pace.coast);
            busy |= !mover.drawn.resting;
            if mover.ripples && now - mover.born >= RIPPLE {
                mover.ripples = false;
            }
            busy |= mover.ripples;
        }
        busy
    }

    /// Everything under the map's routes and markers; the track under the pointer.
    fn draw(&mut self, frame: &LayerFrame<'_>) -> Option<String> {
        let now = frame.time();
        let still = frame.still();
        let tracks = std::mem::take(&mut self.tracks);
        let busy = self.report(&tracks, now, still, frame.hidden());
        self.tracks = tracks;
        self.places.clear();
        self.over.clear();
        if !self.visible {
            return None;
        }
        let ctx = frame.ui.ctx().clone();
        let t = frame.tokens;
        let projector = frame.projector;
        let zoom = projector.zoom();
        let room = frame.rect();
        let selected = frame.selected.map(str::to_owned);
        let tracks = &self.tracks;
        let scale = if self.effects.scale { track_scale(zoom) } else { 1.0 };
        let drawn_size = self.size * scale;
        let dark = t.dark;
        // the light is fainter over a light map, and the more tracks share the canvas
        let count = self.movers.len().max(1) as f32;
        let crowd = (300.0 / count).sqrt().clamp(0.4, 1.0);
        let glow = if self.effects.glow {
            opacity(t, "track-layer.base.rest.glow", if dark { 0.42 } else { 0.24 }) * crowd
        } else {
            0.0
        };
        let pulse_strength = opacity(t, "track-layer.base.rest.pulse", if dark { 0.5 } else { 0.34 }) * crowd;
        let started = self.started.unwrap_or(now);
        let at = |lon: f64, lat: f64| frame.at((lat, lon));

        // the tracks in the order given, each where it is drawn
        let mut order: Vec<(&Mover, Pos2)> = Vec::new();
        let mut placed_ids = HashSet::new();
        for track in tracks {
            if let Some(mover) = self.movers.get(&track.id)
                && placed_ids.insert(track.id.clone())
            {
                order.push((mover, at(mover.drawn.lon, mover.drawn.lat)));
            }
        }

        // nearby tracks gathered into clusters, as far in as the layer clusters
        let clusters = match self.cluster {
            Some(cluster) if zoom <= cluster.max_zoom => gather(&order, cluster.radius),
            _ => Vec::new(),
        };
        let clustered: HashSet<usize> = clusters.iter().flat_map(|c| c.members.iter().copied()).collect();
        let alone: Vec<usize> = (0..order.len()).filter(|i| !clustered.contains(i)).collect();

        let mut shapes: Vec<Shape> = Vec::new();
        if self.trails {
            let trail_opacity = if self.effects.fade { 0.9 } else { 0.6 };
            for (mover, point) in &order {
                let track = &mover.report;
                let past: Vec<(f64, f64)> = track
                    .trail
                    .iter()
                    .copied()
                    .filter(|(lat, lon)| lon.is_finite() && lat.is_finite())
                    .collect();
                let Some(&newest) = past.last() else {
                    continue;
                };
                let color = self.trail_color(t, track);
                let line: Vec<Pos2> = past.iter().map(|&(lat, lon)| at(lon, lat)).collect();
                if line.len() > 1 {
                    if self.effects.fade {
                        shapes.push(faded_line(line, color, trail_opacity));
                    } else {
                        shapes.push(Shape::line(line, Stroke::new(2.0, color.gamma_multiply(trail_opacity))));
                    }
                }
                let mut head = vec![at(newest.1, newest.0)];
                if mover.drawn.past {
                    head.push(at(mover.course.from.0, mover.course.from.1));
                }
                head.push(*point);
                shapes.push(Shape::line(head, Stroke::new(2.0, color.gamma_multiply(trail_opacity))));
            }
        }

        // the pulse under each hostile track, then the glows, the ripples, the halo, the rings
        let lit = !still;
        if self.effects.pulse && lit {
            let beat = ((now - started) % PULSE) / PULSE;
            let swell = 1.0 - (1.0 - beat).powi(3);
            let strength = if beat < PULSE_RISE {
                beat / PULSE_RISE
            } else {
                ((1.0 - beat) / (1.0 - PULSE_RISE)).powi(2)
            };
            let radius = drawn_size * (0.8 + 1.3 * swell as f32);
            let hostile = self.affiliation_color(t, TrackAffiliation::Hostile);
            for &i in &alone {
                let (mover, point) = order[i];
                if mover.report.affiliation == TrackAffiliation::Hostile {
                    shapes.push(soft_circle(
                        point,
                        radius,
                        hostile.gamma_multiply(pulse_strength * strength as f32),
                        0.7,
                    ));
                }
            }
        }
        if glow > 0.0 {
            for &i in &alone {
                let (mover, point) = order[i];
                let color = self.color_of(t, &mover.report);
                shapes.push(soft_circle(point, drawn_size * 1.1, color.gamma_multiply(glow), 1.0));
            }
        }
        for &i in &alone {
            let (mover, point) = order[i];
            if !mover.ripples || still {
                continue;
            }
            let raw = ((now - mover.born) / RIPPLE).clamp(0.0, 1.0);
            let spread = (1.0 - (1.0 - raw).powi(2)) as f32;
            let color = self.color_of(t, &mover.report);
            let radius = drawn_size * (0.45 + 1.9 * spread);
            shapes.push(Shape::circle_filled(
                point,
                radius,
                color.gamma_multiply(0.18 * (1.0 - spread).powi(2)),
            ));
            shapes.push(Shape::circle_stroke(
                point,
                radius,
                Stroke::new(1.5, color.gamma_multiply(0.9 * (1.0 - spread))),
            ));
        }
        let selection = t.color("map-selection");
        let hovered = if self.interactive {
            frame.pointer.filter(|p| room.contains(*p)).and_then(|pos| {
                alone
                    .iter()
                    .map(|&i| order[i])
                    .filter(|(_, at)| at.distance(pos) <= drawn_size * 0.5 + 4.0)
                    .min_by(|a, b| a.1.distance(pos).total_cmp(&b.1.distance(pos)))
                    .map(|(mover, _)| mover.report.id.clone())
            })
        } else {
            None
        };
        for &i in &alone {
            let (mover, point) = order[i];
            let id = &mover.report.id;
            if selected.as_deref() == Some(id.as_str()) {
                if self.effects.halo {
                    let breath = if lit {
                        (0.5 - 0.5 * (std::f64::consts::TAU * (now - started) / BREATH).cos()) as f32
                    } else {
                        0.0
                    };
                    let (most, fades) = if dark { (0.5, 0.3) } else { (0.36, 0.22) };
                    let most = opacity(t, "track-layer.base.selected.halo", most);
                    shapes.push(soft_circle(
                        point,
                        drawn_size * (1.05 + 0.75 * breath),
                        selection.gamma_multiply(most - fades * breath),
                        0.65,
                    ));
                }
                shapes.push(circle(
                    point,
                    drawn_size * 0.75,
                    selection.gamma_multiply(0.18),
                    Stroke::new(2.0, selection),
                ));
            } else if hovered.as_deref() == Some(id.as_str()) {
                let edge = mix(t.color("foreground"), t.color("card"), 0.55).gamma_multiply(0.8);
                shapes.push(Shape::circle_stroke(point, drawn_size * 0.75, Stroke::new(1.25, edge)));
            }
        }
        // the symbols, ringed in the card
        let halo = Stroke::new(1.25, t.color("card"));
        let hair = 0.6 / ctx.pixels_per_point();
        for &i in &alone {
            let (mover, point) = order[i];
            let heading = mover.report.heading.map(|_| mover.drawn.heading as f32);
            let color = self.color_of(t, &mover.report);
            shapes.extend(
                mover
                    .report
                    .kind
                    .shapes(point, drawn_size, heading, color, Some(halo), hair),
            );
        }

        // the clusters, each a circle of its count
        let cluster_ground = mix(t.color("foreground"), t.color("card"), 0.86);
        let mut cluster_hit = None;
        for cluster in &clusters {
            let n = cluster.members.len();
            let radius = match n {
                0..10 => 12.0,
                10..50 => 15.0,
                50..150 => 18.0,
                _ => 22.0,
            };
            let hostile = cluster
                .members
                .iter()
                .any(|&i| order[i].0.report.affiliation == TrackAffiliation::Hostile);
            let ring = if hostile {
                Stroke::new(3.0, self.affiliation_color(t, TrackAffiliation::Hostile))
            } else {
                Stroke::new(2.0, t.color("card"))
            };
            shapes.push(circle(cluster.center, radius, cluster_ground, ring));
            // its count over the markers, as the web writes it in the map's overlay
            let galley = small_galley(&ctx, t, &compact(n), true, t.color("card"), true);
            let at = cluster.center - galley.size() / 2.0;
            self.over.push(Shape::galley(at, galley, t.color("card")));
            if self.interactive
                && frame
                    .pointer
                    .is_some_and(|p| p.distance(cluster.center) <= radius + 2.0)
            {
                cluster_hit = Some(cluster);
            }
        }

        // the labels beside the tracks that stand alone, where each is clear
        if self.labels {
            let offset = (drawn_size * 0.75).round() + 4.0;
            let symbol_boxes: Vec<(&str, Rect)> = alone
                .iter()
                .map(|&i| {
                    let (mover, point) = order[i];
                    (
                        mover.report.id.as_str(),
                        Rect::from_center_size(point, vec2(drawn_size, drawn_size)),
                    )
                })
                .collect();
            let mut named: Vec<usize> = alone
                .iter()
                .copied()
                .filter(|&i| order[i].0.report.label.as_deref().is_some_and(|l| !l.is_empty()))
                .collect();
            named.sort_by_key(|&i| selected.as_deref() != Some(order[i].0.report.id.as_str()));
            let mut taken: Vec<Rect> = Vec::new();
            for i in named {
                let (mover, point) = order[i];
                let id = mover.report.id.as_str();
                let chosen = selected.as_deref() == Some(id);
                let text = mover.report.label.as_deref().unwrap_or_default();
                let galley = small_galley(&ctx, t, text, chosen, t.color("foreground"), false);
                let height = galley.size().y.max(16.0);
                let chip = Rect::from_min_size(
                    pos2(point.x + offset, point.y - height / 2.0),
                    vec2(galley.size().x + 8.0, height),
                );
                let clear = chosen
                    || (!taken.iter().any(|other| other.intersects(chip))
                        && !symbol_boxes
                            .iter()
                            .any(|(key, symbol)| *key != id && symbol.intersects(chip)));
                if !clear {
                    continue;
                }
                taken.push(chip);
                self.over
                    .extend(label_chip(t, galley, pos2(point.x + offset, point.y), false, chosen));
            }
            // for the zones' names and the links' measures to keep clear of
            frame.labels.take(LabelRank::Track, taken);
        }

        // where each track is drawn, so the map keeps its selection and a popup finds it
        self.places = order
            .iter()
            .map(|(mover, point)| (mover.report.id.clone(), *point))
            .collect();
        frame.painter.extend(shapes);

        if self.interactive
            && let Some(cluster) = cluster_hit
        {
            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
            // a press on a cluster zooms to its tracks, which the app hands the map
            if frame.ui.input(|i| i.pointer.primary_clicked()) {
                self.zoom = cluster
                    .members
                    .iter()
                    .map(|&i| (order[i].0.drawn.lon, order[i].0.drawn.lat))
                    .fold(None::<[f64; 4]>, |b, (lon, lat)| {
                        Some(match b {
                            None => [lon, lat, lon, lat],
                            Some([w, s, e, n]) => [w.min(lon), s.min(lat), e.max(lon), n.max(lat)],
                        })
                    });
            }
        }
        let lit_on = !still && ((self.effects.halo && selected.is_some()) || self.effects.pulse);
        if busy || (lit_on && !self.movers.is_empty()) {
            frame.keep_moving();
        }
        hovered
    }
}

impl MapLayer for TrackLayer {
    fn paint(&mut self, frame: &LayerFrame<'_>) -> Option<String> {
        self.draw(frame)
    }

    fn paint_over(&mut self, frame: &LayerFrame<'_>) {
        frame.painter.extend(std::mem::take(&mut self.over));
    }

    fn holds(&self, id: &str) -> bool {
        self.movers.contains_key(id)
    }

    fn places(&self) -> Vec<(String, Pos2)> {
        self.places.clone()
    }
}

/// How long the selected track's halo takes to breathe out and in, a new track's ripple to
/// spread, and one pulse under a hostile track, in seconds; and the share of a pulse spent rising.
const BREATH: f64 = 3.2;
const RIPPLE: f64 = 1.8;
const PULSE: f64 = 3.6;
const PULSE_RISE: f64 = 0.14;

/// A paint's opacity, or `or` where the theme lacks it.
fn opacity(t: &Tokens, key: &str, or: f32) -> f32 {
    t.paint(key).and_then(|p| p.opacity).unwrap_or(or)
}

/// A filled circle with an edge.
fn circle(center: Pos2, radius: f32, fill: Color32, stroke: Stroke) -> Shape {
    Shape::Circle(egui::epaint::CircleShape {
        center,
        radius,
        fill,
        stroke,
    })
}

/// A circle `radius` across from its middle, solid in `color` out to `1 - blur` of it, then
/// fading to nothing at its edge, as maplibre's `circle-blur`.
fn soft_circle(center: Pos2, radius: f32, color: Color32, blur: f32) -> Shape {
    const STEPS: usize = 48;
    let inner = radius * (1.0 - blur).max(0.0);
    let mut mesh = Mesh::default();
    mesh.colored_vertex(center, color);
    for i in 0..STEPS {
        let angle = std::f32::consts::TAU * i as f32 / STEPS as f32;
        let dir = vec2(angle.cos(), angle.sin());
        mesh.colored_vertex(center + dir * inner, color);
        mesh.colored_vertex(center + dir * radius, Color32::TRANSPARENT);
    }
    for i in 0..STEPS {
        let j = (i + 1) % STEPS;
        let (a, b) = (1 + 2 * i as u32, 1 + 2 * j as u32);
        mesh.add_triangle(0, a, b);
        mesh.add_triangle(a, a + 1, b + 1);
        mesh.add_triangle(a, b + 1, b);
    }
    Shape::mesh(mesh)
}

/// A trail 2 wide that fades along its length from nothing at its oldest end to `color` at
/// `opacity` at its newest, as the web's `fadeAlong`.
fn faded_line(points: Vec<Pos2>, color: Color32, opacity: f32) -> Shape {
    let mut lengths = vec![0.0_f32];
    for pair in points.windows(2) {
        let last = *lengths.last().unwrap_or(&0.0);
        lengths.push(last + pair[0].distance(pair[1]));
    }
    let total = lengths.last().copied().unwrap_or(0.0).max(1e-3);
    let line = Arc::new((points.clone(), lengths));
    let stroke = PathStroke::new_uv(2.0, move |_, at| {
        let (points, lengths) = &*line;
        let share = progress(points, lengths, at) / total;
        color.gamma_multiply(opacity * fade_at(share))
    });
    Shape::line(points, stroke)
}

/// How far along `points` the point nearest `at` lies.
fn progress(points: &[Pos2], lengths: &[f32], at: Pos2) -> f32 {
    let mut best = (f32::INFINITY, 0.0);
    for (i, pair) in points.windows(2).enumerate() {
        let (a, b) = (pair[0], pair[1]);
        let along = b - a;
        let span = along.length_sq().max(1e-6);
        let share = ((at - a).dot(along) / span).clamp(0.0, 1.0);
        let near = a + along * share;
        let away = near.distance_sq(at);
        if away < best.0 {
            best = (away, lengths[i] + share * span.sqrt());
        }
    }
    best.1
}

/// The fade's opacity a share of the way along: 0, 0.16 at 0.4, 0.5 at 0.75 and full at the end.
fn fade_at(share: f32) -> f32 {
    const STOPS: [(f32, f32); 4] = [(0.0, 0.0), (0.4, 0.16), (0.75, 0.5), (1.0, 1.0)];
    let share = share.clamp(0.0, 1.0);
    for pair in STOPS.windows(2) {
        let ((from, low), (to, high)) = (pair[0], pair[1]);
        if share <= to {
            return low + (share - from) / (to - from) * (high - low);
        }
    }
    1.0
}

/// Tracks gathered within `radius` of one another, each cluster of two or more where its tracks
/// stand on average.
struct Cluster {
    members: Vec<usize>,
    center: Pos2,
}

/// Each track not yet taken gathers every other within `radius` of it, in the order given.
fn gather(order: &[(&Mover, Pos2)], radius: f32) -> Vec<Cluster> {
    let mut taken = vec![false; order.len()];
    let mut clusters = Vec::new();
    for i in 0..order.len() {
        if taken[i] {
            continue;
        }
        let here = order[i].1;
        let members: Vec<usize> = (i..order.len())
            .filter(|&j| !taken[j] && order[j].1.distance(here) <= radius)
            .collect();
        if members.len() < 2 {
            continue;
        }
        for &j in &members {
            taken[j] = true;
        }
        let sum = members
            .iter()
            .fold(vec2(0.0, 0.0), |sum, &j| sum + order[j].1.to_vec2());
        clusters.push(Cluster {
            center: (sum / members.len() as f32).to_pos2(),
            members,
        });
    }
    clusters
}

/// A count as a cluster says it: as it is under a thousand, then 1.2K, 3M.
fn compact(count: usize) -> String {
    let short = |value: f64, unit: &str| {
        let text = format!("{value:.1}");
        format!("{}{unit}", text.trim_end_matches(".0"))
    };
    match count {
        0..1_000 => count.to_string(),
        1_000..1_000_000 => short(count as f64 / 1_000.0, "K"),
        _ => short(count as f64 / 1_000_000.0, "M"),
    }
}

/// Words in `text.2xs`, at medium weight when `medium`, set tight, in tabular figures when
/// `tabular`.
pub(crate) fn small_galley(
    ctx: &egui::Context,
    t: &Tokens,
    text: &str,
    medium: bool,
    color: Color32,
    tabular: bool,
) -> Arc<Galley> {
    let spec = t.text("2xs");
    let mut format = egui::TextFormat {
        font_id: egui::FontId::proportional(spec.size),
        color,
        // leading-tight
        line_height: Some((spec.size * 1.25).round()),
        ..Default::default()
    };
    let wght = if medium { t.weight(Weight::Medium) } else { spec.weight };
    format.coords.push("wght", wght);
    let job = if tabular {
        sokkel_egui::tabular_job(ctx, text, format)
    } else {
        let mut job = egui::text::LayoutJob::default();
        job.append(text, 0.0, format);
        job
    };
    ctx.fonts_mut(|fonts| fonts.layout_job(job))
}

/// A label's chip: the words on the card at 80%, padded 4 across, rounded by `radius-mini`, its
/// left edge at `at` (centered on it with `centered`) and its middle on `at`'s height; a chosen
/// one on the card, ringed 1 in the selection.
pub(crate) fn label_chip(t: &Tokens, galley: Arc<Galley>, at: Pos2, centered: bool, chosen: bool) -> Vec<Shape> {
    let size = galley.size() + vec2(8.0, 0.0);
    let left = if centered { at.x - size.x / 2.0 } else { at.x };
    let chip = Rect::from_min_size(pos2(left, at.y - size.y / 2.0), size);
    let corners = egui::CornerRadius::same(t.length("radius-mini").floor() as u8);
    let mut shapes = Vec::new();
    if chosen {
        shapes.push(Shape::rect_filled(chip, corners, t.color("card")));
        shapes.push(Shape::rect_stroke(
            chip,
            corners,
            Stroke::new(1.0, t.color("map-selection")),
            StrokeKind::Outside,
        ));
    } else {
        shapes.push(Shape::rect_filled(chip, corners, t.color_at("card", 0.8)));
    }
    let color = t.color("foreground");
    shapes.push(Shape::galley(chip.min + vec2(4.0, 0.0), galley, color));
    shapes
}

/// What a layer's next course is reckoned with: whether it moves tracks on, for how long, and
/// how long each settles, in seconds.
#[derive(Clone, Copy, Debug)]
struct Pace {
    moving: bool,
    coast: f64,
    blend: f64,
    transition: f64,
}

/// Where a track was drawn when a report came, with the pace it had.
#[derive(Clone, Copy, Debug)]
struct Was {
    lon: f64,
    lat: f64,
    heading: Option<f64>,
    pace: f64,
}

/// The shortest turn from one heading to another, in degrees, from -180 to 180.
fn turn(from: f64, to: f64) -> f64 {
    (to - from + 180.0).rem_euclid(360.0) - 180.0
}

/// The course a report sets a track on, as the web's `plotCourse`: a track with a speed and a
/// heading goes on along its heading at its speed; any other stands where the report put it. It
/// starts as far off as `was` and sheds that over the blend (or the transition); a moving track
/// drawn ahead of its report waits for its course to reach it rather than move back.
fn plot_course(track: &Track, was: Option<Was>, pace: Pace) -> Course {
    let lat = track.position.0;
    let mut lon = was.map_or(track.position.1, |was| run_on(was.lon, track.position.1));
    if lon.abs() > 270.0 {
        lon -= lon.signum() * 360.0;
    }
    let speed = track.speed.unwrap_or(f64::NAN);
    let headed = track.heading.is_some_and(f32::is_finite);
    let reckoned = pace.moving && headed && speed.is_finite() && speed > 0.0;
    let bearing_now = if headed {
        f64::from(track.heading.unwrap_or(0.0))
    } else {
        0.0
    };
    let along = if reckoned { bearing_now } else { 0.0 };
    let pace_now = if reckoned { speed } else { 0.0 };
    let settle = if reckoned { pace.blend } else { pace.transition };
    let (mut ahead, mut aside, mut turned) = (0.0, 0.0, 0.0);
    if let Some(was) = was
        && settle > 0.0
    {
        let away = distance((lat, lon), (was.lat, was.lon));
        let toward = if away == 0.0 {
            0.0
        } else {
            (bearing((lat, lon), (was.lat, was.lon)) - along).to_radians()
        };
        ahead = away * toward.cos();
        aside = away * toward.sin();
        turned = match (headed, was.heading) {
            (true, Some(heading)) => turn(bearing_now, heading),
            _ => 0.0,
        };
    }
    let most = pace_now.max(was.map_or(0.0, |w| w.pace));
    let hold = reckoned && ahead > 0.0 && ahead <= most * pace.coast;
    let off = ahead != 0.0 || aside != 0.0 || turned != 0.0;
    Course {
        from: (lon, lat),
        bearing: bearing_now,
        pace: pace_now,
        along,
        ahead,
        aside,
        turned,
        hold,
        settle: if off { settle } else { 0.0 },
    }
}

/// Where a course has brought its track `elapsed` seconds after its report, as the web's
/// `courseAt`: on along its heading for at most `coast`, and as much nearer its course as it has
/// settled, easing out.
fn follow(course: &Course, elapsed: f64, coast: f64) -> Drawn {
    let since = elapsed.max(0.0);
    let run = course.pace * since.min(coast);
    let left = if since < course.settle {
        (1.0 - since / course.settle).powi(2)
    } else {
        0.0
    };
    let mut ahead = run + course.ahead * left;
    if course.hold && ahead < course.ahead {
        ahead = course.ahead;
    }
    let aside = course.aside * left;
    let far = ahead.hypot(aside);
    let (lon, lat) = if far == 0.0 {
        course.from
    } else {
        let toward = course.along.to_radians() + aside.atan2(ahead);
        let start = course.from.1.to_radians();
        let angle = far / EARTH_RADIUS;
        let sine = (start.sin() * angle.cos() + start.cos() * angle.sin() * toward.cos()).clamp(-1.0, 1.0);
        let turned = (toward.sin() * angle.sin() * start.cos()).atan2(angle.cos() - start.sin() * sine);
        (course.from.0 + turned.to_degrees(), sine.asin().to_degrees())
    };
    let heading = if left == 0.0 {
        course.bearing
    } else {
        (course.bearing + course.turned * left).rem_euclid(360.0)
    };
    Drawn {
        lon,
        lat,
        heading,
        past: course.pace > 0.0 && ahead > 0.0,
        resting: left == 0.0 && (course.pace == 0.0 || since >= coast),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pace() -> Pace {
        Pace {
            moving: true,
            coast: 60.0,
            blend: 1.0,
            transition: 0.6,
        }
    }

    #[test]
    fn the_scale_follows_the_zoom() {
        assert_eq!(track_scale(2.0), 0.72);
        assert_eq!(track_scale(6.0), 1.0);
        assert_eq!(track_scale(14.0), 1.25);
        assert!((track_scale(8.5) - 1.125).abs() < 1e-6);
    }

    #[test]
    fn a_track_with_a_speed_and_a_heading_coasts_then_stops() {
        let track = Track::new("a", (60.0, 5.0), TrackAffiliation::Friend, TrackKind::Vessel)
            .heading(90.0)
            .speed(10.0);
        let course = plot_course(&track, None, pace());
        let ten = follow(&course, 10.0, 60.0);
        assert!((distance((60.0, 5.0), (ten.lat, ten.lon)) - 100.0).abs() < 0.5);
        assert!(ten.lon > 5.0 && !ten.resting);
        let late = follow(&course, 120.0, 60.0);
        assert!((distance((60.0, 5.0), (late.lat, late.lon)) - 600.0).abs() < 1.0);
        assert!(late.resting);
    }

    #[test]
    fn a_track_drawn_ahead_of_its_report_waits_for_it() {
        let track = Track::new("a", (60.0, 5.0), TrackAffiliation::Friend, TrackKind::Vessel)
            .heading(0.0)
            .speed(10.0);
        // drawn 50 m north of where the report puts it
        let was = Was {
            lon: 5.0,
            lat: 60.0 + 50.0 / 111_195.0,
            heading: Some(0.0),
            pace: 10.0,
        };
        let course = plot_course(&track, Some(was), pace());
        assert!(course.hold);
        let soon = follow(&course, 0.5, 60.0);
        assert!(soon.lat >= was.lat - 1e-9, "it never moves back");
    }

    #[test]
    fn a_still_track_glides_to_its_report() {
        let track = Track::new("a", (60.0, 5.0), TrackAffiliation::Neutral, TrackKind::Other);
        let was = Was {
            lon: 4.9,
            lat: 60.0,
            heading: None,
            pace: 0.0,
        };
        let course = plot_course(&track, Some(was), pace());
        let start = follow(&course, 0.0, 60.0);
        assert!((start.lon - 4.9).abs() < 1e-6);
        let end = follow(&course, 0.6, 60.0);
        assert!((end.lon - 5.0).abs() < 1e-9 && end.resting);
    }

    #[test]
    fn a_turn_is_the_short_way_round() {
        assert_eq!(turn(350.0, 10.0), 20.0);
        assert_eq!(turn(10.0, 350.0), -20.0);
    }

    #[test]
    fn nearby_tracks_gather() {
        let mover = Mover {
            report: Track::new("a", (0.0, 0.0), TrackAffiliation::Friend, TrackKind::Vessel),
            course: plot_course(
                &Track::new("a", (0.0, 0.0), TrackAffiliation::Friend, TrackKind::Vessel),
                None,
                pace(),
            ),
            at: 0.0,
            born: 0.0,
            ripples: false,
            drawn: Drawn {
                lon: 0.0,
                lat: 0.0,
                heading: 0.0,
                past: false,
                resting: true,
            },
        };
        let order = vec![
            (&mover, pos2(0.0, 0.0)),
            (&mover, pos2(10.0, 0.0)),
            (&mover, pos2(200.0, 0.0)),
        ];
        let clusters = gather(&order, 40.0);
        assert_eq!(clusters.len(), 1);
        assert_eq!(clusters[0].members, vec![0, 1]);
        assert_eq!(clusters[0].center, pos2(5.0, 0.0));
    }

    #[test]
    fn counts_are_compact() {
        assert_eq!(compact(240), "240");
        assert_eq!(compact(1_000), "1K");
        assert_eq!(compact(1_260), "1.3K");
    }

    #[test]
    fn a_trail_fades_from_nothing() {
        assert_eq!(fade_at(0.0), 0.0);
        assert!((fade_at(0.4) - 0.16).abs() < 1e-6);
        assert_eq!(fade_at(1.0), 1.0);
    }
}
