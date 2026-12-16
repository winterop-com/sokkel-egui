//! The camera's moves the map's overlays ask for (easing to a place, flying to one) and the corners
//! they stand in, after sokkel-ui-maps' `holdCamera` and corner stacks.

use egui::{Rect, Vec2, pos2};
use walkers::{Position, lat_lon};

use crate::MapView;

/// A corner of the map, where an overlay stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MapCorner {
    #[default]
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl MapCorner {
    fn index(self) -> usize {
        match self {
            MapCorner::TopLeft => 0,
            MapCorner::TopRight => 1,
            MapCorner::BottomLeft => 2,
            MapCorner::BottomRight => 3,
        }
    }

    fn top(self) -> bool {
        matches!(self, MapCorner::TopLeft | MapCorner::TopRight)
    }

    fn left(self) -> bool {
        matches!(self, MapCorner::TopLeft | MapCorner::BottomLeft)
    }
}

/// How a move eases.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ease {
    /// Slow at both ends, as maplibre's default easing.
    InOut,
    /// Fast at first, slowing to its end, as a track layer's transition.
    Out,
}

impl Ease {
    fn at(self, t: f64) -> f64 {
        match self {
            Ease::InOut => t * t * (3.0 - 2.0 * t),
            Ease::Out => 1.0 - (1.0 - t) * (1.0 - t),
        }
    }
}

/// A move of the camera under way.
#[derive(Clone, Copy, Debug)]
struct Flight {
    from: Option<(Position, f64)>,
    to: Position,
    zoom: Option<f64>,
    seconds: f64,
    ease: Ease,
    /// When it began, on the context's clock, once it is first drawn.
    began: Option<f64>,
    /// The bounds the map frames again where it lands, so it fits them from then on as a map the
    /// reader has not moved does.
    refit: Option<[f64; 4]>,
}

/// What the camera does between frames, and what the overlays took of each corner on this one.
#[derive(Debug, Default)]
pub(crate) struct Camera {
    flight: Option<Flight>,
    /// What a follow keeps the map on, and the frame it last did.
    pub(crate) followed: Option<(Position, u64)>,
    /// Whether the reader moved the map by hand (a drag, the wheel, the zoom buttons) since a
    /// follow took the camera: the map then stays where the reader left it when the follow ends.
    pub(crate) by_hand: bool,
    /// How far into the map each corner's overlays reach so far this frame.
    stacks: [f32; 4],
    /// Where each corner's stack starts, from the map's edges.
    starts: [f32; 4],
    /// Whether the reader began dragging the map this frame.
    pub(crate) dragged: bool,
}

/// The room around a corner's stack, as the web's `top-3 left-3`.
const INSET: f32 = 12.0;
/// The gap between overlays stacked in one corner.
const GAP: f32 = 8.0;

impl Camera {
    /// A new frame's corners: the top right one under the map's controls, the bottom ones over
    /// the credits when they are shown.
    pub(crate) fn corners(&mut self, controls_bottom: f32, credits: bool) {
        let bottom = if credits { 28.0 } else { INSET };
        self.starts = [INSET, controls_bottom + GAP, bottom, bottom];
        self.stacks = self.starts;
    }

    /// Moves the camera along its flight, if one is under way: where and how far in it looks now,
    /// and, as it lands, the bounds it frames again there.
    pub(crate) fn step(
        &mut self,
        now: f64,
        center: Position,
        zoom: f64,
        reduced: bool,
    ) -> Option<(Position, Option<f64>, Option<[f64; 4]>)> {
        let flight = self.flight.as_mut()?;
        let (from, from_zoom) = *flight.from.get_or_insert((center, zoom));
        let began = *flight.began.get_or_insert(now);
        let t = if reduced || flight.seconds <= 0.0 {
            1.0
        } else {
            ((now - began) / flight.seconds).clamp(0.0, 1.0)
        };
        let k = flight.ease.at(t);
        let at = lat_lon(
            from.y() + (flight.to.y() - from.y()) * k,
            from.x() + (flight.to.x() - from.x()) * k,
        );
        let zoom = flight.zoom.map(|to| from_zoom + (to - from_zoom) * k);
        let mut refit = None;
        if t >= 1.0 {
            refit = flight.refit;
            self.flight = None;
        }
        Some((at, zoom, refit))
    }

    #[cfg(test)]
    fn flying(&self) -> bool {
        self.flight.is_some()
    }

    pub(crate) fn land(&mut self) {
        self.flight = None;
    }
}

impl MapView {
    /// Where the map looks now, as latitude and longitude.
    pub fn center(&self) -> (f64, f64) {
        let at = self.memory.detached().unwrap_or(self.home);
        (at.y(), at.x())
    }

    /// Moves the camera to a place over `seconds`, slow at both ends, and to `zoom` when given; the
    /// camera is held there after, as the web's `flyTo` holds it. With motion off it goes at once.
    /// Dragging the map, or framing it again, stops the move where it is.
    pub fn fly_to(&mut self, lat: f64, lon: f64, zoom: Option<f64>, seconds: f64) {
        self.move_camera(lat_lon(lat, lon), zoom, seconds, Ease::InOut);
    }

    /// Moves the camera after a moving thing: fast at first, slowing to its end, as a track
    /// layer's transition, so the two glide as one.
    pub(crate) fn ease_after(&mut self, to: Position, seconds: f64) {
        self.move_camera(to, None, seconds, Ease::Out);
    }

