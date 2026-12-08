//! The parts that read what a finder saw in a video: the detections over the picture. The clip is a
//! drawn street, as sokkel-ui's stories draw it: two walkers crossing each other and a vehicle
//! passing in front of them, its detections sampled four times a second as a detector would.

use eframe::egui::{self, Painter, Rect, Sense, Ui, pos2, vec2};
use sokkel_egui::{
    Button, ButtonSize, ButtonVariant, Camera, CameraControl, CameraFact, CameraPreset, CameraState, CameraWall,
    CameraWallMin, Detection, DetectionGallery, DetectionLook, DetectionOverlay, DetectionSample, DetectionTimeline,
    Icon, PictureZone, PictureZones, Sighting, TextRole, TimelineSpan, TrackAffiliation, VideoFollow, VideoPlayer,
    ZoneKind, ZoneTone, tokens,
};

use super::{State, section};

const WIDTH: f32 = 640.0;
const HEIGHT: f32 = 360.0;
const STEP: f64 = 0.25;

/// Where each thing on the street is at `t`, in the clip's 640 by 360.
fn walker_a(t: f64) -> [f32; 4] {
    [40.0 + 40.0 * t as f32, 150.0, 26.0, 88.0]
}

fn walker_b(t: f64) -> [f32; 4] {
    [560.0 - 30.0 * t as f32, 171.0, 24.0, 81.0]
}

fn vehicle(t: f64) -> [f32; 4] {
    [-110.0 + 90.0 * t as f32, 228.0, 110.0, 56.0]
}

/// Samples every quarter second from `from` to `to`, leaving out the times `skip` says.
fn sampled(from: f64, to: f64, at: fn(f64) -> [f32; 4], skip: fn(f64) -> bool) -> Vec<DetectionSample> {
    let mut samples = Vec::new();
    let mut step = (from / STEP).round() as i32;
    while f64::from(step) * STEP <= to {
        let t = f64::from(step) * STEP;
        step += 1;
        if skip(t) {
            continue;
        }
        let [x, y, w, h] = at(t);
        let confidence = ((0.93 - 0.08 * (t * 1.7).sin().abs()) * 100.0).round() / 100.0;
        samples
            .push(DetectionSample::new(t, x / WIDTH, y / HEIGHT, w / WIDTH, h / HEIGHT).confidence(confidence as f32));
    }
    samples
}

/// What a finder saw on the street. The second walker is hidden behind the vehicle from 4.75 to 5.75
/// seconds, so the finder loses it there and finds it again.
pub fn street_detections() -> Vec<Detection> {
    vec![
        Detection::new("p-17", sampled(0.0, 11.75, walker_a, |_| false)).label("person"),
        Detection::new("p-23", sampled(0.0, 11.75, walker_b, |t| t > 4.6 && t < 5.9))
            .label("person")
            .affiliation(TrackAffiliation::Unknown),
        Detection::new("v-4", sampled(1.25, 7.0, vehicle, |_| false))
            .label("vehicle")
            .affiliation(TrackAffiliation::Neutral),
    ]
}

/// The street at `t`, drawn into `rect`: the far wall, the pavement, the road, and the walkers and
/// the vehicle where the clip has them.
pub fn street(time: f64) -> impl Fn(&Painter, Rect) {
    move |painter, rect| {
        let t = tokens(painter.ctx());
        let scale = rect.width() / WIDTH;
        let place = |[x, y, w, h]: [f32; 4]| Rect::from_min_size(rect.min + vec2(x, y) * scale, vec2(w, h) * scale);
        painter.rect_filled(rect, 0.0, t.color("terminal"));
        let band = |top: f32, bottom: f32| {
            Rect::from_min_max(
                pos2(rect.left(), rect.top() + top * scale),
                pos2(rect.right(), rect.top() + bottom * scale),
            )
        };
        painter.rect_filled(band(210.0, 300.0), 0.0, t.color("terminal-faint").gamma_multiply(0.5));
        painter.rect_filled(band(240.0, 244.0), 0.0, t.color("terminal-muted").gamma_multiply(0.4));
        for walker in [walker_a(time), walker_b(time)] {
            painter.rect_filled(place(walker), 6.0 * scale, t.color("terminal-muted"));
        }
        painter.rect_filled(place(vehicle(time)), 8.0 * scale, t.color("terminal-foreground"));
    }
}

