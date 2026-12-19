//! One tracked thing, densely, after sokkel-ui's `TrackCard`.

use std::sync::Arc;

use egui::{
    Color32, CornerRadius, Galley, Id, Painter, Rect, Sense, Stroke, StrokeKind, TextWrapMode, Ui, UiBuilder,
    WidgetText, pos2, vec2,
};

use super::{
    Chip, ChipMenuAlign, ChipTone, Freshness, FreshnessThresholds, FreshnessWords, MenuItem, TrackGlyph,
    TrackGlyphSize, TrackKind, TrackNameWords,
};
use crate::{TextRole, TrackAffiliation, tokens};

/// A state a track is in, as a chip after its affiliation: a word ("Simulated"), outlined, or a
/// word in a tone ("Tasked" in info), as sokkel-ui's `TrackState`.
#[derive(Clone, Debug)]
pub struct TrackState {
    pub label: String,
    pub tone: ChipTone,
}

impl TrackState {
    /// A word, in an outline chip.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            tone: ChipTone::Outline,
        }
    }

    /// The chip in a tone of its own.
    pub fn tone(mut self, tone: ChipTone) -> Self {
        self.tone = tone;
        self
    }
}

impl<S: Into<String>> From<S> for TrackState {
    fn from(label: S) -> Self {
        Self::new(label)
    }
}

/// The words a track card says, English by default, as sokkel-ui's `TrackCardWords`
/// (`trackCard.*`), with the track names its glyph and chip say and its freshness's words.
#[derive(Clone, Debug)]
pub struct TrackCardWords {
    /// The affiliation chip's name when it opens a menu; `{affiliation}` is the affiliation's name
    /// (`trackCard.changeAffiliation`).
    pub change_affiliation: String,
    /// The affiliations' and kinds' names (`trackNames.*`).
    pub names: TrackNameWords,
    /// What the freshness at the head's end says.
    pub freshness: FreshnessWords,
}

impl Default for TrackCardWords {
    fn default() -> Self {
        Self {
            change_affiliation: "Affiliation: {affiliation}. Change".into(),
            names: TrackNameWords::default(),
            freshness: FreshnessWords::default(),
        }
    }
}

impl TrackCardWords {
    /// The affiliation chip's name for a menu, given the affiliation's name.
    pub fn change_affiliation(&self, affiliation: &str) -> String {
        self.change_affiliation.replace("{affiliation}", affiliation)
    }
}

/// What a track card did this frame.
pub struct TrackCardResponse {
    /// The card's whole response.
    pub response: egui::Response,
    /// The card was pressed (with [`TrackCard::selectable`]): a click, or Enter or Space on it.
    pub pressed: bool,
    /// The affiliation chosen from the chip's menu (with [`TrackCard::affiliation_menu`]), when it
    /// differs from the one the card has.
    pub affiliation: Option<TrackAffiliation>,
}

type Thumbnail<'a> = Box<dyn Fn(&Painter, Rect) + 'a>;

/// One track, densely, after sokkel-ui's `TrackCard`: its kind's glyph in its affiliation's color
/// turned to its heading and named, its name at 450 and its id in the code face (the id giving way
/// first), its freshness at the head's end; under them its affiliation as a chip with a dot in its
/// color (a menu of the five affiliations with [`TrackCard::affiliation_menu`]), the states it is
/// in as chips and a quiet line of detail, 6 apart and wrapping. A 40 square thumbnail may lead
/// it. With [`TrackCard::selectable`] the whole card is one control (washed under the pointer,
/// ringed with the focus outline under the keyboard), the affiliation chip still its own, reached
/// by Tab after it. Framed it is a card on `card`, edged and padded 10, edged and ringed in primary
/// when chosen; unframed it is a list's row. It fills the width it is given.
pub struct TrackCard<'a> {
    id: Id,
    name: String,
    code: Option<String>,
    kind: TrackKind,
    affiliation: TrackAffiliation,
    heading: Option<f32>,
    thumbnail: Option<Thumbnail<'a>>,
    states: Vec<TrackState>,
    detail: Option<String>,
    updated_at: Option<i64>,
    now: Option<i64>,
    thresholds: FreshnessThresholds,
    menu: bool,
    selectable: bool,
    selected: bool,
    framed: bool,
    words: TrackCardWords,
}

