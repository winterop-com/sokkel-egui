//! What the watch keeps on the simulated backend, as the web's `data.ts` and `watch.tsx` keep it:
//! each camera's state and view, the zones drawn on them, the alerts they raised and the tags
//! people on watch put on what the finder saw, on the shared backend's held clock
//! (`tidevann_shared::backend`). The pictures themselves, and everything in them, come from the
//! scenes in `sim::world`.
//!
//! The zones are watched once a second as the clock moves, over the rows as the pages last heard
//! them, from where they were last watched (`checked`, kept between visits) up to the second: a
//! visit raises what happened while it was away, and only an alert raised now is told.

use std::collections::{BTreeSet, HashMap};

use sokkel_egui::{CameraState, ZoneKind, ZoneTone};
use tidevann_shared::backend::{self, Clock, Row};

use crate::settings::Settings;
use crate::sim::world::{CAMERAS, HOME, Label, View, clamp_view};
use crate::sim::zones::hits_between;

/// Who is on watch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Person {
    Ada,
    Grace,
    Linus,
    Margaret,
}

impl Person {
    pub fn key(self) -> &'static str {
        match self {
            Person::Ada => "ada",
            Person::Grace => "grace",
            Person::Linus => "linus",
            Person::Margaret => "margaret",
        }
    }
}

/// Who is on watch here.
pub const ME: Person = Person::Ada;

/// A camera as the watch keeps it: its state, where it looks, and since when it records.
#[derive(Clone, Debug, PartialEq)]
pub struct CameraRow {
    pub id: String,
    pub state: CameraState,
    pub view: View,
    /// The preset it stands at, until it is turned by hand.
    pub preset: Option<String>,
    /// Since when it has recorded, in scene seconds; none while it does not.
    pub recording_since: Option<f64>,
    /// Since when a battery camera has rested, in scene seconds: its last picture is from then.
    pub asleep_since: Option<f64>,
}

/// A zone on a camera's picture, its corners in the camera's panorama so it stays put as the
/// camera turns.
#[derive(Clone, Debug, PartialEq)]
pub struct ZoneRow {
    pub id: String,
    pub camera: String,
    pub name: String,
    pub kind: ZoneKind,
    pub points: Vec<[f64; 2]>,
    /// Primary only counts what enters; warning and critical raise an alert.
    pub tone: ZoneTone,
    /// What it watches for.
    pub labels: Vec<Label>,
}

/// An alert's tone: a zone that raises alerts is one or the other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlertTone {
    Warning,
    Critical,
}

/// An alert a zone raised: what entered or crossed it, and when.
#[derive(Clone, Debug, PartialEq)]
pub struct AlertRow {
    pub id: String,
    pub camera: String,
    pub zone: String,
    pub zone_name: String,
    pub tone: AlertTone,
    /// The finder's detection, which the review and the sightings know it by.
    pub detection: String,
    pub label: Label,
    /// Scene seconds.
    pub at: f64,
    pub read: bool,
    /// Who took it, once someone has.
    pub acknowledged_by: Option<Person>,
}

/// What people on watch said of something the finder saw.
#[derive(Clone, Debug, PartialEq)]
pub struct MarkRow {
    /// The camera and the detection: `harbor-gate/p2-418`.
    pub id: String,
    pub tags: Vec<String>,
}

impl Row for CameraRow {
    fn id(&self) -> &str {
        &self.id
    }
}

impl Row for ZoneRow {
    fn id(&self) -> &str {
        &self.id
    }
}

impl Row for AlertRow {
    fn id(&self) -> &str {
        &self.id
    }
}

impl Row for MarkRow {
    fn id(&self) -> &str {
        &self.id
    }
}

/// The backend's collections, by the names the web gives them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Name {
    Cameras,
    Zones,
    Alerts,
    Marks,
}

impl backend::Name for Name {
    fn key(self) -> &'static str {
        match self {
            Name::Cameras => "cameras",
            Name::Zones => "zones",
            Name::Alerts => "alerts",
            Name::Marks => "marks",
        }
    }
}

pub type Collection<T> = backend::Collection<T, Name>;

/// What a timer on the watch's clock does when it fires.
#[derive(Clone, Debug, PartialEq)]
pub enum Job {
    /// A collection's rows told to the pages, after a change or a list.
    Tell(Name),
    /// A camera that was connecting records again.
    Reconnected(String),
    /// A battery camera that was woken comes on live.
    Woke(String),
    /// A woken battery camera rests again, unless someone set it recording.
    Rested(String),
}

/// How long a battery camera stays awake once woken, in seconds, before it rests again.
pub const AWAKE: f64 = 120.0;

