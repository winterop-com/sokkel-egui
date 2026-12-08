//! One camera, as the web's `pages/Camera.tsx`: its picture live and large with its zones and the
//! finder's boxes over it, a box pressed to follow it, the actions its state allows; and beside it
//! the panel: the camera turned while a direction or a zoom is held, its presets and what is known
//! of it, and its zones drawn, picked, renamed, toned, narrowed to what they watch for and taken
//! away. Review, while it records, goes to its review (`review`).
//!
//! The page and the panel draw from the watch as it stands and answer with what was asked
//! (`Ask`); the app makes those changes once the frame is drawn (`apply`).

use eframe::egui::Ui;
use sokkel_egui::{
    Button, ButtonSize, ButtonVariant, CameraControl, CameraMove, CameraPreset, CameraState, Chip, DescriptionList,
    Detection, DetectionOverlay, Empty, Icon, PageHeader, PicturePoint, PictureZone, PictureZones, Segmented,
    SidePanel, TextField, TextRole, VideoFollow, VideoPlayer, ZoneKind, ZoneTone, panel_section, tokens,
};

use crate::data::{CameraRow, Watch, ZoneRow, sending};
use crate::format::format_clock;
use crate::sim::picture::paint_picture;
use crate::sim::world::{CameraSpec, HOME, Label, View, camera_of, to_panorama, to_picture};
use crate::wall::live_detections;

/// What the camera page holds between frames, as the web's stores: the detection followed, the
/// zone chosen, a zone being drawn, the panel's tab, and what the turning holds.
#[derive(Clone, Debug, Default)]
pub struct Looking {
    /// The detection followed: the camera and its id.
    pub followed: Option<(String, String)>,
    /// The zone chosen, whose corners can be moved.
    pub chosen: Option<String>,
    /// A zone being drawn: the camera and the kind.
    pub drawing: Option<(String, ZoneKind)>,
    /// The panel's tab, Camera or Zones.
    pub tab: usize,
    pub turning: Turning,
}

/// What is held on the camera's controls, and when the view last stepped.
#[derive(Clone, Copy, Debug, Default)]
pub struct Turning {
    pub moving: Option<CameraMove>,
    pub zoom: i8,
    /// When the view last stepped, in the clock's milliseconds, while something is held.
    pub last: Option<i64>,
}

/// How often a held direction or zoom steps the view, in milliseconds, as the web's interval.
const STEP: i64 = 40;

/// What the page and the panel ask of the app.
#[derive(Clone, Debug, PartialEq)]
pub enum Ask {
    /// To the camera's review; the app goes there.
    Review,
    Reconnect,
    /// A battery camera woken.
    Wake,
    Record(bool),
    TakeOffline,
    /// Follow a detection, or let it go.
    Follow(Option<String>),
    /// Choose a zone, or none.
    Choose(Option<String>),
    /// Start drawing a zone of a kind, or give up.
    Draw(Option<ZoneKind>),
    /// A zone drawn, its corners in the picture.
    Drawn(Vec<PicturePoint>),
    /// A zone's corners moved, in the panorama.
    Moved(String, Vec<[f64; 2]>),
    /// A direction taken or let go.
    Move(Option<CameraMove>),
    /// A zoom taken (1 in, -1 out) or let go (0).
    Zoom(i8),
    /// Go to a view, at a preset or none.
    GoTo(View, Option<String>),
    Rename(String, String),
    Tone(String, ZoneTone),
    FlipLabel(String, Label),
    Remove(String),
}

/// The words for a camera's state.
pub fn state_words(state: CameraState) -> &'static str {
    match state {
        CameraState::Live => "Live",
        CameraState::Recording => "Recording",
        CameraState::Offline => "Offline",
        CameraState::Connecting => "Connecting",
        CameraState::Asleep => "Asleep",
    }
}

/// A camera's zones as the picture shows them, through its view.
fn shown_zones(rows: &[ZoneRow], camera: &str, view: View) -> Vec<PictureZone> {
    rows.iter()
        .filter(|zone| zone.camera == camera)
        .map(|zone| {
            let points = zone
                .points
                .iter()
                .map(|point| {
                    let [x, y] = to_picture(view, *point);
                    [x as f32, y as f32]
                })
                .collect();
            PictureZone::new(&zone.id, &zone.name, zone.kind, points).tone(zone.tone)
        })
        .collect()
}

