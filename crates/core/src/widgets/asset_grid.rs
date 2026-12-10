//! A project's assets as tiles or as a list, after sokkel-ui's `AssetGrid` and `AssetTile`.

use egui::{
    Color32, Id, Key, LayerId, Modifiers, Order, Rect, Response, Sense, Stroke, StrokeKind, TextWrapMode, Ui, Widget,
    WidgetText, pos2, vec2,
};

use super::{
    Cell, Column, DataTable, DragData, FileKind, RangePress, Segmented, StackPlace, TableState, TableVariant,
    carried_from, carry_pick_up, carry_steer, focus_ring, range_select,
};
use crate::{Icon, TextRole, icons, tokens};

/// The narrowest a tile gets, in px, before a row holds one fewer, unless `tile_size` says
/// otherwise, as the web's `ASSET_TILE_SIZE`.
pub const ASSET_TILE_SIZE: f32 = 88.0;

/// The kind an asset dragged out carries, as the web's `ASSET_DRAG_KIND`.
pub const ASSET_DRAG_KIND: &str = "asset";

/// What an asset carries as it is dragged out, by the pointer (egui's drag payload) or from the
/// keyboard: kind [`ASSET_DRAG_KIND`], its name, its id as the value, and its own kind as
/// `item_kind`, which a reference field takes it by.
pub fn asset_drag_data(item: &AssetItem) -> DragData {
    DragData {
        kind: ASSET_DRAG_KIND.to_owned(),
        label: item.name.clone(),
        duration: None,
        item_kind: Some(item.kind.name().to_owned()),
        value: item.id.clone(),
    }
}

/// The room between tiles, and between the bar's controls.
const GAP: f32 = 6.0;
/// A tile's padding, and the room between its thumb and its name.
const PAD: f32 = 4.0;

/// One asset of a project: a material, a clip, a script, a scene, as the web's `AssetItem`.
#[derive(Clone, Debug)]
pub struct AssetItem {
    pub id: String,
    pub name: String,
    /// What it is, which picks its icon where it has no `thumbnail`.
    pub kind: FileKind,
    /// A picture of it, covering the thumb.
    pub thumbnail: Option<egui::ImageSource<'static>>,
}

impl AssetItem {
    pub fn new(id: impl Into<String>, name: impl Into<String>, kind: FileKind) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            kind,
            thumbnail: None,
        }
    }

    pub fn thumbnail(mut self, thumbnail: impl Into<egui::ImageSource<'static>>) -> Self {
        self.thumbnail = Some(thumbnail.into());
        self
    }
}

/// How the assets are laid out: tiles, or a list's rows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AssetView {
    #[default]
    Grid,
    List,
}

/// The words an asset grid says.
#[derive(Clone, Debug)]
pub struct AssetGridWords {
    /// What the view switch is, for a screen reader.
    pub view: String,
    pub grid: String,
    pub list: String,
    /// The list view's column heads.
    pub name: String,
    pub kind: String,
    /// Said while there are no assets.
    pub empty: String,
    /// A tile's grip, for the asset it drags; `{name}` the asset's name.
    pub drag: String,
    /// Each kind's name, in the list view's kind column.
    pub kinds: AssetKindWords,
}

/// Each kind's name, as the web's `words.kinds`.
#[derive(Clone, Debug)]
pub struct AssetKindWords {
    pub folder: String,
    pub image: String,
    pub table: String,
    pub json: String,
    pub text: String,
    pub code: String,
    pub pdf: String,
    pub archive: String,
    pub material: String,
    pub audio: String,
    pub script: String,
    pub scene: String,
    pub prefab: String,
    pub sky: String,
    pub other: String,
}

impl AssetKindWords {
    /// The name of `kind`.
    pub fn of(&self, kind: FileKind) -> &str {
        match kind {
            FileKind::Folder => &self.folder,
            FileKind::Image => &self.image,
            FileKind::Table => &self.table,
            FileKind::Json => &self.json,
            FileKind::Text => &self.text,
            FileKind::Code => &self.code,
            FileKind::Pdf => &self.pdf,
            FileKind::Archive => &self.archive,
            FileKind::Material => &self.material,
            FileKind::Audio => &self.audio,
            FileKind::Script => &self.script,
            FileKind::Scene => &self.scene,
            FileKind::Prefab => &self.prefab,
            FileKind::Sky => &self.sky,
            FileKind::Other => &self.other,
        }
    }
}

