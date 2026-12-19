//! sokkel-egui's maps: one engine, walkers, as sokkel-ui draws every map with one engine. A
//! [`MapView`] keeps where the map looks and its tiles; [`MapView::show`] draws it at a size, with
//! markers and routes over it in the chart colors, its frame in the tokens' rule and corner, and
//! zoom buttons. Its tiles are OpenFreeMap's vector street map, as sokkel-ui's default basemap,
//! drawn light or dark by the scheme over the ground in `card`, so a tile not yet loaded shows the
//! ground. Without tiles (tests, or offline) it draws the ground with a graticule, so the markers
//! and routes still sit somewhere.

use egui::{Color32, CornerRadius, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2, WidgetText, pos2, vec2};
use sokkel_egui::{Icon, TextRole, Tokens, icons, tokens};
mod area;
mod camera;
mod coordinates;
mod coverage;
mod follow;
pub mod geodesy;
mod go_to;
mod layer;
mod link;
mod note;
mod popup;
mod scale;
mod search;
mod tone;
mod tools;
mod track;
mod zone;
pub use area::{AreaHandle, DrawnArea, MapArea, MapAreaResponse, MapAreaShape, MapAreaWords};
pub use camera::MapCorner;
pub use coordinates::{CoordinateFormat, Hemispheres, format_coordinates, round_scale, scale_bar};
pub use coverage::{CoverageLayer, CoverageSweep, RangeRings, SensorCone};
pub use follow::{MapFollow, MapFollowWords};
pub use geodesy::DistanceUnit;
pub use go_to::{MapGoTo, MapGoToState, MapGoToWords, parse_coordinates};
pub use layer::{LabelRank, LabelRegistry, LayerFrame, MapLayer, id_phase};
pub use link::{ARC_HEIGHT, LinkLayer, LinkPath, LinkWords, MapLink, SayMeasured};
pub use note::MapNote;
pub use popup::{MapPopup, MapPopupResponse, MapPopupRow, MapPopupWords};
pub use scale::{ClassWords, ScaleFormat, SequentialScale};
pub use search::{MapPlace, MapSearch, MapSearchResponse, MapSearchState, MapSearchWords};
pub use tone::{MapTone, ToneColors};
pub use tools::{
    MapCompass, MapCompassWords, MapCoordinates, MapCoordinatesWords, MapLayerToggle, MapRuler, MapRulerResponse,
    MapRulerWords, Measurement,
};
pub use track::{Track, TrackCluster, TrackEffects, TrackLayer, TrackMotion, track_scale};
pub use zone::{Zone, ZoneEdge, ZoneFill, ZoneLayer};

use walkers::{
    HttpOptions, HttpTiles, Map, MapMemory, Position, Projector, Style, StyleLayer, TileId, Tiles, lat_lon,
    sources::{Attribution, OpenFreeMap, TileSource},
};

/// Gets the maps ready to draw their street map's land, water and roads, which are drawn on the
/// GPU: call it once at startup with eframe's wgpu render state,
/// `sokkel_egui_maps::install(cc.wgpu_render_state.as_ref())`. Without it a map draws only the
/// street map's names.
pub use walkers::install_renderer as install;

/// A point on the map with a label, in a series' chart color or a color of its own (a state's).
/// An empty label draws the point alone.
#[derive(Clone, Debug)]
pub struct Marker {
    /// What the map calls the point when it is chosen; its label when not given.
    pub id: String,
    pub lat: f64,
    pub lon: f64,
    pub label: String,
    pub series: usize,
    pub color: Option<Color32>,
    /// Its radius; 7 when not sized by a value.
    pub radius: f32,
}

impl Marker {
    pub fn new(lat: f64, lon: f64, label: impl Into<String>) -> Self {
        let label = label.into();
        Self {
            id: label.clone(),
            lat,
            lon,
            label,
            series: 0,
            color: None,
            radius: 7.0,
        }
    }

    /// The point this large, as a point layer sizes each by its value: larger points are drawn
    /// first, under the smaller, with a thin ring in the card.
    pub fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    pub fn series(mut self, series: usize) -> Self {
        self.series = series;
        self
    }

    /// What the map calls the point when it is chosen, such as a site's id.
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = id.into();
        self
    }

    /// The point in this color rather than its series', such as its state's.
    pub fn color(mut self, color: Color32) -> Self {
        self.color = Some(color);
        self
    }
}

/// Where a map keeps the tokens it wore on the last frame, by its response's id.
fn worn_id(map: egui::Id) -> egui::Id {
    map.with("sokkel-map-worn")
}

/// Where a map's legend keeps the corner it took on the last frame, by the map's response's id.
fn legend_corner_id(map: egui::Id) -> egui::Id {
    map.with("sokkel-map-legend-corner")
}

/// A corner of the map an overlay takes, as the web's `cornerBoxes`: how far it reaches in from
/// the map's side and from its top or bottom.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct CornerBox {
    left: bool,
    top: bool,
    width: f32,
    height: f32,
}

/// The room kept around framed data, as the web's `FIT_MARGIN`.
const FIT_MARGIN: f32 = 24.0;

/// The padding at each side (left, right, top, bottom) that frames data in a map `size` large
/// largest while keeping clear of every corner in `boxes`, as the web's `fitCamera`: each corner is
/// cleared either sideways or vertically, whichever leaves the data bigger. `scale` is how many
/// points the bounds take at zoom 0, across and down.
fn fit_padding(size: Vec2, boxes: &[CornerBox], scale: (f64, f64)) -> [f32; 4] {
    let mut best: Option<(f64, [f32; 4])> = None;
    for mask in 0..1_u32 << boxes.len() {
        let mut pad = [FIT_MARGIN; 4];
        for (index, corner) in boxes.iter().enumerate() {
            if (mask >> index) & 1 == 1 {
                let side = if corner.left { 0 } else { 1 };
                pad[side] = pad[side].max(corner.width + 8.0);
            } else {
                let side = if corner.top { 2 } else { 3 };
                pad[side] = pad[side].max(corner.height + 8.0);
            }
        }
        if pad[0] + pad[1] >= size.x - 16.0 || pad[2] + pad[3] >= size.y - 16.0 {
            continue;
        }
        let zoom = (f64::from(size.x - pad[0] - pad[1]) / scale.0)
            .log2()
            .min((f64::from(size.y - pad[2] - pad[3]) / scale.1).log2());
        if best.is_none_or(|(most, _)| zoom > most) {
            best = Some((zoom, pad));
        }
    }
    best.map_or([FIT_MARGIN; 4], |(_, pad)| pad)
}

/// The page's theme in a scheme, read in a child of `ui` so the page's layout keeps no room for it.
fn in_scheme(ui: &mut Ui, theme: &str, dark: bool) -> std::sync::Arc<Tokens> {
    let mut aside = ui.new_child(egui::UiBuilder::new());
    sokkel_egui::scope(&mut aside, theme, Some(dark), |ui| tokens(ui.ctx()))
}

/// What a map's corner says its points' colors mean, after sokkel-ui's `MapLegend`: a title, a
/// line under it, and a row per class with its dot, its words and how many points are in it.
#[derive(Clone, Debug)]
pub struct MapLegend {
    title: String,
    description: Option<String>,
    rows: Vec<(Color32, String, usize)>,
    ramp: Option<(Vec<Color32>, String, String)>,
    /// A scale's classes as a stepped ramp, each break written under the edge it stands at.
    scale: Option<(Vec<Color32>, Vec<String>)>,
    captions: Option<(String, String)>,
    no_data: Option<String>,
}