/// The page, for a camera the address names.
pub fn camera_page(ui: &mut Ui, watch: &Watch, looking: &Looking, id: &str) -> Vec<Ask> {
    let mut asks = Vec::new();
    let (Some(spec), Some(row)) = (camera_of(id), watch.cameras.seen_get(id)) else {
        Empty::new("No such camera")
            .description("It may have been taken off the watch.")
            .show(ui, |_| {});
        return asks;
    };
    let on = sending(Some(row));
    let _ = PageHeader::new(spec.name).count(state_words(row.state)).show(ui, |ui| {
        match row.state {
            CameraState::Offline => {
                if ui
                    .add(Button::new("Reconnect").size(ButtonSize::Sm).icon(Icon::Plug))
                    .clicked()
                {
                    asks.push(Ask::Reconnect);
                }
            }
            CameraState::Asleep => {
                if ui
                    .add(Button::new("Wake").size(ButtonSize::Sm).icon(Icon::Moon))
                    .clicked()
                {
                    asks.push(Ask::Wake);
                }
            }
            CameraState::Connecting => {}
            CameraState::Live | CameraState::Recording => {
                let recording = row.state == CameraState::Recording;
                let (said, icon) = if recording {
                    ("Stop recording", Icon::Square)
                } else {
                    ("Record", Icon::Circle)
                };
                // the header lays its actions from the end: Take offline, then Record before it
                let offline = Button::new("Take offline")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .icon(Icon::Power);
                if ui.add(offline).clicked() {
                    asks.push(Ask::TakeOffline);
                }
                let record = Button::new(said)
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .icon(icon);
                if ui.add(record).clicked() {
                    asks.push(Ask::Record(!recording));
                }
            }
        }
        // laid from the end, so Review, added last, stands first
        if row.recording_since.is_some() {
            let review = Button::new("Review")
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Sm)
                .icon(Icon::History);
            if ui.add(review).clicked() {
                asks.push(Ask::Review);
            }
        }
    });
    if on {
        live(ui, watch, looking, spec, &mut asks);
    } else {
        let (title, description) = match row.state {
            CameraState::Connecting => ("Connecting", "The camera is coming back on."),
            CameraState::Asleep => ("Asleep", "The camera rests its battery. Wake it to see its picture."),
            _ => ("No picture", "The camera is offline. Reconnect it to see its picture."),
        };
        Empty::new(title).description(description).show(ui, |_| {});
    }
    asks
}

