//! The simulated cameras, as the web's `sim/world.ts` makes them: what each looks at (a panorama
//! twice as wide as one picture, drawn from a seed), what moves through it (vessels, people and
//! vehicles on loops of their own) and so what the finder sees. Everything is a function of the
//! scene's time in seconds, so the live feeds, the finder's boxes, the alerts and the review all
//! agree, and the review can go back to any moment.
//!
//! The numbers are the web's to the bit: `f64` throughout, `Math.round` rounding a half up, and
//! the seeded generator the clips share (`tidevann_shared::clips::Seeded`).

use std::collections::HashMap;
use std::sync::LazyLock;

use sokkel_egui::{Detection, DetectionSample, PicturePoint, TrackAffiliation};
use tidevann_shared::clips::Seeded;

/// What a camera looks over: water with a quay, or land with a road.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SceneKind {
    Water,
    Land,
}

/// What the finder knows how to see.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Label {
    Vessel,
    Person,
    Vehicle,
}

impl Label {
    pub const ALL: [Label; 3] = [Label::Vessel, Label::Person, Label::Vehicle];

    /// The label as the web writes it.
    pub fn key(self) -> &'static str {
        match self {
            Label::Vessel => "vessel",
            Label::Person => "person",
            Label::Vehicle => "vehicle",
        }
    }

    /// The label as a person reads it.
    pub fn words(self) -> &'static str {
        match self {
            Label::Vessel => "Vessel",
            Label::Person => "Person",
            Label::Vehicle => "Vehicle",
        }
    }

    pub fn from_key(key: &str) -> Option<Label> {
        Label::ALL.into_iter().find(|label| label.key() == key)
    }
}

/// Where a camera stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Place {
    Harbor,
    Juniper,
    Larkspur,
}

impl Place {
    pub const ALL: [Place; 3] = [Place::Harbor, Place::Juniper, Place::Larkspur];

    pub fn key(self) -> &'static str {
        match self {
            Place::Harbor => "harbor",
            Place::Juniper => "juniper",
            Place::Larkspur => "larkspur",
        }
    }

    pub fn words(self) -> &'static str {
        match self {
            Place::Harbor => "Harbor",
            Place::Juniper => "Juniper",
            Place::Larkspur => "Larkspur",
        }
    }
}

/// A camera's view of its panorama: the left and top of the picture in it, and how far in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub x: f64,
    pub y: f64,
    pub zoom: f64,
}

/// The panorama's width, in pictures at zoom 1; its height is one picture.
pub const WIDE: f64 = 2.0;

pub const ZOOM_MAX: f64 = 4.0;

pub const HOME: View = View {
    x: 0.5,
    y: 0.0,
    zoom: 1.0,
};

/// A place a camera that turns keeps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Preset {
    pub id: &'static str,
    pub name: &'static str,
    pub view: View,
}

/// A camera of the watch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub place: Place,
    pub kind: SceneKind,
    pub seed: u32,
    /// Whether the camera turns and zooms.
    pub turns: bool,
    /// Whether it runs on a battery, resting asleep until someone wakes it.
    pub battery: bool,
    pub presets: &'static [Preset],
}

/// The colors the movers are painted in: what the picture shows, not the interface, so the scene's
/// own and not tokens.
pub const PALETTE: [&str; 8] = [
    "#d9dde3", "#c2462e", "#2f5d8a", "#e2b33c", "#3b7a57", "#8a4f9e", "#f0efe9", "#4a4f57",
];

pub const CAMERAS: [CameraSpec; 6] = [
    CameraSpec {
        id: "harbor-quay",
        name: "Harbor quay",
        place: Place::Harbor,
        kind: SceneKind::Water,
        seed: 11,
        turns: true,
        battery: false,
        presets: &[
            Preset {
                id: "mouth",
                name: "Harbor mouth",
                view: View {
                    x: 1.0,
                    y: 0.0,
                    zoom: 1.0,
                },
            },
            Preset {
                id: "berth",
                name: "Berth 2",
                view: View {
                    x: 0.2,
                    y: 0.35,
                    zoom: 2.0,
                },
            },
        ],
    },
    CameraSpec {
        id: "harbor-gate",
        name: "Harbor gate",
        place: Place::Harbor,
        kind: SceneKind::Land,
        seed: 23,
        turns: true,
        battery: false,
        presets: &[
            Preset {
                id: "gate",
                name: "Gate",
                view: View {
                    x: 0.8,
                    y: 0.4,
                    zoom: 2.5,
                },
            },
            Preset {
                id: "road",
                name: "Road",
                view: View {
                    x: 0.0,
                    y: 0.0,
                    zoom: 1.0,
                },
            },
        ],
    },
    CameraSpec {
        id: "juniper-dock",
        name: "Juniper dock",
        place: Place::Juniper,
        kind: SceneKind::Water,
        seed: 37,
        turns: false,
        battery: false,
        presets: &[],
    },
    CameraSpec {
        id: "juniper-yard",
        name: "Juniper yard",
        place: Place::Juniper,
        kind: SceneKind::Land,
        seed: 41,
        turns: false,
        battery: true,
        presets: &[],
    },
    CameraSpec {
        id: "larkspur-road",
        name: "Larkspur road",
        place: Place::Larkspur,
        kind: SceneKind::Land,
        seed: 53,
        turns: true,
        battery: false,
        presets: &[Preset {
            id: "bend",
            name: "The bend",
            view: View {
                x: 1.0,
                y: 0.3,
                zoom: 2.0,
            },
        }],
    },
    CameraSpec {
        id: "larkspur-pier",
        name: "Larkspur pier",
        place: Place::Larkspur,
        kind: SceneKind::Water,
        seed: 67,
        turns: false,
        battery: false,
        presets: &[],
    },
];

