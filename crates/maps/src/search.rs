//! A place search over a map, after sokkel-ui-maps' `MapSearch`: the app brings the geocoder.

use egui::{Rect, Sense, Stroke, StrokeKind, Ui, UiBuilder, vec2};
use sokkel_egui::{Catalog, Search, SearchGroup, SearchResult, SearchWords, tokens};

use crate::{MapCorner, MapView};

/// The words a place search says; the search's own (searching, nothing matches, retry) are
/// [`SearchWords`].
#[derive(Clone, Debug)]
pub struct MapSearchWords {
    /// What the field says while empty.
    pub placeholder: String,
    /// The heading over the places found.
    pub places: String,
}

impl Default for MapSearchWords {
    fn default() -> Self {
        Self {
            placeholder: "Search places".into(),
            places: "Places".into(),
        }
    }
}

impl MapSearchWords {
    /// The words as the catalog holds them (`mapSearch.*`), English where it has none.
    pub fn from_catalog(catalog: &Catalog) -> Self {
        let english = Self::default();
        Self {
            placeholder: catalog.word("mapSearch.placeholder", &english.placeholder),
            places: catalog.word("mapSearch.places", &english.places),
        }
    }
}

/// A place the app's search found: a result as a search lists it, and where it is.
#[derive(Clone, Debug, PartialEq)]
pub struct MapPlace {
    pub result: SearchResult,
    /// Where it stands (`(lat, lon)`), flown to unless it has bounds.
    pub position: Option<(f64, f64)>,
    /// What it covers (`[west, south, east, north]`), such as a city or a region: the map frames
    /// it.
    pub bounds: Option<[f64; 4]>,
}

/// What a place search holds between frames: what is typed, and the app's answer to it.
#[derive(Clone, Debug, Default)]
pub struct MapSearchState {
    /// What is typed; the place last chosen's title once one is.
    pub query: String,
    /// The places the app's search answered with, for [`answered`](Self::answered).
    pub places: Vec<MapPlace>,
    /// The query the places answer.
    pub answered: String,
    /// The app's search is awaited: what is listed stays and cannot be chosen.
    pub searching: bool,
    /// The app's search failed, for this reason: the list says so with Retry.
    pub failed: Option<String>,
    /// The query last asked, and when the field last changed, on the context's clock.
    asked: Option<String>,
    typed_at: Option<f64>,
}

impl MapSearchState {
    /// The app's answer to `query`: the places it names. The search is no longer awaited.
    pub fn answer(&mut self, query: impl Into<String>, places: Vec<MapPlace>) {
        self.answered = query.into();
        self.places = places;
        self.searching = false;
        self.failed = None;
    }

    /// The app's search failed for `reason`.
    pub fn fail(&mut self, reason: impl Into<String>) {
        self.searching = false;
        self.failed = Some(reason.into());
    }
}

/// What a place search asked of the app this frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapSearchResponse {
    /// Ask the app's search for this query: after a pause in typing, once it is long enough, or
    /// again after Retry. The state is marked searching; answer it with
    /// [`MapSearchState::answer`] or [`MapSearchState::fail`], now or on a later frame.
    pub ask: Option<String>,
    /// A place chosen: the map has started toward it.
    pub chosen: Option<MapPlace>,
}

/// A place search over the map, in a corner (the top left by default, with the go-to field): what
/// is typed goes to the app's own search (the app brings the geocoder), asked after a pause in
/// typing once it holds `min_query` characters, and the places it answers are listed under the
/// field as the page's search lists results, under one heading, Places, with Searching, nothing
/// matching and Retry as it says them. Choosing one flies the map there over 900 ms, framing a
/// place's bounds with 48 round it or going to its position, and holds the camera from then on;
/// the field keeps the place's title. A card 224 wide at most, `card` at 95%, padded 4, rounded
/// by `radius-surface`, with the surface's elevation and a 1 ring of the foreground at 10%.
pub struct MapSearch<'a> {
    state: &'a mut MapSearchState,
    corner: MapCorner,
    zoom: f64,
    debounce: f64,
    min_query: usize,
    words: Option<MapSearchWords>,
    search_words: Option<SearchWords>,
}

impl<'a> MapSearch<'a> {
    pub fn new(state: &'a mut MapSearchState) -> Self {
        Self {
            state,
            corner: MapCorner::TopLeft,
            zoom: 12.0,
            debounce: 150.0,
            min_query: 2,
            words: None,
            search_words: None,
        }
    }

    /// The corner it stands in; the top left by default.
    pub fn corner(mut self, corner: MapCorner) -> Self {
        self.corner = corner;
        self
    }

    /// The zoom it flies to for a place with a position alone, unless the map is in closer
    /// already, and the deepest it frames bounds at: 12 by default.
    pub fn zoom(mut self, zoom: f64) -> Self {
        self.zoom = zoom;
        self
    }

    /// Milliseconds of quiet typing before the search is asked again: 150 by default, as the page
    /// search's.
    pub fn debounce(mut self, milliseconds: f64) -> Self {
        self.debounce = milliseconds.max(0.0);
        self
    }