/// The live player: the picture with the zones and the finder's boxes over it, which a press
/// follows, and the banner of what is followed.
fn live(ui: &mut Ui, watch: &Watch, looking: &Looking, spec: &'static CameraSpec, asks: &mut Vec<Ask>) {
    let t = watch.now();
    let view = watch.view_of(spec.id);
    let detections = live_detections(spec.id, view, t);
    let options = watch.settings;
    let drawing = looking
        .drawing
        .as_ref()
        .filter(|(camera, _)| camera == spec.id)
        .map(|(_, kind)| *kind);
    let editing = drawing.is_some() || looking.chosen.is_some();
    let zones = shown_zones(watch.zones.seen(), spec.id, view);
    let followed = looking
        .followed
        .as_ref()
        .filter(|(camera, _)| camera == spec.id)
        .map(|(_, id)| id.as_str());
    // out of the finder's window altogether, the passage is over: followed with no samples
    let lost = followed.map(|id| Detection::new(id, Vec::new()));
    let detection = followed.and_then(|id| detections.iter().find(|one| one.id == id).or(lost.as_ref()));
    let follow = detection.map(|detection| VideoFollow::new(("follow", spec.id), detection).time(t));
    let region = follow.as_ref().and_then(|follow| follow.view(ui.ctx()));
    let mut released = false;
    let mut player = VideoPlayer::new(("camera", spec.id))
        .picture(move |painter, picture| paint_picture(painter, picture, spec, view, t))
        .layer(|ui, picture| {
            if options.zones || editing {
                let shown = PictureZones::new(("zones", spec.id), &zones)
                    .selected(looking.chosen.as_deref())
                    .selectable(true)
                    .editable(true)
                    .draw(drawing)
                    .show(ui, picture);
                if let Some(select) = shown.select {
                    asks.push(Ask::Choose(select));
                }
                if let Some(changed) = shown.zones_change {
                    for zone in changed {
                        let was = zones.iter().find(|one| one.id == zone.id);
                        if was.is_some_and(|was| was.points != zone.points) {
                            let points = zone
                                .points
                                .iter()
                                .map(|[x, y]| to_panorama(view, [f64::from(*x), f64::from(*y)]))
                                .collect();
                            asks.push(Ask::Moved(zone.id.clone(), points));
                        }
                    }
                }
                if let Some(points) = shown.drawn {
                    asks.push(Ask::Drawn(points));
                }
                if shown.cancelled {
                    asks.push(Ask::Draw(None));
                }
            }
            if !editing {
                let shown = DetectionOverlay::new(("boxes", spec.id), &detections)
                    .time(t)
                    .look(options.look)
                    .trail(options.trail.seconds())
                    .ids(options.ids)
                    .selectable(true)
                    .selected(followed)
                    .show(ui, picture);
                if let Some(select) = shown.select {
                    asks.push(Ask::Follow(select));
                }
            }
        })
        .title(format!("{} \u{b7} {}", spec.name, format_clock(t)))
        .live(true)
        .started(true)
        .playing(true)
        .volume(1.0, true)
        .view(region);
    if let Some(follow) = &follow {
        player = player.overlay(|ui| released = follow.show(ui));
    }
    let _ = player.show(ui);
    if released {
        asks.push(Ask::Follow(None));
    }
}

/// Beside the camera: its controls and what is known of it, and its zones.
pub fn camera_panel(ui: &mut Ui, watch: &Watch, looking: &Looking, tab: &mut usize, id: &str) -> Vec<Ask> {
    let mut asks = Vec::new();
    let (Some(spec), Some(row)) = (camera_of(id), watch.cameras.seen_get(id)) else {
        return asks;
    };
    SidePanel::new(("camera-panel", id), &["Camera", "Zones"], tab)
        .icons(&[Icon::Video, Icon::Spline])
        .show(ui, |tab, ui| match tab {
            0 => camera_tab(ui, watch, looking, spec, row, &mut asks),
            _ => zones_tab(ui, watch, looking, spec, row, &mut asks),
        });
    asks
}

fn camera_tab(
    ui: &mut Ui,
    watch: &Watch,
    looking: &Looking,
    spec: &'static CameraSpec,
    row: &CameraRow,
    asks: &mut Vec<Ask>,
) {
    let on = sending(Some(row));
    if spec.turns {
        panel_section(ui, "Turn", |ui| {
            let presets: Vec<CameraPreset> = spec
                .presets
                .iter()
                .map(|preset| CameraPreset::new(preset.id, preset.name))
                .collect();
            let asked = CameraControl::new(("turn", spec.id))
                .zoom(true)
                .home(true)
                .presets(&presets, row.preset.as_deref())
                .enabled(on)
                .show(ui);
            if let Some(moving) = asked.moving {
                asks.push(Ask::Move(moving));
            }
            if let Some(zoom) = asked.zoom {
                asks.push(Ask::Zoom(zoom));
            }
            if asked.home {
                asks.push(Ask::GoTo(HOME, None));
            }
            if let Some(found) = asked
                .preset
                .and_then(|id| spec.presets.iter().find(|preset| preset.id == id))
            {
                asks.push(Ask::GoTo(found.view, Some(found.id.to_owned())));
            }
        });
    }
    panel_section(ui, "Camera", |ui| {
        let raised = watch
            .alerts
            .seen()
            .iter()
            .filter(|alert| alert.camera == spec.id)
            .count();
        let following = match &looking.followed {
            Some((camera, id)) if camera == spec.id => id.clone(),
            _ => "Nothing; press a box to follow it".to_owned(),
        };
        DescriptionList::new()
            .small(true)
            .text("State", state_words(row.state))
            .numeric("Zoom", format!("{:.1}\u{d7}", watch.view_of(spec.id).zoom))
            .text(
                "Recording",
                row.recording_since.map_or("Not recording".to_owned(), |since| {
                    format!("Since {}", format_clock(since))
                }),
            )
            .numeric("Alerts", raised.to_string())
            .text("Following", following)
            .show(ui);
    });
}

