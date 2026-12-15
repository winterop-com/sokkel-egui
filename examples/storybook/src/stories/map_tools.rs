//! The map's tools after sokkel-ui's `Maps/Tracks` stories: the ruler, the compass and the
//! pointer's position, over the waters off the harbor.

use eframe::egui::{Ui, vec2};
use sokkel_egui::{Icon, SearchResult};
use sokkel_egui_maps::{CoordinateFormat, DistanceUnit, DrawnArea, MapArea, MapAreaShape, MapCorner, MapGoTo};
use sokkel_egui_maps::{MapCompass, MapCoordinates, MapLayerToggle, MapNote, MapRuler, MapView, Marker, Route};
use sokkel_egui_maps::{MapPlace, MapSearch, MapSearchState};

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
    note_maps: [MapView; 2],
    toggle_map: MapView,
    /// Whether the toggles' sites and the patrol's route are shown.
    shown: [bool; 2],
    area_maps: [MapView; 2],
    areas: [MapArea; 2],
    search_map: MapView,
    pub search: MapSearchState,
    go_to: sokkel_egui_maps::MapGoToState,
    /// The place last chosen in the search story.
    found: Option<MapPlace>,
}

impl Default for Maps {
    fn default() -> Self {
        Self {
            ruler_map: MapView::new(60.58, 4.8, 8.0),
            ruler: MapRuler::new().default_active(true).default_points(HARBOR, CONTACT),
            tools_map: MapView::new(60.58, 4.8, 8.0),
            tools_ruler: MapRuler::new(),
            note_maps: [MapView::new(60.38, 5.26, 10.0), MapView::new(60.38, 5.26, 10.0)],
            toggle_map: MapView::new(60.38, 5.26, 10.0),
            shown: [true, false],
            area_maps: [MapView::new(60.38, 5.26, 10.0), MapView::new(60.38, 5.26, 10.0)],
            areas: [
                MapArea::new().default_area(Some(DrawnArea::boxed((60.32, 5.08), (60.48, 5.44)))),
                MapArea::new()
                    .shape(MapAreaShape::Circle)
                    .default_area(Some(DrawnArea::circle((60.40, 5.26), 9_000.0))),
            ],
            search_map: MapView::new(60.38, 5.26, 10.0),
            search: MapSearchState::default(),
            go_to: Default::default(),
            found: None,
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

/// The sites the controls' stories show round harbor, by their state's series.
fn sites() -> Vec<Marker> {
    vec![
        Marker::new(60.39, 5.32, "Harbor").id("harbor"),
        Marker::new(60.45, 5.12, "Juniper").id("juniper").series(1),
        Marker::new(60.34, 5.40, "Larkspur").id("larkspur").series(2),
        Marker::new(60.29, 5.18, "North quay").id("north-quay").series(3),
    ]
}

/// The patrol's route between the sites.
fn patrol() -> Route {
    Route::new([(60.39, 5.32), (60.45, 5.12), (60.29, 5.18), (60.34, 5.40)]).series(4)
}

/// Whether a site stands inside an area: within a box's bounds, or a circle's reach of its center.
fn inside(area: &DrawnArea, site: &Marker) -> bool {
    match area.radius {
        Some(radius) => sokkel_egui_maps::geodesy::distance(area.center, (site.lat, site.lon)) <= radius,
        None => {
            let [west, south, east, north] = area.bounds;
            site.lon >= west && site.lon <= east && site.lat >= south && site.lat <= north
        }
    }
}

pub fn note(state: &mut State, ui: &mut Ui) {
    let width = ui.available_width();
    let Maps { note_maps, .. } = &mut state.tool_maps;
    let chosen = note_maps[0].selected.clone();
    section(ui, "What a press does, then which site is chosen");
    ui.push_id("note-wide", |ui| {
        let map = &mut note_maps[0];
        map.show(ui, vec2(width, 300.0), &sites(), &[]);
        let note = match &chosen {
            None => MapNote::new("Press a site to inspect it").icon(Icon::MousePointerClick),
            Some(id) => MapNote::new(format!("{} chosen", site_name(id))).icon(Icon::MapPin),
        };
        note.show(ui, map);
    });
    section(ui, "A narrow map, the note wrapping in the bottom right");
    ui.push_id("note-narrow", |ui| {
        let map = &mut note_maps[1];
        map.show(ui, vec2(280.0, 220.0), &sites(), &[]);
        MapNote::new("Drag the map to look around; press a site to see its last run.")
            .corner(MapCorner::BottomRight)
            .show(ui, map);
    });
}

/// A site's name by its id.
fn site_name(id: &str) -> String {
    sites()
        .into_iter()
        .find(|site| site.id == id)
        .map_or_else(|| id.to_owned(), |site| site.label)
}

pub fn layer_toggles(state: &mut State, ui: &mut Ui) {
    let width = ui.available_width();
    let Maps {
        toggle_map: map, shown, ..
    } = &mut state.tool_maps;
    section(ui, "The sites shown, the patrol's route hidden");
    let markers = if shown[0] { sites() } else { Vec::new() };
    let routes = if shown[1] { vec![patrol()] } else { Vec::new() };
    map.show(ui, vec2(width, 420.0), &markers, &routes);
    let [sites_shown, route_shown] = shown;
    MapLayerToggle::new("Sites", Icon::MapPin, sites_shown).show(ui, map);
    MapLayerToggle::new("Patrol route", Icon::Route, route_shown).show(ui, map);
}

pub fn area(state: &mut State, ui: &mut Ui) {
    area_story(
        state,
        ui,
        0,
        "A box over harbor: its corners move its edges, its middle moves it",
    );
}

pub fn circle_area(state: &mut State, ui: &mut Ui) {
    area_story(
        state,
        ui,
        1,
        "A circle round harbor: its center moves it, the handle on its edge sets its radius",
    );
}

fn area_story(state: &mut State, ui: &mut Ui, at: usize, title: &str) {
    let width = ui.available_width();
    let Maps { area_maps, areas, .. } = &mut state.tool_maps;
    section(ui, title);
    let (map, tool) = (&mut area_maps[at], &mut areas[at]);
    let all = sites();
    let chosen: Vec<String> = tool.shown().map_or_else(Vec::new, |area| {
        all.iter()
            .filter(|site| inside(area, site))
            .map(|site| site.id.clone())
            .collect()
    });
    // the sites in the area drawn larger
    let markers: Vec<Marker> = all
        .into_iter()
        .map(|site| {
            if chosen.contains(&site.id) {
                site.radius(9.0)
            } else {
                site
            }
        })
        .collect();
    ui.push_id(("area", at), |ui| {
        map.show(ui, vec2(width, 460.0), &markers, &[]);
        tool.show(ui, map);
        let said = match tool.shown() {
            None => "No area drawn".to_owned(),
            Some(_) if chosen.len() == 1 => "1 site in the area".to_owned(),
            Some(_) => format!("{} sites in the area", chosen.len()),
        };
        MapNote::new(said).icon(Icon::SquareDashed).show(ui, map);
    });
}

/// The story's own geocoder: the sites, flown to, and the harbor district, framed by its bounds.
fn gazetteer() -> Vec<MapPlace> {
    let mut places = vec![MapPlace {
        result: SearchResult {
            id: "district-harbor".into(),
            title: "Harbor district".into(),
            detail: Some("District".into()),
            icon: Some(Icon::Map),
            ..Default::default()
        },
        position: None,
        bounds: Some([5.08, 60.28, 5.44, 60.47]),
    }];
    places.extend(sites().into_iter().map(|site| MapPlace {
        result: SearchResult {
            id: format!("site-{}", site.id),
            title: format!("{} site", site.label),
            detail: Some("Site in the harbor district".into()),
            icon: Some(Icon::Building2),
            ..Default::default()
        },
        position: Some((site.lat, site.lon)),
        bounds: None,
    }));
    places
}

/// Places whose name starts a word with what is typed, the first eight.
pub fn find_places(query: &str) -> Vec<MapPlace> {
    let query = query.to_lowercase();
    gazetteer()
        .into_iter()
        .filter(|place| {
            place
                .result
                .title
                .to_lowercase()
                .split_whitespace()
                .any(|word| word.starts_with(&query))
        })
        .take(8)
        .collect()
}

pub fn place_search(state: &mut State, ui: &mut Ui) {
    let width = ui.available_width();
    let Maps {
        search_map: map,
        search,
        go_to,
        found,
        ..
    } = &mut state.tool_maps;
    section(ui, "Find a place by its name");
    map.show(ui, vec2(width, 460.0), &sites(), &[]);
    let asked = MapSearch::new(search).show(ui, map);
    // the story answers at once, as a geocoder close at hand would
    if let Some(query) = asked.ask {
        search.answer(query.clone(), find_places(&query));
    }
    if asked.chosen.is_some() {
        *found = asked.chosen;
    }
    MapGoTo::new(go_to).show(ui, map);
    if let Some(place) = found {
        let detail = place.result.detail.clone().unwrap_or_default();
        MapNote::new(format!("{} \u{b7} {detail}", place.result.title))
            .corner(MapCorner::BottomLeft)
            .show(ui, map);
    }
}

pub fn basemap_gallery(state: &mut State, ui: &mut Ui) {
    let Maps { toggle_map: map, .. } = &mut state.tool_maps;
    section(ui, "Every basemap as a tile, three to a row");
    ui.scope(|ui| {
        ui.set_max_width(240.0);
        map.basemap_gallery(ui, None);
    });
}
