//! The map's tools after sokkel-ui's `Maps/Tracks` stories: the ruler, the compass and the
//! pointer's position, over the waters off the harbor.

use eframe::egui::{Ui, vec2};
use sokkel_egui_maps::{CoordinateFormat, DistanceUnit};
use sokkel_egui_maps::{MapCompass, MapCoordinates, MapRuler, MapView, Marker};

use super::{State, section};

/// Harbor, as the watch's stories place it.
const HARBOR: (f64, f64) = (60.4, 5.27);
/// A contact out at sea, north-west of harbor.
const CONTACT: (f64, f64) = (60.78, 4.26);

/// Each story's map and ruler, kept between frames.
pub struct Maps {
    ruler_map: MapView,
    ruler: MapRuler,
    tools_map: MapView,
    tools_ruler: MapRuler,
}

impl Default for Maps {
    fn default() -> Self {
        Self {
            ruler_map: MapView::new(60.58, 4.8, 8.0),
            ruler: MapRuler::new().default_active(true).default_points(HARBOR, CONTACT),
            tools_map: MapView::new(60.58, 4.8, 8.0),
            tools_ruler: MapRuler::new(),
        }
    }
}

fn places() -> Vec<Marker> {
    vec![
        Marker::new(HARBOR.0, HARBOR.1, "Harbor").id("harbor"),
        Marker::new(CONTACT.0, CONTACT.1, "Contact 14")
            .id("contact-14")
            .series(3),
    ]
}

pub fn ruler(state: &mut State, ui: &mut Ui) {
    let width = ui.available_width();
    section(ui, "From harbor to a contact");
    let Maps {
        ruler_map: map, ruler, ..
    } = &mut state.tool_maps;
    map.show(ui, vec2(width, 460.0), &places(), &[]);
    ruler.show(ui, map);
    MapCoordinates::new().show(ui, map);
}

pub fn tools(state: &mut State, ui: &mut Ui) {
    let width = ui.available_width();
    section(ui, "Ruler, compass and position");
    let Maps {
        tools_map: map,
        tools_ruler: ruler,
        ..
    } = &mut state.tool_maps;
    map.show(ui, vec2(width, 460.0), &places(), &[]);
    ruler.show(ui, map);
    MapCompass::new().show(ui, map);
    MapCoordinates::new()
        .format(CoordinateFormat::Dms)
        .unit(DistanceUnit::Nmi)
        .show(ui, map);
}
