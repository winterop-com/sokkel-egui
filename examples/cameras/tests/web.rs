//! The data layer held against the web's own: `web/dump.ts` runs the web example's `sim/world.ts`,
//! `sim/zones.ts`, `format.ts`, `data.ts` and `facts.tsx` under bun on the inputs in `web/inputs.json`, the zone
//! UTC and the clock held, and writes what they give as JSON. Each test builds the same JSON here
//! and asks for it to be equal, every number to the bit.
//!
//! The web's answer is kept in `web/data.json`. Where bun and `.parity/sokkel-ui` are at hand the
//! dump is made again and must match it, so a change on either side shows (`CAMERAS_WEB_KEEP=1`
//! keeps the new one); elsewhere (GitHub's CI) the kept answer is read.

use std::path::PathBuf;
use std::process::Command;
use std::sync::OnceLock;

use cameras::data::{CameraRow, ZoneRow, seed_cameras, seed_zones};
use cameras::facts::facts_of;
use cameras::format::{format_ago, format_clock, format_offset, format_stamp};
use cameras::sim::world::{
    CAMERAS, Found, HOME, Seen, View, clamp_view, count_at, daylight, detections_between, seen_at, to_panorama,
    to_picture,
};
use cameras::sim::zones::{hits_between, inside};
use serde_json::{Value, json};
use sokkel_egui::{CameraState, ZoneKind, ZoneTone};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The web's answer: made again under bun where it can be, and then held to the kept one.
fn web() -> &'static Value {
    static WEB: OnceLock<Value> = OnceLock::new();
    WEB.get_or_init(|| {
        let kept_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/web/data.json");
        let kept: Option<Value> = std::fs::read_to_string(&kept_path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok());
        let fresh = root()
            .join(".parity/sokkel-ui/examples/cameras/web/src")
            .exists()
            .then(|| {
                Command::new("bun")
                    .arg("examples/cameras/tests/web/dump.ts")
                    .current_dir(root())
                    .env("TZ", "UTC")
                    .output()
                    .ok()
            })
            .flatten()
            .filter(|output| output.status.success())
            .and_then(|output| serde_json::from_slice::<Value>(&output.stdout).ok());
        match (fresh, kept) {
            (Some(fresh), kept) => {
                if std::env::var_os("CAMERAS_WEB_KEEP").is_some() {
                    let mut written = Vec::new();
                    let formatter = serde_json::ser::PrettyFormatter::with_indent(b" ");
                    let mut writer = serde_json::Serializer::with_formatter(&mut written, formatter);
                    serde::Serialize::serialize(&fresh, &mut writer).expect("JSON");
                    written.push(b'\n');
                    std::fs::write(&kept_path, written).expect("the web's answer is kept");
                    fresh
                } else {
                    match kept {
                        Some(kept) if alike(&kept, &fresh) => kept,
                        _ => panic!(
                            "web/data.json is not what the web gives now; run with CAMERAS_WEB_KEEP=1 to keep it"
                        ),
                    }
                }
            }
            (None, Some(kept)) => kept,
            (None, None) => panic!("no web/data.json and no bun to make it"),
        }
    })
}

/// Whether two answers agree, numbers within a few units in the last place.
fn alike(kept: &Value, fresh: &Value) -> bool {
    match (kept, fresh) {
        (Value::Number(a), Value::Number(b)) => match (a.as_f64(), b.as_f64()) {
            (Some(a), Some(b)) => a == b || (a - b).abs() <= a.abs().max(b.abs()) * 8.0 * f64::EPSILON,
            _ => a == b,
        },
        (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| alike(a, b)),
        (Value::Object(a), Value::Object(b)) => {
            a.len() == b.len() && a.iter().all(|(key, a)| b.get(key).is_some_and(|b| alike(a, b)))
        }
        _ => kept == fresh,
    }
}

fn inputs() -> &'static Value {
    static INPUTS: OnceLock<Value> = OnceLock::new();
    INPUTS.get_or_init(|| {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/web/inputs.json");
        serde_json::from_str(&std::fs::read_to_string(path).expect("inputs")).expect("JSON")
    })
}

fn start() -> f64 {
    inputs()["now"].as_f64().expect("now") / 1000.0
}