pub fn detection_overlay(state: &mut State, ui: &mut Ui) {
    let t = tokens(ui.ctx());
    let detections = street_detections();
    section(ui, "The three looks on the same frame, four seconds in");
    let gap = 16.0;
    let width = ((ui.available_width() - 2.0 * gap) / 3.0).min(320.0);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for (look, caption) in [
            (DetectionLook::Box, "box"),
            (DetectionLook::Brackets, "brackets"),
            (DetectionLook::Marker, "marker"),
        ] {
            ui.allocate_ui(vec2(width, width * 9.0 / 16.0 + 24.0), |ui| {
                ui.set_width(width);
                ui.vertical(|ui| {
                    let overlay = DetectionOverlay::new(("looks", caption), &detections)
                        .time(4.0)
                        .look(look);
                    let street = street(4.0);
                    let _ = VideoPlayer::new(("street", caption))
                        .picture(move |painter, rect| {
                            street(painter, rect);
                            overlay.paint(painter, rect);
                        })
                        .title(format!("Street, {caption}"))
                        .position(4.0, 12.0)
                        .playing(true)
                        .show(ui);
                    ui.label(TextRole::Help.rich(&t, caption).color(t.color("muted-foreground")));
                });
            });
        }
    });
    section(
        ui,
        "Selected, with two seconds of trail and ids: a press picks another or lets it go",
    );
    let width = ui.available_width().min(480.0);
    let (picture, _) = ui.allocate_exact_size(vec2(width, width * 9.0 / 16.0), Sense::hover());
    street(4.5)(ui.painter(), picture);
    let shown = DetectionOverlay::new("following", &detections)
        .time(4.5)
        .trail(2.0)
        .ids(true)
        .selectable(true)
        .selected(state.detection.as_deref())
        .show(ui, picture);
    if let Some(select) = shown.select {
        state.detection = select;
    }
}

pub fn video_follow(state: &mut State, ui: &mut Ui) {
    let detections = street_detections();
    let width = ui.available_width().min(480.0);
    for (time, caption, key) in [
        (
            4.0,
            "Following the second walker, four seconds in: the view comes in around it",
            "following",
        ),
        (
            5.25,
            "Lost behind the vehicle, followed from here on: the whole street until it is found",
            "lost",
        ),
    ] {
        section(ui, caption);
        let follow = VideoFollow::new(("follow", key), &detections[1]).time(time);
        let following = state.following.contains(&key);
        let view = if following { follow.view(ui.ctx()) } else { None };
        let overlay = DetectionOverlay::new(("follow-overlay", key), &detections)
            .time(time)
            .selected(Some("p-23"));
        let street = street(time);
        let mut released = false;
        ui.allocate_ui(vec2(width, width * 9.0 / 16.0), |ui| {
            ui.set_width(width);
            let mut player = VideoPlayer::new(("follow-player", key))
                .picture(move |painter, rect| {
                    street(painter, rect);
                    overlay.paint(painter, rect);
                })
                .title("Street")
                .position(time, 12.0)
                .playing(true)
                .view(view);
            if following {
                player = player.overlay(|ui| released = follow.show(ui));
            }
            let _ = player.show(ui);
        });
        if released {
            state.following.retain(|held| *held != key);
        }
    }
}

/// Six cameras in every state: recording with one calling for a look, live, connecting, offline.
fn cameras() -> Vec<Camera> {
    vec![
        Camera::new("harbor-gate", "Harbor gate", CameraState::Recording)
            .detections(3)
            .alert(true),
        Camera::new("harbor-quay", "Harbor quay", CameraState::Live),
        Camera::new("juniper-yard", "Juniper yard", CameraState::Live).detections(1),
        Camera::new("juniper-dock", "Juniper dock", CameraState::Connecting),
        Camera::new("larkspur-road", "Larkspur road", CameraState::Offline),
        Camera::new("larkspur-lot", "Larkspur lot", CameraState::Recording),
    ]
}

/// Each camera's feed: the street at its own moment, or a drawn cover for the quay and the lot.
/// A feed drawn into its tile.
type Feed = Box<dyn Fn(&Painter, Rect)>;

