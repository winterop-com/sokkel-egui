//! Layers a map draws between its areas and its routes and markers, as sokkel-ui-maps' layers
//! are children of its map: [`MapView::show_with`](crate::MapView::show_with) hands each the
//! map's painter and projector every frame.

use egui::{Painter, Pos2, Rect, Ui};
use sokkel_egui::Tokens;
use walkers::{Projector, lat_lon};

use crate::geodesy::run_on;

/// What a layer is handed to draw with on a frame.
pub struct LayerFrame<'a> {
    pub ui: &'a Ui,
    /// The map's painter, clipped to the map.
    pub painter: &'a Painter,
    /// The tokens the map wears (the dark scheme's over a dark basemap).
    pub tokens: &'a Tokens,
    pub projector: &'a Projector<'a>,
    /// Where the pointer is over the map, when it is and nothing is dragged.
    pub pointer: Option<Pos2>,
    /// The map's selection, by id.
    pub selected: Option<&'a str>,
}

impl LayerFrame<'_> {
    /// The map's room on the screen.
    pub fn rect(&self) -> Rect {
        self.painter.clip_rect()
    }

    /// Where a position `(lat, lon)` stands on the screen.
    pub fn at(&self, position: (f64, f64)) -> Pos2 {
        self.projector.project(lat_lon(position.0, position.1)).to_pos2()
    }

    /// Where a position stands on the screen, its longitude moved by whole turns to within half a
    /// turn of `near`'s, so a shape round a position across the antimeridian stays whole.
    pub fn at_near(&self, position: (f64, f64), near: f64) -> Pos2 {
        self.at((position.0, run_on(near, position.1)))
    }

    /// Whether motion is reduced: the look's motion setting off, which holds egui's animations still.
    pub fn still(&self) -> bool {
        self.ui.style().animation_time <= 0.0
    }

    /// The seconds since the app started, the clock a layer's motion runs on.
    pub fn time(&self) -> f64 {
        self.ui.input(|i| i.time)
    }

    /// Asks for the next frame while the map is in sight, for a layer that moves.
    pub fn keep_moving(&self) {
        if self.ui.is_rect_visible(self.rect()) {
            self.ui.ctx().request_repaint();
        }
    }
}

/// A layer drawn on a map: under the routes and markers, and its labels over them.
pub trait MapLayer {
    /// Draw under the map's routes and markers; give back the id of what lies under the pointer,
    /// when the layer answers the pointer: a press there makes it the map's selection.
    fn paint(&mut self, frame: &LayerFrame<'_>) -> Option<String>;

    /// Draw over the markers: labels and chips, as the web writes them in the map's overlay.
    fn paint_over(&mut self, _frame: &LayerFrame<'_>) {}

    /// Whether the map's selection may name this id: the layer draws something by it.
    fn holds(&self, _id: &str) -> bool {
        false
    }

    /// Where the layer drew what can be chosen on the last frame, by id, so a popup finds it as it
    /// finds a marker.
    fn places(&self) -> Vec<(String, Pos2)> {
        Vec::new()
    }
}

/// Where in a turn something keyed by `id` starts, from 0 to 1, the same every time: FNV-1a over
/// its UTF-16 units, as the web's `idPhase`.
pub fn id_phase(id: &str) -> f64 {
    let mut hash: u32 = 2_166_136_261;
    for unit in id.encode_utf16() {
        hash = (hash ^ u32::from(unit)).wrapping_mul(16_777_619);
    }
    f64::from(hash) / 4_294_967_296.0
}