impl MapLegend {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            description: None,
            rows: Vec::new(),
            ramp: None,
            scale: None,
            captions: None,
            no_data: None,
        }
    }

    /// A sequential scale as a stepped ramp 10 tall, each break written under the edge between two
    /// classes, as the web's `MapLegend` with a `scale` in its `ramp` layout.
    pub fn scale(mut self, scale: &SequentialScale) -> Self {
        self.scale = Some((scale.colors.clone(), scale.break_labels()));
        self
    }

    /// Words under the two ends of a scale's ramp, such as `Less` and `More`, as the web's `captions`.
    pub fn captions(mut self, low: impl Into<String>, high: impl Into<String>) -> Self {
        self.captions = Some((low.into(), high.into()));
        self
    }

    /// The swatch an area with no figure is drawn in (hatched), with this label, as the web's
    /// `noData`; its words default to `No data` there.
    pub fn no_data(mut self, label: impl Into<String>) -> Self {
        self.no_data = Some(label.into());
        self
    }

    /// A sequential scale's classes as a stepped ramp 10 tall, with `low` and `high` under its
    /// ends, as the web's legend of a scale with `captions`.
    pub fn ramp(mut self, colors: Vec<Color32>, low: impl Into<String>, high: impl Into<String>) -> Self {
        self.ramp = Some((colors, low.into(), high.into()));
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn row(mut self, color: Color32, label: impl Into<String>, count: usize) -> Self {
        self.rows.push((color, label.into(), count));
        self
    }

    /// Draws the legend in the bottom-left corner of the map, 12 in, 224 wide: `map` is what
    /// [`MapView::show`] returned, so the legend stands in the map's layer, full screen too.
    pub fn show(self, ui: &Ui, map: &Response) {
        let painter = ui.ctx().layer_painter(map.layer_id).with_clip_rect(map.rect);
        let worn = worn_id(map.id);
        let map_id = map.id;
        let map = map.rect;
        let t = ui
            .ctx()
            .data(|d| d.get_temp::<std::sync::Arc<Tokens>>(worn))
            .unwrap_or_else(|| tokens(ui.ctx()));
        let font = TextRole::Help.font(&t);
        let line = t.text("help").line_height;
        let rows = self.rows.len() as f32;
        let ramp_height = self.ramp.as_ref().map_or(0.0, |_| 10.0 + 4.0 + line);
        // the scale's ramp, its breaks' row 16 tall under it, then the captions' row
        let small = egui::FontId::new(t.text("2xs").size, egui::FontFamily::Proportional);
        let small_line = t.text("2xs").line_height;
        let scale_height = self.scale.as_ref().map_or(0.0, |_| {
            10.0 + 4.0 + small_line + self.captions.as_ref().map_or(0.0, |_| small_line)
        });
        let no_data_height = self.no_data.as_ref().map_or(0.0, |_| 6.0 + line);
        let height = 12.0
            + line
            + self.description.as_ref().map_or(0.0, |_| line)
            + 8.0
            + rows * 24.0
            + ramp_height
            + scale_height
            + no_data_height
            + 8.0;
        let width = 224.0_f32.min(map.width() - 24.0);
        let card = Rect::from_min_size(
            pos2(map.left() + 12.0, map.bottom() - 12.0 - height),
            vec2(width, height),
        );
        // the corner it takes, which the map keeps clear of when it frames its data
        let corner = CornerBox {
            left: true,
            top: false,
            width: card.right() - map.left(),
            height: map.bottom() - card.top(),
        };
        ui.ctx().data_mut(|d| d.insert_temp(legend_corner_id(map_id), corner));
        painter.rect(
            card,
            t.radius("surface"),
            t.color("popover"),
            Stroke::new(1.0, t.color("border-strong")),
            StrokeKind::Inside,
        );
        let ink = t.color("popover-foreground");
        let muted = t.color("muted-foreground");
        let x = card.left() + 12.0;
        let mut y = card.top() + 12.0;
        let title = WidgetText::from(
            TextRole::Help
                .rich(&t, &self.title)
                .variation("wght", t.weight(sokkel_egui::Weight::Medium)),
        )
        .into_galley(ui, Some(egui::TextWrapMode::Truncate), width - 24.0, font.clone());
        painter.galley(pos2(x, y + (line - title.size().y) / 2.0), title, ink);
        y += line;
        if let Some(description) = &self.description {
            painter.text(
                pos2(x, y + line / 2.0),
                egui::Align2::LEFT_CENTER,
                description,
                font.clone(),
                muted,
            );
            y += line;
        }
        y += 8.0;
        if let Some((colors, low, high)) = &self.ramp {
            let bar = Rect::from_min_size(pos2(x, y), vec2(width - 24.0, 10.0));
            let step = bar.width() / colors.len().max(1) as f32;
            for (index, color) in colors.iter().enumerate() {
                let cell = Rect::from_min_size(pos2(bar.left() + step * index as f32, bar.top()), vec2(step, 10.0));
                painter.rect_filled(cell, CornerRadius::ZERO, *color);
            }
            painter.rect_stroke(
                bar,
                t.radius("mini"),
                Stroke::new(1.0, t.color_at("foreground", 0.1)),
                StrokeKind::Outside,
            );
            let under = bar.bottom() + 4.0 + line / 2.0;
            painter.text(
                pos2(bar.left(), under),
                egui::Align2::LEFT_CENTER,
                low,
                font.clone(),
                muted,
            );
            painter.text(
                pos2(bar.right(), under),
                egui::Align2::RIGHT_CENTER,
                high,
                font.clone(),
                muted,
            );
            y += ramp_height;
        }
        if let Some((colors, breaks)) = &self.scale {
            let bar = Rect::from_min_size(pos2(x, y), vec2(width - 24.0, 10.0));
            let step = bar.width() / colors.len().max(1) as f32;
            for (index, color) in colors.iter().enumerate() {
                let cell = Rect::from_min_size(pos2(bar.left() + step * index as f32, bar.top()), vec2(step, 10.0));
                painter.rect_filled(cell, CornerRadius::ZERO, *color);
            }
            painter.rect_stroke(
                bar,
                t.radius("mini"),
                Stroke::new(1.0, t.color_at("foreground", 0.1)),
                StrokeKind::Outside,
            );
            let row = bar.bottom() + 4.0;
            for (index, written) in breaks.iter().enumerate() {
                painter.text(
                    pos2(bar.left() + step * (index + 1) as f32, row + small_line / 2.0),
                    egui::Align2::CENTER_CENTER,
                    written,
                    small.clone(),
                    muted,
                );
            }
            if let Some((low, high)) = &self.captions {
                let under = row + small_line + small_line / 2.0;
                painter.text(
                    pos2(bar.left(), under),
                    egui::Align2::LEFT_CENTER,
                    low,
                    small.clone(),
                    muted,
                );
                painter.text(
                    pos2(bar.right(), under),
                    egui::Align2::RIGHT_CENTER,
                    high,
                    small.clone(),
                    muted,
                );
            }
            y += scale_height;
        }
        if let Some(label) = &self.no_data {
            let middle = y + 6.0 + line / 2.0;
            let swatch = Rect::from_center_size(pos2(x + 6.0, middle), vec2(12.0, 12.0));
            no_data_swatch(&painter, &t, swatch);
            painter.text(
                pos2(x + 20.0, middle),
                egui::Align2::LEFT_CENTER,
                label,
                font.clone(),
                ink,
            );
            y += no_data_height;
        }
        for (color, label, count) in &self.rows {
            let middle = y + 12.0;
            painter.circle_filled(pos2(x + 6.0, middle), 6.0, *color);
            painter.text(
                pos2(x + 20.0, middle),
                egui::Align2::LEFT_CENTER,
                label,
                font.clone(),
                ink,
            );
            painter.text(
                pos2(card.right() - 12.0, middle),
                egui::Align2::RIGHT_CENTER,
                count.to_string(),
                font.clone(),
                muted,
            );
            y += 24.0;
        }
    }
}

/// A line through points, in a chart color.
#[derive(Clone, Debug)]
pub struct Route {
    pub points: Vec<(f64, f64)>,
    pub series: usize,
}

impl Route {
    pub fn new(points: impl IntoIterator<Item = (f64, f64)>) -> Self {
        Self {
            points: points.into_iter().collect(),
            series: 0,
        }
    }

    pub fn series(mut self, series: usize) -> Self {
        self.series = series;
        self
    }
}

/// What the map draws under its markers, as sokkel-ui-maps' preset basemaps: the street map
/// light or dark (both in the tokens' colors), NASA's Blue Marble, or the ground alone. A map
/// that has not been given one draws the street map light or dark by the scheme.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Basemap {
    Light,
    Dark,
    Satellite,
    Blank,
}

impl Basemap {
    /// Every basemap the switcher offers, in the web's order.
    pub const ALL: [Basemap; 4] = [Basemap::Light, Basemap::Dark, Basemap::Satellite, Basemap::Blank];

    pub fn name(self) -> &'static str {
        match self {
            Basemap::Light => "Light",
            Basemap::Dark => "Dark",
            Basemap::Satellite => "Satellite",
            Basemap::Blank => "Blank",
        }
    }

    /// The preview the switcher shows beside its name, as the web's; none for the ground alone.
    fn preview(self) -> Option<&'static [u8]> {
        match self {
            Basemap::Light => Some(include_bytes!("../assets/previews/light.jpg")),
            Basemap::Dark => Some(include_bytes!("../assets/previews/dark.jpg")),
            Basemap::Satellite => Some(include_bytes!("../assets/previews/satellite.jpg")),
            Basemap::Blank => None,
        }
    }

    fn credits(self) -> Option<&'static str> {
        match self {
            Basemap::Light | Basemap::Dark => Some("OpenFreeMap © OpenMapTiles © OpenStreetMap contributors"),
            Basemap::Satellite => Some("NASA Blue Marble NASA GIBS"),
            Basemap::Blank => None,
        }
    }
}

/// Where a map looks and what it draws its ground from; keep one per map between frames.
pub struct MapView {
    memory: MapMemory,
    /// Where the street map comes from, once asked for.
    source: Option<Source>,
    /// The street map, styled for the colors in `styled`.
    tiles: Option<HttpTiles>,
    styled: Option<([Color32; 2], bool)>,
    home: Position,
    /// Where the map was made to look.
    start: Position,
    zoom: f64,
    framed: bool,
    /// The bounds to frame once the map's size is known, as `[west, south, east, north]`.
    pending: Option<Option<[f64; 4]>>,
    /// The marker chosen by pressing it, by its id; pressing the map elsewhere lets it go.
    pub selected: Option<String>,
    /// Where each marker was drawn on the last frame, by its id, and the map's room.
    points: Vec<(String, Pos2)>,
    room: Rect,
    /// The bounds last framed, which Fit goes back to; every marker when none were.
    bounds: Option<[f64; 4]>,
    /// What Fit frames without bounds on the last frame: every marker, else every area.
    every: Option<[f64; 4]>,
    /// The size and zoom the bounds were last framed at: a map the reader has not moved since is
    /// framed again when its size changes, as a grid settles its widths.
    fitted: Option<(Vec2, f64)>,
    /// The corners the overlays took when the bounds were last framed, and on the last frame: a
    /// map framed before its legend was drawn is framed again clear of it.
    fitted_corners: Vec<CornerBox>,
    corners: Vec<CornerBox>,
    /// The map's response's id on the last frame, which its legend keeps its corner under.
    last_id: Option<egui::Id>,
    /// Drawn over the whole window, as the web's full screen.
    pub full: bool,
    /// The layer the map was drawn in on the last frame, which its legend and card draw in too.
    layer: egui::LayerId,
    /// Whether the map wore the dark scheme over a dark basemap in the light scheme on the last
    /// frame, so its legend and card wear it too.
    dark_ground: bool,
    /// The basemap chosen; the street map by the scheme when none is.
    pub basemap: Option<Basemap>,
    /// NASA's Blue Marble, once it is drawn.
    satellite: Option<HttpTiles>,
    /// Whether the basemap switcher's menu is open.
    switching: bool,
    /// Boundaries drawn under the markers, pressed to choose one by its id.
    pub areas: Vec<Area>,
    /// No basemap offered: the card's ground alone, and no switcher, as the web's `basemaps={[]}`.
    pub bare: bool,
    /// The camera's moves and the corners' overlays.
    camera: camera::Camera,
    /// Where the pointer is over the map on this frame, and where a press on it landed.
    pointer: Option<Pos2>,
    press: Option<Pos2>,
    /// A tool (the ruler) takes the map's presses: they measure rather than choose, and Escape is
    /// the tool's. `taking` is set by the tool as it draws, `taken` read from the frame before.
    taking: bool,
    taken: bool,
    /// A tool (the area's drawing) holds the map still under a drag: `holding` is set by the tool
    /// as it draws, `held` read from the frame before.
    holding: bool,
    held: bool,
    /// Where a press on the map itself (not on an overlay over it) began, while it is held down.
    down: Option<Pos2>,
}