fn feed(camera: &Camera) -> Feed {
    match camera.id.as_str() {
        "harbor-gate" => Box::new(street(4.0)),
        "juniper-yard" => Box::new(street(9.0)),
        "harbor-quay" => Box::new(|painter: &Painter, rect: Rect| {
            sokkel_egui_media::Artwork::new("harbor-quay")
                .wide(true)
                .paint(painter, rect)
        }),
        "larkspur-lot" => Box::new(|painter: &Painter, rect: Rect| {
            sokkel_egui_media::Artwork::new("larkspur-lot")
                .wide(true)
                .paint(painter, rect)
        }),
        _ => Box::new(|_: &Painter, _: Rect| {}),
    }
}

pub fn camera_wall(state: &mut State, ui: &mut Ui) {
    section(
        ui,
        "Six cameras in every state: narrow the canvas and the wall takes columns away",
    );
    let plain = cameras();
    let _ = CameraWall::new("wall-plain", &plain).show(ui, |ui, camera, rect| feed(camera)(ui.painter(), rect));

    section(
        ui,
        "The gate taken large as a player with the finder's boxes: press another tile, or its button",
    );
    let detections = street_detections();
    let focused = state.camera.clone();
    let cameras: Vec<Camera> = cameras()
        .into_iter()
        .map(|camera| {
            let own = focused.as_deref() == Some("harbor-gate") && camera.id == "harbor-gate";
            camera.own_presses(own)
        })
        .collect();
    let shown = CameraWall::new("wall-focused", &cameras)
        .focused(focused.as_deref())
        .focusable(true)
        .show(ui, |ui, camera, rect| {
            if camera.own_presses {
                let overlay = DetectionOverlay::new("wall-overlay", &detections)
                    .time(4.0)
                    .look(DetectionLook::Brackets);
                let street = street(4.0);
                ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
                    let _ = VideoPlayer::new("wall-player")
                        .picture(move |painter, rect| {
                            street(painter, rect);
                            overlay.paint(painter, rect);
                        })
                        .title(camera.name.clone())
                        .position(4.0, 12.0)
                        .playing(true)
                        .height(rect.height())
                        .show(ui);
                });
            } else {
                feed(camera)(ui.painter(), rect);
            }
        });
    if let Some(focus) = shown.focus {
        state.camera = focus;
    }
}

pub fn camera_wall_health(state: &mut State, ui: &mut Ui) {
    let cameras = vec![
        Camera::new("harbor-gate", "Harbor gate", CameraState::Recording).facts([
            CameraFact::new("battery", "Battery", "84%").icon(Icon::BatteryMedium),
            CameraFact::new("signal", "Signal", "\u{2212}58 dBm").icon(Icon::Wifi),
            CameraFact::new("lag", "Behind live", "1.2 s"),
        ]),
        Camera::new(
            "juniper-yard",
            "Juniper yard",
            if state.awake {
                CameraState::Connecting
            } else {
                CameraState::Asleep
            },
        )
        .facts([
            CameraFact::new("battery", "Battery", "31%").icon(Icon::BatteryLow),
            CameraFact::new("motion", "Last motion", "12 min ago"),
        ]),
        Camera::new("harbor-quay", "Harbor quay", CameraState::Live)
            .facts([CameraFact::new("power", "On power", "Mains").icon(Icon::PlugZap)]),
    ];
    let shown = CameraWall::new("wall-health", &cameras)
        .wakeable(true)
        .min(CameraWallMin::Md)
        .show(ui, |ui, camera, rect| match camera.id.as_str() {
            "harbor-gate" => street(4.0)(ui.painter(), rect),
            "juniper-yard" => street(9.0)(ui.painter(), rect),
            _ => sokkel_egui_media::Artwork::new("harbor-quay")
                .wide(true)
                .paint(ui.painter(), rect),
        });
    if shown.wake.is_some() {
        state.awake = true;
    }
}

/// The street's walkers and vehicle as spans, the unknown walker's raised as an alert.
fn street_spans() -> Vec<TimelineSpan> {
    let timing = sokkel_egui::detections::DetectionTiming::default();
    sokkel_egui::detections::detection_spans(&street_detections(), timing)
        .into_iter()
        .map(|span| {
            let alert = span.affiliation == Some(TrackAffiliation::Unknown);
            TimelineSpan { alert, ..span.into() }
        })
        .collect()
}