/// How many alerts the watch keeps; the oldest go first.
pub const KEEP_ALERTS: usize = 300;

/// How far back a camera's recording reaches, in seconds.
pub const KEPT: f64 = 30.0 * 60.0;

/// The tags offered on a sighting.
pub const TAG_SUGGESTIONS: [&str; 10] = [
    "staff",
    "visitor",
    "delivery",
    "pilot boat",
    "ferry",
    "fishing",
    "after hours",
    "checked",
    "false alarm",
    "follow up",
];

/// The cameras as the watch starts them, `start` the moment the watch opened.
pub fn seed_cameras(start: f64) -> Vec<CameraRow> {
    CAMERAS
        .iter()
        .map(|camera| {
            let off = camera.id == "larkspur-pier";
            CameraRow {
                id: camera.id.to_owned(),
                state: if off {
                    CameraState::Offline
                } else if camera.battery {
                    CameraState::Asleep
                } else {
                    CameraState::Recording
                },
                view: HOME,
                preset: None,
                recording_since: (!off && camera.id != "juniper-yard").then_some(start - 3.0 * 3600.0),
                asleep_since: camera.battery.then_some(start - 600.0),
            }
        })
        .collect()
}

fn zone(
    id: &str,
    camera: &str,
    name: &str,
    kind: ZoneKind,
    points: &[[f64; 2]],
    tone: ZoneTone,
    label: Label,
) -> ZoneRow {
    ZoneRow {
        id: id.to_owned(),
        camera: camera.to_owned(),
        name: name.to_owned(),
        kind,
        points: points.to_vec(),
        tone,
        labels: vec![label],
    }
}

/// Where the watch's own zones start, in each camera's panorama (x across 0 to 2, y down 0 to 1).
pub fn seed_zones() -> Vec<ZoneRow> {
    use Label::{Person, Vehicle, Vessel};
    use ZoneKind::{Line, Region};
    use ZoneTone::{Critical, Primary, Warning};
    vec![
        zone(
            "quay-edge",
            "harbor-quay",
            "Quay edge",
            Region,
            &[[0.9, 0.8], [1.2, 0.8], [1.2, 0.98], [0.9, 0.98]],
            Warning,
            Person,
        ),
        zone(
            "harbor-mouth",
            "harbor-quay",
            "Harbor mouth",
            Line,
            &[[1.3, 0.45], [1.3, 0.75]],
            Warning,
            Vessel,
        ),
        zone(
            "gate",
            "harbor-gate",
            "Gate",
            Region,
            &[[0.9, 0.84], [1.25, 0.84], [1.3, 0.99], [0.85, 0.99]],
            Critical,
            Person,
        ),
        zone(
            "gate-line",
            "harbor-gate",
            "Gate line",
            Line,
            &[[1.05, 0.6], [1.05, 0.82]],
            Primary,
            Vehicle,
        ),
        zone(
            "dock",
            "juniper-dock",
            "Dock",
            Region,
            &[[0.3, 0.82], [0.7, 0.82], [0.7, 0.98], [0.3, 0.98]],
            Primary,
            Person,
        ),
        zone(
            "yard",
            "juniper-yard",
            "Yard",
            Region,
            &[[0.7, 0.86], [1.3, 0.86], [1.3, 0.99], [0.7, 0.99]],
            Warning,
            Person,
        ),
        zone(
            "turnoff",
            "larkspur-road",
            "Turnoff",
            Line,
            &[[0.9, 0.6], [0.9, 0.82]],
            Primary,
            Vehicle,
        ),
        zone(
            "pier-end",
            "larkspur-pier",
            "Pier end",
            Region,
            &[[1.2, 0.8], [1.6, 0.8], [1.6, 0.98], [1.2, 0.98]],
            Critical,
            Person,
        ),
    ]
}

/// Whether a camera sends a picture.
pub fn sending(row: Option<&CameraRow>) -> bool {
    matches!(
        row.map(|row| row.state),
        Some(CameraState::Live | CameraState::Recording)
    )
}

/// The watch as every page reads it: the clock, the rows the backend keeps, the zones' alerts
/// and where each camera looks now.
#[derive(Clone, Debug)]
pub struct Watch {
    pub clock: Clock<Job>,
    pub cameras: Collection<CameraRow>,
    pub zones: Collection<ZoneRow>,
    pub alerts: Collection<AlertRow>,
    pub marks: Collection<MarkRow>,
    pub settings: Settings,
    /// Up to when the zones have been watched, in scene seconds.
    pub checked: f64,
    /// The last second the zones were watched at.
    watched: Option<f64>,
    /// A new critical alert, for the notice in the corner, until it is taken.
    pub raised: Option<AlertRow>,
    /// Where each camera looks now; the backend's row is written once a turn ends.
    views: HashMap<String, View>,
    /// How many rows `create_zone` has made, as the backend's `made`.
    made: u32,
}

