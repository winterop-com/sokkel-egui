//! Layers a map draws between its areas and its routes and markers, as sokkel-ui-maps' layers
//! are children of its map: [`MapView::show_with`](crate::MapView::show_with) hands each the
//! map's painter and projector every frame.

use std::cell::RefCell;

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
    /// The boxes the layers' overlay labels take, so each keeps clear of those of a lower rank.
    pub labels: &'a LabelRegistry,
}

/// Which overlay labels yield to which, as the web's `LABEL_RANK`: a layer's labels keep clear of
/// those of every layer of a lower rank, so a zone's name gives way to a track's, a link's measure
/// to both, and a point's name to all three.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LabelRank {
    Track,
    Zone,
    Link,
    Point,
}

/// The boxes a map's overlay labels take, by the rank of the layer that wrote them, as the web's
/// label registry: a rank written this frame is read as written, one not yet written as it stood
/// on the frame before, so a layer drawn earlier still yields to one of a lower rank drawn after.
#[derive(Debug, Default)]
pub struct LabelRegistry {
    before: Vec<(LabelRank, Rect)>,
    now: RefCell<Vec<(LabelRank, Rect)>>,
    written: RefCell<Vec<LabelRank>>,
}

impl LabelRegistry {
    /// A registry holding the boxes of the frame before.
    pub fn after(before: Vec<(LabelRank, Rect)>) -> Self {
        Self {
            before,
            ..Self::default()
        }
    }

    /// The boxes the labels of every rank lower than `rank` take.
    pub fn taken_before(&self, rank: LabelRank) -> Vec<Rect> {
        let written = self.written.borrow();
        let now = self.now.borrow();
        let from_now = now.iter().filter(|(r, _)| *r < rank);
        let from_before = self.before.iter().filter(|(r, _)| *r < rank && !written.contains(r));
        from_now.chain(from_before).map(|(_, rect)| *rect).collect()
    }

    /// Writes the boxes a layer of `rank` takes this frame, after those of its rank written before.
    pub fn take(&self, rank: LabelRank, boxes: impl IntoIterator<Item = Rect>) {
        let mut written = self.written.borrow_mut();
        if !written.contains(&rank) {
            written.push(rank);
        }
        self.now.borrow_mut().extend(boxes.into_iter().map(|rect| (rank, rect)));
    }

    /// The boxes written this frame, for the next frame's registry.
    pub fn into_written(self) -> Vec<(LabelRank, Rect)> {
        self.now.into_inner()
    }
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

    /// Whether the window is out of sight, minimized or wholly covered, as the web's hidden page.
    pub fn hidden(&self) -> bool {
        self.ui
            .input(|i| i.viewport().minimized == Some(true) || i.viewport().occluded == Some(true))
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

#[cfg(test)]
mod tests {
    use egui::{Rect, pos2, vec2};

    use super::{LabelRank, LabelRegistry};

    fn at(x: f32) -> Rect {
        Rect::from_min_size(pos2(x, 0.0), vec2(10.0, 10.0))
    }

    #[test]
    fn labels_keep_clear_of_those_of_a_lower_rank() {
        // the frame before: a track's name and a zone's
        let registry = LabelRegistry::after(vec![(LabelRank::Track, at(0.0)), (LabelRank::Zone, at(20.0))]);
        // a zone yields to the track's alone, a link to both
        assert_eq!(registry.taken_before(LabelRank::Zone), [at(0.0)]);
        assert_eq!(registry.taken_before(LabelRank::Link), [at(0.0), at(20.0)]);
        assert!(registry.taken_before(LabelRank::Track).is_empty());
        // the tracks written this frame stand in for the frame before's
        registry.take(LabelRank::Track, [at(40.0)]);
        assert_eq!(registry.taken_before(LabelRank::Zone), [at(40.0)]);
        assert_eq!(registry.into_written(), [(LabelRank::Track, at(40.0))]);
    }
}