impl MapView {
    /// A map centered on a place at a zoom level (0 the world, about 12 a city), with no tiles.
    pub fn new(lat: f64, lon: f64, zoom: f64) -> Self {
        let mut memory = MapMemory::default();
        let _ = memory.set_zoom(zoom);
        Self {
            memory,
            source: None,
            tiles: None,
            styled: None,
            home: lat_lon(lat, lon),
            start: lat_lon(lat, lon),
            zoom,
            framed: true,
            pending: None,
            selected: None,
            points: Vec::new(),
            room: Rect::NOTHING,
            bounds: None,
            every: None,
            fitted: None,
            fitted_corners: Vec::new(),
            corners: Vec::new(),
            last_id: None,
            full: false,
            layer: egui::LayerId::background(),
            dark_ground: false,
            basemap: None,
            satellite: None,
            switching: false,
            areas: Vec::new(),
            bare: false,
            camera: camera::Camera::default(),
            pointer: None,
            press: None,
            taking: false,
            taken: false,
            holding: false,
            held: false,
            down: None,
        }
    }

    /// Whether the map draws its own border and corners; off for a map that fills a pane.
    pub fn framed(mut self, framed: bool) -> Self {
        self.framed = framed;
        self
    }

    /// Frame `bounds` (`[west, south, east, north]` in degrees) the next time the map is drawn, or,
    /// with `None`, the place and zoom it was made with.
    pub fn frame(&mut self, bounds: Option<[f64; 4]>) {
        self.pending = Some(bounds);
        self.bounds = bounds;
    }

    /// Look at `bounds` within a map `size` large at the deepest zoom that shows them whole, 24 in
    /// from its edges and clear of the corners its overlays (the controls, a legend) took on the
    /// last frame, as the web's `fitCamera`: the bounds' middle in the middle of the room left.
    fn fit(&mut self, bounds: [f64; 4], size: Vec2) {
        let (home, zoom) = self.fit_view(bounds, size);
        self.home = home;
        self.memory = MapMemory::default();
        let _ = self.memory.set_zoom(zoom);
        self.fitted = Some((size, self.memory.zoom()));
        self.fitted_corners = self.corners.clone();
        self.camera.land();
    }

    /// Where the map looks, and how far in, to frame `bounds` in a map `size` large, as
    /// [`fit`](Self::fit) frames them.
    fn fit_view(&self, bounds: [f64; 4], size: Vec2) -> (walkers::Position, f64) {
        let [west, south, east, north] = bounds;
        let y = |lat: f64| {
            let r = lat.clamp(-85.0, 85.0).to_radians();
            (1.0 - (r.tan() + 1.0 / r.cos()).ln() / std::f64::consts::PI) / 2.0
        };
        let (top, bottom) = (y(north), y(south));
        let wide = ((east - west) / 360.0).max(1e-6);
        let tall = (bottom - top).max(1e-6);
        let corners = self.corners.clone();
        let [left, right, over, under] = fit_padding(size, &corners, (wide * 256.0, tall * 256.0));
        let room = |side: f32, pad: f32| f64::from((side - pad).max(side * 0.5));
        let zoom = (room(size.x, left + right) / (wide * 256.0))
            .log2()
            .min((room(size.y, over + under) / (tall * 256.0)).log2())
            .clamp(0.0, 18.0);
        // the bounds' middle moved by half the difference of the padding either side, in the
        // world's units at that zoom
        let world = 256.0 * 2f64.powf(zoom);
        let x = ((west + east) / 2.0 + 180.0) / 360.0 - f64::from(left - right) / 2.0 / world;
        let middle = (top + bottom) / 2.0 - f64::from(over - under) / 2.0 / world;
        let lat = (std::f64::consts::PI * (1.0 - 2.0 * middle)).sinh().atan().to_degrees();
        (lat_lon(lat, x * 360.0 - 180.0), zoom)
    }

    /// Draw OpenFreeMap's vector street map under the map, light or dark by the scheme, as
    /// sokkel-ui's default basemap: with an identifying `user_agent` (natively; a browser sends its
    /// own), and `cache`, a folder that keeps tiles until they expire.
    pub fn with_tiles(
        mut self,
        ctx: &egui::Context,
        user_agent: &'static str,
        cache: Option<std::path::PathBuf>,
    ) -> Self {
        self.source = Some(Source {
            ctx: ctx.clone(),
            user_agent,
            cache,
        });
        self
    }

    /// The street map styled for the tokens in use, made again when their ground or ink changes.
    fn tiles_for(&mut self, t: &Tokens, dark: bool) {
        let Some(source) = self.source.as_ref() else {
            return;
        };
        let key = ([t.color("card"), t.color("foreground")], dark);
        if self.styled != Some(key) || self.tiles.is_none() {
            let options = HttpOptions {
                cache: source.cache.clone(),
                user_agent: Some(walkers::HeaderValue::from_static(source.user_agent)),
                ..HttpOptions::default()
            };
            self.tiles = Some(HttpTiles::with_options_and_style(
                Planet::new(source.user_agent),
                options,
                street_style(t, dark),
                source.ctx.clone(),
            ));
            self.styled = Some(key);
        }
    }

    /// The basemap drawn: the one chosen, or the street map by the scheme.
    pub fn shown(&self, dark: bool) -> Basemap {
        self.basemap
            .unwrap_or(if dark { Basemap::Dark } else { Basemap::Light })
    }

    /// NASA's Blue Marble from its tile service, made the first time it is drawn.
    fn satellite_tiles(&mut self) {
        let Some(source) = self.source.as_ref() else {
            return;
        };
        if self.satellite.is_none() {
            let options = HttpOptions {
                cache: source.cache.clone(),
                user_agent: Some(walkers::HeaderValue::from_static(source.user_agent)),
                ..HttpOptions::default()
            };
            self.satellite = Some(HttpTiles::with_options(BlueMarble, options, source.ctx.clone()));
        }
    }

    /// Look at the place and zoom the map was made with again.
    pub fn reset(&mut self) {
        self.home = self.start;
        self.memory = MapMemory::default();
        let _ = self.memory.set_zoom(self.zoom);
        self.camera.land();
    }

    /// Draw the map at `size`, with `routes` and then `markers` over it. Drag to pan, scroll or
    /// pinch to zoom; its buttons zoom in and out, fit back to what it framed (or to every
    /// marker), and take it to full screen: over the whole window, its place in the page keeping
    /// its ground, until Exit full screen or Escape.
    pub fn show(&mut self, ui: &mut Ui, size: Vec2, markers: &[Marker], routes: &[Route]) -> Response {
        self.show_with(ui, size, markers, routes, &mut [])
    }