pub fn detection_timeline(state: &mut State, ui: &mut Ui) {
    let spans = street_spans();
    section(
        ui,
        "The street's twelve seconds: the walker lost behind the vehicle shows as two stretches",
    );
    let _ = DetectionTimeline::new("timeline-alone", &spans, 12.0)
        .time(Some(4.0))
        .show(ui);

    section(
        ui,
        "Under the player it drives: press a span to go to its start, or a lane anywhere",
    );
    let width = ui.available_width().min(480.0);
    let time = state.timeline_time;
    let detections = street_detections();
    ui.allocate_ui(vec2(width, 0.0), |ui| {
        ui.set_width(width);
        ui.vertical(|ui| {
            let overlay = DetectionOverlay::new("timeline-overlay", &detections).time(time);
            let street = street(time);
            let played = VideoPlayer::new("timeline-player")
                .picture(move |painter, rect| {
                    street(painter, rect);
                    overlay.paint(painter, rect);
                })
                .title("Street")
                .position(time, 12.0)
                .show(ui);
            if let Some(seconds) = played.seek {
                state.timeline_time = seconds;
            }
            if let Some(seconds) = DetectionTimeline::new("timeline-player", &spans, 12.0)
                .time(Some(time))
                .seekable(true)
                .show(ui)
            {
                state.timeline_time = seconds;
            }
        });
    });
}

/// Every detection on the street at four moments, from two cameras, each cropped from that
/// moment's frame; the unknown walker's ringed as alerts.
fn street_sightings() -> Vec<(Sighting, f64)> {
    let places = ["Harbor gate", "Juniper yard"];
    let detections = street_detections();
    let mut seen = Vec::new();
    for (index, time) in [2.0, 4.0, 6.0, 9.0].into_iter().enumerate() {
        for detection in &detections {
            let Some(sample) = detection.samples.iter().find(|sample| sample.t == time) else {
                continue;
            };
            let mut sighting = Sighting::new(format!("{}@{time}", detection.id), format!("14:02:0{time}"))
                .place(places[index % 2])
                .affiliation(detection.affiliation)
                .found(sokkel_egui::detections::DetectionBox {
                    x: sample.x,
                    y: sample.y,
                    w: sample.w,
                    h: sample.h,
                    confidence: sample.confidence,
                })
                .alert(detection.affiliation == Some(TrackAffiliation::Unknown));
            if let Some(label) = &detection.label {
                sighting = sighting.label(label.clone());
            }
            if let Some(confidence) = sample.confidence {
                sighting = sighting.confidence(confidence);
            }
            seen.push((sighting, time));
        }
    }
    seen
}

pub fn detection_gallery(state: &mut State, ui: &mut Ui) {
    let seen = street_sightings();
    let sightings: Vec<Sighting> = seen.iter().map(|(sighting, _)| sighting.clone()).collect();
    let moment = |id: &str| {
        seen.iter()
            .find(|(sighting, _)| sighting.id == id)
            .map_or(0.0, |(_, time)| *time)
    };
    section(ui, "The street's sightings, the unknown walker's ringed as alerts");
    let _ = DetectionGallery::new("gallery-plain", &sightings).show(ui, |drawn, sighting| {
        street(moment(&sighting.id))(drawn.painter, drawn.frame)
    });
    section(
        ui,
        "Each tile a button, one picked: a press picks another, as a player beside it would seek to it",
    );
    // one row of them, the first seven
    if let Some(id) = DetectionGallery::new("gallery-picked", &sightings[..7.min(sightings.len())])
        .selectable(true)
        .selected(state.sighting.as_deref())
        .show(ui, |drawn, sighting| {
            street(moment(&sighting.id))(drawn.painter, drawn.frame)
        })
    {
        state.sighting = Some(id);
    }
}

/// A road, a gate line and a quay over the street.
pub fn street_zones() -> Vec<PictureZone> {
    vec![
        PictureZone::new(
            "road",
            "Road",
            ZoneKind::Region,
            vec![[0.0, 0.63], [1.0, 0.63], [1.0, 0.85], [0.0, 0.85]],
        )
        .tone(ZoneTone::Warning),
        PictureZone::new("gate", "Gate line", ZoneKind::Line, vec![[0.5, 0.3], [0.5, 0.75]]).tone(ZoneTone::Critical),
        PictureZone::new(
            "quay",
            "Quay",
            ZoneKind::Region,
            vec![[0.68, 0.38], [0.9, 0.4], [0.92, 0.6], [0.7, 0.62]],
        ),
    ]
}