impl Default for AssetGridWords {
    fn default() -> Self {
        Self {
            view: "View".into(),
            grid: "Grid".into(),
            list: "List".into(),
            name: "Name".into(),
            kind: "Kind".into(),
            empty: "Nothing here.".into(),
            drag: "Drag {name}".into(),
            kinds: AssetKindWords {
                folder: "Folder".into(),
                image: "Image".into(),
                table: "Table".into(),
                json: "JSON".into(),
                text: "Text".into(),
                code: "Code".into(),
                pdf: "PDF".into(),
                archive: "Archive".into(),
                material: "Material".into(),
                audio: "Audio".into(),
                script: "Script".into(),
                scene: "Scene".into(),
                prefab: "Prefab".into(),
                sky: "Sky".into(),
                other: "File".into(),
            },
        }
    }
}

/// The place an arrow key moves to among `count` tiles laid `columns` to a row, as the web's
/// `gridStep`: Left and Right a tile, Up and Down a row, Home and End the ends; it stays at an
/// edge. `None` for any other key.
pub fn grid_step(key: Key, at: usize, count: usize, columns: usize) -> Option<usize> {
    if count == 0 {
        return None;
    }
    let (at, count, across) = (at as isize, count as isize, columns.max(1) as isize);
    let to = match key {
        Key::ArrowRight => at + 1,
        Key::ArrowLeft => at - 1,
        Key::ArrowDown => at + across,
        Key::ArrowUp => at - across,
        Key::Home => 0,
        Key::End => count - 1,
        _ => return None,
    };
    if to < 0 || to >= count {
        if matches!(key, Key::ArrowDown | Key::ArrowUp) {
            return Some(at as usize);
        }
        return Some(to.clamp(0, count - 1) as usize);
    }
    Some(to as usize)
}

/// One asset as a tile, as sokkel-ui's `AssetTile`: its picture, or its kind's icon on a wash where
/// it has none, over its name. Chosen, it is washed and edged in the primary color; with
/// `draggable` it drags out to a drop target as a [`DragData`] payload ([`asset_drag_data`]), a
/// grip in its corner shown on hover or focus. Tab from the tile reaches the grip, which picks the
/// asset up from the keyboard: Space or Enter, then the arrows to a drop target, Space or Enter to
/// let it go there, Escape to put it back.
#[must_use = "add it with `ui.add(...)`"]
pub struct AssetTile<'a> {
    item: &'a AssetItem,
    id: Option<Id>,
    selected: bool,
    draggable: bool,
    width: Option<f32>,
    words: Option<&'a AssetGridWords>,
}

impl<'a> AssetTile<'a> {
    pub fn new(item: &'a AssetItem) -> Self {
        Self {
            item,
            id: None,
            selected: false,
            draggable: false,
            width: None,
            words: None,
        }
    }

    /// The tile's id, which its response and its focus take; its asset's id within the parent's
    /// when not given.
    pub fn id(mut self, id: Id) -> Self {
        self.id = Some(id);
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Drags the asset to a drop target elsewhere, as a [`DragData`] payload of egui's drag and
    /// drop, or carried from the keyboard by its grip.
    pub fn draggable(mut self, draggable: bool) -> Self {
        self.draggable = draggable;
        self
    }

    /// A width of its own, rather than the room it is given.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn words(mut self, words: &'a AssetGridWords) -> Self {
        self.words = Some(words);
        self
    }

    /// How tall a tile of `width` stands: its padding, the square thumb, the gap and its name.
    pub fn height(ui: &Ui, width: f32) -> f32 {
        let t = tokens(ui.ctx());
        width + PAD + TextRole::Help.line_height(&t)
    }
}