fn zones_tab(
    ui: &mut Ui,
    watch: &Watch,
    looking: &Looking,
    spec: &'static CameraSpec,
    row: &CameraRow,
    asks: &mut Vec<Ask>,
) {
    let on = sending(Some(row));
    let own: Vec<&ZoneRow> = watch
        .zones
        .seen()
        .iter()
        .filter(|zone| zone.camera == spec.id)
        .collect();
    let zone = own.iter().find(|one| Some(&one.id) == looking.chosen.as_ref()).copied();
    let drawing = looking.drawing.as_ref().is_some_and(|(camera, _)| camera == spec.id);
    let title = zone.map_or("Zones", |zone| zone.name.as_str());
    panel_section(ui, title, |ui| {
        let t = tokens(ui.ctx());
        let muted = |ui: &mut Ui, said: &str| {
            ui.label(TextRole::Body.rich(&t, said).color(t.color("muted-foreground")));
        };
        if let Some(zone) = zone {
            // the name as kept, so it does not slip back while the change is told
            let kept = watch.zones.get(&zone.id).unwrap_or(zone);
            zone_editor(ui, kept, asks);
        } else if drawing {
            muted(
                ui,
                "Press the picture for each corner, then Enter or a double press to finish. Escape gives up.",
            );
            if ui.add(outline("Give up")).clicked() {
                asks.push(Ask::Draw(None));
            }
        } else {
            ui.horizontal_wrapped(|ui| {
                for (said, icon, kind) in [
                    ("Draw a zone", Icon::Pencil, ZoneKind::Region),
                    ("Draw a line", Icon::Move, ZoneKind::Line),
                ] {
                    if ui.add(outline(said).icon(icon).enabled(on)).clicked() {
                        asks.push(Ask::Draw(Some(kind)));
                    }
                }
            });
            if own.is_empty() {
                muted(ui, "No zones on this camera.");
            } else {
                for one in &own {
                    let icon = if one.tone == ZoneTone::Primary {
                        Icon::CircleOff
                    } else {
                        Icon::Circle
                    };
                    let pressed = ui
                        .add(
                            Button::new(&one.name)
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .icon(icon),
                        )
                        .clicked();
                    if pressed {
                        asks.push(Ask::Choose(Some(one.id.clone())));
                    }
                }
            }
        }
    });
}

fn outline(said: &str) -> Button {
    Button::new(said).variant(ButtonVariant::Outline).size(ButtonSize::Sm)
}

/// The chosen zone's name, tone and what it watches for, and the way to remove it.
fn zone_editor(ui: &mut Ui, zone: &ZoneRow, asks: &mut Vec<Ask>) {
    let mut name = zone.name.clone();
    ui.add(TextField::new("Name", &mut name));
    if name != zone.name {
        asks.push(Ask::Rename(zone.id.clone(), name));
    }
    const TONES: [ZoneTone; 3] = [ZoneTone::Primary, ZoneTone::Warning, ZoneTone::Critical];
    let mut tone = TONES.iter().position(|one| *one == zone.tone).unwrap_or(0);
    ui.add(Segmented::new(&mut tone, ["Count", "Warn", "Alert"]));
    if TONES[tone] != zone.tone {
        asks.push(Ask::Tone(zone.id.clone(), TONES[tone]));
    }
    ui.horizontal_wrapped(|ui| {
        for label in Label::ALL {
            let chip = Chip::new(label.words())
                .button()
                .selected(zone.labels.contains(&label))
                .show(ui);
            if chip.pressed {
                asks.push(Ask::FlipLabel(zone.id.clone(), label));
            }
        }
    });
    ui.horizontal(|ui| {
        if ui.add(outline("Done")).clicked() {
            asks.push(Ask::Choose(None));
        }
        let remove = Button::new("Remove")
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Sm)
            .icon(Icon::Trash2);
        if ui.add(remove).clicked() {
            asks.push(Ask::Remove(zone.id.clone()));
        }
    });
}