    /// [`show`](Self::show) with `layers` drawn over its areas and under its routes and markers,
    /// in order, each one's labels over the markers: a press on what a layer answers with makes it
    /// the map's selection, after a marker under the press.
    pub fn show_with(
        &mut self,
        ui: &mut Ui,
        size: Vec2,
        markers: &[Marker],
        routes: &[Route],
        layers: &mut [&mut dyn MapLayer],
    ) -> Response {
        self.taken = std::mem::take(&mut self.taking);
        self.held = std::mem::take(&mut self.holding);
        if !self.full {
            return self.draw(ui, size, markers, routes, layers);
        }
        let t = tokens(ui.ctx());
        let (place, _) = ui.allocate_exact_size(size, Sense::hover());
        ui.painter().rect_filled(place, CornerRadius::ZERO, t.color("card"));
        // Escape leaves full screen, unless a card is open to close first
        if self.selected.is_none() && !self.taken && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.full = false;
            ui.ctx().request_repaint();
        }
        let screen = ui.ctx().content_rect();
        egui::Area::new(ui.scope_id().with("map-full"))
            .order(egui::Order::Foreground)
            .fixed_pos(screen.min)
            .show(ui.ctx(), |ui| self.draw(ui, screen.size(), markers, routes, layers))
            .inner
    }

    /// The layer the map was drawn in on the last frame: its page's, or the full screen's.
    pub fn layer(&self) -> egui::LayerId {
        self.layer
    }

    /// Whether the map wore the dark scheme on the last frame where the page wears the light one:
    /// over a dark basemap, as its parts read on that ground.
    pub fn dark_ground(&self) -> bool {
        self.dark_ground
    }

    fn draw(
        &mut self,
        ui: &mut Ui,
        size: Vec2,
        markers: &[Marker],
        routes: &[Route],
        layers: &mut [&mut dyn MapLayer],
    ) -> Response {
        let t = tokens(ui.ctx());
        let dark = ui.visuals().dark_mode;
        let shown = self.shown(dark);
        let has_tiles = self.source.is_some() && shown != Basemap::Blank;
        // the corners the overlays took on the last frame: the controls', and a legend's
        let legend = self
            .last_id
            .and_then(|id| ui.ctx().data_mut(|d| d.remove_temp::<CornerBox>(legend_corner_id(id))));
        self.corners.retain(|corner| !(corner.left && !corner.top));
        self.corners.extend(legend);
        // what Fit frames without bounds: every marker, else every area
        self.every = markers
            .iter()
            .fold(None::<[f64; 4]>, |b, m| {
                Some(match b {
                    None => [m.lon, m.lat, m.lon, m.lat],
                    Some([w, s, e, n]) => [w.min(m.lon), s.min(m.lat), e.max(m.lon), n.max(m.lat)],
                })
            })
            .or_else(|| areas_bounds(&self.areas));
        self.room = Rect::from_min_size(ui.cursor().min, size);
        // a follow not shown on the frame before has ended: the camera is taken back
        let frame_nr = ui.ctx().cumulative_frame_nr();
        if self.camera.followed.is_some_and(|(_, shown)| shown + 1 < frame_nr) {
            self.let_go();
        }
        match self.pending.take() {
            Some(Some(bounds)) => self.fit(bounds, size),
            Some(None) => self.reset(),
            None => {
                let unmoved = self.fitted.is_some_and(|(at, zoom)| {
                    (at != size || self.fitted_corners != self.corners)
                        && self.memory.detached().is_none()
                        && self.memory.zoom() == zoom
                });
                if unmoved && let Some(bounds) = self.bounds {
                    self.fit(bounds, size);
                }
            }
        }
        // a move of the camera under way, held where it lands
        let reduced = ui.style().animation_time <= 0.0;
        let now = ui.input(|i| i.time);
        let center = self.memory.detached().unwrap_or(self.home);
        if let Some((at, zoom, refit)) = self.camera.step(now, center, self.memory.zoom(), reduced) {
            self.memory.center_at(at);
            if let Some(zoom) = zoom {
                let _ = self.memory.set_zoom(zoom.clamp(0.0, 18.0));
            }
            // landed back on its bounds: framed by them again, as a map the reader has not moved
            if let Some(bounds) = refit {
                self.fit(bounds, size);
            }
            ui.ctx().request_repaint();
        }
        // never so far out that the world is narrower than the map: it is drawn once, not
        // repeated sideways, so the room either side of it would stand empty
        let least = least_zoom(size);
        if self.memory.zoom() < least {
            let _ = self.memory.set_zoom(least);
        }
        // a zoom the reader makes by hand (the wheel, a pinch) keeps the map where they leave it
        let zoom_before = self.memory.zoom();
        let home = self.home;
        // over a dark basemap (the dark street map, the satellite's) in the light scheme the map
        // wears the dark scheme, in the page's theme, so its layers, labels, chips and controls read
        // on its ground; a light basemap in the dark scheme keeps the page's scheme
        let dark_ground = !t.dark && matches!(shown, Basemap::Dark | Basemap::Satellite);
        let map_t = if dark_ground {
            in_scheme(ui, &t.theme, true)
        } else {
            t.clone()
        };
        let t_page = t;
        let t = map_t;
        let tiles = match shown {
            Basemap::Light | Basemap::Dark => {
                // the street map is styled in its own scheme's colors whatever the page's
                let dark_tiles = shown == Basemap::Dark;
                let style_t = if dark_tiles == t.dark {
                    t.clone()
                } else {
                    in_scheme(ui, &t.theme, dark_tiles)
                };
                self.tiles_for(&style_t, dark_tiles);
                self.tiles.as_mut().map(|tiles| tiles as &mut dyn Tiles)
            }
            Basemap::Satellite => {
                self.satellite_tiles();
                self.satellite.as_mut().map(|tiles| tiles as &mut dyn Tiles)
            }
            Basemap::Blank => None,
        };
        let mut points = Vec::new();
        let mut anchors: Vec<(String, Pos2)> = Vec::new();
        let mut area_hit: Option<String> = None;
        let mut dragged = false;
        let held = self.held;
        let mut down = None;
        let mut layer_hit: Option<String> = None;
        let selected = self.selected.clone();
        let response = ui
            .allocate_ui(size, |ui| {
                ui.set_min_size(size);
                // the ground in `card`, under the tiles, showing where one has not loaded
                let room = Rect::from_min_size(ui.cursor().min, size);
                let corners = if self.framed && !self.full {
                    t.radius("surface")
                } else {
                    CornerRadius::ZERO
                };
                ui.painter().rect_filled(room, corners, t.color("card"));
                Map::new(tiles, &mut self.memory, home)
                    .zoom_with_ctrl(false)
                    // a tool drawing on the map holds it still under a drag
                    .drag_pan_buttons(if held {
                        egui::DragPanButtons::empty()
                    } else {
                        egui::DragPanButtons::PRIMARY
                    })
                    .show(ui, |ui, response, projector, _| {
                        let painter = ui.painter_at(response.rect);
                        dragged = response.drag_started();
                        down = response
                            .is_pointer_button_down_on()
                            .then(|| ui.input(|i| i.pointer.press_origin()))
                            .flatten();
                        if self.bare {
                            painter.rect_filled(response.rect, corners, t.color("card"));
                        } else if !has_tiles {
                            ground(&painter, &t, response.rect, projector, corners);
                        }
                        // the area under the pointer, outlined
                        let hovered = response.hover_pos().and_then(|pos| {
                            let at = projector.unproject(pos.to_vec2());
                            self.areas
                                .iter()
                                .find(|a| a.holds(at.x(), at.y()))
                                .map(|a| a.id.clone())
                        });
                        draw_areas(&painter, &t, projector, &self.areas, hovered.as_deref());
                        // the area under a press, as longitude and latitude
                        if response.clicked()
                            && let Some(pos) = response.interact_pointer_pos()
                        {
                            let at = projector.unproject(pos.to_vec2());
                            area_hit = self
                                .areas
                                .iter()
                                .find(|a| a.holds(at.x(), at.y()))
                                .map(|a| a.id.clone());
                        }
                        let labels_id = response.id.with("labels");
                        let labels = LabelRegistry::after(
                            ui.data(|d| d.get_temp::<Vec<(LabelRank, Rect)>>(labels_id))
                                .unwrap_or_default(),
                        );
                        let frame = LayerFrame {
                            ui,
                            painter: &painter,
                            tokens: &t,
                            projector,
                            pointer: response.hover_pos().filter(|_| !response.dragged()),
                            selected: selected.as_deref(),
                            labels: &labels,
                        };
                        // the last layer drawn is the top one, which answers the pointer first
                        for layer in layers.iter_mut() {
                            if let Some(id) = layer.paint(&frame) {
                                layer_hit = Some(id);
                            }
                        }
                        overlays(&painter, &t, projector, markers, routes);
                        for layer in layers.iter_mut() {
                            layer.paint_over(&frame);
                        }
                        ui.data_mut(|d| d.insert_temp(labels_id, labels.into_written()));
                        // where a popup stands for each area: the middle of its largest outline
                        anchors = self
                            .areas
                            .iter()
                            .filter_map(|area| {
                                let (lon, lat) = area.anchor()?;
                                Some((area.id.clone(), projector.project(lat_lon(lat, lon)).to_pos2()))
                            })
                            .collect();
                        points = markers
                            .iter()
                            .map(|m| {
                                let at = projector.project(lat_lon(m.lat, m.lon)).to_pos2();
                                (m.id.clone(), at, m.radius)
                            })
                            .collect();
                        if has_tiles && let Some(credits) = shown.credits() {
                            attribution(ui, &painter, &t, response.rect, credits);
                        }
                    })
                    .response
            })
            .inner;
        let rect = response.rect;
        // a marker pressed is chosen, the map pressed elsewhere lets it go
        let near = |pos: Pos2| {
            points
                .iter()
                .filter(|(_, at, radius)| at.distance(pos) <= radius.max(7.0) + 3.0)
                .min_by(|a, b| a.1.distance(pos).total_cmp(&b.1.distance(pos)))
                .map(|(id, _, _)| id.clone())
        };
        if !self.taken && (response.hover_pos().and_then(near).is_some() || layer_hit.is_some()) {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        self.pointer = response
            .contains_pointer()
            .then(|| ui.input(|i| i.pointer.hover_pos()))
            .flatten()
            .filter(|at| rect.contains(*at));
        self.press = response.clicked().then(|| response.interact_pointer_pos()).flatten();
        self.down = down;
        if response.clicked() && !self.taken {
            self.selected = response
                .interact_pointer_pos()
                .and_then(near)
                .or(layer_hit)
                .or(area_hit);
        }
        if let Some(chosen) = &self.selected
            && !points.iter().any(|(id, _, _)| id == chosen)
            && !self.areas.iter().any(|a| a.id == *chosen)
            && !layers.iter().any(|layer| layer.holds(chosen))
        {
            self.selected = None;
        }
        self.points = points.into_iter().map(|(id, at, _)| (id, at)).collect();
        self.points.extend(anchors);
        // where each layer drew what it can be chosen by, so a popup finds it
        for layer in layers.iter() {
            self.points.extend(layer.places());
        }
        self.room = rect;
        self.layer = response.layer_id;
        self.dark_ground = dark_ground;
        // dragging the map stops a move of the camera where it is
        self.camera.dragged = dragged;
        if dragged {
            self.camera.land();
        }
        if dragged || self.memory.zoom() != zoom_before {
            self.camera.by_hand = true;
        }
        // the tokens the map wears, for its legend, which knows the map by its response
        ui.ctx().data_mut(|d| d.insert_temp(worn_id(response.id), t.clone()));
        if self.framed && !self.full {
            ui.painter().rect_stroke(
                rect,
                t_page.radius("surface"),
                Stroke::new(1.0, t_page.color("border")),
                StrokeKind::Inside,
            );
        }
        // the controls in the scheme the map wears, as its layers are
        let controls_bottom = if dark_ground {
            let mut over = ui.new_child(egui::UiBuilder::new().max_rect(rect));
            sokkel_egui::scope(&mut over, &t.theme, Some(true), |ui| {
                self.controls(ui, &t, rect, markers, shown)
            })
        } else {
            self.controls(ui, &t, rect, markers, shown)
        };
        let credits = has_tiles && shown.credits().is_some();
        self.camera.corners(controls_bottom - rect.top(), credits);
        // the controls' corner, 10 in from the top right, the stack 28 wide; the legend's is
        // kept by the legend under this frame's id
        self.corners.retain(|corner| !(!corner.left && corner.top));
        self.corners.push(CornerBox {
            left: false,
            top: true,
            width: 10.0 + 28.0,
            height: controls_bottom - 8.0 - rect.top(),
        });
        self.last_id = Some(response.id);
        response
    }

    /// Where the marker with this id was drawn on the last frame, or the area's card stands.
    pub fn point_of(&self, id: &str) -> Option<Pos2> {
        self.points.iter().find(|(one, _)| one == id).map(|(_, at)| *at)
    }

    /// The zoom the map looks at now: 0 the world in 256 points, one more each halving.
    pub fn zoom(&self) -> f64 {
        self.memory.zoom()
    }

    /// The map's room on the last frame.
    pub fn room(&self) -> Rect {
        self.room
    }

    /// Look at `bounds` (`[west, south, east, north]`) the next time the map is drawn, without
    /// changing what Fit goes back to.
    pub fn zoom_to(&mut self, bounds: [f64; 4]) {
        self.pending = Some(Some(bounds));
    }

    /// The tokens the map answering `map` wore, which its legend draws in: the dark scheme over a
    /// dark basemap.
    pub fn worn(ctx: &egui::Context, map: &Response) -> std::sync::Arc<Tokens> {
        ctx.data(|d| d.get_temp::<std::sync::Arc<Tokens>>(worn_id(map.id)))
            .unwrap_or_else(|| tokens(ctx))
    }

    /// The control stack in the top right corner: zoom in, zoom out and fit as one group, then
    /// full screen, each a 28 square in the popover's ground, as the web's map controls. Where the
    /// stack ends.
    fn controls(&mut self, ui: &mut Ui, t: &Tokens, rect: Rect, markers: &[Marker], shown: Basemap) -> f32 {
        const SIZE: f32 = 28.0;
        let right = rect.right() - 10.0;
        let mut top = rect.top() + 10.0;
        let fit_words = "Fit to the data";
        let (full_icon, full_words) = if self.full {
            (Icon::Shrink, "Exit full screen")
        } else {
            (Icon::Expand, "Full screen")
        };
        let basemap_words = "Basemap";
        let groups: [&[(Icon, &str)]; 3] = [
            &[
                (Icon::Plus, "Zoom in"),
                (Icon::Minus, "Zoom out"),
                (Icon::LocateFixed, fit_words),
            ],
            &[(full_icon, full_words)],
            &[(Icon::Layers, basemap_words)],
        ];
        // a map with no basemap offered has no switcher
        let groups = if self.bare { &groups[..2] } else { &groups[..] };
        let mut switcher = Rect::NOTHING;
        let mut pressed = None;
        for group in groups {
            let whole = Rect::from_min_size(pos2(right - SIZE, top), vec2(SIZE, SIZE * group.len() as f32));
            let corners = t.radius("control");
            ui.painter().rect_filled(whole, corners, t.color("popover"));
            for (i, (icon, label)) in group.iter().enumerate() {
                let button = Rect::from_min_size(pos2(whole.left(), whole.top() + i as f32 * SIZE), vec2(SIZE, SIZE));
                let response = ui.interact(button, ui.scope_id().with(("map-control", *label)), Sense::click());
                response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, *label));
                if response.hovered() {
                    let corner = |first: bool| if first { corners.nw } else { 0 };
                    let last = i + 1 == group.len();
                    let shape = CornerRadius {
                        nw: corner(i == 0),
                        ne: corner(i == 0),
                        sw: if last { corners.sw } else { 0 },
                        se: if last { corners.se } else { 0 },
                    };
                    ui.painter().rect_filled(button, shape, t.color("muted"));
                }
                if i > 0 {
                    ui.painter()
                        .hline(button.x_range(), button.top(), Stroke::new(1.0, t.color("border")));
                }
                icons::paint(ui.painter(), button.center(), *icon, 16.0, t.color("foreground"));
                if *label == basemap_words {
                    switcher = button;
                }
                if response.on_hover_text(*label).clicked() {
                    pressed = Some(*label);
                }
            }
            ui.painter()
                .rect_stroke(whole, corners, Stroke::new(1.0, t.color("border")), StrokeKind::Inside);
            top = whole.bottom() + 8.0;
        }
        match pressed {
            Some("Zoom in") => {
                let _ = self.memory.set_zoom((self.memory.zoom() + 1.0).clamp(2.0, 18.0));
                self.camera.by_hand = true;
            }
            Some("Zoom out") => {
                let least = least_zoom(rect.size()).max(2.0);
                let _ = self.memory.set_zoom((self.memory.zoom() - 1.0).clamp(least, 18.0));
                self.camera.by_hand = true;
            }
            Some(label) if label == fit_words => {
                let every = markers.iter().fold(None::<[f64; 4]>, |b, m| {
                    Some(match b {
                        None => [m.lon, m.lat, m.lon, m.lat],
                        Some([w, s, e, n]) => [w.min(m.lon), s.min(m.lat), e.max(m.lon), n.max(m.lat)],
                    })
                });
                // with no markers, every area
                let every = every.or_else(|| areas_bounds(&self.areas));
                self.pending = Some(self.bounds.or(every));
            }
            Some(label) if label == basemap_words => self.switching = !self.switching,
            Some(_) => {
                self.full = !self.full;
                ui.ctx().request_repaint();
            }
            None => {}
        }
        if self.switching && pressed != Some(basemap_words) {
            self.basemap_menu(ui, t, switcher, shown);
        }
        top - 8.0
    }

    /// The basemap switcher's menu, to the left of its button: the label, then a row per basemap
    /// with its preview and name, a check before the one drawn, as the web's `BasemapSwitcher`.
    fn basemap_menu(&mut self, ui: &mut Ui, t: &Tokens, button: Rect, shown: Basemap) {
        const ROW: f32 = 44.0;
        const LABEL: f32 = 28.0;
        let size = vec2(208.0, 4.0 + LABEL + ROW * Basemap::ALL.len() as f32 + 4.0);
        let menu = Rect::from_min_size(pos2(button.left() - 4.0 - size.x, button.top()), size);
        // over the map and its legend, a full screen map too
        let area = egui::Area::new(ui.scope_id().with("map-basemap-menu"))
            .order(egui::Order::Tooltip)
            .fixed_pos(menu.min)
            .show(ui.ctx(), |ui| Self::basemap_rows(ui, t, menu, shown));
        let chosen = area.inner;
        let away = ui.input(|i| i.pointer.any_click())
            && ui
                .input(|i| i.pointer.interact_pos())
                .is_some_and(|p| !menu.contains(p) && !button.contains(p));
        if let Some(basemap) = chosen {
            self.basemap = Some(basemap);
            self.switching = false;
        } else if away || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.switching = false;
        }
    }

    /// The menu's ground, its label and a row per basemap; the basemap pressed.
    fn basemap_rows(ui: &mut Ui, t: &Tokens, menu: Rect, shown: Basemap) -> Option<Basemap> {
        const ROW: f32 = 44.0;
        const LABEL: f32 = 28.0;
        let size = menu.size();
        ui.allocate_rect(menu, Sense::hover());
        let corners = t.radius("md");
        ui.painter().add(t.shadow("elevation-pop").as_shape(menu, corners));
        ui.painter().rect(
            menu,
            corners,
            t.color("popover"),
            Stroke::new(1.0, t.color("border")),
            StrokeKind::Inside,
        );
        let label = WidgetText::from(
            TextRole::Help
                .rich(t, "Basemap")
                .variation("wght", t.weight(sokkel_egui::Weight::Medium)),
        )
        .into_galley(
            ui,
            Some(egui::TextWrapMode::Extend),
            f32::INFINITY,
            TextRole::Help.font(t),
        );
        ui.painter().galley(
            pos2(
                menu.left() + 4.0 + 6.0,
                menu.top() + 4.0 + (LABEL - label.size().y) / 2.0,
            ),
            label,
            t.color("muted-foreground"),
        );
        let mut chosen = None;
        for (i, basemap) in Basemap::ALL.into_iter().enumerate() {
            let row = Rect::from_min_size(
                pos2(menu.left() + 4.0, menu.top() + 4.0 + LABEL + i as f32 * ROW),
                vec2(size.x - 8.0, ROW),
            );
            let response = ui.interact(row, ui.scope_id().with(("map-basemap", basemap.name())), Sense::click());
            response.widget_info(|| {
                egui::WidgetInfo::selected(egui::Role::RadioButton, true, basemap == shown, basemap.name())
            });
            if response.hovered() {
                ui.painter().rect_filled(row, t.radius("md"), t.color("accent"));
            }
            if basemap == shown {
                icons::paint(
                    ui.painter(),
                    pos2(row.left() + 6.0 + 8.0, row.center().y),
                    Icon::Check,
                    16.0,
                    t.color("popover-foreground"),
                );
            }
            let preview = Rect::from_min_size(pos2(row.left() + 28.0, row.center().y - 16.0), vec2(44.0, 32.0));
            let mini = CornerRadius::same(t.length("radius-mini").floor() as u8);
            match basemap
                .preview()
                .and_then(|bytes| preview_texture(ui.ctx(), basemap.name(), bytes))
            {
                Some(texture) => {
                    egui::Image::new((texture.id(), preview.size()))
                        .corner_radius(mini)
                        .paint_at(ui, preview);
                }
                None => {
                    // the ground alone: the card with a dot every 6, as the web's blank preview
                    ui.painter().rect_filled(preview, mini, t.color("card"));
                    let dots = ui.painter().with_clip_rect(preview.shrink(1.0));
                    let mut y = preview.top() + 3.0;
                    while y < preview.bottom() {
                        let mut x = preview.left() + 3.0;
                        while x < preview.right() {
                            dots.circle_filled(pos2(x, y), 0.5, t.color("border-strong"));
                            x += 6.0;
                        }
                        y += 6.0;
                    }
                }
            }
            ui.painter().rect_stroke(
                preview,
                mini,
                Stroke::new(1.0, t.color_at("foreground", 0.15)),
                StrokeKind::Outside,
            );
            ui.painter().text(
                pos2(preview.right() + 10.0, row.center().y),
                egui::Align2::LEFT_CENTER,
                basemap.name(),
                TextRole::Body.font(t),
                t.color("popover-foreground"),
            );
            if response.clicked() {
                chosen = Some(basemap);
            }
        }
        chosen
    }
}