pub fn camera_of(id: &str) -> Option<&'static CameraSpec> {
    CAMERAS.iter().find(|camera| camera.id == id)
}

/// Where the ground meets the sky or the water, as a share of the picture's height.
pub const HORIZON: f64 = 0.38;

/// `Math.round`: a half up.
pub fn js_round(value: f64) -> f64 {
    let floor = value.floor();
    if value - floor >= 0.5 { floor + 1.0 } else { floor }
}

/// One thing that moves through a scene: on a path it walks once a cycle, seen for part of it.
#[derive(Clone, Debug, PartialEq)]
pub struct Mover {
    pub id: String,
    pub label: Label,
    /// The path's corners in the panorama: x across 0 to WIDE, y down 0 to 1, at the thing's foot.
    pub path: Vec<[f64; 2]>,
    /// Seconds a cycle lasts, and when in it the passage starts and how long it takes.
    pub period: f64,
    pub start: f64,
    pub duration: f64,
    /// Its size at zoom 1, in shares of the picture.
    pub w: f64,
    pub h: f64,
    pub color: &'static str,
}

/// What a mover is before it has its id, label and color.
struct Shape {
    path: Vec<[f64; 2]>,
    period: f64,
    start: f64,
    duration: f64,
    w: f64,
    h: f64,
}

/// The movers of a scene, made from its seed, in the web's order of draws.
pub fn movers_of(camera: &CameraSpec) -> Vec<Mover> {
    let mut random = Seeded::new(camera.seed);
    let mut movers = Vec::new();
    let mut add = |random: &mut Seeded, label: Label, count: usize, make: &dyn Fn(&mut Seeded) -> Shape| {
        for index in 0..count {
            // the color is drawn before the rest, as the web's object spread reads `color()` first
            let color = PALETTE[(random.next() * PALETTE.len() as f64).floor() as usize];
            let shape = make(random);
            movers.push(Mover {
                id: format!("{}{}", &label.key()[..1], index + 1),
                label,
                path: shape.path,
                period: shape.period,
                start: shape.start,
                duration: shape.duration,
                w: shape.w,
                h: shape.h,
                color,
            });
        }
    };
    fn between(random: &mut Seeded, low: f64, high: f64) -> f64 {
        low + random.next() * (high - low)
    }
    match camera.kind {
        SceneKind::Water => {
            add(&mut random, Label::Vessel, 3, &|random| {
                let y = between(random, 0.5, 0.68);
                let leftward = random.next() < 0.5;
                let period = js_round(between(random, 420.0, 900.0));
                let path = if leftward {
                    vec![[WIDE + 0.3, y], [-0.3, y + between(random, -0.05, 0.05)]]
                } else {
                    vec![[-0.3, y], [WIDE + 0.3, y + between(random, -0.05, 0.05)]]
                };
                let start = js_round(between(random, 0.0, period));
                let duration = js_round(between(random, 110.0, 180.0));
                let w = between(random, 0.16, 0.26);
                let h = between(random, 0.07, 0.11);
                Shape {
                    path,
                    period,
                    start,
                    duration,
                    w,
                    h,
                }
            });
            add(&mut random, Label::Person, 4, &|random| {
                let period = js_round(between(random, 300.0, 720.0));
                let y = between(random, 0.86, 0.95);
                let from = between(random, -0.1, 0.4);
                let path = vec![
                    [from, y],
                    [from + between(random, 0.6, 1.4), y],
                    [from + between(random, 0.2, 0.6), y - 0.03],
                ];
                let start = js_round(between(random, 0.0, period));
                let duration = js_round(between(random, 40.0, 80.0));
                Shape {
                    path,
                    period,
                    start,
                    duration,
                    w: 0.025,
                    h: 0.11,
                }
            });
        }
        SceneKind::Land => {
            add(&mut random, Label::Vehicle, 4, &|random| {
                let period = js_round(between(random, 60.0, 180.0));
                let lane = random.next() < 0.5;
                let y = if lane { 0.66 } else { 0.76 };
                let path = if lane {
                    vec![[WIDE + 0.2, y], [-0.2, y]]
                } else {
                    vec![[-0.2, y], [WIDE + 0.2, y]]
                };
                let start = js_round(between(random, 0.0, period));
                let duration = js_round(between(random, 14.0, 26.0));
                let w = between(random, 0.1, 0.14);
                let h = between(random, 0.07, 0.09);
                Shape {
                    path,
                    period,
                    start,
                    duration,
                    w,
                    h,
                }
            });
            add(&mut random, Label::Person, 5, &|random| {
                let period = js_round(between(random, 360.0, 900.0));
                let y = between(random, 0.88, 0.96);
                let from = between(random, 0.0, 1.6);
                let to = (WIDE - 0.05).min(0.05_f64.max(from + between(random, -0.8, 0.8)));
                let path = vec![[from, y], [(from + to) / 2.0, 0.58], [to, y]];
                let start = js_round(between(random, 0.0, period));
                let duration = js_round(between(random, 35.0, 70.0));
                Shape {
                    path,
                    period,
                    start,
                    duration,
                    w: 0.025,
                    h: 0.12,
                }
            });
        }
    }
    movers
}