/// Makes what the page and the panel asked of camera `id`.
pub fn apply(watch: &mut Watch, looking: &mut Looking, id: &str, asks: Vec<Ask>) {
    for ask in asks {
        match ask {
            Ask::Review => {}
            Ask::Reconnect => watch.reconnect(id),
            Ask::Wake => watch.wake(id),
            Ask::Record(on) => watch.set_recording(id, on),
            Ask::TakeOffline => watch.take_offline(id),
            Ask::Follow(detection) => looking.followed = detection.map(|one| (id.to_owned(), one)),
            Ask::Choose(zone) => looking.chosen = zone,
            Ask::Draw(kind) => looking.drawing = kind.map(|kind| (id.to_owned(), kind)),
            Ask::Drawn(points) => {
                let Some((_, kind)) = looking.drawing.take() else {
                    continue;
                };
                let view = watch.view_of(id);
                let count = watch.zones.seen().iter().filter(|zone| zone.camera == id).count() + 1;
                let name = if kind == ZoneKind::Line { "Line" } else { "Zone" };
                let zone = ZoneRow {
                    id: String::new(),
                    camera: id.to_owned(),
                    name: format!("{name} {count}"),
                    kind,
                    points: points
                        .iter()
                        .map(|[x, y]| to_panorama(view, [f64::from(*x), f64::from(*y)]))
                        .collect(),
                    tone: ZoneTone::Warning,
                    labels: Label::ALL.to_vec(),
                };
                looking.chosen = Some(watch.create_zone(zone));
            }
            Ask::Moved(zone, points) => watch.update_zone(&zone, |row| row.points = points),
            Ask::Move(moving) => looking.turning.moving = moving,
            Ask::Zoom(zoom) => looking.turning.zoom = zoom,
            Ask::GoTo(view, preset) => {
                watch.set_view(id, view);
                let kept = watch.view_of(id);
                watch.update_camera(id, |row| {
                    row.view = kept;
                    row.preset = preset;
                });
            }
            Ask::Rename(zone, name) => watch.update_zone(&zone, |row| row.name = name),
            Ask::Tone(zone, tone) => watch.update_zone(&zone, |row| row.tone = tone),
            Ask::FlipLabel(zone, label) => watch.update_zone(&zone, |row| {
                if row.labels.contains(&label) {
                    row.labels.retain(|one| *one != label);
                } else {
                    row.labels.push(label);
                }
            }),
            Ask::Remove(zone) => {
                looking.chosen = None;
                watch.remove_zone(&zone);
            }
        }
    }
}

/// Turns camera `id` while a direction or a zoom is held, a step every 40 milliseconds of the
/// clock, and keeps where it ends up once both are let go, as the web's `useTurning`.
pub fn turn(watch: &mut Watch, looking: &mut Looking, id: &str, now: i64) {
    let turning = &mut looking.turning;
    if turning.moving.is_none() && turning.zoom == 0 {
        if turning.last.take().is_some() {
            let kept = watch.view_of(id);
            watch.update_camera(id, |row| {
                row.view = kept;
                row.preset = None;
            });
        }
        return;
    }
    let mut last = *turning.last.get_or_insert(now);
    while now - last >= STEP {
        last += STEP;
        let view = watch.view_of(id);
        let rate = 0.03 / view.zoom;
        // zooms about the picture's middle, and turns by a share of what is in view
        let middle = (view.x + 0.5 / view.zoom, view.y + 0.5 / view.zoom);
        let next = view.zoom * (1.0 + f64::from(turning.zoom) * 0.04);
        let (pan, tilt) = turning
            .moving
            .map_or((0.0, 0.0), |way| (f64::from(way.pan), f64::from(way.tilt)));
        watch.set_view(
            id,
            View {
                zoom: next,
                x: middle.0 - 0.5 / next + pan * rate,
                y: middle.1 - 0.5 / next + tilt * rate,
            },
        );
    }
    turning.last = Some(last);
}