/// A number as JavaScript's `toString(36)` writes it.
fn base36(mut value: u64) -> String {
    let mut digits = Vec::new();
    loop {
        digits.push(char::from_digit((value % 36) as u32, 36).unwrap_or('0'));
        value /= 36;
        if value == 0 {
            break;
        }
    }
    digits.iter().rev().collect()
}

impl Watch {
    /// The watch as it opens at `now` (milliseconds), each collection listed once as the pages
    /// list them, the zones watched from `checked`.
    pub fn new(now: i64, checked: f64, settings: Settings) -> Self {
        let mut clock = Clock::new(now);
        let start = now as f64 / 1000.0;
        let mut cameras = Collection::new(Name::Cameras, seed_cameras(start));
        let mut zones = Collection::new(Name::Zones, seed_zones());
        let mut alerts = Collection::new(Name::Alerts, Vec::new());
        let mut marks = Collection::new(Name::Marks, Vec::new());
        cameras.tell(&mut clock, Job::Tell);
        zones.tell(&mut clock, Job::Tell);
        alerts.tell(&mut clock, Job::Tell);
        marks.tell(&mut clock, Job::Tell);
        Watch {
            clock,
            cameras,
            zones,
            alerts,
            marks,
            settings,
            checked,
            watched: None,
            raised: None,
            views: HashMap::new(),
            made: 0,
        }
    }

    /// Scene seconds.
    pub fn now(&self) -> f64 {
        self.clock.now as f64 / 1000.0
    }

    /// Whether the pages have heard the cameras, the zones and the alerts.
    pub fn ready(&self) -> bool {
        self.cameras.loaded() && self.zones.loaded() && self.alerts.loaded()
    }

    /// Moves the clock to `to` (milliseconds), firing every timer due on the way, and watches the
    /// zones up to each second reached once the rows are heard.
    pub fn advance(&mut self, to: i64) {
        while let Some((seq, job)) = self.clock.take_due(to) {
            self.fire(seq, job);
            self.watch_second();
        }
        self.clock.reach(to);
        self.watch_second();
    }

    fn fire(&mut self, seq: u64, job: Job) {
        match job {
            Job::Tell(name) => match name {
                Name::Cameras => self.cameras.heard(seq),
                Name::Zones => self.zones.heard(seq),
                Name::Alerts => self.alerts.heard(seq),
                Name::Marks => self.marks.heard(seq),
            },
            Job::Woke(id) => {
                self.update_camera(&id, |row| row.state = CameraState::Live);
                self.clock.after((AWAKE * 1000.0) as i64, Job::Rested(id));
            }
            Job::Rested(id) => {
                let now = self.now();
                self.update_camera(&id, |row| {
                    if row.state == CameraState::Live {
                        row.state = CameraState::Asleep;
                        row.asleep_since = Some(now);
                    }
                });
            }
            Job::Reconnected(id) => {
                let now = self.now();
                let _ = self.cameras.update(
                    &mut self.clock,
                    &id,
                    |row| {
                        row.state = CameraState::Recording;
                        row.recording_since = Some(row.recording_since.unwrap_or(now));
                    },
                    Job::Tell,
                );
            }
        }
    }

    fn watch_second(&mut self) {
        if !self.ready() {
            return;
        }
        let second = self.now().floor();
        if self.watched == Some(second) {
            return;
        }
        self.watched = Some(second);
        self.watch_zones(second);
    }

    /// Raises the alerts the zones saw from where they were last watched up to `to`.
    fn watch_zones(&mut self, to: f64) {
        let from = self.checked.max(to - KEPT);
        self.checked = to;
        if to - from < 1.0 {
            return;
        }
        let kept = self.alerts.seen().to_vec();
        let mut known: BTreeSet<String> = kept.iter().map(|alert| alert.id.clone()).collect();
        let mut fresh = Vec::new();
        for row in self.cameras.seen() {
            if !sending(Some(row)) {
                continue;
            }
            for hit in hits_between(&row.id, self.zones.seen(), from, to) {
                let tone = match hit.zone.tone {
                    ZoneTone::Primary => continue,
                    ZoneTone::Warning => AlertTone::Warning,
                    ZoneTone::Critical => AlertTone::Critical,
                };
                let id = format!("{}/{}/{}", row.id, hit.zone.id, hit.detection);
                if !known.insert(id.clone()) {
                    continue;
                }
                fresh.push(AlertRow {
                    id,
                    camera: row.id.clone(),
                    zone: hit.zone.id.clone(),
                    zone_name: hit.zone.name.clone(),
                    tone,
                    detection: hit.detection,
                    label: hit.label,
                    at: hit.at,
                    read: false,
                    acknowledged_by: None,
                });
            }
        }
        if fresh.is_empty() {
            return;
        }
        let mut next = fresh.clone();
        next.extend(self.alerts.rows.iter().cloned());
        self.alerts.save(&mut self.clock, next, Job::Tell);
        let overflow = (kept.len() + fresh.len()).saturating_sub(KEEP_ALERTS);
        if overflow > 0 {
            let mut oldest = kept;
            oldest.sort_by(|a, b| a.at.total_cmp(&b.at));
            for old in oldest.into_iter().take(overflow) {
                self.alerts.remove(&mut self.clock, &old.id, Job::Tell);
            }
        }
        // Only an alert raised now is told; one found for the time away waits in the inbox.
        if let Some(latest) = fresh
            .into_iter()
            .rfind(|alert| alert.tone == AlertTone::Critical && to - alert.at < 5.0)
        {
            self.raised = Some(latest);
        }
    }