impl Widget for AssetTile<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let t = tokens(ui.ctx());
        let width = self.width.unwrap_or_else(|| ui.available_width().min(ASSET_TILE_SIZE));
        let size = vec2(width, Self::height(ui, width));
        let sense = if self.draggable {
            Sense::click_and_drag()
        } else {
            Sense::click()
        };
        let item = self.item;
        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
        let id = self.id.unwrap_or_else(|| ui.make_persistent_id(&item.id));
        let response = ui.interact(rect, id, sense);
        response.widget_info(|| egui::WidgetInfo::selected(egui::Role::ListBoxOption, true, self.selected, &item.name));
        let grip_id = response.id.with("grip");
        let carried = self.draggable && carried_from(ui.ctx(), grip_id);
        let pulled = self.draggable && (response.dragged() || ui.ctx().is_being_dragged(grip_id));
        if pulled {
            egui::DragAndDrop::set_payload(ui.ctx(), asset_drag_data(item));
        }
        let dragging = pulled || carried;
        if !ui.is_rect_visible(rect) {
            return response;
        }
        let radius = t.radius("surface");
        let hovered = response.hovered() && !dragging;
        let (ground, edge, ink) = match (self.selected, hovered) {
            (true, false) => (
                t.color_at("primary", 0.12),
                t.color_at("primary", 0.5),
                t.color("primary-ink"),
            ),
            (true, true) => (
                t.color_at("primary", 0.18),
                t.color_at("primary", 0.5),
                t.color("primary-ink"),
            ),
            (false, true) => (t.color("hover"), Color32::TRANSPARENT, t.color("foreground")),
            (false, false) => (Color32::TRANSPARENT, Color32::TRANSPARENT, t.color("foreground")),
        };
        // a tile being dragged fades in its place while a copy follows the pointer
        let fade = if dragging { 0.4 } else { 1.0 };
        let painter = ui.painter().clone();
        painter.rect(
            rect,
            radius,
            ground.gamma_multiply(fade),
            Stroke::new(1.0, edge.gamma_multiply(fade)),
            StrokeKind::Inside,
        );
        let thumb = Rect::from_min_size(rect.min + vec2(PAD, PAD), vec2(width - 2.0 * PAD, width - 2.0 * PAD));
        paint_thumb(ui, &painter, thumb, item, fade);
        let galley = WidgetText::from(TextRole::Help.rich(&t, &item.name)).into_galley(
            ui,
            Some(TextWrapMode::Truncate),
            (width - 2.0 * PAD - 4.0).max(1.0),
            TextRole::Help.font(&t),
        );
        if galley.elided {
            super::tooltip(response.clone(), &item.name);
        }
        let name_top = thumb.bottom() + PAD;
        painter.galley(
            pos2(rect.center().x - galley.size().x / 2.0, name_top),
            galley,
            ink.gamma_multiply(fade),
        );
        focus_ring(&painter, &t, rect, radius, &response);
        if self.draggable {
            // the grip in the top right corner, on a card wash, shown on hover or focus: Tab from
            // the tile reaches it, and the keyboard picks the asset up by it
            let grip_focused = ui.memory(|m| m.has_focus(grip_id));
            let shown = response.hovered()
                || response.has_focus()
                || response.lost_focus()
                || response.gained_focus()
                || grip_focused
                || carried
                || ui.ctx().is_being_dragged(grip_id);
            if shown && !pulled {
                let side = 20.0;
                let grip = Rect::from_min_size(pos2(rect.right() - 6.0 - side, rect.top() + 6.0), vec2(side, side));
                let words = self.words.cloned().unwrap_or_default();
                let said = words.drag.replace("{name}", &item.name);
                let hit = ui.interact(grip, grip_id, Sense::click_and_drag());
                hit.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, carried, &said));
                painter.add(t.shadow("elevation-surface").as_shape(grip, t.radius("md")));
                painter.rect_filled(grip, t.radius("md"), t.color_at("card", 0.9));
                let lit = if hit.hovered() || carried {
                    "foreground"
                } else {
                    "muted-foreground"
                };
                icons::paint(&painter, grip.center(), Icon::GripVertical, 12.0, t.color(lit));
                focus_ring(&painter, &t, grip, t.radius("md"), &hit);
                if carried && !hit.has_focus() {
                    // the focus gone elsewhere puts the asset back
                    super::carry_cancel(ui.ctx());
                } else if hit.has_focus() {
                    if carried {
                        carry_steer(ui, grip_id);
                    } else if ui.input_mut(|i| {
                        i.consume_key(egui::Modifiers::NONE, Key::Space)
                            || i.consume_key(egui::Modifiers::NONE, Key::Enter)
                    }) {
                        carry_pick_up(ui.ctx(), grip_id, asset_drag_data(item));
                        ui.ctx().request_repaint();
                    }
                }
            }
            if pulled && let Some(pointer) = ui.ctx().pointer_interact_pos() {
                paint_drag_copy(ui, item, pointer);
            }
        }
        response
    }
}