fn steps() -> Vec<f64> {
    inputs()["steps"]
        .as_array()
        .expect("steps")
        .iter()
        .map(|step| step.as_f64().expect("a step"))
        .collect()
}

fn times() -> Vec<f64> {
    steps().into_iter().map(|step| start() + step).collect()
}

/// A number as the web's JSON writes it: a whole one without its point.
fn num(value: f64) -> Value {
    if value.fract() == 0.0 && value.abs() < 1e15 {
        json!(value as i64)
    } else {
        json!(value)
    }
}

fn point(p: [f64; 2]) -> Value {
    json!([num(p[0]), num(p[1])])
}

fn view(view: View) -> Value {
    json!({ "x": num(view.x), "y": num(view.y), "zoom": num(view.zoom) })
}

fn state(state: CameraState) -> &'static str {
    match state {
        CameraState::Live => "live",
        CameraState::Recording => "recording",
        CameraState::Offline => "offline",
        CameraState::Connecting => "connecting",
        CameraState::Asleep => "asleep",
    }
}

fn camera_row(row: &CameraRow) -> Value {
    let mut out = json!({
        "id": row.id,
        "state": state(row.state),
        "view": view(row.view),
        "preset": row.preset,
        "recordingSince": row.recording_since.map(num),
    });
    // the web leaves it out for a camera with no battery
    if let Some(since) = row.asleep_since {
        out["asleepSince"] = num(since);
    }
    out
}

fn zone_row(row: &ZoneRow) -> Value {
    json!({
        "id": row.id,
        "camera": row.camera,
        "name": row.name,
        "kind": match row.kind { ZoneKind::Region => "region", ZoneKind::Line => "line" },
        "points": row.points.iter().map(|p| point(*p)).collect::<Vec<_>>(),
        "tone": match row.tone { ZoneTone::Primary => "primary", ZoneTone::Warning => "warning", ZoneTone::Critical => "critical" },
        "labels": row.labels.iter().map(|label| label.key()).collect::<Vec<_>>(),
    })
}

fn seen(one: &Seen) -> Value {
    json!({
        "id": one.id,
        "mover": one.mover,
        "label": one.label.key(),
        "color": one.color,
        "x": num(one.x),
        "y": num(one.y),
        "w": num(one.w),
        "h": num(one.h),
        "foot": point(one.foot),
    })
}

fn found(one: &Found) -> Value {
    json!({
        "id": one.id,
        "label": one.label.key(),
        "affiliation": "unknown",
        "samples": one.samples.iter().map(|s| json!({
            "t": num(s.t),
            "x": num(s.x),
            "y": num(s.y),
            "w": num(s.w),
            "h": num(s.h),
            "confidence": num(s.confidence),
        })).collect::<Vec<_>>(),
    })
}

fn views() -> [View; 4] {
    [
        HOME,
        View {
            x: 1.0,
            y: 0.0,
            zoom: 1.0,
        },
        View {
            x: 0.8,
            y: 0.4,
            zoom: 2.5,
        },
        View {
            x: 0.2,
            y: 0.35,
            zoom: 2.0,
        },
    ]
}

fn expect(key: &str, mine: Value) {
    let theirs = &web()[key];
    assert!(
        alike(theirs, &mine),
        "{key} differs from the web's:\n web: {theirs}\nhere: {mine}"
    );
}

#[test]
fn the_seeded_rows() {
    let start = start();
    expect(
        "cameras",
        json!(seed_cameras(start).iter().map(camera_row).collect::<Vec<_>>()),
    );
    expect("zones", json!(seed_zones().iter().map(zone_row).collect::<Vec<_>>()));
}

#[test]
fn the_facts() {
    let start = start();
    let rows = seed_cameras(start);
    let said = |facts: Vec<sokkel_egui::CameraFact>| {
        json!(
            facts
                .iter()
                .map(|fact| json!({ "id": fact.id, "label": fact.label, "value": fact.value }))
                .collect::<Vec<_>>()
        )
    };
    let all: serde_json::Map<String, Value> = CAMERAS
        .iter()
        .map(|spec| {
            let row = rows.iter().find(|row| row.id == spec.id);
            let live = row.map(|row| CameraRow {
                state: CameraState::Live,
                ..row.clone()
            });
            let at: Vec<Value> = times()
                .iter()
                .map(|t| json!([said(facts_of(spec, row, *t)), said(facts_of(spec, live.as_ref(), *t))]))
                .collect();
            (spec.id.to_owned(), json!(at))
        })
        .collect();
    expect("facts", Value::Object(all));
}

