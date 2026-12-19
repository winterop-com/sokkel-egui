//! A call's picture, after sokkel-ui's `CallStage`.

use egui::{
    Id, InnerResponse, Key, Modifiers, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui, UiBuilder, WidgetInfo,
    pos2, vec2,
};

use super::{CallTile, Columns};
use crate::{Tokens, tokens};

/// The words a call stage says, English by default, as the web's `CALL_STAGE_WORDS`.
#[derive(Clone, Debug)]
pub struct CallStageWords {
    /// The filled stage's name, said when it takes focus to scroll its tiles.
    pub label: String,
}

impl Default for CallStageWords {
    fn default() -> Self {
        Self {
            label: "People on the call".into(),
        }
    }
}

/// The stage's pad around its tiles, and the bar's distance from its sides, its foot and the last row.
const PAD: f32 = 12.0;
/// Between the tiles.
const GAP: f32 = 8.0;
/// A column's least width: narrower, the stage takes a column away, down to one.
pub const CALL_STAGE_COLUMN: f32 = 160.0;
/// What ArrowUp and ArrowDown scroll a filled stage by.
const LINE: f32 = 40.0;

/// How many columns the stage asks for `people`: two for up to four, three for up to nine, four
/// past that (fewer as the room narrows).
pub fn call_stage_columns(people: usize) -> usize {
    match people {
        0..=4 => 2,
        5..=9 => 3,
        _ => 4,
    }
}

type Overlay<'a> = Box<dyn FnOnce(&mut Ui) + 'a>;

/// A call's picture, after sokkel-ui's `CallStage`: the call tiles in the order given, in equal
/// columns 8 apart with 12 around them (two for up to four people, three for up to nine, four past
/// that, fewer while a column would be narrower than 160), on the call's `terminal` ground in its
/// `terminal-foreground` ink, all of it worn in the dark scheme in either scheme, so the tiles and
/// the bar draw as on a dark page on a light one too. Each tile is given the stage's ground for its
/// video's corners.
///
/// The bar ([`CallStage::show_with_bar`], a [`super::CallBar`]) floats 12 in from the stage's
/// sides and foot and keeps its own height and 12 more under the last row, so it never covers a
/// name. The overlay is drawn over the tiles and under the bar, in a ui over the whole stage; it is
/// for pictures and words (captions, a reaction just given), never for controls.
///
/// The stage is as tall as its tiles and the bar and rounded by `radius-surface`; with `fill` it is
/// as tall as its room, square, its tiles scrolling under the bar, and it takes the focus (said as
/// `words.label`) with a `ring/50` ring inside its edge, ArrowUp and ArrowDown scrolling a line,
/// PageUp, PageDown and Space a view, Home and End to the first or the last row.
#[must_use = "show it with `.show(ui)` or `.show_with_bar(ui, ...)`"]
pub struct CallStage<'a> {
    id_salt: Id,
    tiles: Vec<CallTile<'a>>,
    overlay: Option<Overlay<'a>>,
    fill: bool,
    words: CallStageWords,
}

impl<'a> CallStage<'a> {
    /// The people on the call, a call tile each, in the order they stand.
    pub fn new(id_salt: impl egui::AsIdSalt, tiles: Vec<CallTile<'a>>) -> Self {
        Self {
            id_salt: Id::unique(id_salt),
            tiles,
            overlay: None,
            fill: false,
            words: CallStageWords::default(),
        }
    }

    /// Drawn over the tiles and under the bar, in a ui over the whole stage in the dark scheme.
    pub fn overlay(mut self, add: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.overlay = Some(Box::new(add));
        self
    }

    /// Fills its room's height, square, the tiles scrolling under the bar; the stage then takes
    /// the focus, and the keys scroll it.
    pub fn fill(mut self, fill: bool) -> Self {
        self.fill = fill;
        self
    }

    pub fn words(mut self, words: CallStageWords) -> Self {
        self.words = words;
        self
    }

    /// The stage without a bar.
    pub fn show(self, ui: &mut Ui) -> Response {
        self.show_inner(ui, None::<fn(&mut Ui)>).response
    }