/// The thumb: the asset's picture covering a square on `muted` with a `border` edge, or its kind's
/// icon half its width, drawn thin.
fn paint_thumb(ui: &Ui, painter: &egui::Painter, thumb: Rect, item: &AssetItem, fade: f32) {
    let t = tokens(ui.ctx());
    let corner = t.radius("control");
    painter.rect_filled(thumb, corner, t.color("muted").gamma_multiply(fade));
    let mut drawn = false;
    if let Some(picture) = &item.thumbnail {
        let image = egui::Image::new(picture.clone())
            .corner_radius(corner)
            .show_loading_spinner(false)
            .tint(Color32::WHITE.gamma_multiply(fade));
        if let Ok(egui::load::TexturePoll::Ready { texture }) = image.load_for_size(ui.ctx(), thumb.size()) {
            // the picture covers the square, cut to it
            let aspect = texture.size.x / texture.size.y.max(1.0);
            let uv = if aspect > 1.0 {
                let cut = (1.0 - 1.0 / aspect) / 2.0;
                Rect::from_min_max(pos2(cut, 0.0), pos2(1.0 - cut, 1.0))
            } else {
                let cut = (1.0 - aspect) / 2.0;
                Rect::from_min_max(pos2(0.0, cut), pos2(1.0, 1.0 - cut))
            };
            image.uv(uv).paint_at(ui, thumb);
            drawn = true;
        }
    }
    if !drawn {
        let ink = t.color(item.kind.tone()).gamma_multiply(fade);
        icons::paint(painter, thumb.center(), item.kind.icon(), thumb.width() / 2.0, ink);
    }
    painter.rect_stroke(
        thumb,
        corner,
        Stroke::new(1.0, t.color("border").gamma_multiply(fade)),
        StrokeKind::Inside,
    );
}

/// The copy of a dragged asset that follows the pointer: its kind's icon and its name on the
/// popover ground.
fn paint_drag_copy(ui: &Ui, item: &AssetItem, pointer: egui::Pos2) {
    let t = tokens(ui.ctx());
    let painter = ui
        .ctx()
        .layer_painter(LayerId::new(Order::Tooltip, Id::unique("asset-drag")));
    let galley = WidgetText::from(TextRole::Help.rich(&t, &item.name)).into_galley(
        ui,
        Some(TextWrapMode::Extend),
        f32::INFINITY,
        TextRole::Help.font(&t),
    );
    let size = vec2(8.0 + 14.0 + 6.0 + galley.size().x + 8.0, 24.0);
    let place = Rect::from_min_size(pointer + vec2(12.0, 8.0), size);
    painter.add(t.shadow("elevation-pop").as_shape(place, t.radius("md")));
    painter.rect(
        place,
        t.radius("md"),
        t.color("popover"),
        Stroke::new(1.0, t.color("border")),
        StrokeKind::Inside,
    );
    icons::paint(
        &painter,
        pos2(place.left() + 15.0, place.center().y),
        item.kind.icon(),
        14.0,
        t.color(item.kind.tone()),
    );
    painter.galley(
        pos2(place.left() + 28.0, place.center().y - galley.size().y / 2.0),
        galley,
        t.color("popover-foreground"),
    );
}

/// The app's tools drawn at the start of an asset grid's bar.
type Toolbar<'a> = Box<dyn FnOnce(&mut Ui) + 'a>;

