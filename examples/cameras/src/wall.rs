//! The wall, as the web's `pages/Wall.tsx`: every camera side by side, each with its state and how
//! many things the finder sees in it, those sending as live players; the one taken large with the
//! finder's boxes drawn over its picture; each camera's facts at its tile's foot, and a battery
//! camera asleep under its last picture with a button that wakes it; narrowed to a place with the
//! segmented control; and Open, which goes to the camera taken large.

use eframe::egui::{Rect, Ui, UiBuilder};
use sokkel_egui::{
    Button, ButtonSize, ButtonVariant, Camera, CameraState, CameraWall, CameraWallMin, Detection, DetectionOverlay,
    Icon, PageHeader, Segmented, VideoPlayer, tour_target,
};

use crate::data::{Watch, sending};
use crate::facts::facts_of;
use crate::sim::picture::paint_picture;
use crate::sim::world::{CAMERAS, CameraSpec, Place, View, camera_of, count_at, detections_between};

/// How far either side of now the live boxes are sampled, in seconds; they are sampled again on
/// each half of it, as the web's `useLive` does.
const AROUND: f64 = 12.0;

/// What the finder sees in a camera's view around `t`, as the live boxes draw it.
pub fn live_detections(camera: &str, view: View, t: f64) -> Vec<Detection> {
    let slot = (t / (AROUND / 2.0)).floor();
    detections_between(
        camera,
        view,
        slot * (AROUND / 2.0) - AROUND,
        slot * (AROUND / 2.0) + AROUND,
        0.25,
    )
    .iter()
    .map(|found| found.detection())
    .collect()
}

/// The places the wall narrows to, all first.
pub const SHOWN: [Option<Place>; 4] = [None, Some(Place::Harbor), Some(Place::Juniper), Some(Place::Larkspur)];

/// What the wall asks of the app.
#[derive(Default)]
pub struct WallAsked {
    /// The camera taken large, or none.
    pub focus: Option<Option<String>>,
    /// The camera to open, by its id.
    pub open: Option<String>,
    /// A battery camera to wake, by its id.
    pub wake: Option<String>,
}

/// A camera's live picture as a player, its boxes over it when `boxes`.
pub fn live_player(ui: &mut Ui, watch: &Watch, spec: &'static CameraSpec, rect: Rect, boxes: bool) {
    let t = watch.now();
    let view = watch.view_of(spec.id);
    let detections = if boxes {
        live_detections(spec.id, view, t)
    } else {
        Vec::new()
    };
    let options = watch.settings;
    let overlay = DetectionOverlay::new(("live-boxes", spec.id), &detections)
        .time(t)
        .look(options.look)
        .trail(options.trail.seconds())
        .ids(options.ids);
    ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
        let _ = VideoPlayer::new(("live", spec.id))
            .picture(|painter, picture| {
                paint_picture(painter, picture, spec, view, t);
                if boxes {
                    overlay.paint(painter, picture);
                }
            })
            .title(spec.name)
            .live(true)
            .started(true)
            .playing(true)
            .volume(1.0, true)
            .height(rect.height())
            .show(ui);
    });
}

/// The wall page.
pub fn wall(ui: &mut Ui, watch: &Watch, focused: Option<&str>, shown: &mut usize) -> WallAsked {
    let mut asked = WallAsked::default();
    let place = SHOWN[(*shown).min(SHOWN.len() - 1)];
    let specs: Vec<&'static CameraSpec> = CAMERAS
        .iter()
        .filter(|camera| place.is_none_or(|place| camera.place == place))
        .collect();
    let now = watch.now();
    let alerting: Vec<&str> = watch
        .alerts
        .seen()
        .iter()
        .filter(|alert| !alert.read && now - alert.at < 60.0)
        .map(|alert| alert.camera.as_str())
        .collect();
    let cameras: Vec<Camera> = specs
        .iter()
        .map(|spec| {
            let row = watch.cameras.seen_get(spec.id);
            let on = sending(row);
            let mut camera = Camera::new(spec.id, spec.name, row.map_or(CameraState::Connecting, |row| row.state))
                .alert(alerting.contains(&spec.id))
                .own_presses(on)
                .facts(facts_of(spec, row, now));
            if on {
                camera = camera.detections(count_at(spec.id, watch.view_of(spec.id), now) as u64);
            }
            camera
        })
        .collect();
    let sending_count = cameras
        .iter()
        .filter(|camera| matches!(camera.state, CameraState::Live | CameraState::Recording))
        .count();
    let open = focused.and_then(camera_of);
    let _ = PageHeader::new("Wall")
        .count(format!("{sending_count} of {} sending", cameras.len()))
        .show(ui, |ui| {
            if let Some(open) = open {
                let button = Button::new(format!("Open {}", open.name))
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .icon(Icon::Maximize2);
                if ui.add(button).clicked() {
                    asked.open = Some(open.id.to_owned());
                }
            }
        });
    let counts = SHOWN.iter().map(|place| {
        Some(
            CAMERAS
                .iter()
                .filter(|camera| place.is_none_or(|place| camera.place == place))
                .count(),
        )
    });
    let labels = SHOWN.iter().map(|place| place.map_or("All", Place::words));
    ui.add(Segmented::new(shown, labels).counts(counts));
    let top = ui.cursor().min;
    let response = CameraWall::new("wall", &cameras)
        .focused(focused)
        .focusable(true)
        .wakeable(true)
        .min(CameraWallMin::Md)
        .show(ui, |ui, camera, rect| {
            let Some(spec) = CAMERAS.iter().find(|spec| spec.id == camera.id) else {
                return;
            };
            if camera.own_presses {
                live_player(ui, watch, spec, rect, focused == Some(spec.id));
            } else if camera.state == CameraState::Asleep {
                // its last picture, from when it began to rest, as the web's poster
                let at = watch
                    .cameras
                    .seen_get(spec.id)
                    .and_then(|row| row.asleep_since)
                    .unwrap_or(now)
                    .floor();
                paint_picture(ui.painter(), rect, spec, watch.view_of(spec.id), at);
            }
        });
    tour_target(ui.ctx(), "wall", Rect::from_min_max(top, ui.min_rect().max));
    if let Some(focus) = response.focus {
        asked.focus = Some(focus);
    }
    asked.wake = response.wake;
    asked
}