    fn move_camera(&mut self, to: Position, zoom: Option<f64>, seconds: f64, ease: Ease) {
        self.camera.flight = Some(Flight {
            from: None,
            to,
            zoom,
            seconds,
            ease,
            began: None,
            refit: None,
        });
    }

    /// Whether the map had room to draw in on this frame: a map not given its size yet (under a
    /// split pane that has not opened) cannot go to a place.
    pub fn has_size(&self) -> bool {
        self.room.width() > 0.0 && self.room.height() > 0.0
    }

    /// Takes the camera back when a follow ends, as the web's `holdCamera` lets it go: the map
    /// eases over 400 ms, slow at both ends, back to its bounds, or to what Fit frames without
    /// them, unless the reader moved it by hand meanwhile; then it stays where the reader left it.
    pub(crate) fn let_go(&mut self) {
        self.camera.followed = None;
        if std::mem::take(&mut self.camera.by_hand) {
            return;
        }
        let Some(bounds) = self.bounds.or(self.every) else {
            return;
        };
        let (to, zoom) = self.fit_view(bounds, self.room.size());
        self.move_camera(to, Some(zoom), 0.4, Ease::InOut);
        if let Some(flight) = self.camera.flight.as_mut() {
            flight.refit = Some(bounds);
        }
    }

    /// Whether the reader began dragging the map on this frame, as an overlay that holds the
    /// camera lets go then.
    pub fn drag_started(&self) -> bool {
        self.camera.dragged
    }

    /// Takes room `size` large in a `corner` of the map as it was drawn this frame, under (or, in a
    /// bottom corner, over) what overlays took it before, 8 apart, 12 in from the map's edges, as
    /// the web stacks its corners: the top right one under the map's controls.
    pub fn corner_place(&mut self, corner: MapCorner, size: Vec2) -> Rect {
        let room = self.room;
        let i = corner.index();
        let taken = self.camera.stacks[i];
        let x = if corner.left() {
            room.left() + INSET
        } else {
            room.right() - INSET - size.x
        };
        let y = if corner.top() {
            room.top() + taken
        } else {
            room.bottom() - taken - size.y
        };
        self.camera.stacks[i] = taken + size.y + GAP;
        Rect::from_min_size(pos2(x, y), size)
    }

    /// The position (`(lat, lon)`) and zoom that frame `bounds` (`[west, south, east, north]`) in
    /// the map's room with `pad` round it, no deeper than `most`, as maplibre's `fitBounds` with
    /// its `padding` and `maxZoom`.
    pub(crate) fn bounds_view(&self, bounds: [f64; 4], pad: f32, most: f64) -> ((f64, f64), f64) {
        let [west, south, east, north] = bounds;
        let y = |lat: f64| {
            let r = lat.clamp(-85.0, 85.0).to_radians();
            (1.0 - (r.tan() + 1.0 / r.cos()).ln() / std::f64::consts::PI) / 2.0
        };
        let (top, bottom) = (y(north), y(south));
        let wide = ((east - west) / 360.0).max(1e-9);
        let tall = (bottom - top).max(1e-9);
        let room = |side: f32| f64::from((side - pad * 2.0).max(1.0));
        let size = self.room.size();
        let zoom = (room(size.x) / (wide * 256.0))
            .log2()
            .min((room(size.y) / (tall * 256.0)).log2())
            .clamp(0.0, most.max(0.0));
        let middle = (top + bottom) / 2.0;
        let lat = (std::f64::consts::PI * (1.0 - 2.0 * middle)).sinh().atan().to_degrees();
        ((lat, (west + east) / 2.0), zoom)
    }

    /// The widest an overlay in a corner may be: the map less its corners' insets.
    pub fn corner_width(&self) -> f32 {
        (self.room.width() - INSET * 2.0).max(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flight_eases_to_its_end_and_lands() {
        let mut camera = Camera {
            flight: Some(Flight {
                from: None,
                to: lat_lon(60.0, 10.0),
                zoom: Some(10.0),
                seconds: 1.0,
                ease: Ease::InOut,
                began: None,
                refit: None,
            }),
            ..Camera::default()
        };
        let (at, zoom, _) = camera.step(5.0, lat_lon(50.0, 0.0), 4.0, false).unwrap();
        assert_eq!(
            (at.y(), at.x(), zoom),
            (50.0, 0.0, Some(4.0)),
            "it starts where the map is"
        );
        let (at, zoom, _) = camera.step(5.5, lat_lon(0.0, 0.0), 0.0, false).unwrap();
        assert!(
            (at.y() - 55.0).abs() < 1e-9 && (zoom.unwrap() - 7.0).abs() < 1e-9,
            "halfway at half time"
        );
        assert!(camera.flying());
        let (at, _, _) = camera.step(6.0, lat_lon(0.0, 0.0), 0.0, false).unwrap();
        assert_eq!((at.y(), at.x()), (60.0, 10.0));
        assert!(!camera.flying(), "it lands");
    }

    #[test]
    fn with_motion_off_it_goes_at_once() {
        let mut camera = Camera {
            flight: Some(Flight {
                from: None,
                to: lat_lon(60.0, 10.0),
                zoom: None,
                seconds: 1.0,
                ease: Ease::Out,
                began: None,
                refit: None,
            }),
            ..Camera::default()
        };
        let (at, zoom, _) = camera.step(0.0, lat_lon(50.0, 0.0), 4.0, true).unwrap();
        assert_eq!((at.y(), at.x(), zoom), (60.0, 10.0, None));
        assert!(!camera.flying());
    }
}