/// What an asset grid keeps between frames: the ids chosen (in the order shown), the view, and
/// where the keys and a Shift press stand.
#[derive(Clone, Debug, Default)]
pub struct AssetGridState {
    pub selected: Vec<String>,
    pub view: AssetView,
    anchor: Option<String>,
    focus: Option<String>,
    table: TableState,
}

impl AssetGridState {
    /// The ids chosen at the start, as the web's `defaultSelected`.
    pub fn with(selected: impl IntoIterator<Item = impl Into<String>>, view: AssetView) -> Self {
        Self {
            selected: selected.into_iter().map(Into::into).collect(),
            view,
            ..Default::default()
        }
    }
}

/// What an asset grid did this frame.
#[derive(Clone, Debug, Default)]
pub struct AssetGridResponse {
    /// The choice changed: [`AssetGridState::selected`] holds it.
    pub changed: bool,
    /// The view switch was pressed.
    pub view_changed: bool,
    /// An asset was opened, by a double-click or Enter (in the list, by a press on its row).
    pub opened: Option<String>,
}

/// A project's assets, as tiles as many to a row as the room holds, or as a list, after sokkel-ui's
/// `AssetGrid`. A press chooses a tile alone, Cmd (Ctrl) adds or takes one away, and Shift chooses
/// the run from the last tile pressed, in the order shown; the arrows move, Shift with them extends
/// the run, Space adds or takes away, Cmd+A chooses all, and Enter or a double-click opens. A bar
/// over the assets holds the app's `toolbar` and, with `switchable`, the view switch.
pub struct AssetGrid<'a> {
    id: Id,
    items: &'a [AssetItem],
    label: String,
    state: &'a mut AssetGridState,
    tile_size: f32,
    switchable: bool,
    draggable: bool,
    toolbar: Option<Toolbar<'a>>,
    height: Option<f32>,
    words: AssetGridWords,
}

impl<'a> AssetGrid<'a> {
    pub fn new(
        id: impl std::hash::Hash + std::fmt::Debug,
        items: &'a [AssetItem],
        label: impl Into<String>,
        state: &'a mut AssetGridState,
    ) -> Self {
        Self {
            id: Id::unique(id),
            items,
            label: label.into(),
            state,
            tile_size: ASSET_TILE_SIZE,
            switchable: false,
            draggable: false,
            toolbar: None,
            height: None,
            words: AssetGridWords::default(),
        }
    }

    /// The narrowest a tile gets, in px, before a row holds one fewer.
    pub fn tile_size(mut self, size: f32) -> Self {
        self.tile_size = size;
        self
    }

    /// The view switch at the bar's end, as the web shows it given `onViewChange` or `defaultView`.
    pub fn switchable(mut self, switchable: bool) -> Self {
        self.switchable = switchable;
        self
    }

    /// Tiles, and the list's rows, drag out to a drop target as a [`DragData`] payload of egui's
    /// drag and drop ([`asset_drag_data`]); a tile's grip carries its asset from the keyboard.
    pub fn draggable(mut self, draggable: bool) -> Self {
        self.draggable = draggable;
        self
    }

    /// The app's tools at the start of the bar, such as kind filters and a tile size.
    pub fn toolbar(mut self, toolbar: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.toolbar = Some(Box::new(toolbar));
        self
    }