/// A basemap's preview as a texture, decoded once and kept by the context.
impl MapView {
    /// Every basemap as a preview tile with its name, the drawn one ringed, after sokkel-ui-maps'
    /// `BasemapGallery`: the choice laid out in a panel rather than behind the map's switcher. A
    /// [`SwatchPicker`](sokkel_egui::SwatchPicker) three to a row at its small size, named
    /// `label` (`basemap.label`, "Basemap"), so the arrow keys move between the basemaps and
    /// choose; marked changed when one is chosen.
    pub fn basemap_gallery(&mut self, ui: &mut Ui, label: Option<&str>) -> Response {
        let ctx = ui.ctx().clone();
        let label = label.map_or_else(
            || sokkel_egui::Catalog::of(&ctx).word("basemap.label", "Basemap"),
            str::to_owned,
        );
        let options: Vec<sokkel_egui::SwatchOption> = Basemap::ALL
            .into_iter()
            .map(|basemap| {
                let picture = match basemap
                    .preview()
                    .and_then(|bytes| preview_texture(&ctx, basemap.name(), bytes))
                {
                    Some(texture) => sokkel_egui::SwatchPicture::Image(egui::ImageSource::Texture(
                        egui::load::SizedTexture::from_handle(&texture),
                    )),
                    None => sokkel_egui::SwatchPicture::Paint(std::sync::Arc::new(|painter, rect, t| {
                        blank_preview(painter, t, rect)
                    })),
                };
                sokkel_egui::SwatchOption::new(basemap.name(), basemap.name(), picture)
            })
            .collect();
        let shown = self.shown(ui.visuals().dark_mode);
        let mut chosen = Some(shown.name().to_owned());
        let response = sokkel_egui::SwatchPicker::new(("basemap-gallery", ui.scope_id()), &mut chosen, &options)
            .size(sokkel_egui::SwatchSize::Sm)
            .columns(3)
            .label(label)
            .show(ui);
        if response.changed()
            && let Some(basemap) = Basemap::ALL.into_iter().find(|b| Some(b.name()) == chosen.as_deref())
        {
            self.basemap = Some(basemap);
        }
        response
    }
}