    /// The stage with the call bar `bar` draws, floating over its foot.
    pub fn show_with_bar<R>(self, ui: &mut Ui, bar: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        let shown = self.show_inner(ui, Some(bar));
        let inner = shown.inner.expect("the bar was drawn");
        InnerResponse::new(inner, shown.response)
    }

    fn show_inner<R>(self, ui: &mut Ui, bar: Option<impl FnOnce(&mut Ui) -> R>) -> InnerResponse<Option<R>> {
        let theme = tokens(ui.ctx()).theme.clone();
        crate::scope(ui, &theme, Some(true), |ui| self.draw(ui, bar))
    }

    fn draw<R>(self, ui: &mut Ui, bar: Option<impl FnOnce(&mut Ui) -> R>) -> InnerResponse<Option<R>> {
        let t = tokens(ui.ctx());
        let id = ui.make_persistent_id(self.id_salt);
        let ground = super::ground(&t, "call-stage.base.rest.container", "terminal");
        let ink = super::ink(&t, "call-stage.base.rest.container", "terminal-foreground");
        let bar_height_id = id.with("bar-height");
        let with_bar = bar.is_some();
        // the bar's height, as it was drawn last; kept under the last row
        let bar_height = if with_bar {
            ui.ctx()
                .data(|d| d.get_temp::<f32>(bar_height_id))
                .unwrap_or_else(|| t.density("control-lg") + 14.0)
        } else {
            0.0
        };
        let under = if with_bar { PAD + bar_height } else { 0.0 };
        let people = self.tiles.len();
        let count = call_stage_columns(people);
        let mut tiles: Vec<Option<CallTile<'a>>> =
            self.tiles.into_iter().map(|tile| Some(tile.ground(ground))).collect();
        let lay_tiles = |ui: &mut Ui, tiles: &mut Vec<Option<CallTile<'a>>>| {
            Columns::new(count)
                .min(CALL_STAGE_COLUMN)
                .gap(GAP)
                .show(ui, people, |ui, index, _| {
                    if let Some(tile) = tiles[index].take() {
                        ui.add(tile);
                    }
                });
        };
        ui.visuals_mut().override_text_color = Some(ink);