    /// The most the assets stand, scrolling inside it; the room left when not given.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    pub fn words(mut self, words: AssetGridWords) -> Self {
        self.words = words;
        self
    }

    pub fn show(self, ui: &mut Ui) -> AssetGridResponse {
        let t = tokens(ui.ctx());
        let mut response = AssetGridResponse::default();
        let Self {
            id,
            items,
            label,
            state,
            tile_size,
            switchable,
            draggable,
            toolbar,
            height,
            words,
        } = self;
        if toolbar.is_some() || switchable {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(GAP, GAP);
                if let Some(toolbar) = toolbar {
                    toolbar(ui);
                }
                if switchable {
                    let mut at = usize::from(state.view == AssetView::List);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let switch = ui.add(
                            Segmented::new(&mut at, [words.grid.as_str(), words.list.as_str()])
                                .icons([Some(Icon::LayoutGrid), Some(Icon::List)])
                                .icon_only(true),
                        );
                        if switch.changed() {
                            state.view = if at == 1 { AssetView::List } else { AssetView::Grid };
                            response.view_changed = true;
                        }
                    });
                }
            });
            ui.add_space(GAP);
        }
        if state.view == AssetView::List {
            list(ui, id, items, state, &words, draggable, &mut response);
            return response;
        }
        if items.is_empty() {
            ui.add_space(12.0);
            ui.label(TextRole::Body.rich(&t, &words.empty).color(t.color("muted-foreground")));
            ui.add_space(12.0);
            return response;
        }
        let width = ui.available_width();
        let least = tile_size.min(width);
        let columns = (((width + GAP) / (least + GAP)).floor() as usize).max(1);
        let tile = (width - GAP * (columns - 1) as f32) / columns as f32;
        let order: Vec<&str> = items.iter().map(|item| item.id.as_str()).collect();
        let mut press: Option<(usize, RangePress)> = None;
        let mut focused: Option<usize> = None;
        let mut move_to: Option<usize> = None;
        let scroll = egui::ScrollArea::vertical()
            .id_salt(id.with("scroll"))
            .auto_shrink([false, true])
            .max_height(height.unwrap_or(f32::INFINITY));
        let listbox = scroll.show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(GAP, GAP);
            for (row, chunk) in items.chunks(columns).enumerate() {
                ui.horizontal(|ui| {
                    for (column, item) in chunk.iter().enumerate() {
                        let index = row * columns + column;
                        let chosen = state.selected.contains(&item.id);
                        let hit = ui.add(
                            AssetTile::new(item)
                                .id(id.with(&item.id))
                                .selected(chosen)
                                .draggable(draggable)
                                .width(tile)
                                .words(&words),
                        );
                        if hit.clicked() {
                            press = Some((index, RangePress::of(ui.input(|i| i.modifiers))));
                            hit.request_focus();
                        }
                        if hit.double_clicked() {
                            response.opened = Some(item.id.clone());
                        }
                        if hit.has_focus() {
                            // the arrows are the grid's own, never egui's move to the widget beside
                            ui.memory_mut(|m| {
                                m.set_focus_lock_filter(
                                    hit.id,
                                    egui::EventFilter {
                                        horizontal_arrows: true,
                                        vertical_arrows: true,
                                        ..Default::default()
                                    },
                                )
                            });
                            focused = Some(index);
                        }
                    }
                });
            }
        });
        if listbox.inner_rect.is_positive() {
            let named = ui.interact(listbox.inner_rect, id, Sense::hover());
            named.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ListBox, true, &label));
        }
        let mut choose = |state: &mut AssetGridState, index: usize, how: RangePress| {
            let (next, anchor) = range_select(&order, &state.selected, state.anchor.as_deref(), &items[index].id, how);
            if next != state.selected {
                state.selected = next;
                response.changed = true;
            }
            state.anchor = anchor;
        };
        if let Some((index, how)) = press {
            state.focus = Some(items[index].id.clone());
            choose(state, index, how);
        }
        if let Some(at) = focused {
            state.focus = Some(items[at].id.clone());
            let keys = [
                Key::ArrowLeft,
                Key::ArrowRight,
                Key::ArrowUp,
                Key::ArrowDown,
                Key::Home,
                Key::End,
            ];
            let mut stepped = None;
            for key in keys {
                // Shift first: a plain key's pattern would take it too
                let shifted = ui.input_mut(|i| i.consume_key(Modifiers::SHIFT, key));
                let plain = !shifted && ui.input_mut(|i| i.consume_key(Modifiers::NONE, key));
                if plain || shifted {
                    stepped = grid_step(key, at, items.len(), columns).map(|to| (to, shifted));
                    break;
                }
            }
            if let Some((to, shifted)) = stepped {
                move_to = Some(to);
                if shifted {
                    if state.anchor.as_deref().is_none_or(|a| !order.contains(&a)) {
                        state.anchor = Some(items[at].id.clone());
                    }
                    choose(
                        state,
                        to,
                        RangePress {
                            range: true,
                            toggle: false,
                        },
                    );
                }
            } else if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Space)) {
                choose(
                    state,
                    at,
                    RangePress {
                        range: false,
                        toggle: true,
                    },
                );
            } else if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
                response.opened = Some(items[at].id.clone());
            } else if ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::A)) {
                let all: Vec<String> = order.iter().map(|id| (*id).to_owned()).collect();
                if all != state.selected {
                    state.selected = all;
                    response.changed = true;
                }
            }
        }
        if let Some(to) = move_to {
            state.focus = Some(items[to].id.clone());
            ui.memory_mut(|m| m.request_focus(id.with(&items[to].id)));
        }
        response
    }
}