/// The ground alone, as the blank basemap's preview: the card with a dot every 6, as the web's.
fn blank_preview(painter: &egui::Painter, t: &Tokens, preview: Rect) {
    painter.rect_filled(preview, t.radius("mini"), t.color("card"));
    let dots = painter.with_clip_rect(preview.shrink(1.0).intersect(painter.clip_rect()));
    let mut y = preview.top() + 3.0;
    while y < preview.bottom() {
        let mut x = preview.left() + 3.0;
        while x < preview.right() {
            dots.circle_filled(pos2(x, y), 0.5, t.color("border-strong"));
            x += 6.0;
        }
        y += 6.0;
    }
}

fn preview_texture(ctx: &egui::Context, name: &str, bytes: &[u8]) -> Option<egui::TextureHandle> {
    let id = egui::Id::unique(("sokkel-map-preview", name));
    if let Some(texture) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return Some(texture);
    }
    let image = image::load_from_memory_with_format(bytes, image::ImageFormat::Jpeg)
        .ok()?
        .to_rgba8();
    let size = [image.width() as usize, image.height() as usize];
    let pixels = egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw());
    let texture = ctx.load_texture(format!("map-preview-{name}"), pixels, egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, texture.clone()));
    Some(texture)
}

/// OpenFreeMap's current build of the world map, which it names at `https://tiles.openfreemap.org/planet`
/// (its TileJSON). Its builds are dated and an old one may be retired, so the build is looked up
/// once a run, in the background; until the answer comes, or if the lookup fails, tiles come from
/// the build walkers names.
struct Planet {
    current: &'static std::sync::Mutex<Option<String>>,
}

impl Planet {
    fn new(user_agent: &'static str) -> Self {
        static CURRENT: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
        static ASKED: std::sync::Once = std::sync::Once::new();
        ASKED.call_once(|| {
            std::thread::spawn(move || {
                if let Some(template) = current_planet(user_agent)
                    && let Ok(mut current) = CURRENT.lock()
                {
                    *current = Some(template);
                }
            });
        });
        Self { current: &CURRENT }
    }
}

/// The tile url template OpenFreeMap's TileJSON names for its current build.
fn current_planet(user_agent: &str) -> Option<String> {
    let answer = reqwest::blocking::Client::builder()
        .user_agent(user_agent)
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .ok()?
        .get("https://tiles.openfreemap.org/planet")
        .send()
        .ok()?
        .error_for_status()
        .ok()?
        .text()
        .ok()?;
    let json: serde_json::Value = serde_json::from_str(&answer).ok()?;
    let template = json.get("tiles")?.get(0)?.as_str()?;
    template.contains("{z}").then(|| template.to_owned())
}

impl TileSource for Planet {
    fn tile_url(&self, tile_id: TileId) -> String {
        match self.current.lock().ok().and_then(|c| c.clone()) {
            Some(template) => template
                .replace("{z}", &tile_id.zoom.to_string())
                .replace("{x}", &tile_id.x.to_string())
                .replace("{y}", &tile_id.y.to_string()),
            None => OpenFreeMap.tile_url(tile_id),
        }
    }

    fn attribution(&self) -> Attribution {
        OpenFreeMap.attribution()
    }

    fn tile_size(&self) -> u32 {
        OpenFreeMap.tile_size()
    }

    fn max_zoom(&self) -> u8 {
        OpenFreeMap.max_zoom()
    }
}

/// NASA's cloud-free Blue Marble mosaic from GIBS, public domain, sharp to about a region's scale.
struct BlueMarble;

impl TileSource for BlueMarble {
    fn tile_url(&self, tile_id: TileId) -> String {
        format!(
            "https://gibs.earthdata.nasa.gov/wmts/epsg3857/best/BlueMarble_NextGeneration/default/GoogleMapsCompatible_Level8/{}/{}/{}.jpeg",
            tile_id.zoom, tile_id.y, tile_id.x
        )
    }

    fn attribution(&self) -> Attribution {
        Attribution {
            text: "NASA Blue Marble, NASA GIBS",
            url: "https://earthobservatory.nasa.gov/features/BlueMarble",
            logo_light: None,
            logo_dark: None,
        }
    }

    fn max_zoom(&self) -> u8 {
        8
    }
}

/// Where a map's street map comes from: the host's identifying user agent and a tile cache.
struct Source {
    ctx: egui::Context,
    user_agent: &'static str,
    cache: Option<std::path::PathBuf>,
}

/// `share` of `a` over `b`, as `color-mix` mixes two opaque colors.
fn mix(a: Color32, b: Color32, share: f32) -> Color32 {
    let channel = |x: u8, y: u8| (x as f32 * share + y as f32 * (1.0 - share)).round() as u8;
    Color32::from_rgb(channel(a.r(), b.r()), channel(a.g(), b.g()), channel(a.b(), b.b()))
}

/// The street map in the tokens' colors, a pale map after the web's light and dark street maps:
/// no background of its own, so the ground (`card`) is the land; water, land use, buildings, roads
/// and borders in the foreground at small shares over it; place names in the web's ink (the
/// foreground at 80%) over a halo in the ground, the rest of the names muted; and every name in
/// its Latin form where the tiles have one, so a name in a script the fonts lack still reads.
fn street_style(t: &Tokens, dark: bool) -> Style {
    let palette = if dark {
        walkers::Palette::dark()
    } else {
        walkers::Palette::light()
    };
    let mut style = walkers::Waymark::new(palette).build();
    let ground = t.color("card");
    let ink = t.color("foreground");
    let tone = |share: f32| walkers::Color(walkers::json!(sokkel_egui::hex(mix(ink, ground, share))));
    let source = |layer: &walkers::SourceLayer| layer.to_string();
    style
        .layers
        .retain(|layer| !matches!(layer, StyleLayer::Background { .. }));
    for layer in &mut style.layers {
        match layer {
            StyleLayer::Fill {
                source_layer, paint, ..
            } => {
                let from = source(source_layer);
                let share = if from.contains("water") {
                    0.12
                } else if from.contains("building") {
                    0.07
                } else {
                    0.04
                };
                paint.fill_color = Some(tone(share));
            }
            StyleLayer::Line {
                source_layer, paint, ..
            } => {
                let from = source(source_layer);
                let share = if from.contains("boundary") {
                    0.28
                } else if from.contains("water") {
                    0.12
                } else {
                    0.1
                };
                paint.line_color = Some(tone(share));
            }
            StyleLayer::Symbol {
                source_layer,
                filter,
                layout,
                paint,
                ..
            } => {
                let place = source(source_layer).contains("place");
                // a country's name small, as the web's street maps write it, not walkers' 18
                if place && format!("{filter:?}").contains("\"country\"") {
                    layout.text_size = Some(walkers::Float(walkers::json!(11.0)));
                    layout.text_field = Some(walkers::json!([
                        "coalesce",
                        ["get", "name:latin"],
                        ["get", "name:en"],
                        ["get", "name"]
                    ]));
                }
                if layout.text_field == Some(walkers::json!(["get", "name"])) {
                    layout.text_field = Some(walkers::json!(["coalesce", ["get", "name:latin"], ["get", "name"]]));
                }
                let paint = paint.get_or_insert_with(Default::default);
                paint.text_color = Some(if place {
                    tone(0.8)
                } else {
                    walkers::Color(walkers::json!(sokkel_egui::hex(t.color("muted-foreground"))))
                });
                paint.text_halo_color = Some(walkers::Color(walkers::json!(sokkel_egui::hex(ground))));
            }
            _ => {}
        }
    }
    style
}

/// The least zoom at which the world, 256 points wide at zoom 0, is as wide as `size`.
fn least_zoom(size: Vec2) -> f64 {
    (f64::from(size.x.max(1.0)) / 256.0).log2().max(0.0)
}

/// The ground without tiles: `card`, and a graticule in the foreground at 14% over it, its lines
/// at least 64 apart (every 1, 2, 5, 10, 15, 30 or 45 degrees, as the zoom allows) across the view.
fn ground(painter: &egui::Painter, t: &Tokens, rect: Rect, projector: &Projector, corners: CornerRadius) {
    painter.rect_filled(rect, corners, t.color("card"));
    let stroke = Stroke::new(1.0, t.color_at("foreground", 0.14));
    let corner = |p: Pos2| projector.unproject(p.to_vec2());
    let (nw, se) = (corner(rect.left_top()), corner(rect.right_bottom()));
    let (west, east) = (nw.x(), se.x());
    let (north, south) = (nw.y().min(85.0), se.y().max(-85.0));
    let per_degree = f64::from(rect.width()) / (east - west).max(1e-6);
    let step = [1.0, 2.0, 5.0, 10.0, 15.0, 30.0, 45.0]
        .into_iter()
        .find(|step| step * per_degree >= 64.0)
        .unwrap_or(90.0);
    let mut lat = (south / step).floor() * step;
    while lat <= north {
        let a = projector.project(lat_lon(lat, west)).to_pos2();
        let b = projector.project(lat_lon(lat, east)).to_pos2();
        painter.line_segment([a, b], stroke);
        lat += step;
    }
    let mut lon = (west / step).floor() * step;
    while lon <= east {
        let a = projector.project(lat_lon(north, lon)).to_pos2();
        let b = projector.project(lat_lon(south, lon)).to_pos2();
        painter.line_segment([a, b], stroke);
        lon += step;
    }
}

fn series_color(t: &Tokens, series: usize) -> Color32 {
    t.color(&format!("chart-{}", series % 5 + 1))
}

/// Routes, cased in the ground so they read over any tile, then markers with their labels.
fn overlays(painter: &egui::Painter, t: &Tokens, projector: &Projector, markers: &[Marker], routes: &[Route]) {
    let at = |lat: f64, lon: f64| -> Pos2 { projector.project(lat_lon(lat, lon)).to_pos2() };
    for route in routes {
        let points: Vec<Pos2> = route.points.iter().map(|(lat, lon)| at(*lat, *lon)).collect();
        painter.add(egui::Shape::line(
            points.clone(),
            Stroke::new(5.0, t.color("background")),
        ));
        painter.add(egui::Shape::line(
            points,
            Stroke::new(3.0, series_color(t, route.series)),
        ));
    }
    let font = TextRole::Help.font(t);
    let mut order: Vec<&Marker> = markers.iter().collect();
    order.sort_by(|a, b| b.radius.total_cmp(&a.radius));
    for marker in order {
        let point = at(marker.lat, marker.lon);
        let sized = marker.radius != 7.0;
        let fill = marker.color.unwrap_or_else(|| series_color(t, marker.series));
        painter.circle(
            point,
            marker.radius,
            if sized { fill.gamma_multiply(0.95) } else { fill },
            Stroke::new(if sized { 1.25 } else { 1.5 }, t.color("card")),
        );
        if marker.label.is_empty() {
            continue;
        }
        let galley = painter.layout_no_wrap(marker.label.clone(), font.clone(), t.color("popover-foreground"));
        let pill = Rect::from_min_size(pos2(point.x + 10.0, point.y - 10.0), galley.size() + vec2(12.0, 4.0));
        painter.rect(
            pill,
            t.radius("chip"),
            t.color("popover"),
            Stroke::new(1.0, t.color("border")),
            StrokeKind::Inside,
        );
        painter.galley(pill.min + vec2(6.0, 2.0), galley, t.color("popover-foreground"));
    }
}