static MOVERS: LazyLock<HashMap<&'static str, Vec<Mover>>> =
    LazyLock::new(|| CAMERAS.iter().map(|camera| (camera.id, movers_of(camera))).collect());

/// Where a mover is at `t`, at its foot in the panorama, which passage it is on and how far along;
/// nothing while it is out of sight.
fn place_of(mover: &Mover, t: f64) -> Option<(f64, f64, f64)> {
    let cycle = ((t - mover.start) / mover.period).floor();
    let into = t - mover.start - cycle * mover.period;
    if into < 0.0 || into > mover.duration {
        return None;
    }
    let share = into / mover.duration;
    let legs = (mover.path.len() - 1) as f64;
    let along = share * legs;
    let leg = (legs - 1.0).min(along.floor());
    let [ax, ay] = mover.path[leg as usize];
    let [bx, by] = mover.path[leg as usize + 1];
    let part = along - leg;
    Some((ax + (bx - ax) * part, ay + (by - ay) * part, cycle))
}

/// How big a thing at foot height `y` looks: nearer the camera, larger.
fn depth(y: f64) -> f64 {
    0.45 + ((y - HORIZON) / (1.0 - HORIZON)) * 0.75
}

/// A thing in sight at a moment, in the panorama: its box and where its foot stands.
#[derive(Clone, Debug, PartialEq)]
pub struct Seen {
    pub id: String,
    pub mover: String,
    pub label: Label,
    pub color: &'static str,
    /// The box, in the panorama's units (x as a share of its width).
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub foot: [f64; 2],
}

/// Everything in sight in a camera's panorama at `t`.
pub fn seen_at(camera: &str, t: f64) -> Vec<Seen> {
    let mut seen = Vec::new();
    for mover in MOVERS.get(camera).map(Vec::as_slice).unwrap_or_default() {
        let Some((x, y, passage)) = place_of(mover, t) else {
            continue;
        };
        let scale = depth(y);
        let w = (mover.w * scale) / WIDE;
        let h = mover.h * scale;
        seen.push(Seen {
            // Short enough to read on a tag; a passage's number comes round again only after a
            // thousand of them.
            id: format!("{}-{}", mover.id, ((passage % 1000.0) + 1000.0) % 1000.0),
            mover: mover.id.clone(),
            label: mover.label,
            color: mover.color,
            x: x / WIDE - w / 2.0,
            y: y - h,
            w,
            h,
            foot: [x, y],
        });
    }
    seen
}

/// A panorama point (x across 0 to WIDE) as a share of the picture the view shows.
pub fn to_picture(view: View, [x, y]: [f64; 2]) -> [f64; 2] {
    [(x - view.x) * view.zoom, (y - view.y) * view.zoom]
}

/// A share of the picture as a panorama point.
pub fn to_panorama(view: View, [x, y]: [f64; 2]) -> [f64; 2] {
    [x / view.zoom + view.x, y / view.zoom + view.y]
}

