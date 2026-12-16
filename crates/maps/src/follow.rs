//! Keeps a map on one moving thing, after sokkel-ui-maps' `MapFollow`: each new position is eased
//! to and the camera held, and a banner in a corner says what is followed, with a button that lets
//! it go.

use egui::{Frame, Margin, RichText, Sense, Stroke, StrokeKind, Ui, UiBuilder, vec2};
use sokkel_egui::{Icon, IconButton, Weight, icons, tokens};
use walkers::lat_lon;

use crate::{MapCorner, MapView};

/// The words a follow's banner says. `{name}` stands for what is followed.
#[derive(Clone, Debug)]
pub struct MapFollowWords {
    /// While the map follows something.
    pub following: String,
    /// The button that lets it go.
    pub release: String,
}

impl Default for MapFollowWords {
    fn default() -> Self {
        Self {
            following: "Following {name}".into(),
            release: "Stop following".into(),
        }
    }
}

/// Keeps the map centered on one moving thing, such as the chosen track, for as long as it is shown
/// each frame after [`MapView::show`]: it goes to the thing first (to `zoom`, unless the map is in
/// closer already), then eases after each new position over `duration`, the camera held so the map
/// no longer fits its data. A map without its size yet is gone in to once it has it. A banner in
/// its corner says what is followed, with a button that lets it go; dragging the map lets it go
/// too. Stop showing it once it is let go: when the follow ends, by the button or by the app no
/// longer showing it, the map eases back to its bounds (or what Fit frames) unless the reader
/// moved it meanwhile.
pub struct MapFollow {
    lat: f64,
    lon: f64,
    name: String,
    zoom: Option<f64>,
    duration: f64,
    corner: MapCorner,
    words: MapFollowWords,
}

impl MapFollow {
    /// Follows what is at `lat`, `lon` now, named `name`.
    pub fn new(lat: f64, lon: f64, name: impl Into<String>) -> Self {
        Self {
            lat,
            lon,
            name: name.into(),
            zoom: None,
            duration: 600.0,
            corner: MapCorner::TopLeft,
            words: MapFollowWords::default(),
        }
    }

    /// The zoom the map goes to when it starts following, unless it is in closer already.
    pub fn zoom(mut self, zoom: f64) -> Self {
        self.zoom = Some(zoom);
        self
    }

    /// How long each step after the followed thing takes, in milliseconds: 600 unless given, as a
    /// track layer's transition.
    pub fn duration(mut self, milliseconds: f64) -> Self {
        self.duration = milliseconds.max(0.0);
        self
    }

    /// The corner the banner stands in; the top left unless given.
    pub fn corner(mut self, corner: MapCorner) -> Self {
        self.corner = corner;
        self
    }

    pub fn words(mut self, words: MapFollowWords) -> Self {
        self.words = words;
        self
    }

    /// Keeps the map on the thing and draws the banner, after the map has been drawn this frame.
    /// True when the reader let it go, by the banner's button or by dragging the map.
    pub fn show(self, ui: &mut Ui, map: &mut MapView) -> bool {
        let frame = ui.ctx().cumulative_frame_nr();
        if map.drag_started() {
            map.camera.followed = None;
            return true;
        }
        let at = lat_lon(self.lat, self.lon);
        // shown on the frame before too: it is following already
        let last = map.camera.followed.filter(|(_, shown)| shown + 1 >= frame);
        // a map not given its size yet cannot go in to a place: the first move waits for it
        let sized = map.has_size();
        match last {
            None if sized => {
                map.camera.by_hand = false;
                let zoom = map.zoom().max(self.zoom.unwrap_or(0.0));
                map.fly_to(self.lat, self.lon, Some(zoom), 0.5);
            }
            None => {}
            Some((was, _)) if was != at => map.ease_after(at, self.duration / 1000.0),
            Some(_) => {}
        }
        if sized || last.is_some() {
            map.camera.followed = Some((at, frame));
        }
        ui.ctx().request_repaint();
        // the banner sits in the map's corner, which a map not laid out yet does not have
        if !sized {
            return false;
        }
        let released = if map.dark_ground() {
            let theme = tokens(ui.ctx()).theme.clone();
            sokkel_egui::scope(ui, &theme, Some(true), |ui| self.banner(ui, map))
        } else {
            self.banner(ui, map)
        };
        // the map takes its camera back, unless the reader moved it meanwhile
        if released {
            map.let_go();
        }
        released
    }

    /// The banner: a crosshair in map-selection, Following and the name cut with an ellipsis, and
    /// the button that lets it go, on the card at 95% with a ring in map-selection.
    fn banner(&self, ui: &mut Ui, map: &mut MapView) -> bool {
        let t = tokens(ui.ctx());
        let spec = t.text("xs");
        let said = self.words.following.replace("{name}", &self.name);
        let text = RichText::new(said)
            .size(spec.size)
            .line_height(Some(spec.line_height))
            .variation("wght", t.weight(Weight::Medium))
            .color(t.color("card-foreground"));
        let button = t.density("control-xs");
        let (icon, gap, pad_start, pad_end, pad_y) = (14.0, 6.0, 8.0, 2.0, 2.0);
        // as wide as its words, never wider than the map's corner leaves
        let fixed = pad_start + icon + gap + gap + button + pad_end;
        let most = map.corner_width();
        let words = egui::WidgetText::from(text.clone()).into_galley(
            ui,
            Some(egui::TextWrapMode::Extend),
            f32::INFINITY,
            egui::TextStyle::Body,
        );
        let width = (fixed + words.size().x.ceil()).min(most);
        let height = pad_y + button.max(spec.line_height) + pad_y;
        let place = map.corner_place(self.corner, vec2(width, height));
        let room = map.room();
        let mut layered = ui.new_child(UiBuilder::new().layer_id(map.layer()).max_rect(room));
        let ui = &mut layered;
        let corners = t.radius("control");
        ui.painter().add(t.shadow("elevation-surface").as_shape(place, corners));
        // the banner takes the pointer, so pressing it does not press or drag the map under it
        let _ = ui.interact(place, ui.scope_id().with("map-follow"), Sense::click());
        let mut released = false;
        let mut inside = ui.new_child(UiBuilder::new().max_rect(place));
        Frame::NONE
            .fill(t.color_at("card", 0.95))
            .corner_radius(corners)
            .inner_margin(Margin {
                left: pad_start as i8,
                right: pad_end as i8,
                top: pad_y as i8,
                bottom: pad_y as i8,
            })
            .show(&mut inside, |ui| {
                ui.set_width(width - pad_start - pad_end);
                ui.spacing_mut().item_spacing.x = gap;
                ui.horizontal(|ui| {
                    let (mark, _) = ui.allocate_exact_size(vec2(icon, icon), Sense::hover());
                    icons::paint(
                        ui.painter(),
                        mark.center(),
                        Icon::LocateFixed,
                        icon,
                        t.color("map-selection"),
                    );
                    // the words give way to the button, cut with an ellipsis
                    let room = (ui.available_width() - button - gap).max(0.0);
                    ui.scope(|ui| {
                        ui.set_max_width(room);
                        ui.add(egui::Label::new(text).truncate());
                    });
                    released = ui.add(IconButton::new(Icon::X, &self.words.release).xs()).clicked();
                });
            });
        ui.painter().rect_stroke(
            place,
            corners,
            Stroke::new(1.0, t.color("map-selection")),
            StrokeKind::Outside,
        );
        released
    }
}
