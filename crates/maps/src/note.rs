//! A short instruction or state over a map, in a corner, after sokkel-ui-maps' `MapNote`.

use egui::{Sense, Stroke, StrokeKind, Ui, UiBuilder, pos2, vec2};
use sokkel_egui::{Icon, Tokens, icons, tokens};

use crate::{MapCorner, MapView};

/// A short instruction or state over the map, in a corner (the top left by default), such as
/// "Press the map to set the start": on the card's ground with the surface's elevation and a 1 ring
/// of the foreground at 10%, so it reads over any basemap, padded 8 across and 4 down, its words in
/// `text.xs` wrapping within the corner, an icon before them in the muted ink. A screen reader
/// hears it as a status as it changes. Shown each frame after [`MapView::show`].
#[derive(Clone, Debug)]
pub struct MapNote {
    text: String,
    icon: Option<Icon>,
    corner: MapCorner,
}

impl MapNote {
    /// A note saying `text`.
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            icon: None,
            corner: MapCorner::TopLeft,
        }
    }

    /// A mark before the words, 14 square in the muted ink.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// The corner it stands in; the top left by default.
    pub fn corner(mut self, corner: MapCorner) -> Self {
        self.corner = corner;
        self
    }

    /// Draws the note in its corner, after the map has been drawn this frame.
    pub fn show(self, ui: &mut Ui, map: &mut MapView) -> egui::Response {
        if map.dark_ground() {
            let theme = tokens(ui.ctx()).theme.clone();
            return sokkel_egui::scope(ui, &theme, Some(true), |ui| self.draw(ui, map));
        }
        self.draw(ui, map)
    }

    fn draw(self, ui: &mut Ui, map: &mut MapView) -> egui::Response {
        let t = tokens(ui.ctx());
        let (pad_x, pad_y, gap, icon) = (8.0, 4.0, 6.0, 14.0);
        let lead = if self.icon.is_some() { icon + gap } else { 0.0 };
        // as wide as its words, wrapping where the corner is narrower
        let most = map.corner_width();
        let room = (most - pad_x * 2.0 - lead).max(1.0);
        let galley = egui::WidgetText::from(sized(&t, "xs", &self.text)).into_galley(
            ui,
            Some(egui::TextWrapMode::Wrap),
            room,
            egui::TextStyle::Body,
        );
        let line = t.text("xs").line_height;
        let inner = vec2(lead + galley.size().x.ceil(), galley.size().y.max(line));
        let place = map.corner_place(self.corner, inner + vec2(pad_x * 2.0, pad_y * 2.0));
        let mut layered = ui.new_child(UiBuilder::new().layer_id(map.layer()).max_rect(map.room()));
        let ui = &mut layered;
        let corners = t.radius("control");
        let painter = ui.painter();
        painter.add(t.shadow("elevation-surface").as_shape(place, corners));
        painter.rect(
            place,
            corners,
            t.color("card"),
            Stroke::new(1.0, t.color_at("foreground", 0.10)),
            StrokeKind::Outside,
        );
        let top = place.top() + pad_y;
        let mut x = place.left() + pad_x;
        if let Some(mark) = self.icon {
            // centered on the words' first line, as `items-center` sets one line
            let middle = if galley.rows.len() > 1 {
                place.center().y
            } else {
                top + inner.y / 2.0
            };
            icons::paint(
                painter,
                pos2(x + icon / 2.0, middle),
                mark,
                icon,
                t.color("muted-foreground"),
            );
            x += lead;
        }
        let text_top = top + (inner.y - galley.size().y) / 2.0;
        painter.galley(pos2(x, text_top), galley, t.color("card-foreground"));
        // the note takes the pointer, so pressing it does not press or drag the map under it
        let response = ui.interact(place, ui.scope_id().with("map-note"), Sense::click());
        let said = self.text;
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_role(egui::accesskit::Role::Status);
            node.set_live(egui::accesskit::Live::Polite);
            node.set_label(said);
        });
        response
    }
}

/// `text` at one of the tokens' text sizes (`text-xs`), at its line height and
/// weight, as the web's size classes set it.
pub(crate) fn sized(t: &Tokens, size: &str, text: &str) -> egui::RichText {
    let spec = t.text(size);
    egui::RichText::new(text)
        .size(spec.size)
        .line_height(Some(spec.line_height))
        .variation("wght", spec.weight)
}