/// A view kept inside the panorama.
pub fn clamp_view(view: View) -> View {
    let zoom = ZOOM_MAX.min(1.0_f64.max(view.zoom));
    let size = 1.0 / zoom;
    View {
        zoom,
        x: (WIDE - size).min(0.0_f64.max(view.x)),
        y: (1.0 - size).min(0.0_f64.max(view.y)),
    }
}

/// A box in shares of the picture, at a moment, with how sure the finder was.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    pub t: f64,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub confidence: f64,
}

/// A seen box as the view shows it, in shares of the picture: left, top, width and height;
/// nothing when it is out of the picture.
fn in_view(view: View, seen: &Seen) -> Option<[f64; 4]> {
    let [x, y] = to_picture(view, [seen.x * WIDE, seen.y]);
    let w = seen.w * WIDE * view.zoom;
    let h = seen.h * view.zoom;
    if x + w < 0.0 || y + h < 0.0 || x > 1.0 || y > 1.0 {
        return None;
    }
    Some([x, y, w, h])
}

/// How sure the finder is of a thing at a moment: steady for its passage, wavering a little.
pub fn confidence(id: &str, t: f64) -> f64 {
    let mut hash: u32 = 0;
    for unit in id.encode_utf16() {
        hash = hash.wrapping_mul(31).wrapping_add(u32::from(unit));
    }
    let base = 0.72 + f64::from(hash % 23) / 100.0;
    js_round(0.99_f64.min(base + (t * 0.7 + f64::from(hash)).sin() * 0.03) * 100.0) / 100.0
}

/// One thing the finder saw over a span, every moment it was in the view.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub id: String,
    pub label: Label,
    pub samples: Vec<Sample>,
}

impl Found {
    /// As the core's detection: its label's words, of an unknown affiliation.
    pub fn detection(&self) -> Detection {
        Detection::new(
            self.id.clone(),
            self.samples
                .iter()
                .map(|s| {
                    DetectionSample::new(s.t, s.x as f32, s.y as f32, s.w as f32, s.h as f32)
                        .confidence(s.confidence as f32)
                })
                .collect(),
        )
        .label(self.label.key())
        .affiliation(TrackAffiliation::Unknown)
    }
}

/// What the finder sees between `from` and `to` in a view, sampled every `step` seconds, in the
/// order each was first seen.
pub fn detections_between(camera: &str, view: View, from: f64, to: f64, step: f64) -> Vec<Found> {
    let mut found: Vec<Found> = Vec::new();
    let mut t = (from / step).ceil() * step;
    while t <= to {
        for seen in seen_at(camera, t) {
            let Some([x, y, w, h]) = in_view(view, &seen) else {
                continue;
            };
            let sample = Sample {
                t,
                x,
                y,
                w,
                h,
                confidence: confidence(&seen.id, t),
            };
            match found.iter_mut().find(|one| one.id == seen.id) {
                Some(one) => one.samples.push(sample),
                None => found.push(Found {
                    id: seen.id,
                    label: seen.label,
                    samples: vec![sample],
                }),
            }
        }
        t += step;
    }
    found
}

/// How many things the finder sees in a view at `t`.
pub fn count_at(camera: &str, view: View, t: f64) -> usize {
    seen_at(camera, t)
        .iter()
        .filter(|seen| in_view(view, seen).is_some())
        .count()
}

/// A building along a land scene's far side: where across the panorama, its size and color.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Building {
    pub x: f64,
    pub w: f64,
    pub h: f64,
    pub color: &'static str,
}

/// The fixed things a land scene holds: buildings along the far side.
pub fn buildings_of(camera: &CameraSpec) -> Vec<Building> {
    let mut random = Seeded::new(camera.seed * 7);
    let mut out = Vec::new();
    let mut x = -0.05;
    while x < WIDE {
        let w = 0.08 + random.next() * 0.16;
        let h = 0.08 + random.next() * 0.2;
        let color = if random.next() < 0.5 { "#6b7079" } else { "#8a7f72" };
        out.push(Building { x, w, h, color });
        x += 0.12 + random.next() * 0.2;
    }
    out
}

pub static BUILDINGS: LazyLock<HashMap<&'static str, Vec<Building>>> =
    LazyLock::new(|| CAMERAS.iter().map(|camera| (camera.id, buildings_of(camera))).collect());

/// How light the day is at `t`: 1 at noon, low at night.
pub fn daylight(t: f64) -> f64 {
    let hours = (((t / 3600.0) % 24.0) + 24.0) % 24.0;
    0.35 + 0.65 * 0.0_f64.max(((hours - 6.0) / 12.0 * std::f64::consts::PI).sin())
}

/// A panorama point as the picture zones take it.
pub fn point(p: [f64; 2]) -> PicturePoint {
    [p[0] as f32, p[1] as f32]
}