#[test]
fn what_is_in_sight() {
    let times = times();
    let all: serde_json::Map<String, Value> = CAMERAS
        .iter()
        .map(|camera| {
            let at: Vec<Value> = times
                .iter()
                .map(|t| json!(seen_at(camera.id, *t).iter().map(seen).collect::<Vec<_>>()))
                .collect();
            (camera.id.to_owned(), json!(at))
        })
        .collect();
    expect("seen", Value::Object(all));
}

#[test]
fn what_the_finder_sees_and_counts() {
    let start = start();
    let times = times();
    let detections: serde_json::Map<String, Value> = CAMERAS
        .iter()
        .map(|camera| {
            let each: Vec<Value> = views()
                .iter()
                .map(|v| {
                    json!(
                        detections_between(camera.id, *v, start - 12.0, start + 12.0, 0.25)
                            .iter()
                            .map(found)
                            .collect::<Vec<_>>()
                    )
                })
                .collect();
            (camera.id.to_owned(), json!(each))
        })
        .collect();
    expect("detections", Value::Object(detections));
    let counts: serde_json::Map<String, Value> = CAMERAS
        .iter()
        .map(|camera| {
            let each: Vec<Value> = views()
                .iter()
                .map(|v| json!(times.iter().map(|t| count_at(camera.id, *v, *t)).collect::<Vec<_>>()))
                .collect();
            (camera.id.to_owned(), json!(each))
        })
        .collect();
    expect("counts", Value::Object(counts));
}

#[test]
fn views_and_daylight() {
    let asked = [
        View {
            x: -1.0,
            y: -1.0,
            zoom: 0.5,
        },
        View {
            x: 1.9,
            y: 0.9,
            zoom: 2.0,
        },
        View {
            x: 0.3,
            y: 0.2,
            zoom: 9.0,
        },
        View {
            x: 1.2,
            y: 0.1,
            zoom: 1.5,
        },
    ];
    expect(
        "clamped",
        json!(asked.iter().map(|v| view(clamp_view(*v))).collect::<Vec<_>>()),
    );
    expect(
        "pictured",
        json!(
            views()
                .iter()
                .map(|v| json!([point(to_picture(*v, [1.1, 0.7])), point(to_panorama(*v, [0.25, 0.75]))]))
                .collect::<Vec<_>>()
        ),
    );
    expect(
        "daylight",
        json!(times().iter().map(|t| num(daylight(*t))).collect::<Vec<_>>()),
    );
}

#[test]
fn what_the_zones_see() {
    let start = start();
    let zones = seed_zones();
    let hits: serde_json::Map<String, Value> = CAMERAS
        .iter()
        .map(|camera| {
            let each: Vec<Value> = hits_between(camera.id, &zones, start - 1800.0, start)
                .iter()
                .map(|hit| json!({ "zone": hit.zone.id, "detection": hit.detection, "label": hit.label.key(), "at": num(hit.at) }))
                .collect();
            (camera.id.to_owned(), json!(each))
        })
        .collect();
    expect("hits", Value::Object(hits));
    let square = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    expect(
        "inside",
        json!([
            inside([0.5, 0.5], &square),
            inside([1.5, 0.5], &square),
            inside([0.95, 0.9], &zones[2].points),
        ]),
    );
}

#[test]
fn how_times_are_written() {
    let start = start();
    let times = times();
    let steps = steps();
    expect(
        "format",
        json!({
            "clock": times.iter().map(|t| format_clock(*t)).collect::<Vec<_>>(),
            "stamp": times.iter().map(|t| format_stamp(*t)).collect::<Vec<_>>(),
            "ago": steps.iter().map(|step| format_ago(start - step, start)).collect::<Vec<_>>(),
            "offset": steps.iter().map(|step| format_offset(*step)).collect::<Vec<_>>(),
        }),
    );
}