    /// Characters needed before the search is asked: 2 by default.
    pub fn min_query(mut self, least: usize) -> Self {
        self.min_query = least.max(1);
        self
    }

    pub fn words(mut self, words: MapSearchWords) -> Self {
        self.words = Some(words);
        self
    }

    /// The search's own words: searching, nothing matches, failed, retry.
    pub fn search_words(mut self, words: SearchWords) -> Self {
        self.search_words = Some(words);
        self
    }

    /// Draws the search in its corner, after the map has been drawn this frame.
    pub fn show(self, ui: &mut Ui, map: &mut MapView) -> MapSearchResponse {
        if map.dark_ground() {
            let theme = tokens(ui.ctx()).theme.clone();
            return sokkel_egui::scope(ui, &theme, Some(true), |ui| self.draw(ui, map));
        }
        self.draw(ui, map)
    }

    fn draw(self, ui: &mut Ui, map: &mut MapView) -> MapSearchResponse {
        let ctx = ui.ctx().clone();
        let catalog = Catalog::of(&ctx);
        let words = self.words.unwrap_or_else(|| MapSearchWords::from_catalog(&catalog));
        let mut search_words = self.search_words.unwrap_or_else(|| SearchWords::from_catalog(&catalog));
        search_words.placeholder = words.placeholder.clone();
        let t = tokens(&ctx);
        let pad = 4.0;
        let width = 224.0_f32.min(map.corner_width());
        // a finger tall on a phone, as the field is
        let field = if sokkel_egui::is_phone(&ctx) {
            t.density("control").max(t.length("spacing-finger"))
        } else {
            t.density("control")
        };
        let place = map.corner_place(self.corner, vec2(width, pad + field + pad));
        let mut layered = ui.new_child(UiBuilder::new().layer_id(map.layer()).max_rect(map.room()));
        let ui = &mut layered;
        let corners = t.radius("surface");
        let painter = ui.painter().clone();
        painter.add(t.shadow("elevation-surface").as_shape(place, corners));
        painter.rect_filled(place, corners, t.color_at("card", 0.95));
        painter.rect_stroke(
            place,
            corners,
            Stroke::new(1.0, t.color_at("foreground", 0.10)),
            StrokeKind::Outside,
        );
        // the card takes the pointer, so pressing it does not press or drag the map under it
        let _ = ui.interact(place, ui.scope_id().with("map-search"), Sense::click());

        let state = self.state;
        let mut answer = MapSearchResponse::default();
        // the places listed only for the query they answer
        let trimmed = state.query.trim().to_owned();
        let groups = if state.places.is_empty() {
            Vec::new()
        } else {
            vec![SearchGroup {
                kind: "places".into(),
                title: words.places.clone(),
                results: state.places.iter().map(|p| p.result.clone()).collect(),
                total: None,
            }]
        };
        // an answer to an earlier query stays, out of reach, until the app answers this one
        let stale = state.failed.is_none() && (state.searching || state.answered != trimmed);
        let before = state.query.clone();
        let row = Rect::from_min_size(place.min + vec2(pad, pad), vec2(width - pad * 2.0, field));
        let mut row_ui = ui.new_child(UiBuilder::new().max_rect(row));
        let asked = Search::new(("map-search", ui.scope_id()), &mut state.query, &groups)
            .width(row.width())
            .shortcut(false)
            .min_query(self.min_query)
            .searching(stale)
            .failed(state.failed.clone())
            .within(map.room())
            .words(search_words)
            .show(&mut row_ui);
        let now = ctx.input(|i| i.time);
        if state.query != before {
            state.typed_at = Some(now);
        }
        // the search asked at once the first time, then after a pause in typing
        let query = state.query.trim().to_owned();
        if asked.retry {
            state.failed = None;
            state.asked = None;
        }
        if query.chars().count() < self.min_query {
            state.asked = None;
        } else if state.asked.as_deref() != Some(query.as_str()) {
            let quiet = state.typed_at.map_or(f64::INFINITY, |at| (now - at) * 1000.0);
            if state.asked.is_none() || quiet >= self.debounce {
                state.asked = Some(query.clone());
                state.searching = true;
                state.failed = None;
                answer.ask = Some(query);
            } else {
                ctx.request_repaint_after(std::time::Duration::from_secs_f64(
                    (self.debounce - quiet).max(0.0) / 1000.0,
                ));
            }
        }
        if let Some((_, id)) = asked.opened
            && let Some(chosen) = state.places.iter().find(|p| p.result.id == id).cloned()
        {
            // the field keeps the place's title
            state.query = chosen.result.title.clone();
            state.asked = Some(state.query.trim().to_owned());
            state.answered = state.query.trim().to_owned();
            if let Some(bounds) = chosen.bounds {
                let ((lat, lon), zoom) = map.bounds_view(bounds, 48.0, self.zoom);
                map.fly_to(lat, lon, Some(zoom), 0.9);
            } else if let Some((lat, lon)) = chosen.position {
                map.fly_to(lat, lon, Some(map.zoom().max(self.zoom)), 0.9);
            }
            answer.chosen = Some(chosen);
        }
        answer
    }
}