    /// Where a camera looks now.
    pub fn view_of(&self, camera: &str) -> View {
        self.views.get(camera).copied().unwrap_or(HOME)
    }

    /// Turns a camera to look somewhere else, kept inside its panorama.
    pub fn set_view(&mut self, camera: &str, view: View) {
        self.views.insert(camera.to_owned(), clamp_view(view));
    }

    /// Changes a camera's row and tells the pages.
    pub fn update_camera(&mut self, id: &str, change: impl FnOnce(&mut CameraRow)) {
        let _ = self.cameras.update(&mut self.clock, id, change, Job::Tell);
    }

    /// Turns a camera back on after it lost its link: connecting for a moment, then recording
    /// again.
    pub fn reconnect(&mut self, id: &str) {
        self.update_camera(id, |row| row.state = CameraState::Connecting);
        self.clock.after(3000, Job::Reconnected(id.to_owned()));
    }

    /// Wakes a battery camera: it comes on live, and rests again after `AWAKE` unless someone set
    /// it recording.
    pub fn wake(&mut self, id: &str) {
        self.update_camera(id, |row| row.state = CameraState::Connecting);
        self.clock.after(2000, Job::Woke(id.to_owned()));
    }

    /// Starts or stops a camera's recording; a stopped camera stays live.
    pub fn set_recording(&mut self, id: &str, on: bool) {
        let now = self.now();
        self.update_camera(id, |row| {
            row.state = if on { CameraState::Recording } else { CameraState::Live };
            row.recording_since = on.then_some(now);
        });
    }

    /// Takes a camera off the watch, as for its upkeep.
    pub fn take_offline(&mut self, id: &str) {
        self.update_camera(id, |row| {
            row.state = CameraState::Offline;
            row.recording_since = None;
        });
    }

    /// Adds a zone at the front and answers with its id, made as the backend's `create` makes one:
    /// the collection's name, the clock in base 36 and how many it has made.
    pub fn create_zone(&mut self, mut zone: ZoneRow) -> String {
        self.made += 1;
        zone.id = format!("zones-{}-{}", base36(self.clock.now.max(0) as u64), self.made);
        let id = zone.id.clone();
        self.zones.prepend(&mut self.clock, zone, Job::Tell);
        id
    }

    /// Changes a zone and tells the pages.
    pub fn update_zone(&mut self, id: &str, change: impl FnOnce(&mut ZoneRow)) {
        let _ = self.zones.update(&mut self.clock, id, change, Job::Tell);
    }

    /// Takes a zone away.
    pub fn remove_zone(&mut self, id: &str) {
        self.zones.remove(&mut self.clock, id, Job::Tell);
    }

    /// Takes an alert, as the web's `acknowledge`: marks it read, and taken by whoever is on watch
    /// here unless someone took it already.
    pub fn acknowledge(&mut self, id: &str) {
        let _ = self.alerts.update(
            &mut self.clock,
            id,
            |alert| {
                alert.read = true;
                alert.acknowledged_by = alert.acknowledged_by.or(Some(ME));
            },
            Job::Tell,
        );
    }

    /// Puts a sighting's tags, as the web's `marks.upsert`: its mark changed, or made when it has
    /// none.
    pub fn tag(&mut self, id: &str, tags: Vec<String>) {
        if self.marks.get(id).is_some() {
            let _ = self
                .marks
                .update(&mut self.clock, id, |mark| mark.tags = tags, Job::Tell);
        } else {
            let mark = MarkRow {
                id: id.to_owned(),
                tags,
            };
            self.marks.prepend(&mut self.clock, mark, Job::Tell);
        }
    }
}