        let (stage, response) = if self.fill {
            let size = ui.available_size();
            let (stage, _) = ui.allocate_exact_size(size, Sense::hover());
            // the stage takes the focus first, before its tiles' and the bar's controls
            let response = ui.interact(stage, id.with("focus"), Sense::focusable_noninteractive());
            response.widget_info(|| WidgetInfo::labeled(egui::Role::ScrollView, true, &self.words.label));
            ui.painter().rect_filled(stage, 0.0, ground);
            let scroll_id = id.with("scroll");
            let mut area = egui::ScrollArea::vertical()
                .id_salt(scroll_id)
                .auto_shrink([false, false]);
            if response.has_focus() {
                ui.memory_mut(|m| {
                    m.set_focus_lock_filter(
                        response.id,
                        egui::EventFilter {
                            vertical_arrows: true,
                            ..Default::default()
                        },
                    );
                });
                let state = egui::scroll_area::State::load(ui.ctx(), ui.make_persistent_id(scroll_id));
                let now = state.map_or(0.0, |s| s.clamped_offset().y);
                let view = stage.height();
                let to = ui.input_mut(|i| {
                    if i.consume_key(Modifiers::NONE, Key::ArrowDown) {
                        Some(now + LINE)
                    } else if i.consume_key(Modifiers::NONE, Key::ArrowUp) {
                        Some(now - LINE)
                    } else if i.consume_key(Modifiers::NONE, Key::PageDown)
                        || i.consume_key(Modifiers::NONE, Key::Space)
                    {
                        Some(now + view)
                    } else if i.consume_key(Modifiers::NONE, Key::PageUp) {
                        Some(now - view)
                    } else if i.consume_key(Modifiers::NONE, Key::Home) {
                        Some(0.0)
                    } else if i.consume_key(Modifiers::NONE, Key::End) {
                        Some(f32::INFINITY)
                    } else {
                        None
                    }
                });
                if let Some(to) = to {
                    // held between the top and the last row, as the scroll area last measured them
                    let most = ui.ctx().data(|d| d.get_temp::<f32>(id.with("most"))).unwrap_or(0.0);
                    area = area.vertical_scroll_offset(to.clamp(0.0, most.max(0.0)));
                }
            }
            ui.scope_builder(UiBuilder::new().max_rect(stage), |ui| {
                ui.set_clip_rect(stage.intersect(ui.clip_rect()));
                let shown = area.show(ui, |ui| {
                    ui.add_space(PAD);
                    ui.horizontal(|ui| {
                        ui.add_space(PAD);
                        let width = ui.available_width() - PAD;
                        ui.allocate_ui(vec2(width, 0.0), |ui| {
                            ui.vertical(|ui| {
                                ui.set_width(width);
                                lay_tiles(ui, &mut tiles);
                            });
                        });
                    });
                    ui.add_space(under + PAD);
                });
                let most = shown.content_size.y - shown.inner_rect.height();
                ui.ctx().data_mut(|d| d.insert_temp(id.with("most"), most));
            });
            (stage, response)
        } else {
            // the ground goes under the tiles once the stage's height is known
            let ground_at = ui.painter().add(Shape::Noop);
            let width = ui.available_width();
            let shown = ui.allocate_ui(vec2(width, 0.0), |ui| {
                ui.set_width(width);
                ui.vertical(|ui| {
                    ui.add_space(PAD);
                    ui.horizontal(|ui| {
                        ui.add_space(PAD);
                        ui.allocate_ui(vec2(width - 2.0 * PAD, 0.0), |ui| {
                            ui.vertical(|ui| {
                                ui.set_width(width - 2.0 * PAD);
                                lay_tiles(ui, &mut tiles);
                            });
                        });
                    });
                    ui.add_space(under + PAD);
                });
            });
            let stage = Rect::from_min_size(shown.response.rect.min, vec2(width, shown.response.rect.height()));
            ui.painter()
                .set(ground_at, Shape::rect_filled(stage, t.radius("surface"), ground));
            (stage, shown.response)
        };

        if let Some(overlay) = self.overlay {
            // a child of its own, over the tiles, that moves nothing in the page
            let mut over = ui.new_child(UiBuilder::new().max_rect(stage).id_salt(id.with("overlay")));
            over.set_clip_rect(stage.intersect(ui.clip_rect()));
            overlay(&mut over);
        }

        let mut inner = None;
        if let Some(bar) = bar {
            let room = Rect::from_min_max(
                pos2(stage.left() + PAD, stage.bottom() - PAD - bar_height),
                pos2(stage.right() - PAD, stage.bottom() - PAD),
            );
            let mut bar_ui = ui.new_child(
                UiBuilder::new()
                    .max_rect(Rect::from_min_max(room.min, pos2(room.right(), stage.bottom())))
                    .id_salt(id.with("bar")),
            );
            // the stage clips what it holds, the bar's shadow too
            bar_ui.set_clip_rect(stage.intersect(ui.clip_rect()));
            let drawn = bar(&mut bar_ui);
            let height = bar_ui.min_rect().height();
            if (height - bar_height).abs() > 0.5 {
                ui.ctx().data_mut(|d| d.insert_temp(bar_height_id, height));
                // the tiles' room under their last row follows in the same frame
                ui.ctx().request_discard("the call bar's height changed");
                ui.ctx().request_repaint();
            }
            inner = Some(drawn);
        }

        if self.fill {
            paint_focus(ui, &t, stage, &response);
        }
        InnerResponse::new(inner, response)
    }
}

/// The filled stage's focus: a `ring/50` ring `focus-ring-width` wide inside its edge, from the
/// keyboard only, as a press gives it no focus.
fn paint_focus(ui: &Ui, t: &Tokens, stage: Rect, response: &Response) {
    if !response.has_focus() {
        return;
    }
    let (color, width) = t
        .paint("call-stage.base.focus.container")
        .and_then(|p| p.ring)
        .unwrap_or((t.color_at("ring", 0.5), t.length("focus-ring-width")));
    ui.painter()
        .rect_stroke(stage, 0.0, Stroke::new(width, color), StrokeKind::Inside);
}