/// The list view: a table's list variant with a box on each row, the name with its picture 16
/// across (or its kind's icon) and the kind's name; with `draggable` a row drags out as a tile
/// does.
fn list(
    ui: &mut Ui,
    id: Id,
    items: &[AssetItem],
    state: &mut AssetGridState,
    words: &AssetGridWords,
    draggable: bool,
    response: &mut AssetGridResponse,
) {
    let columns = [
        Column::new(&words.name, 160.0).fill().hideable(false),
        Column::new(&words.kind, 112.0).stack(StackPlace::Secondary),
    ];
    let rows: Vec<Vec<Cell>> = items
        .iter()
        .map(|item| {
            vec![
                Cell::KindName {
                    icon: item.kind.icon(),
                    ink: item.kind.tone(),
                    name: item.name.clone(),
                    picture: item.thumbnail.clone(),
                },
                Cell::Muted(words.kinds.of(item.kind).to_owned()),
            ]
        })
        .collect();
    state.table.selected = items
        .iter()
        .enumerate()
        .filter(|(_, item)| state.selected.contains(&item.id))
        .map(|(index, _)| index)
        .collect();
    let empty = words.empty.clone();
    DataTable::new(id.with("list"), &columns, &rows, &mut state.table)
        .variant(TableVariant::List)
        .selectable(true)
        .drag_rows(draggable)
        .footer(false)
        .keys(items.iter().map(|item| item.id.as_str()))
        .empty(move |ui| {
            let t = tokens(ui.ctx());
            ui.label(TextRole::Body.rich(&t, &empty).color(t.color("muted-foreground")));
        })
        .show(ui);
    let chosen: Vec<String> = items
        .iter()
        .enumerate()
        .filter(|(index, _)| state.table.selected.contains(index))
        .map(|(_, item)| item.id.clone())
        .collect();
    if chosen != state.selected {
        state.selected = chosen;
        response.changed = true;
    }
    if let Some(row) = state.table.opened.take() {
        response.opened = items.get(row).map(|item| item.id.clone());
    }
    // a row dragged out carries its asset, as a tile does
    if let Some(item) = state.table.dragged_out.and_then(|row| items.get(row)) {
        egui::DragAndDrop::set_payload(ui.ctx(), asset_drag_data(item));
        if let Some(pointer) = ui.ctx().pointer_interact_pos() {
            paint_drag_copy(ui, item, pointer);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::grid_step;
    use egui::Key;

    #[test]
    fn the_keys_step_a_tile_or_a_row_and_stay_at_the_edges() {
        assert_eq!(grid_step(Key::ArrowRight, 0, 10, 4), Some(1));
        assert_eq!(grid_step(Key::ArrowLeft, 0, 10, 4), Some(0));
        assert_eq!(grid_step(Key::ArrowDown, 1, 10, 4), Some(5));
        assert_eq!(grid_step(Key::ArrowDown, 7, 10, 4), Some(7));
        assert_eq!(grid_step(Key::ArrowUp, 2, 10, 4), Some(2));
        assert_eq!(grid_step(Key::End, 2, 10, 4), Some(9));
        assert_eq!(grid_step(Key::Home, 9, 10, 4), Some(0));
        assert_eq!(grid_step(Key::ArrowRight, 9, 10, 4), Some(9));
        assert_eq!(grid_step(Key::Enter, 0, 10, 4), None);
    }
}