pub fn picture_zones(state: &mut State, ui: &mut Ui) {
    let width = ui.available_width().min(480.0);
    section(
        ui,
        "A road, a gate line and a quay over the street, with the finder's boxes, four seconds in",
    );
    let zones = street_zones();
    let detections = street_detections();
    ui.allocate_ui(vec2(width, width * 9.0 / 16.0), |ui| {
        ui.set_width(width);
        let layer = PictureZones::new("zones-shown", &zones);
        let overlay = DetectionOverlay::new("zones-overlay", &detections).time(4.0);
        let street = street(4.0);
        let _ = VideoPlayer::new("zones-player")
            .picture(move |painter, rect| {
                street(painter, rect);
                layer.paint(painter, rect);
                overlay.paint(painter, rect);
            })
            .title("Street")
            .position(4.0, 12.0)
            .playing(true)
            .show(ui);
    });

    section(
        ui,
        "The quay picked, its corners handles; New region and New line draw one anew",
    );
    ui.horizontal(|ui| {
        for (kind, said) in [(ZoneKind::Region, "New region"), (ZoneKind::Line, "New line")] {
            let pressed = ui
                .add(Button::new(said).variant(ButtonVariant::Outline).size(ButtonSize::Sm))
                .clicked();
            if pressed {
                state.zone_draw = Some(kind);
            }
        }
    });
    let (picture, _) = ui.allocate_exact_size(vec2(width, width * 9.0 / 16.0), Sense::hover());
    street(4.0)(ui.painter(), picture);
    let shown = PictureZones::new("zones-editing", &state.zones)
        .selected(state.zone.as_deref())
        .selectable(true)
        .editable(true)
        .draw(state.zone_draw)
        .show(ui, picture);
    if let Some(select) = shown.select {
        state.zone = select;
    }
    if let Some(changed) = shown.zones_change {
        state.zones = changed;
    }
    if let Some(points) = shown.drawn {
        let place = state.zones.len() + 1;
        let id = format!("zone-{place}");
        let kind = state.zone_draw.unwrap_or_default();
        state
            .zones
            .push(PictureZone::new(id.clone(), format!("Zone {place}"), kind, points));
        state.zone = Some(id);
        state.zone_draw = None;
    }
    if shown.cancelled {
        state.zone_draw = None;
    }
}

fn presets() -> Vec<CameraPreset> {
    vec![
        CameraPreset::new("gate", "Gate"),
        CameraPreset::new("quay", "Quay"),
        CameraPreset::new("road", "Road"),
        CameraPreset::new("yard", "Yard"),
    ]
}

pub fn camera_control(state: &mut State, ui: &mut Ui) {
    let t = tokens(ui.ctx());
    let presets = presets();
    section(
        ui,
        "The pad, the zoom and four presets, the camera standing at the gate",
    );
    let _ = CameraControl::new("control-plain")
        .zoom(true)
        .home(true)
        .presets(&presets, Some("gate"))
        .show(ui);
    section(ui, "Offline: every control off");
    let _ = CameraControl::new("control-off")
        .zoom(true)
        .home(true)
        .presets(&presets, None)
        .enabled(false)
        .show(ui);
    section(ui, "Beside the camera it drives, saying what the camera is told");
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 24.0;
        let width = (ui.available_width() - 280.0).clamp(240.0, 360.0);
        ui.allocate_ui(vec2(width, width * 9.0 / 16.0), |ui| {
            ui.set_width(width);
            let _ = VideoPlayer::new("control-player")
                .picture(street(4.0))
                .title("Harbor gate")
                .position(4.0, 12.0)
                .playing(true)
                .show(ui);
        });
        ui.vertical(|ui| {
            let asked = CameraControl::new("control-beside")
                .zoom(true)
                .home(true)
                .presets(&presets, Some(state.camera_preset.as_str()))
                .show(ui);
            if let Some(moving) = asked.moving {
                state.camera_said = match moving {
                    Some(way) => format!("Turning {}, {}", way.pan, way.tilt),
                    None => "Standing".into(),
                };
            }
            if let Some(zoom) = asked.zoom {
                state.camera_said = match zoom {
                    0 => "Standing".into(),
                    1 => "Zooming in".into(),
                    _ => "Zooming out".into(),
                };
            }
            if asked.home {
                state.camera_preset = "gate".into();
            }
            if let Some(preset) = asked.preset {
                state.camera_preset = preset;
            }
            ui.label(
                TextRole::Help
                    .rich(&t, state.camera_said.clone())
                    .color(t.color("muted-foreground")),
            );
        });
    });
}