impl<'a> TrackCard<'a> {
    pub fn new(
        id: impl egui::AsIdSalt,
        name: impl Into<String>,
        kind: TrackKind,
        affiliation: TrackAffiliation,
    ) -> Self {
        Self {
            id: Id::unique(id),
            name: name.into(),
            code: None,
            kind,
            affiliation,
            heading: None,
            thumbnail: None,
            states: Vec::new(),
            detail: None,
            updated_at: None,
            now: None,
            thresholds: FreshnessThresholds::default(),
            menu: false,
            selectable: false,
            selected: false,
            framed: true,
            words: TrackCardWords::default(),
        }
    }

    /// Its id, in the code face after the name; not drawn where it is the name.
    pub fn code(mut self, code: impl Into<String>) -> Self {
        self.code = Some(code.into());
        self
    }

    /// Which way it is going, in degrees clockwise from north, which turns its glyph.
    pub fn heading(mut self, degrees: f32) -> Self {
        self.heading = Some(degrees);
        self
    }

    /// A picture of it at the card's start, painted to cover a 40 square on `muted` with the
    /// control's corners.
    pub fn thumbnail(mut self, paint: impl Fn(&Painter, Rect) + 'a) -> Self {
        self.thumbnail = Some(Box::new(paint));
        self
    }

    /// Chips for the states it is in, after its affiliation ("Simulated", "Tasked" in info).
    pub fn states(mut self, states: impl IntoIterator<Item = impl Into<TrackState>>) -> Self {
        self.states = states.into_iter().map(Into::into).collect();
        self
    }

    /// One quiet line of what it is doing, such as its speed and heading.
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// When it was last heard from, in milliseconds since the epoch, said as its freshness at the
    /// head's end; without it no freshness is drawn.
    pub fn updated_at(mut self, ms: i64) -> Self {
        self.updated_at = Some(ms);
        self
    }

    /// The moment its freshness counts from; without it, the system clock.
    pub fn now(mut self, ms: i64) -> Self {
        self.now = Some(ms);
        self
    }

    /// Where its freshness turns stale and lost.
    pub fn freshness(mut self, thresholds: FreshnessThresholds) -> Self {
        self.thresholds = thresholds;
        self
    }

    /// Makes the affiliation chip a menu of the five affiliations, as sokkel-ui's
    /// `onAffiliationChange`; the one chosen is [`TrackCardResponse::affiliation`].
    pub fn affiliation_menu(mut self, menu: bool) -> Self {
        self.menu = menu;
        self
    }

    /// Makes the whole card one control, as sokkel-ui's `onSelect`; its press is
    /// [`TrackCardResponse::pressed`].
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    /// Draws it as the one chosen: edged and ringed in primary.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// `false` drops its edge, ground and padding, as a row of a list that draws its own.
    pub fn framed(mut self, framed: bool) -> Self {
        self.framed = framed;
        self
    }

    pub fn words(mut self, words: TrackCardWords) -> Self {
        self.words = words;
        self
    }