/// The credits the street map's hosts ask to be shown on the map, as the web's.
fn attribution(ui: &Ui, painter: &egui::Painter, t: &Tokens, rect: Rect, credits: &str) {
    let text = WidgetText::from(TextRole::Help.rich(t, credits)).into_galley(
        ui,
        Some(egui::TextWrapMode::Extend),
        f32::INFINITY,
        TextRole::Help.font(t),
    );
    let pill = Rect::from_min_size(
        rect.right_bottom() - text.size() - vec2(16.0, 10.0),
        text.size() + vec2(10.0, 4.0),
    );
    painter.rect_filled(pill, t.radius("chip"), t.color("popover").gamma_multiply(0.9));
    painter.galley(pill.min + vec2(5.0, 2.0), text, t.color("muted-foreground"));
}

/// The colors of a sequential scale of `count` classes, as sokkel-ui-maps' `sequentialScale` ramps
/// them from `hue`: the first 70% of the way from 26% of the hue over the card to the hue itself,
/// the rest toward the foreground, 35% at the last.
pub fn sequential_colors(t: &Tokens, hue: &str, count: usize) -> Vec<Color32> {
    let hue = t.color(hue);
    (0..count)
        .map(|index| {
            let at = if count <= 1 {
                1.0
            } else {
                index as f32 / (count - 1) as f32
            };
            if at <= 0.7 {
                let share = (26.0 + 74.0 * at / 0.7).round() / 100.0;
                mix(hue, t.color("card"), share)
            } else {
                let share = (35.0 * (at - 0.7) / 0.3).round() / 100.0;
                mix(t.color("foreground"), hue, share)
            }
        })
        .collect()
}

/// The class of `value` on a scale of ascending `breaks`: how many breaks it reaches.
pub fn class_of(breaks: &[f64], value: f64) -> usize {
    breaks.iter().take_while(|b| value >= **b).count()
}

/// A point's radius sized by its value, as sokkel-ui-maps' `pointRadius`: the value's square root
/// drawn from `near` to `far` across the domain from 0 to `most`.
pub fn point_radius(value: f64, most: f64, near: f32, far: f32) -> f32 {
    if most <= 0.0 {
        return far;
    }
    let share = (value.max(0.0).sqrt() / most.sqrt()).clamp(0.0, 1.0) as f32;
    near + (far - near) * share
}

#[cfg(test)]
mod tests {
    /// Asks OpenFreeMap for its current build; it reaches the network, so it runs only when asked
    /// (`cargo test -p sokkel-egui-maps -- --ignored`).
    #[test]
    #[ignore]
    fn the_current_planet_is_named() {
        let template = super::current_planet("sokkel-egui-test").expect("an answer");
        assert!(template.starts_with("https://tiles.openfreemap.org/planet/"));
        assert!(template.ends_with("/{z}/{x}/{y}.pbf"));
    }

    #[test]
    fn areas_are_read_from_geojson() {
        let geojson = serde_json::json!({
            "type": "FeatureCollection",
            "features": [
                {"type": "Feature", "id": "harbor", "properties": {"name": "Harbor"},
                 "geometry": {"type": "Polygon", "coordinates": [[[0.0, 0.0], [2.0, 0.0], [2.0, 2.0], [0.0, 0.0]]]}},
                {"type": "Feature", "properties": {"code": 7, "name": "Juniper"},
                 "geometry": {"type": "MultiPolygon", "coordinates": [
                     [[[3.0, 0.0], [4.0, 0.0], [4.0, 1.0], [3.0, 0.0]]],
                     [[[5.0, 5.0], [6.0, 5.0], [6.0, 6.0], [5.0, 5.0]]]]}},
                {"type": "Feature", "id": "point", "properties": {},
                 "geometry": {"type": "Point", "coordinates": [1.0, 1.0]}}
            ]
        });
        let areas = super::areas_from_geojson(&geojson, "code", "name");
        assert_eq!(areas.len(), 2);
        assert_eq!((areas[0].id.as_str(), areas[0].label.as_str()), ("harbor", "Harbor"));
        assert_eq!((areas[1].id.as_str(), areas[1].rings().len()), ("7", 2));
        assert!(areas[0].holds(1.5, 0.5));
        assert_eq!(super::areas_bounds(&areas), Some([0.0, 0.0, 6.0, 6.0]));
    }
}

/// How an area stands out, as sokkel-ui-maps' `AREA_EMPHASIS`: the selection, what is lit with it,
/// or a plain area.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Emphasis {
    Plain,
    Highlighted,
    Selected,
}

impl Emphasis {
    /// Its fill and edge, as the web's `AREA_EMPHASIS`: the color at the fill's share over the
    /// card, and the edge in the color itself (a plain edge the muted ink at 70% over the card).
    pub fn colors(self, t: &Tokens) -> (Color32, Color32) {
        let over = |color: Color32, share: f32| mix(color, t.color("card"), share);
        match self {
            Emphasis::Selected => (over(t.color("map-selection"), 0.3), t.color("map-selection")),
            Emphasis::Highlighted => (over(t.color("map-highlight"), 0.16), t.color("map-highlight")),
            Emphasis::Plain => (
                over(t.color("muted-foreground"), 0.07),
                mix(t.color("muted-foreground"), t.color("card"), 0.7),
            ),
        }
    }
}

/// A region's boundary on the map, as sokkel-ui-maps' `BoundaryLayer` draws one: its outlines as
/// longitude and latitude, filled and edged by its emphasis, pressed to choose it.
#[derive(Clone, Debug)]
pub struct Area {
    pub id: String,
    pub label: String,
    /// What the area is filled with: its emphasis, or a choropleth's class color, or the hatch
    /// of no figure.
    pub fill: AreaFill,
    /// Each polygon's outer ring, as longitude and latitude.
    rings: Vec<Vec<(f64, f64)>>,
    /// Each ring's triangles, as indices into it, cut once when the area is made.
    triangles: Vec<Vec<[usize; 3]>>,
    pub emphasis: Emphasis,
}

impl Area {
    /// An area from its polygons' outer rings, each as longitude and latitude.
    pub fn new(id: impl Into<String>, label: impl Into<String>, rings: Vec<Vec<(f64, f64)>>) -> Self {
        let triangles = rings.iter().map(|ring| triangulate(ring)).collect();
        Self {
            id: id.into(),
            label: label.into(),
            rings,
            triangles,
            emphasis: Emphasis::Plain,
            fill: AreaFill::Plain,
        }
    }

    pub fn emphasis(mut self, emphasis: Emphasis) -> Self {
        self.emphasis = emphasis;
        self
    }

    /// Filled as a choropleth fills it: in its class's color, or hatched where it has no figure
    /// (`None`), as the web's `BoundaryLayer` with a `scale`.
    pub fn class_color(mut self, color: Option<Color32>) -> Self {
        self.fill = color.map_or(AreaFill::NoData, AreaFill::Class);
        self
    }

    /// Where a card about the area stands: the middle of the bounds of its largest outline, as
    /// longitude and latitude.
    pub fn anchor(&self) -> Option<(f64, f64)> {
        let size = |ring: &Vec<(f64, f64)>| {
            let (w, s, e, n) = ring
                .iter()
                .fold((f64::MAX, f64::MAX, f64::MIN, f64::MIN), |(w, s, e, n), (lon, lat)| {
                    (w.min(*lon), s.min(*lat), e.max(*lon), n.max(*lat))
                });
            ((e - w) * (n - s), ((w + e) / 2.0, (s + n) / 2.0))
        };
        self.rings
            .iter()
            .filter(|ring| !ring.is_empty())
            .map(size)
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, middle)| middle)
    }

    /// The outer rings of its polygons, as longitude and latitude.
    pub fn rings(&self) -> &[Vec<(f64, f64)>] {
        &self.rings
    }

    /// Whether a place, as longitude and latitude, lies inside the area.
    pub fn holds(&self, lon: f64, lat: f64) -> bool {
        self.rings.iter().any(|ring| {
            let mut inside = false;
            let mut j = ring.len().saturating_sub(1);
            for i in 0..ring.len() {
                let (xi, yi) = ring[i];
                let (xj, yj) = ring[j];
                if (yi > lat) != (yj > lat) && lon < (xj - xi) * (lat - yi) / (yj - yi) + xi {
                    inside = !inside;
                }
                j = i;
            }
            inside
        })
    }

    /// Its bounds, as `[west, south, east, north]`.
    pub fn bounds(&self) -> Option<[f64; 4]> {
        let mut points = self.rings.iter().flatten();
        let first = points.next()?;
        let mut b = [first.0, first.1, first.0, first.1];
        for (lon, lat) in points {
            b[0] = b[0].min(*lon);
            b[1] = b[1].min(*lat);
            b[2] = b[2].max(*lon);
            b[3] = b[3].max(*lat);
        }
        Some(b)
    }
}

/// The bounds of every area, as `[west, south, east, north]`; none for no areas.
pub fn areas_bounds(areas: &[Area]) -> Option<[f64; 4]> {
    areas
        .iter()
        .filter_map(Area::bounds)
        .reduce(|[w, s, e, n], [w2, s2, e2, n2]| [w.min(w2), s.min(s2), e.max(e2), n.max(n2)])
}

/// What an area is filled with, as the web's `BoundaryLayer` paints it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AreaFill {
    /// Plain boundaries: filled by the area's emphasis.
    Plain,
    /// A choropleth's class: this color at 88%, edged in the foreground 22% into the card.
    Class(Color32),
    /// A choropleth's area with no figure: the muted ground, hatched.
    NoData,
}