    pub fn show(self, ui: &mut Ui) -> TrackCardResponse {
        let t = tokens(ui.ctx());
        let rest = t.paint("track-card.base.rest.container").unwrap_or_default();
        let ink = rest.ink.unwrap_or_else(|| t.color("card-foreground"));
        let radius = t.radius("surface");
        let width = ui.available_width();
        let pad = if self.framed { 10.0 + 1.0 } else { 0.0 };
        let ground_at = ui.painter().add(egui::Shape::Noop);
        let cover_id = self.id.with("cover");
        let rect_id = self.id.with("rect");
        let mut pressed = false;
        let mut chosen = None;
        let shown = ui.scope(|ui| {
            let article_id = ui.unique_id();
            // the cover first, over last frame's card, so the affiliation chip drawn after stands
            // over it as its own control
            let cover = self.selectable.then(|| {
                let at: Rect = ui.data(|d| d.get_temp(rect_id)).unwrap_or(Rect::NOTHING);
                let cover = ui.interact(at, cover_id, Sense::click());
                let selected = self.selected;
                cover.widget_info(|| {
                    let mut info = egui::WidgetInfo::labeled(egui::Role::Button, true, &self.name);
                    info.selected = Some(selected);
                    info
                });
                if cover.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                cover
            });
            ui.set_width(width);
            let body = egui::Frame::new()
                .inner_margin(egui::Margin::same(pad as i8))
                .show(ui, |ui| {
                    ui.set_width(width - 2.0 * pad);
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing = vec2(10.0, 0.0);
                        if let Some(paint) = &self.thumbnail {
                            self.paint_thumbnail(ui, paint);
                        }
                        let room = ui.available_width();
                        ui.vertical(|ui| {
                            ui.set_width(room);
                            ui.spacing_mut().item_spacing = vec2(0.0, 4.0);
                            self.head(ui, room, ink);
                            chosen = self.chips(ui);
                        });
                    });
                });
            (article_id, cover, body.response.rect)
        });
        let (article_id, cover, rect) = shown.inner;
        ui.data_mut(|d| d.insert_temp(rect_id, rect));
        if let Some(cover) = &cover {
            pressed = cover.clicked();
        }
        // washed while the pointer is anywhere over the card, its affiliation chip included
        let hovered = cover.is_some() && ui.rect_contains_pointer(rect);
        let focused = cover.as_ref().is_some_and(egui::Response::has_focus);
        ui.ctx().accesskit_node_builder(article_id, |node| {
            node.set_role(egui::accesskit::Role::Article);
            node.set_label(self.name.clone());
            node.set_bounds(egui::accesskit::Rect {
                x0: rect.min.x.into(),
                y0: rect.min.y.into(),
                x1: rect.max.x.into(),
                y1: rect.max.y.into(),
            });
        });

        // the card's ground and edge under its pieces, the ring and focus outline around it
        if self.framed {
            let state = if self.selected {
                "selected"
            } else if hovered {
                "hover"
            } else {
                "rest"
            };
            let paint = t
                .paint(&format!("track-card.base.{state}.container"))
                .unwrap_or_default();
            let ground = paint.ground.or(rest.ground).unwrap_or_else(|| t.color("card"));
            let edge = paint.edge.or(rest.edge).unwrap_or_else(|| t.color("border"));
            // the hover wash replaces the card's ground over the page, as `hover:bg-hover` does
            let mut shapes = Vec::new();
            if state == "hover" {
                shapes.push(egui::Shape::rect_filled(rect, radius, t.color("background")));
            }
            shapes.push(egui::Shape::rect_filled(rect, radius, ground));
            shapes.push(egui::Shape::rect_stroke(
                rect,
                radius,
                Stroke::new(1.0, edge),
                StrokeKind::Inside,
            ));
            ui.painter().set(ground_at, egui::Shape::Vec(shapes));
            if let Some((color, width)) = self.selected.then_some(paint.ring).flatten() {
                let outer = CornerRadius::from(radius.nw.saturating_add(width as u8));
                ui.painter()
                    .rect_stroke(rect, outer, Stroke::new(width, color), StrokeKind::Outside);
            }
        }
        if focused {
            let (color, width, offset) = t
                .paint("track-card.base.focus.container")
                .and_then(|p| p.outline)
                .unwrap_or_else(|| {
                    (
                        t.color("ring"),
                        t.length("focus-ring-width"),
                        t.length("focus-ring-offset"),
                    )
                });
            let outer = CornerRadius::from(radius.nw.saturating_add((offset + width) as u8));
            ui.painter().rect_stroke(
                rect.expand(offset),
                outer,
                Stroke::new(width, color),
                StrokeKind::Outside,
            );
        }
        let response = cover.unwrap_or(shown.response);
        TrackCardResponse {
            response,
            pressed,
            affiliation: chosen,
        }
    }

    /// The thumbnail: 40 square on `muted`, the picture covering it, the control's corners.
    fn paint_thumbnail(&self, ui: &mut Ui, paint: &Thumbnail<'a>) {
        let t = tokens(ui.ctx());
        let radius = t.radius("control");
        let (tile, _) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::hover());
        if !ui.is_rect_visible(tile) {
            return;
        }
        ui.painter().rect_filled(tile, radius, t.color("muted"));
        paint(&ui.painter().with_clip_rect(tile.intersect(ui.clip_rect())), tile);
        // the painter clips to rectangles only: each corner outside its arc takes what is under it
        let under = if self.framed {
            t.paint("track-card.base.rest.container")
                .and_then(|p| p.ground)
                .unwrap_or_else(|| t.color("card"))
        } else {
            // unframed, it stands on what its parent says is beneath: the page, or a row's ground
            ui.visuals().panel_fill
        };
        let mut grounds = vec![under];
        let hovered = self.selectable
            && self.framed
            && !self.selected
            && ui
                .data(|d| d.get_temp::<Rect>(self.id.with("rect")))
                .is_some_and(|rect| ui.rect_contains_pointer(rect));
        if hovered {
            grounds = vec![t.color("background")];
            if let Some(wash) = t.paint("track-card.base.hover.container").and_then(|p| p.ground) {
                grounds.push(wash);
            }
        }
        super::menu::round_corners(ui.painter(), tile, f32::from(radius.nw), &grounds);
    }

    /// The head: the glyph, the name and the id 8 apart, the freshness at the line's end.
    fn head(&self, ui: &mut Ui, width: f32, ink: Color32) {
        let t = tokens(ui.ctx());
        let gap = 8.0;
        let muted = t
            .paint("track-card.base.rest.code")
            .and_then(|p| p.ink)
            .unwrap_or_else(|| t.color("muted-foreground"));
        let name_rich = TextRole::Body
            .rich(&t, &self.name)
            .variation("wght", t.weight(crate::Weight::Medium));
        let name_font = TextRole::Body.font(&t);
        let mono = crate::code_font(ui.ctx(), &t, TextRole::Help);
        let lay = |ui: &Ui, rich: egui::RichText, font: egui::FontId, room: f32| -> Arc<Galley> {
            let wrap = if room.is_finite() {
                TextWrapMode::Truncate
            } else {
                TextWrapMode::Extend
            };
            WidgetText::from(rich).into_galley(ui, Some(wrap), room.max(1.0), font)
        };
        let code = self.code.as_ref().filter(|code| **code != self.name);
        let height = TextRole::Body.line_height(&t).max(16.0);
        let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());

        // the freshness first, from the end, so the name and id take the room it leaves
        let fresh_w = match self.updated_at {
            Some(at) => {
                let mut end = ui.new_child(
                    UiBuilder::new()
                        .id_salt("freshness")
                        .max_rect(rect)
                        .layout(egui::Layout::right_to_left(egui::Align::Center)),
                );
                let mut fresh = Freshness::new(Some(at))
                    .thresholds(self.thresholds)
                    .words(self.words.freshness.clone());
                if let Some(now) = self.now {
                    fresh = fresh.now(now);
                }
                let shown = end.add(fresh);
                // `ms-auto ps-1`: 4 of its own after the gap
                shown.rect.width() + 4.0 + gap
            }
            None => 0.0,
        };

        let glyph = TrackGlyph::new(self.kind)
            .affiliation(self.affiliation)
            .size(TrackGlyphSize::Md)
            .words(self.words.names.clone())
            .named();
        let glyph = match self.heading {
            Some(heading) => glyph.heading(heading),
            None => glyph,
        };
        let side = glyph.side();
        let glyph_rect = Rect::from_min_size(pos2(rect.left(), rect.center().y - side / 2.0), vec2(side, side));
        ui.new_child(UiBuilder::new().id_salt("glyph").max_rect(glyph_rect))
            .add(glyph);

        // the name shrinks once, the id twice, by their widths, as `shrink-[2]` does
        let name_n = lay(ui, name_rich.clone(), name_font.clone(), f32::INFINITY).size().x;
        let code_n = code.map_or(0.0, |c| {
            lay(
                ui,
                egui::RichText::new(c).font(mono.clone()),
                mono.clone(),
                f32::INFINITY,
            )
            .size()
            .x
        });
        let code_gap = if code.is_some() { gap } else { 0.0 };
        let room = (width - side - gap - fresh_w - code_gap).max(2.0);
        let over = (name_n + code_n - room).max(0.0);
        let (name_w, code_w) = if over > 0.0 {
            let basis = name_n + 2.0 * code_n;
            (
                (name_n - over * name_n / basis).max(1.0),
                (code_n - over * 2.0 * code_n / basis).max(1.0),
            )
        } else {
            (name_n, code_n)
        };
        let name = lay(ui, name_rich, name_font, name_w + 0.5);
        let middle = |g: &Galley| rect.center().y - g.size().y / 2.0;
        let mut x = rect.left() + side + gap;
        let name_rect = Rect::from_min_size(pos2(x, middle(&name)), name.size());
        say(ui, "name", name_rect, &self.name);
        x += name.size().x;
        ui.painter().galley(name_rect.min, name, ink);
        if let Some(said) = code {
            let galley = lay(ui, egui::RichText::new(said).font(mono.clone()), mono, code_w + 0.5);
            x += gap;
            let at = Rect::from_min_size(pos2(x, middle(&galley)), galley.size());
            say(ui, "code", at, said);
            ui.painter().galley(at.min, galley, muted);
        }
    }

    /// The chips: the affiliation's (a menu with [`TrackCard::affiliation_menu`]), the states',
    /// then the detail, 6 apart and wrapping; returns the affiliation chosen, if it is new.
    fn chips(&self, ui: &mut Ui) -> Option<TrackAffiliation> {
        let t = tokens(ui.ctx());
        let names = &self.words.names;
        let mut chosen = None;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            let named = names.affiliation(self.affiliation).to_owned();
            let mut chip = Chip::new(&named)
                .dot(t.color(self.affiliation.token()), false)
                .id_salt(self.id.with("affiliation"));
            if self.menu {
                let items = TrackAffiliation::ALL
                    .map(|each| MenuItem::action(names.affiliation(each)).dot(t.color(each.token())));
                chip = chip
                    .menu(items, ChipMenuAlign::Start)
                    .select_label(self.words.change_affiliation(&named));
            }
            let shown = chip.show(ui);
            if !self.menu {
                let said = &named;
                shown
                    .response
                    .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, said));
            }
            if let Some(i) = shown.chosen
                && let Some(each) = TrackAffiliation::ALL.get(i).copied()
                && each != self.affiliation
            {
                chosen = Some(each);
            }
            for (i, state) in self.states.iter().enumerate() {
                ui.push_id(("state", i), |ui| {
                    let chip = ui.add(Chip::new(&state.label).tone(state.tone));
                    chip.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &state.label));
                });
            }
            if let Some(detail) = &self.detail {
                self.detail_line(ui, detail);
            }
        });
        chosen
    }

    /// The detail: `text.help` in the muted ink with tabular figures, on the chips' line when it
    /// fits, else on a line of its own, cut with an ellipsis where it is wider than the card.
    fn detail_line(&self, ui: &mut Ui, detail: &str) {
        let t = tokens(ui.ctx());
        let ink = t
            .paint("track-card.base.rest.detail")
            .and_then(|p| p.ink)
            .unwrap_or_else(|| t.color("muted-foreground"));
        let help = t.text("help");
        let ctx = ui.ctx().clone();
        let layout = |room: f32| {
            let mut format = egui::TextFormat {
                font_id: TextRole::Help.font(&t),
                color: ink,
                line_height: Some(help.line_height),
                ..Default::default()
            };
            format.coords.push("wght", help.weight);
            let mut job = crate::tabular_job(&ctx, detail, format);
            job.wrap = egui::text::TextWrapping::truncate_at_width(room.max(1.0));
            ctx.fonts_mut(|f| f.layout_job(job))
        };
        let natural = layout(f32::INFINITY);
        if natural.size().x > ui.available_width() && ui.cursor().min.x > ui.max_rect().left() + 0.5 {
            ui.end_row();
        }
        let galley = layout(ui.available_width());
        // as tall as a chip, so it sits in the middle of the chips' line
        let (rect, _) = ui.allocate_exact_size(vec2(galley.size().x, galley.size().y.max(20.0)), Sense::hover());
        say(ui, "detail", rect, detail);
        ui.painter().galley(
            pos2(rect.left(), rect.center().y - galley.size().y / 2.0),
            galley,
            Color32::PLACEHOLDER,
        );
    }
}

/// A piece a screen reader reads as a label, over `rect`.
fn say(ui: &Ui, salt: &str, rect: Rect, label: &str) {
    let response = ui.interact(rect, ui.unique_id().with(salt), Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, label));
}