/// Areas read from a GeoJSON `FeatureCollection` of polygons and multipolygons, as the web's
/// `BoundaryLayer` reads its `data`: each feature's id (its `id`, or `id_property` among its
/// properties), its label from `name_property`, and its polygons' outer rings. A feature whose
/// geometry cannot be read is left out.
pub fn areas_from_geojson(geojson: &serde_json::Value, id_property: &str, name_property: &str) -> Vec<Area> {
    let ring = |value: &serde_json::Value| -> Vec<(f64, f64)> {
        value
            .as_array()
            .map(|points| {
                points
                    .iter()
                    .filter_map(|p| Some((p.get(0)?.as_f64()?, p.get(1)?.as_f64()?)))
                    .collect()
            })
            .unwrap_or_default()
    };
    let outer = |polygon: &serde_json::Value| polygon.as_array().and_then(|rings| rings.first()).map(ring);
    let written = |value: &serde_json::Value| match value {
        serde_json::Value::String(text) => Some(text.clone()),
        serde_json::Value::Number(number) => Some(number.to_string()),
        _ => None,
    };
    geojson["features"]
        .as_array()
        .map(|features| {
            features
                .iter()
                .filter_map(|feature| {
                    let geometry = &feature["geometry"];
                    let coordinates = &geometry["coordinates"];
                    let rings: Vec<Vec<(f64, f64)>> = match geometry["type"].as_str()? {
                        "Polygon" => outer(coordinates).into_iter().collect(),
                        "MultiPolygon" => coordinates.as_array()?.iter().filter_map(outer).collect(),
                        _ => return None,
                    };
                    let rings: Vec<_> = rings.into_iter().filter(|r| r.len() >= 3).collect();
                    if rings.is_empty() {
                        return None;
                    }
                    let properties = &feature["properties"];
                    let id = written(&feature["id"]).or_else(|| written(&properties[id_property]))?;
                    let label = written(&properties[name_property]).unwrap_or_else(|| id.clone());
                    Some(Area::new(id, label, rings))
                })
                .collect()
        })
        .unwrap_or_default()
}

/// [`areas_from_geojson`] from GeoJSON text; none where it does not parse.
pub fn areas_from_geojson_text(text: &str, id_property: &str, name_property: &str) -> Vec<Area> {
    serde_json::from_str(text).map_or_else(
        |_| Vec::new(),
        |value| areas_from_geojson(&value, id_property, name_property),
    )
}

/// The no-data swatch: the muted ground hatched in the muted ink 55% into it, as the web's
/// `NO_DATA_BACKGROUND`.
fn no_data_swatch(painter: &egui::Painter, t: &Tokens, rect: Rect) {
    painter.rect_filled(rect, t.radius("mini"), t.color("muted"));
    let points = [
        rect.left_top(),
        rect.right_top(),
        rect.right_bottom(),
        rect.left_bottom(),
    ];
    hatch(
        &painter.with_clip_rect(rect),
        &points,
        no_data_hatch(t),
        4.0 * std::f32::consts::SQRT_2,
        1.0,
    );
}

fn no_data_hatch(t: &Tokens) -> Color32 {
    mix(t.color("muted-foreground"), t.color("muted"), 0.55)
}

/// Lines up to the right `every` apart across, `width` wide, inside a simple polygon of screen
/// points: each line cut where it crosses the polygon's edges, its pieces inside kept.
fn hatch(painter: &egui::Painter, points: &[Pos2], color: Color32, every: f32, width: f32) {
    let stroke = Stroke::new(width, color);
    for line in hatch_lines(std::slice::from_ref(&points.to_vec()), every) {
        painter.line_segment(line, stroke);
    }
}

/// The pieces of the lines up to the right, `every` apart across, that lie inside `rings` of
/// screen points, even-odd, so a ring inside another is a hole.
pub(crate) fn hatch_lines(rings: &[Vec<Pos2>], every: f32) -> Vec<[Pos2; 2]> {
    let edges: Vec<(Pos2, Pos2)> = rings
        .iter()
        .filter(|ring| ring.len() >= 3)
        .flat_map(|ring| (0..ring.len()).map(move |i| (ring[i], ring[(i + 1) % ring.len()])))
        .collect();
    if edges.is_empty() {
        return Vec::new();
    }
    // the lines x + y = c, from the least c to the greatest the polygon reaches
    let reach = |p: &Pos2| p.x + p.y;
    let low = edges.iter().map(|(a, _)| reach(a)).fold(f32::INFINITY, f32::min);
    let high = edges.iter().map(|(a, _)| reach(a)).fold(f32::NEG_INFINITY, f32::max);
    let mut c = (low / every).ceil() * every;
    let mut lines = Vec::new();
    while c <= high {
        let mut crossings: Vec<f32> = Vec::new();
        for (a, b) in &edges {
            let (fa, fb) = (reach(a) - c, reach(b) - c);
            if (fa < 0.0) != (fb < 0.0) {
                let share = fa / (fa - fb);
                crossings.push(a.x + (b.x - a.x) * share);
            }
        }
        crossings.sort_by(f32::total_cmp);
        for [from, to] in crossings.as_chunks::<2>().0 {
            lines.push([pos2(*from, c - from), pos2(*to, c - to)]);
        }
        c += every;
    }
    lines
}

/// A simple polygon cut into triangles by clipping its ears, on its Mercator outline, so the cut
/// holds at every zoom.
fn triangulate(ring: &[(f64, f64)]) -> Vec<[usize; 3]> {
    let mut n = ring.len();
    if n > 3 && ring[0] == ring[n - 1] {
        n -= 1;
    }
    if n < 3 {
        return Vec::new();
    }
    let p: Vec<(f64, f64)> = ring[..n]
        .iter()
        .map(|(lon, lat)| {
            let y = (std::f64::consts::FRAC_PI_4 + lat.to_radians() / 2.0).tan().ln();
            (lon.to_radians(), y)
        })
        .collect();
    let area: f64 = (0..n)
        .map(|i| {
            let (a, b) = (p[i], p[(i + 1) % n]);
            a.0 * b.1 - b.0 * a.1
        })
        .sum();
    let mut left: Vec<usize> = if area > 0.0 {
        (0..n).collect()
    } else {
        (0..n).rev().collect()
    };
    let cross = |a: (f64, f64), b: (f64, f64), c: (f64, f64)| (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
    let inside = |a, b, c, q| cross(a, b, q) >= 0.0 && cross(b, c, q) >= 0.0 && cross(c, a, q) >= 0.0;
    let mut out = Vec::with_capacity(n);
    let mut guard = 0;
    while left.len() > 3 && guard < n * n {
        guard += 1;
        let m = left.len();
        let mut clipped = false;
        for i in 0..m {
            let (ia, ib, ic) = (left[(i + m - 1) % m], left[i], left[(i + 1) % m]);
            let (a, b, c) = (p[ia], p[ib], p[ic]);
            if cross(a, b, c) <= 0.0 {
                continue;
            }
            let blocked = left
                .iter()
                .any(|&k| k != ia && k != ib && k != ic && inside(a, b, c, p[k]));
            if blocked {
                continue;
            }
            out.push([ia, ib, ic]);
            left.remove(i);
            clipped = true;
            break;
        }
        if !clipped {
            // a ring that crosses itself: fan what is left, rather than lose it
            for i in 1..left.len() - 1 {
                out.push([left[0], left[i], left[i + 1]]);
            }
            return out;
        }
    }
    if left.len() == 3 {
        out.push([left[0], left[1], left[2]]);
    }
    out
}

fn draw_areas(painter: &egui::Painter, t: &Tokens, projector: &Projector, areas: &[Area], hovered: Option<&str>) {
    let at = |(lon, lat): (f64, f64)| -> Pos2 { projector.project(lat_lon(lat, lon)).to_pos2() };
    // the plain ones first, so a lit or chosen edge stands over its neighbors'
    let mut order: Vec<&Area> = areas.iter().collect();
    order.sort_by_key(|a| match a.emphasis {
        Emphasis::Plain => 0,
        Emphasis::Highlighted => 1,
        Emphasis::Selected => 2,
    });
    let card = t.color("card");
    for area in order {
        let (plain_fill, plain_edge) = area.emphasis.colors(t);
        let (fill, edge) = match area.fill {
            AreaFill::Plain => (
                plain_fill,
                Stroke::new(if area.emphasis == Emphasis::Plain { 1.0 } else { 1.5 }, plain_edge),
            ),
            AreaFill::Class(color) => (
                color.gamma_multiply(0.88),
                Stroke::new(0.8, mix(t.color("foreground"), card, 0.22)),
            ),
            AreaFill::NoData => (
                t.color("muted").gamma_multiply(0.88),
                Stroke::new(0.8, mix(t.color("foreground"), card, 0.22)),
            ),
        };
        let outlines: Vec<Vec<Pos2>> = area
            .rings
            .iter()
            .map(|ring| ring.iter().map(|p| at(*p)).collect())
            .collect();
        for (points, triangles) in outlines.iter().zip(&area.triangles) {
            let mut mesh = egui::epaint::Mesh::default();
            for point in points {
                mesh.colored_vertex(*point, fill);
            }
            for [a, b, c] in triangles {
                mesh.add_triangle(*a as u32, *b as u32, *c as u32);
            }
            painter.add(egui::Shape::mesh(mesh));
            if area.fill == AreaFill::NoData {
                hatch(painter, points, no_data_hatch(t).gamma_multiply(0.88), 12.0, 2.0);
            }
            painter.add(egui::Shape::closed_line(points.clone(), edge));
        }
        // a choropleth's chosen area outlined in the selection over a halo in the card, one lit
        // with it in the highlight; the area under the pointer in the ink
        let over = |outline: Stroke| {
            for points in &outlines {
                painter.add(egui::Shape::closed_line(points.clone(), outline));
            }
        };
        if area.fill != AreaFill::Plain {
            match area.emphasis {
                Emphasis::Selected => {
                    over(Stroke::new(5.0, card));
                    over(Stroke::new(2.5, t.color("map-selection")));
                }
                Emphasis::Highlighted => over(Stroke::new(1.25, t.color("map-highlight").gamma_multiply(0.9))),
                Emphasis::Plain => {}
            }
        }
        if hovered == Some(area.id.as_str()) && area.emphasis != Emphasis::Selected {
            over(Stroke::new(1.25, t.color("foreground").gamma_multiply(0.75)));
        }
    }
}
