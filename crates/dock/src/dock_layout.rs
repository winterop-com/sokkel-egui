//! An editor's workspace of panes around the documents, after sokkel-ui's `DockLayout`, its panes
//! docked by egui_dock.

use egui::{
    Align, Color32, CornerRadius, EventFilter, Id, Key, LayerId, Layout, Margin, Modifiers, Order, Pos2, Rect,
    RectAlign, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2, WidgetText, pos2, vec2,
};
use egui_dock::{
    AllowedSplits, DockArea, DockState, LeafNode, Node, NodeIndex, OverlayType, Style, TabInteractionStyle, TabViewer,
};
use sokkel_egui::{
    DropdownMenu, Icon, IconButton, MenuItem, PaneAction, PaneTab, PaneTabs, PaneTabsSize, PaneTabsWords, TextRole,
    Tokens, Weight, icons, tokens, tooltip_aside,
};

use crate::layout::{
    DOCK_SIDES, DockAction, DockLayoutInput, DockLayoutValue, DockSide, dock_layout, dock_pane_min, dock_pane_size,
};

/// One panel a dock layout can hold: its tab's title and icon; the [`DockViewer`] draws what it shows.
#[derive(Clone, Debug)]
pub struct DockPanel {
    pub id: String,
    pub title: String,
    /// Stands for the panel in a folded pane's strip.
    pub icon: Option<Icon>,
    /// Buttons that act on the panel, in its pane's header while it is shown, before the pane's
    /// add, more and fold buttons; the pressed one is in [`DockLayoutResponse::action`].
    pub actions: Vec<PaneAction>,
}

impl DockPanel {
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            icon: None,
            actions: Vec::new(),
        }
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn actions(mut self, actions: Vec<PaneAction>) -> Self {
        self.actions = actions;
        self
    }
}

/// What a dock layout's app draws: the documents the panes stand around, and each panel.
pub trait DockViewer {
    /// The documents, between the side panes and over the bottom pane.
    fn documents(&mut self, ui: &mut Ui);
    /// A panel's content, under its pane's tabs, by its id.
    fn panel(&mut self, panel: &str, ui: &mut Ui);
}

/// How wide the bottom pane is, as the web's `bottomSpan`: not part of the layout, the app sets it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DockBottomSpan {
    /// Under the documents alone, between the side panes.
    #[default]
    Documents,
    /// Across the whole workspace, under the side panes too, as a video editor's timeline: the side
    /// panes stand beside the documents alone.
    Full,
}

/// The words a dock layout says.
#[derive(Clone, Debug)]
pub struct DockLayoutWords {
    pub left: String,
    pub right: String,
    pub bottom: String,
    /// A folded pane's open button.
    pub open_left: String,
    pub open_right: String,
    pub open_bottom: String,
    /// The fold button and the pane menu's entry.
    pub fold: String,
    pub maximize: String,
    /// Ends maximizing: the button that stands for fold meanwhile, and the menu's entry.
    pub restore: String,
    /// `{panel}` the shown panel's title.
    pub move_left: String,
    pub move_right: String,
    pub move_bottom: String,
    pub close: String,
    /// The add button, which lists the closed panels.
    pub reopen: String,
    /// The add button's list while no panel is closed.
    pub none_closed: String,
    /// An empty pane's edge while a tab is dragged.
    pub drop: String,
    /// A pane's resize edge.
    pub resize: String,
    /// Each pane's strip's own words: its more button's name.
    pub tabs: PaneTabsWords,
}

impl Default for DockLayoutWords {
    fn default() -> Self {
        Self {
            left: "Left pane".into(),
            right: "Right pane".into(),
            bottom: "Bottom pane".into(),
            open_left: "Open the left pane".into(),
            open_right: "Open the right pane".into(),
            open_bottom: "Open the bottom pane".into(),
            fold: "Fold".into(),
            maximize: "Maximize".into(),
            restore: "Restore".into(),
            move_left: "Move {panel} to the left".into(),
            move_right: "Move {panel} to the right".into(),
            move_bottom: "Move {panel} to the bottom".into(),
            close: "Close {panel}".into(),
            reopen: "Reopen a panel".into(),
            none_closed: "No closed panels".into(),
            drop: "Drop here".into(),
            resize: "Resize the pane".into(),
            tabs: PaneTabsWords::default(),
        }
    }
}

impl DockLayoutWords {
    fn name(&self, side: DockSide) -> &str {
        match side {
            DockSide::Left => &self.left,
            DockSide::Right => &self.right,
            DockSide::Bottom => &self.bottom,
        }
    }

    fn open(&self, side: DockSide) -> &str {
        match side {
            DockSide::Left => &self.open_left,
            DockSide::Right => &self.open_right,
            DockSide::Bottom => &self.open_bottom,
        }
    }

    fn move_to(&self, side: DockSide, panel: &str) -> String {
        let word = match side {
            DockSide::Left => &self.move_left,
            DockSide::Right => &self.move_right,
            DockSide::Bottom => &self.move_bottom,
        };
        word.replace("{panel}", panel)
    }
}

/// What a dock layout did this frame.
#[derive(Clone, Debug, Default)]
pub struct DockLayoutResponse {
    /// The layout as it is now, when it changed, whoever changed it, made whole, as
    /// `onValueChange`; a held value is already set to it.
    pub value_change: Option<DockLayoutValue>,
    /// A panel's action pressed in its pane's header: the panel's id, then the action's.
    pub action: Option<(String, String)>,
}

/// Where a dock layout's layout is kept.
enum Held<'a> {
    /// By the app, as the web's `value` with `onValueChange`.
    Outside(&'a mut DockLayoutValue),
    /// By the part itself: in egui's memory, persisted under a name when it has one.
    Inside,
}

/// The key a dock layout remembers its layout under in egui's persisted memory, which eframe
/// keeps in the app's storage: `dock-layout.` and the name, as the web's storage key after the
/// app's prefix.
pub fn dock_layout_storage_id(name: &str) -> Id {
    Id::unique(format!("dock-layout.{name}"))
}

/// How a pane stands this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Look {
    /// Not drawn: empty, or another pane is maximized.
    Hidden,
    /// Open at its size, docked by egui_dock.
    Open,
    /// Folded to a strip of its panels at its edge.
    Strip,
    /// Empty while a tab is dragged: an edge a tab can be dropped on to start the pane again.
    Edge,
}

/// One of egui_dock's tabs: the documents, or a panel by its id.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Tab {
    Documents,
    Panel(String),
}

/// The width of a folded side pane's strip, or the height of the bottom one's: an `xs` button and
/// 4 at each side.
fn strip_thickness(t: &Tokens) -> f32 {
    t.density("control-xs") + 8.0
}

/// An empty pane's edge while a tab is dragged, as `dropEdge`.
const DROP_EDGE: f32 = 32.0;

/// How a tab is being carried.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum By {
    /// By the pointer, on egui_dock's own drag of its tab.
    Tab,
    /// By the pointer, from a folded strip's button.
    Strip,
    /// From the keyboard: picked up with Space or Enter on the shown tab.
    Keys,
}

/// Where a carried tab would land.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Target {
    /// Before a pane's tab, by its place among the pane's panels.
    Insert { side: DockSide, at: usize },
    /// At the end of a pane, its strip or its drop edge.
    End(DockSide),
}

/// A tab carried this frame, kept in egui's memory from one frame to the next.
#[derive(Clone, Debug)]
struct Carry {
    panel: String,
    by: By,
    target: Option<Target>,
}

/// A place a carried tab can land, this frame.
#[derive(Clone, Copy, Debug)]
struct Place {
    target: Target,
    /// Where the pointer drops on it: a whole pane, a strip, an edge or a tab.
    hit: Rect,
    /// Where the arrows aim at it: a tab, or for a pane's end the room after its last tab.
    aim: Rect,
    /// A strip or a drop edge, which the crate draws, rather than a pane egui_dock docks.
    edge: bool,
}

/// The smallest place under the pointer: a tab, a pane, a strip or a drop edge, never the documents.
fn hit(places: &[Place], at: Pos2) -> Option<Target> {
    places
        .iter()
        .filter(|p| p.hit.contains(at))
        .min_by(|a, b| a.hit.area().total_cmp(&b.hit.area()))
        .map(|p| p.target)
}

/// How long a finger holds still on a tab or a strip's button before it picks it up, in seconds,
/// and how far it may stray meanwhile, as the web's hold.
const HOLD: f64 = 0.3;
const HOLD_TOLERANCE: f32 = 8.0;

/// Whether the press held now may drag a tab.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Press {
    /// Nothing is pressed, or a mouse or a pen is: it drags as it moves.
    Pointer,
    /// A finger, not yet held still long enough.
    Waiting,
    /// A finger held still long enough: it picks the tab up.
    Held,
    /// A finger that moved before it had held still: a swipe, which drags nothing.
    Swiped,
}

impl Press {
    fn drags(self) -> bool {
        matches!(self, Press::Pointer | Press::Held)
    }
}

/// A press as it stands, kept from one frame to the next: when it started, whether a finger made
/// it, and whether that finger swiped before it had held still.
#[derive(Clone, Copy, Debug)]
struct PressKept {
    start: f64,
    touch: bool,
    swiped: bool,
}

/// How the press held now may drag: egui hears a finger as a pointer too, so a finger is known by
/// its touch, and it picks a tab up only once it has held still for a moment, so a swipe drags
/// nothing (the web's hold: 300 ms, 8 of room).
fn press(ui: &Ui, key: Id) -> Press {
    let (down, start, origin, at, now, touch) = ui.input(|i| {
        (
            i.pointer.any_down(),
            i.pointer.press_start_time(),
            i.pointer.press_origin(),
            i.pointer.latest_pos(),
            i.time,
            i.any_touches(),
        )
    });
    let (Some(start), Some(origin), true) = (start, origin, down) else {
        ui.data_mut(|d| d.remove::<PressKept>(key));
        return Press::Pointer;
    };
    let mut held = ui
        .data(|d| d.get_temp::<PressKept>(key))
        .filter(|h| h.start == start)
        .unwrap_or(PressKept {
            start,
            touch,
            swiped: false,
        });
    let press = if !held.touch {
        Press::Pointer
    } else {
        let waited = now - start;
        let strayed = at.is_some_and(|at| at.distance(origin) > HOLD_TOLERANCE);
        if waited < HOLD && strayed {
            held.swiped = true;
        }
        if held.swiped {
            Press::Swiped
        } else if waited >= HOLD {
            Press::Held
        } else {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_secs_f64(HOLD - waited));
            Press::Waiting
        }
    };
    ui.data_mut(|d| d.insert_temp(key, held));
    press
}

/// The nearest place from `from` the way of `toward`.
fn step(places: &[Place], from: Target, toward: Vec2) -> Option<Target> {
    let here = places.iter().find(|p| p.target == from)?.aim.center();
    places
        .iter()
        .filter(|p| p.target != from)
        .filter_map(|p| {
            let d = p.aim.center() - here;
            let along = d.dot(toward);
            let across = (d - toward * along).length();
            (along > 1.0 && across <= along * 2.0).then_some((along + 2.0 * across, p.target))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, target)| target)
}

/// An editor's workspace, after sokkel-ui's `DockLayout`: panes on the left, the right and the
/// bottom around the documents, each a pane's tab strip of panels at `sm`.
///
/// The panes are egui_dock's: a tab drags onto another pane's tabs, an edge between a pane and
/// the documents drags to resize it (the arrows move it 16, Home and End to its least and its
/// most, and a double click or Enter puts it back to its side's default), and a double click on a
/// tab gives its pane the whole workspace until Escape or the restore button. While a tab is
/// dragged every empty pane shows an edge to drop it on, and a folded pane's strip takes it too;
/// a strip's button drags as its panel's tab does. Space or Enter on the shown tab picks it up:
/// the arrows carry it to the nearest tab, pane, strip or drop edge that way, Space or Enter lets
/// it go there and Escape puts it back.
///
/// At each strip's end the shown panel's `actions`, then the add button listing the closed panels
/// to bring back, the more button with the pane menu (fold, maximize, a move to each other side
/// and close, every move without dragging), and the fold button, which folds the pane to a strip
/// of its panels at its edge. On a phone the side panes stand as their strips, and a press on one
/// opens the pane over the documents.
///
/// The layout is plain data ([`DockLayoutValue`]), made whole by [`crate::dock_layout`]: the app
/// holds it ([`DockLayout::new`]) or the part does ([`DockLayout::own`]), remembered across runs
/// under a name with [`DockLayout::remember`]. Every change, whoever made it, is in
/// [`DockLayoutResponse::value_change`].
pub struct DockLayout<'a> {
    id: Id,
    panels: &'a [DockPanel],
    held: Held<'a>,
    default: Option<DockLayoutInput>,
    remember: Option<String>,
    bottom_span: DockBottomSpan,
    words: DockLayoutWords,
}

impl<'a> DockLayout<'a> {
    /// The layout held by the app, as the web's `value` with `onValueChange`.
    pub fn new(id: impl egui::AsIdSalt, panels: &'a [DockPanel], value: &'a mut DockLayoutValue) -> Self {
        Self {
            id: Id::unique(id),
            panels,
            held: Held::Outside(value),
            default: None,
            remember: None,
            bottom_span: DockBottomSpan::Documents,
            words: DockLayoutWords::default(),
        }
    }

    /// The layout held by the part itself, starting from [`DockLayout::default_value`], or every
    /// panel in the left pane.
    pub fn own(id: impl egui::AsIdSalt, panels: &'a [DockPanel]) -> Self {
        Self {
            id: Id::unique(id),
            panels,
            held: Held::Inside,
            default: None,
            remember: None,
            bottom_span: DockBottomSpan::Documents,
            words: DockLayoutWords::default(),
        }
    }

    /// The layout at the start when the part holds it and nothing is remembered, as the web's
    /// `defaultValue`.
    pub fn default_value(mut self, layout: DockLayoutInput) -> Self {
        self.default = Some(layout);
        self
    }

    /// Remembers the layout under this name in egui's persisted memory (eframe keeps it in the
    /// app's storage), so it outlasts a restart, as the web's `id`; unused while the app holds the
    /// layout.
    pub fn remember(mut self, name: impl Into<String>) -> Self {
        self.remember = Some(name.into());
        self
    }

    /// How wide the bottom pane is: under the documents alone (the default), or across the whole
    /// workspace.
    pub fn bottom_span(mut self, span: DockBottomSpan) -> Self {
        self.bottom_span = span;
        self
    }

    pub fn words(mut self, words: DockLayoutWords) -> Self {
        self.words = words;
        self
    }

    /// Fills the room it is given, never scrolling, `viewer` drawing the documents and the panels.
    pub fn show(mut self, ui: &mut Ui, viewer: &mut impl DockViewer) -> DockLayoutResponse {
        let ids: Vec<&str> = self.panels.iter().map(|p| p.id.as_str()).collect();
        let kept_id = self.id.with("value");
        let stored_id = self.remember.as_deref().map(dock_layout_storage_id);
        let before = match &self.held {
            Held::Outside(value) => (**value).clone(),
            Held::Inside => {
                let kept = ui.data_mut(|d| match stored_id {
                    Some(key) => d.get_persisted::<DockLayoutValue>(key),
                    None => d.get_temp::<DockLayoutValue>(kept_id),
                });
                match kept {
                    Some(kept) => dock_layout(Some(&DockLayoutInput::from(&kept)), &ids),
                    None => dock_layout(self.default.as_ref(), &ids),
                }
            }
        };
        let (next, action) = self.draw(ui, viewer, &before);
        let changed = next != before;
        match &mut self.held {
            Held::Outside(value) => {
                if changed {
                    **value = next.clone();
                }
            }
            Held::Inside => ui.data_mut(|d| match stored_id {
                Some(key) => d.insert_persisted(key, next.clone()),
                None => {
                    d.insert_temp(kept_id, next.clone());
                }
            }),
        }
        // a layout remembered under a name follows a change made in another window of the app, as
        // the web's follows another tab: each window drawing it reads it again when it is next
        // drawn, and a change asks every other window that draws it to draw again
        if matches!(self.held, Held::Inside)
            && let Some(key) = stored_id
        {
            let here = ui.ctx().viewport_id();
            let windows = ui.data_mut(|d| {
                let windows = d.get_temp_mut_or_default::<Vec<egui::ViewportId>>(key.with("windows"));
                if !windows.contains(&here) {
                    windows.push(here);
                }
                windows.clone()
            });
            if changed {
                for window in windows.into_iter().filter(|w| *w != here) {
                    ui.ctx().request_repaint_of(window);
                }
            }
        }
        DockLayoutResponse {
            value_change: changed.then_some(next),
            action,
        }
    }

    fn draw(
        &self,
        ui: &mut Ui,
        viewer: &mut impl DockViewer,
        before: &DockLayoutValue,
    ) -> (DockLayoutValue, Option<(String, String)>) {
        let t = tokens(ui.ctx());
        let rect = ui.available_rect_before_wrap();
        ui.allocate_rect(rect, Sense::hover());
        ui.painter()
            .rect_filled(rect, CornerRadius::ZERO, t.color("background"));
        let full = self.bottom_span == DockBottomSpan::Full;
        let mut actions: Vec<DockAction> = Vec::new();
        let mut pressed: Option<(String, String)> = None;
        let phone = sokkel_egui::is_phone(ui.ctx());
        let overlay_key = self.id.with("overlay");
        let carry_key = self.id.with("carry");
        let refocus_key = self.id.with("refocus");
        let mut carry: Option<Carry> = ui.data(|d| d.get_temp::<Option<Carry>>(carry_key)).flatten();
        let refocus: Option<String> = ui.data(|d| d.get_temp::<Option<String>>(refocus_key)).flatten();
        let carrying_keys = carry.as_ref().is_some_and(|c| c.by == By::Keys);
        // a tab egui_dock carried lands where the part says, never where egui_dock moved it
        let carried_by_tab = carry.as_ref().is_some_and(|c| c.by == By::Tab);
        let carried_by_strip = carry.as_ref().is_some_and(|c| c.by == By::Strip);
        let pressed_now = press(ui, self.id.with("press"));
        let dragging = carry.is_some();
        let mut overlay = if phone {
            ui.data(|d| d.get_temp::<Option<DockSide>>(overlay_key)).flatten()
        } else {
            None
        };
        let menu_open = egui::Popup::is_any_open(ui.ctx());
        if !menu_open && !carrying_keys && ui.input(|i| i.key_pressed(Key::Escape)) {
            if overlay.is_some() {
                overlay = None;
            } else if before.maximized.is_some() {
                actions.push(DockAction::Maximize { side: None });
            }
        }
        let look = |side: DockSide| {
            let pane = before.pane(side);
            match before.maximized {
                Some(max) if max == side => Look::Open,
                Some(_) => Look::Hidden,
                None if pane.panels.is_empty() && dragging => Look::Edge,
                None if pane.panels.is_empty() => Look::Hidden,
                None if pane.folded || (phone && side != DockSide::Bottom) => Look::Strip,
                None => Look::Open,
            }
        };
        let thick = strip_thickness(&t);
        let thickness = |side: DockSide| match look(side) {
            Look::Strip => Some(thick),
            Look::Edge => Some(DROP_EDGE),
            _ => None,
        };
        // the strips and drop edges outside the docked area: the side ones, then the bottom one
        // under the documents, or with the bottom pane across the workspace the bottom one, then
        // the side ones beside the documents
        let mut area = rect;
        let mut edges: Vec<(DockSide, Rect)> = Vec::new();
        let mut inner: Vec<(DockSide, f32)> = Vec::new();
        if full {
            if let Some(size) = thickness(DockSide::Bottom) {
                edges.push((
                    DockSide::Bottom,
                    Rect::from_min_max(pos2(area.left(), area.bottom() - size), area.max),
                ));
                area.max.y -= size;
            }
            for side in [DockSide::Left, DockSide::Right] {
                if let Some(size) = thickness(side) {
                    inner.push((side, size));
                }
            }
        } else {
            if let Some(size) = thickness(DockSide::Left) {
                edges.push((
                    DockSide::Left,
                    Rect::from_min_max(area.min, pos2(area.left() + size, area.bottom())),
                ));
                area.min.x += size;
            }
            if let Some(size) = thickness(DockSide::Right) {
                edges.push((
                    DockSide::Right,
                    Rect::from_min_max(pos2(area.right() - size, area.top()), area.max),
                ));
                area.max.x -= size;
            }
            if let Some(size) = thickness(DockSide::Bottom) {
                inner.push((DockSide::Bottom, size));
            }
        }
        let (width, height) = (area.width().max(1.0), area.height().max(1.0));
        // each pane held so the documents keep at least 160
        let most = |side: DockSide| match side {
            DockSide::Bottom => height - 160.0,
            _ => width / 2.0 - 80.0,
        };
        let held = |side: DockSide| before.pane(side).size.min(most(side)).max(dock_pane_min(side));
        let tabs_of = |side: DockSide| -> (Vec<Tab>, usize) {
            let pane = before.pane(side);
            let tabs = pane.panels.iter().map(|id| Tab::Panel(id.clone())).collect();
            let active = pane
                .active
                .as_ref()
                .and_then(|a| pane.panels.iter().position(|id| id == a))
                .unwrap_or(0);
            (tabs, active)
        };
        let mut state;
        if let Some(max) = before.maximized {
            let (tabs, active) = tabs_of(max);
            state = DockState::new(tabs);
            if let Node::Leaf(leaf) = &mut state.main_surface_mut()[NodeIndex::root()] {
                leaf.active = egui_dock::TabIndex(active);
            }
        } else {
            state = DockState::new(vec![Tab::Documents]);
            let tree = state.main_surface_mut();
            if let Node::Leaf(leaf) = &mut tree[NodeIndex::root()] {
                leaf.tab_bar_hidden = true;
            }
            let fraction = |share: f32| share.clamp(0.02, 0.98);
            let set_active = |tree: &mut egui_dock::Tree<Tab>, index: NodeIndex, active: usize| {
                if let Node::Leaf(leaf) = &mut tree[index] {
                    leaf.active = egui_dock::TabIndex(active);
                }
            };
            let left = (look(DockSide::Left) == Look::Open).then(|| held(DockSide::Left));
            let right = (look(DockSide::Right) == Look::Open).then(|| held(DockSide::Right));
            let bottom = (look(DockSide::Bottom) == Look::Open).then(|| held(DockSide::Bottom));
            // each split wraps what stands so far: the last one made is the outermost
            let split_bottom = |tree: &mut egui_dock::Tree<Tab>| {
                if let Some(size) = bottom {
                    let (tabs, active) = tabs_of(DockSide::Bottom);
                    let [_, new] = tree.split_below(NodeIndex::root(), fraction((height - size) / height), tabs);
                    set_active(tree, new, active);
                }
            };
            if !full {
                split_bottom(tree);
            }
            if let Some(size) = right {
                let (tabs, active) = tabs_of(DockSide::Right);
                let middle = width - left.unwrap_or(0.0);
                let [_, new] = tree.split_right(NodeIndex::root(), fraction((middle - size) / middle), tabs);
                set_active(tree, new, active);
            }
            if let Some(size) = left {
                let (tabs, active) = tabs_of(DockSide::Left);
                // the new node stands first, so the split's share is its own
                let [_, new] = tree.split_left(NodeIndex::root(), fraction(size / width), tabs);
                set_active(tree, new, active);
            }
            if full {
                split_bottom(tree);
            }
        }
        let mut style = dock_style(ui, &t);
        // room at each strip's end for the add, more and fold buttons and the most actions shown
        let shown_actions = DOCK_SIDES
            .into_iter()
            .filter(|s| look(*s) == Look::Open)
            .filter_map(|s| before.pane(s).active.as_ref())
            .filter_map(|id| self.panels.iter().find(|p| &p.id == id))
            .map(|p| p.actions.len())
            .max()
            .unwrap_or(0);
        let buttons = 3 + shown_actions;
        let end_room = buttons as f32 * t.density("control-xs") + 2.0 * (buttons - 1) as f32 + 4.0;
        style.tab_bar.inner_margin = Margin {
            left: 4,
            right: end_room.min(127.0) as i8,
            top: 0,
            bottom: 0,
        };
        // each docked pane's tabs stand as their icons when their titles do not fit its strip and
        // every panel there has one, as pane-tabs does
        let open_width = |side: DockSide| if look(side) == Look::Open { held(side) } else { 0.0 };
        let icons = DOCK_SIDES.map(|side| {
            if look(side) != Look::Open {
                return false;
            }
            let pane_width = match side {
                _ if before.maximized == Some(side) => width,
                DockSide::Bottom if full => width,
                DockSide::Bottom => width - open_width(DockSide::Left) - open_width(DockSide::Right),
                _ => held(side),
            };
            let room =
                pane_width - f32::from(style.tab_bar.inner_margin.left) - f32::from(style.tab_bar.inner_margin.right);
            let shown: Vec<&DockPanel> = before
                .pane(side)
                .panels
                .iter()
                .filter_map(|id| self.panels.iter().find(|p| &p.id == id))
                .collect();
            if shown.is_empty() || shown.iter().any(|p| p.icon.is_none()) {
                return false;
            }
            let labeled: f32 = shown
                .iter()
                .map(|p| {
                    title(&t, &p.title)
                        .into_galley(
                            ui,
                            Some(egui::TextWrapMode::Extend),
                            f32::INFINITY,
                            egui::TextStyle::Button,
                        )
                        .size()
                        .x
                        + 2.0 * TAB_PAD
                })
                .sum::<f32>()
                + style.tab.spacing * (shown.len() - 1) as f32;
            labeled > room + 0.5
        });
        let mut tabs = Tabs {
            viewer: &mut *viewer,
            icons,
            panels: self.panels,
            value: before,
            tokens: &t,
            actions: Vec::new(),
            inner: &inner,
            inner_rects: Vec::new(),
            tab_rects: Vec::new(),
            dragged: None,
            pick_up: None,
            refocus: refocus.clone(),
            refocused: false,
        };
        let mut docked = ui.new_child(UiBuilder::new().max_rect(area).layout(Layout::top_down(Align::Min)));
        DockArea::new(&mut state)
            .id(self.id.with("dock"))
            .style(style)
            .show_add_buttons(false)
            .show_close_buttons(false)
            .tab_context_menus(false)
            .draggable_tabs(pressed_now.drags())
            .hidable_tab_bars(true)
            .allowed_splits(AllowedSplits::None)
            .show_leaf_collapse_buttons(false)
            .show_leaf_close_all_buttons(false)
            .show_inside(&mut docked, &mut tabs);
        actions.append(&mut tabs.actions);
        edges.extend(tabs.inner_rects.iter().copied());
        let tab_rects = std::mem::take(&mut tabs.tab_rects);
        let tab_dragged = tabs.dragged.take();
        let pick_up = tabs.pick_up.take();
        if tabs.refocused || refocus.as_ref().is_some_and(|p| before.place(p).is_none()) {
            ui.data_mut(|d| d.insert_temp::<Option<String>>(refocus_key, None));
        }
        drop(tabs);

        // read the layout back from what egui_dock holds now
        let tree = state.main_surface();
        let mut leaves: Vec<(Option<DockSide>, &LeafNode<Tab>)> = Vec::new();
        let mut sizes: [Option<f32>; 3] = [None; 3];
        let mut splits: Vec<(DockSide, Rect, bool)> = Vec::new();
        walk(
            tree,
            NodeIndex::root(),
            before.maximized,
            &mut leaves,
            &mut sizes,
            &mut splits,
        );
        if before.maximized.is_some() {
            sizes = [None; 3];
        }

        // each edge between a pane and the documents: named for a screen reader, and back to its
        // side's default on a double click or Enter, to its least on Home and its most on End
        // found where egui_dock drew them this frame, before a drag or a double click moved them
        let lines: Vec<(DockSide, Rect, bool)> = splits
            .iter()
            .map(|(side, room, across)| (*side, edge_line(*side, *room, held(*side)), *across))
            .collect();
        for (id, side) in name_edges(ui, &lines, &self.words.resize) {
            let Some(edge) = ui.ctx().read_response(id) else {
                continue;
            };
            let default = dock_pane_size(side).min(most(side));
            if edge.double_clicked() {
                actions.push(DockAction::Resize { side, size: default });
            } else if edge.has_focus() {
                let key = ui.input_mut(|i| {
                    [Key::Enter, Key::Home, Key::End]
                        .into_iter()
                        .find(|key| i.consume_key(Modifiers::NONE, *key))
                });
                let size = match key {
                    Some(Key::Enter) => Some(default),
                    Some(Key::Home) => Some(dock_pane_min(side)),
                    Some(Key::End) => Some(most(side)),
                    _ => None,
                };
                if let Some(size) = size {
                    actions.push(DockAction::Resize { side, size });
                }
            }
        }

        let docked_sides: Vec<DockSide> = DOCK_SIDES.into_iter().filter(|s| look(*s) == Look::Open).collect();
        let mut next = before.clone();
        let mut read = before.clone();
        for side in &docked_sides {
            let pane = read.pane_mut(*side);
            pane.panels.clear();
            pane.active = None;
        }
        let mut whole = true;
        for (side, leaf) in &leaves {
            let panels: Vec<String> = leaf
                .tabs
                .iter()
                .filter_map(|tab| match tab {
                    Tab::Panel(id) => Some(id.clone()),
                    Tab::Documents => None,
                })
                .collect();
            match side {
                Some(side) if docked_sides.contains(side) => {
                    let pane = read.pane_mut(*side);
                    if let Some(Tab::Panel(id)) = leaf.tabs.get(leaf.active.0) {
                        pane.active = Some(id.clone());
                    }
                    pane.panels.extend(panels);
                }
                // a panel dropped on the documents: it goes back where it was
                _ if !panels.is_empty() => whole = false,
                _ => {}
            }
        }
        if whole && !carried_by_tab && placed(&read) == placed(before) {
            for side in &docked_sides {
                let pane = read.pane(*side).clone();
                let target = next.pane_mut(*side);
                target.active = pane.active.or_else(|| pane.panels.first().cloned());
                target.panels = pane.panels;
            }
        }
        for side in DOCK_SIDES {
            let Some(size) = sizes[side_index(side)] else { continue };
            if docked_sides.contains(&side) && (size - held(side)).abs() > 0.5 {
                next = next.reduce(&DockAction::Resize { side, size });
            }
        }

        // where a carried tab can land: each docked pane's tabs and its end, each strip and each
        // drop edge
        let bar_height = PaneTabsSize::Sm.height();
        let mut places: Vec<Place> = Vec::new();
        for (side, leaf) in &leaves {
            let Some(side) = *side else { continue };
            if !docked_sides.contains(&side) {
                continue;
            }
            let mut last = leaf.rect.left() + 4.0;
            for (at, id) in before.pane(side).panels.iter().enumerate() {
                if let Some((_, rect)) = tab_rects.iter().find(|(p, _)| p == id) {
                    last = last.max(rect.right());
                    places.push(Place {
                        target: Target::Insert { side, at },
                        hit: *rect,
                        aim: *rect,
                        edge: false,
                    });
                }
            }
            let tail = Rect::from_min_max(
                pos2(last, leaf.rect.top()),
                pos2(
                    (leaf.rect.right() - end_room).max(last + 1.0),
                    leaf.rect.top() + bar_height,
                ),
            );
            places.push(Place {
                target: Target::End(side),
                hit: leaf.rect,
                aim: tail,
                edge: false,
            });
        }
        for (side, rect) in &edges {
            places.push(Place {
                target: Target::End(*side),
                hit: *rect,
                aim: *rect,
                edge: true,
            });
        }
        let land = |carry: &Carry, target: Target| match target {
            Target::Insert { side, at } => DockAction::Move {
                panel: carry.panel.clone(),
                to: side,
                at: Some(at),
            },
            Target::End(side) => DockAction::Move {
                panel: carry.panel.clone(),
                to: side,
                at: None,
            },
        };

        // a tab carried by the pointer, from its tab or from a strip's button
        let pointer = ui.input(|i| i.pointer.latest_pos());
        let released = ui.input(|i| i.pointer.any_released());
        let decided = ui.input(|i| i.pointer.is_decidedly_dragging());
        let strip_dragged = ui.ctx().dragged_id().and_then(|dragged| {
            edges
                .iter()
                .filter(|(side, _)| look(*side) == Look::Strip)
                .flat_map(|(side, _)| before.pane(*side).panels.iter())
                .find(|panel| strip_drag_id(self.id, panel) == dragged)
                .cloned()
        });
        // a finger picks a tab or a strip's button up once it has held still on it
        let now = tab_dragged
            .filter(|_| pressed_now.drags())
            .map(|panel| (panel, By::Tab))
            .or_else(|| {
                strip_dragged
                    .filter(|_| (decided && pressed_now.drags()) || pressed_now == Press::Held)
                    .map(|panel| (panel, By::Strip))
            });
        if let Some((panel, by)) = now {
            let target = pointer.and_then(|at| hit(&places, at));
            carry = Some(Carry { panel, by, target });
        } else if let Some(c) = carry.clone().filter(|c| c.by != By::Keys) {
            if released && let Some(target) = pointer.and_then(|at| hit(&places, at)) {
                // let go on its own strip, a strip's panel stays where it was
                let home = places.iter().any(|p| p.edge && p.target == target)
                    && matches!(target, Target::End(side) if before.place(&c.panel).is_some_and(|(s, _)| s == side));
                if !home {
                    actions.push(land(&c, target));
                }
            }
            carry = None;
        }

        // a tab carried from the keyboard: the focus rests on the workspace meanwhile
        let workspace_id = self.id.with("carrying");
        if let Some(panel) = pick_up
            && let Some((side, at)) = before.place(&panel)
        {
            carry = Some(Carry {
                panel,
                by: By::Keys,
                target: Some(Target::Insert { side, at }),
            });
            ui.memory_mut(|m| m.request_focus(workspace_id));
        } else if let Some(c) = carry.as_mut().filter(|c| c.by == By::Keys) {
            let workspace = ui.interact(rect, workspace_id, Sense::focusable_noninteractive());
            workspace.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Group, true, &c.panel));
            ui.memory_mut(|m| {
                m.request_focus(workspace_id);
                m.set_focus_lock_filter(
                    workspace_id,
                    EventFilter {
                        horizontal_arrows: true,
                        vertical_arrows: true,
                        escape: true,
                        ..Default::default()
                    },
                );
            });
            let key = ui.input_mut(|i| {
                [
                    Key::ArrowLeft,
                    Key::ArrowRight,
                    Key::ArrowUp,
                    Key::ArrowDown,
                    Key::Space,
                    Key::Enter,
                    Key::Escape,
                ]
                .into_iter()
                .find(|key| i.consume_key(Modifiers::NONE, *key))
            });
            let toward = match key {
                Some(Key::ArrowLeft) => Some(vec2(-1.0, 0.0)),
                Some(Key::ArrowRight) => Some(vec2(1.0, 0.0)),
                Some(Key::ArrowUp) => Some(vec2(0.0, -1.0)),
                Some(Key::ArrowDown) => Some(vec2(0.0, 1.0)),
                _ => None,
            };
            // a target gone with the layout's change falls back to the tab's own place
            if !c.target.is_some_and(|target| places.iter().any(|p| p.target == target)) {
                c.target = before
                    .place(&c.panel)
                    .map(|(side, at)| Target::Insert { side, at })
                    .filter(|target| places.iter().any(|p| p.target == *target));
            }
            let pressed_away = ui.input(|i| i.pointer.any_pressed());
            if let Some(toward) = toward {
                if let Some(target) = c.target.and_then(|from| step(&places, from, toward)) {
                    c.target = Some(target);
                }
            } else if matches!(key, Some(Key::Space | Key::Enter)) {
                if let Some(target) = c.target {
                    actions.push(land(c, target));
                }
                let panel = c.panel.clone();
                ui.data_mut(|d| d.insert_temp(refocus_key, Some(panel)));
                carry = None;
            } else if key == Some(Key::Escape) || pressed_away {
                let panel = c.panel.clone();
                ui.data_mut(|d| d.insert_temp(refocus_key, Some(panel)));
                carry = None;
            }
        }
        let lit = carry.as_ref().and_then(|c| c.target);

        // each docked pane's end: the shown panel's actions, the add, more and fold buttons
        for (side, leaf) in &leaves {
            let Some(side) = *side else { continue };
            if !docked_sides.contains(&side) {
                continue;
            }
            let bar = Rect::from_min_size(leaf.rect.min, vec2(leaf.rect.width(), bar_height));
            ui.painter()
                .hline(bar.x_range(), bar.bottom() - 0.5, Stroke::new(1.0, t.color("border")));
            let mut end = ui.new_child(
                UiBuilder::new()
                    .max_rect(bar.shrink2(vec2(4.0, 0.0)))
                    .layout(Layout::right_to_left(Align::Center)),
            );
            end.spacing_mut().item_spacing.x = 2.0;
            if let Some(action) = pane_end(&mut end, before, side, self.panels, &self.words, &mut actions) {
                pressed = Some(action);
            }
        }

        // the folded panes' strips and the empty ones' drop edges
        for (side, strip) in &edges {
            let on = lit == Some(Target::End(*side));
            if look(*side) == Look::Edge {
                draw_edge(ui, &t, *strip, *side, &self.words.drop, on);
                continue;
            }
            let Some(action) = draw_strip(ui, &t, self.id, *strip, *side, before, self.panels, &self.words, on) else {
                continue;
            };
            // a strip's button let go after it carried its panel is not a press on it
            if carried_by_strip {
                continue;
            }
            if phone && *side != DockSide::Bottom {
                // on a phone the layout keeps its folds: the strip opens the pane over the documents
                if let DockAction::Open { panel: Some(panel), .. } = &action {
                    actions.push(DockAction::Show { panel: panel.clone() });
                    actions.push(DockAction::Fold {
                        side: *side,
                        folded: before.pane(*side).folded,
                    });
                }
                overlay = Some(*side);
            } else {
                actions.push(action);
            }
        }

        // where a carried tab would land: a line at a tab's start, or a pane taking hover with a
        // ring inside it; the tab carried from the keyboard at half strength in its place
        if let Some(c) = &carry {
            let shown = |target: Target| places.iter().find(|p| p.target == target);
            match lit.and_then(|target| shown(target).map(|p| (target, p))) {
                Some((Target::Insert { .. }, place)) => {
                    let r = place.aim;
                    let line =
                        Rect::from_min_max(pos2(r.left(), r.top() + 4.0), pos2(r.left() + 2.0, r.bottom() - 4.0));
                    ui.painter().rect_filled(line, CornerRadius::ZERO, t.color("primary"));
                }
                Some((Target::End(_), place)) if !place.edge => {
                    ui.painter()
                        .rect_filled(place.hit, CornerRadius::ZERO, t.color("hover"));
                    ui.painter().rect_stroke(
                        place.hit.shrink(1.0),
                        CornerRadius::ZERO,
                        Stroke::new(2.0, t.color("ring")),
                        StrokeKind::Middle,
                    );
                }
                _ => {}
            }
            if c.by == By::Keys
                && let Some((_, rect)) = tab_rects.iter().find(|(p, _)| *p == c.panel)
            {
                ui.painter()
                    .rect_filled(*rect, CornerRadius::ZERO, t.color("sidebar").gamma_multiply(0.5));
            }
            if c.by == By::Strip
                && let Some(at) = pointer
            {
                let name = self
                    .panels
                    .iter()
                    .find(|p| p.id == c.panel)
                    .map_or(c.panel.as_str(), |p| p.title.as_str());
                carried_card(ui, &t, self.id, at, name);
            }
        }
        ui.data_mut(|d| d.insert_temp(carry_key, carry));

        // on a phone, a side pane opened from its strip stands over the documents
        if let Some(side) = overlay.filter(|s| *s != DockSide::Bottom && !before.pane(*s).panels.is_empty())
            && let Some((_, strip)) = edges.iter().find(|(s, _)| *s == side).copied()
        {
            let shown_panel = actions
                .iter()
                .rev()
                .find_map(|a| match a {
                    DockAction::Show { panel } if before.place(panel).is_some_and(|(s, _)| s == side) => {
                        Some(panel.clone())
                    }
                    _ => None,
                })
                .or_else(|| before.pane(side).active.clone())
                .unwrap_or_default();
            let size = before.pane(side).size.min(rect.width() - 48.0);
            let left = match side {
                DockSide::Left => strip.right(),
                _ => strip.left() - size,
            };
            let place = Rect::from_min_size(pos2(left, strip.top()), vec2(size, strip.height()));
            let tabs: Vec<PaneTab> = before
                .pane(side)
                .panels
                .iter()
                .filter_map(|id| self.panels.iter().find(|p| &p.id == id))
                .map(|p| {
                    let tab = PaneTab::new(&p.id, &p.title).actions(p.actions.clone());
                    match p.icon {
                        Some(icon) => tab.icon(icon),
                        None => tab,
                    }
                })
                .collect();
            let mut shown = shown_panel;
            let mut fold = false;
            let words = &self.words;
            egui::Area::new(self.id.with(("overlay", side)))
                .order(egui::Order::Foreground)
                .fixed_pos(place.min)
                .show(ui.ctx(), |ui| {
                    ui.set_min_size(place.size());
                    ui.set_max_size(place.size());
                    ui.painter()
                        .add(t.shadow("elevation-pop").as_shape(place, CornerRadius::ZERO));
                    ui.painter().rect_filled(place, CornerRadius::ZERO, t.color("sidebar"));
                    let response = PaneTabs::new(self.id.with(("overlay-tabs", side)), &tabs, &mut shown)
                        .side(side)
                        .size(PaneTabsSize::Sm)
                        .label(words.name(side))
                        .words(PaneTabsWords {
                            add: words.reopen.clone(),
                            ..words.tabs.clone()
                        })
                        .show_with(
                            ui,
                            |ui| {
                                let button = IconButton::new(fold_icon(side), &words.fold)
                                    .xs()
                                    .tip(RectAlign::BOTTOM);
                                fold = ui.add(button).clicked();
                            },
                            |id, ui| viewer.panel(id, ui),
                        );
                    if let Some(action) = response.action {
                        pressed = Some((shown.clone(), action));
                    }
                    if let Some(panel) = response.value_change {
                        actions.push(DockAction::Show { panel });
                        actions.push(DockAction::Fold {
                            side,
                            folded: before.pane(side).folded,
                        });
                    }
                });
            let outside = ui.input(|i| {
                i.pointer.any_pressed()
                    && i.pointer
                        .interact_pos()
                        .is_some_and(|p| !place.contains(p) && !edges.iter().any(|(_, r)| r.contains(p)))
            });
            if fold || outside {
                overlay = None;
            }
        }
        ui.data_mut(|d| d.insert_temp(overlay_key, overlay));

        for action in &actions {
            next = next.reduce(action);
        }
        (next, pressed)
    }
}

/// Every panel the layout places in a pane, once each.
fn placed(value: &DockLayoutValue) -> Vec<String> {
    let mut all: Vec<String> = DOCK_SIDES
        .iter()
        .flat_map(|s| value.pane(*s).panels.iter().cloned())
        .collect();
    all.sort();
    all
}

fn side_index(side: DockSide) -> usize {
    match side {
        DockSide::Left => 0,
        DockSide::Right => 1,
        DockSide::Bottom => 2,
    }
}

fn fold_icon(side: DockSide) -> Icon {
    match side {
        DockSide::Left => Icon::PanelLeftClose,
        DockSide::Right => Icon::PanelRightClose,
        DockSide::Bottom => Icon::PanelBottomClose,
    }
}

fn open_icon(side: DockSide) -> Icon {
    match side {
        DockSide::Left => Icon::PanelLeftOpen,
        DockSide::Right => Icon::PanelRightOpen,
        DockSide::Bottom => Icon::PanelBottomOpen,
    }
}

/// Whether the subtree at `index` holds the documents.
fn holds_documents(tree: &egui_dock::Tree<Tab>, index: NodeIndex) -> bool {
    if index.0 >= tree.len() {
        return false;
    }
    match &tree[index] {
        Node::Leaf(leaf) => leaf.tabs.contains(&Tab::Documents),
        Node::Horizontal(_) | Node::Vertical(_) => {
            holds_documents(tree, NodeIndex(2 * index.0 + 1)) || holds_documents(tree, NodeIndex(2 * index.0 + 2))
        }
        Node::Empty => false,
    }
}

/// Each leaf under `index` with the side it stands on (none for the documents), each pane's size
/// as its split now gives it (a side pane's width, the bottom pane's height), and each split
/// between a pane and the documents with its side, its room and whether it stands across.
fn walk<'t>(
    tree: &'t egui_dock::Tree<Tab>,
    index: NodeIndex,
    side: Option<DockSide>,
    leaves: &mut Vec<(Option<DockSide>, &'t LeafNode<Tab>)>,
    sizes: &mut [Option<f32>; 3],
    splits: &mut Vec<(DockSide, Rect, bool)>,
) {
    if index.0 >= tree.len() {
        return;
    }
    let (first, second) = (NodeIndex(2 * index.0 + 1), NodeIndex(2 * index.0 + 2));
    match &tree[index] {
        Node::Leaf(leaf) => leaves.push((side, leaf)),
        Node::Horizontal(split) | Node::Vertical(split) if side.is_some() => {
            let _ = split;
            walk(tree, first, side, leaves, sizes, splits);
            walk(tree, second, side, leaves, sizes, splits);
        }
        Node::Horizontal(split) => {
            if holds_documents(tree, first) {
                sizes[side_index(DockSide::Right)] = Some((1.0 - split.fraction) * split.rect.width());
                splits.push((DockSide::Right, split.rect, true));
                walk(tree, first, None, leaves, sizes, splits);
                walk(tree, second, Some(DockSide::Right), leaves, sizes, splits);
            } else {
                sizes[side_index(DockSide::Left)] = Some(split.fraction * split.rect.width());
                splits.push((DockSide::Left, split.rect, true));
                walk(tree, first, Some(DockSide::Left), leaves, sizes, splits);
                walk(tree, second, None, leaves, sizes, splits);
            }
        }
        Node::Vertical(split) => {
            sizes[side_index(DockSide::Bottom)] = Some((1.0 - split.fraction) * split.rect.height());
            splits.push((DockSide::Bottom, split.rect, false));
            walk(tree, first, None, leaves, sizes, splits);
            walk(tree, second, Some(DockSide::Bottom), leaves, sizes, splits);
        }
        Node::Empty => {}
    }
}

/// Where the edge of a pane `size` big stands in its split's room: a line across it.
fn edge_line(side: DockSide, room: Rect, size: f32) -> Rect {
    match side {
        DockSide::Left => Rect::from_x_y_ranges(room.left() + size..=room.left() + size, room.y_range()),
        DockSide::Right => Rect::from_x_y_ranges(room.right() - size..=room.right() - size, room.y_range()),
        DockSide::Bottom => Rect::from_x_y_ranges(room.x_range(), room.bottom() - size..=room.bottom() - size),
    }
}

/// egui_dock's look from the tokens: each pane's tabs as a pane-tabs strip at `sm` on the sidebar,
/// the edges between the panes and the documents a rule in the border ink.
fn dock_style(ui: &Ui, t: &Tokens) -> Style {
    let mut style = Style::from_egui(ui.style());
    let sidebar = t.color("sidebar");
    let plain = |ink: Color32| TabInteractionStyle {
        outline_color: Color32::TRANSPARENT,
        corner_radius: CornerRadius::ZERO,
        bg_fill: sidebar,
        text_color: ink,
    };
    let focused = |ink: Color32| TabInteractionStyle {
        outline_color: t.color("ring"),
        ..plain(ink)
    };
    style.dock_area_padding = None;
    style.main_surface_border_stroke = Stroke::NONE;
    style.main_surface_border_rounding = CornerRadius::ZERO;
    style.separator.width = 1.0;
    style.separator.extra_interact_width = 4.0;
    style.separator.extra = 0.0;
    style.separator.arrow_key_step_distance = 16.0;
    style.separator.color_idle = t.color("border");
    style.separator.color_hovered = t.color("ring");
    style.separator.color_dragged = t.color("ring");
    style.tab_bar.bg_fill = sidebar;
    style.tab_bar.height = PaneTabsSize::Sm.height();
    style.tab_bar.show_scroll_bar_on_overflow = false;
    style.tab_bar.corner_radius = CornerRadius::ZERO;
    style.tab_bar.hline_color = t.color("border");
    style.tab_bar.fill_tab_bar = false;
    style.tab.active = plain(t.color("foreground"));
    style.tab.focused = plain(t.color("foreground"));
    style.tab.inactive = plain(t.color("muted-foreground"));
    style.tab.hovered = plain(t.color("foreground"));
    style.tab.active_with_kb_focus = focused(t.color("foreground"));
    style.tab.focused_with_kb_focus = focused(t.color("foreground"));
    style.tab.inactive_with_kb_focus = focused(t.color("muted-foreground"));
    style.tab.hline_below_active_tab_name = true;
    style.tab.spacing = 2.0;
    style.tab.minimum_width = None;
    style.tab.tab_body.inner_margin = Margin::ZERO;
    style.tab.tab_body.stroke = Stroke::NONE;
    style.tab.tab_body.corner_radius = CornerRadius::ZERO;
    style.tab.tab_body.bg_fill = sidebar;
    style.tab.tab_body.hidden_tab_bar_drag_height = Some(0.0);
    style.buttons.show_tab_bar_size = 0.0;
    style.buttons.show_tab_bar_hover_expand = 0.0;
    style.buttons.show_tab_bar_color = Color32::TRANSPARENT;
    style.buttons.show_tab_bar_active_color = Color32::TRANSPARENT;
    // egui_dock draws no place of its own: it would take the documents for one, which are not a
    // place a tab lands; the part draws where a dragged tab lands, as it does for the keyboard
    style.overlay.overlay_type = OverlayType::HighlightedAreas;
    style.overlay.selection_color = Color32::TRANSPARENT;
    style.overlay.selection_stroke_width = 0.0;
    style.overlay.hovered_leaf_highlight.color = Color32::TRANSPARENT;
    style.overlay.hovered_leaf_highlight.stroke = Stroke::NONE;
    style
}

/// A pane tab's title as pane-tabs writes it at `sm`: in `text.2xs` at the medium weight,
/// uppercase and tracked wide.
fn title(t: &Tokens, text: &str) -> WidgetText {
    let spec = t.text("2xs");
    egui::RichText::new(text.to_uppercase())
        .size(spec.size)
        .line_height(Some(spec.line_height))
        .extra_letter_spacing(0.025 * spec.size)
        .variation("wght", t.weight(Weight::Medium))
        .into()
}

/// A tab's padding at each side, as egui_dock lays a title out and pane-tabs pads one at `sm`.
const TAB_PAD: f32 = 8.0;

/// A tab standing as its icon: the icon and its padding, as pane-tabs draws one.
const ICON_TAB: f32 = 16.0 + 2.0 * TAB_PAD;

impl<V: DockViewer> Tabs<'_, V> {
    /// Whether the panel's tab stands as its icon.
    fn as_icon(&self, id: &str) -> Option<Icon> {
        let (side, _) = self.value.place(id)?;
        if !self.icons[side_index(side)] {
            return None;
        }
        self.panels.iter().find(|p| p.id == id)?.icon
    }
}

/// What egui_dock asks of a dock layout's tabs.
struct Tabs<'v, V: DockViewer> {
    viewer: &'v mut V,
    /// Whether each pane's tabs stand as their icons, by side.
    icons: [bool; 3],
    panels: &'v [DockPanel],
    value: &'v DockLayoutValue,
    tokens: &'v Tokens,
    actions: Vec<DockAction>,
    /// The strips and drop edges that stand inside the documents' room, by side and thickness.
    inner: &'v [(DockSide, f32)],
    /// Where those were drawn.
    inner_rects: Vec<(DockSide, Rect)>,
    /// Each panel's tab this frame.
    tab_rects: Vec<(String, Rect)>,
    /// The panel whose tab the pointer drags.
    dragged: Option<String>,
    /// The shown panel whose tab Space or Enter picked up.
    pick_up: Option<String>,
    /// The panel whose tab takes the focus back after a carry.
    refocus: Option<String>,
    refocused: bool,
}

impl<V: DockViewer> TabViewer for Tabs<'_, V> {
    type Tab = Tab;

    fn id(&mut self, tab: &mut Tab) -> Id {
        Id::unique(("sokkel-dock-tab", &*tab))
    }

    fn title(&mut self, tab: &mut Tab) -> WidgetText {
        match tab {
            Tab::Documents => WidgetText::default(),
            // a tab standing as its icon has no words: its icon is drawn over it
            Tab::Panel(id) if self.as_icon(id).is_some() => WidgetText::default(),
            Tab::Panel(id) => {
                let name = self
                    .panels
                    .iter()
                    .find(|p| &p.id == id)
                    .map_or(id.as_str(), |p| p.title.as_str());
                title(self.tokens, name)
            }
        }
    }

    fn ui(&mut self, ui: &mut Ui, tab: &mut Tab) {
        match tab {
            Tab::Documents => {
                let room = ui.available_rect_before_wrap();
                // the strips and drop edges beside or under the documents: the bottom one first,
                // under the documents alone, or the side ones beside them
                let mut documents = room;
                for (side, size) in self.inner {
                    let edge = match side {
                        DockSide::Bottom => {
                            let edge =
                                Rect::from_min_max(pos2(documents.left(), documents.bottom() - size), documents.max);
                            documents.max.y = edge.top();
                            edge
                        }
                        DockSide::Left => {
                            let edge =
                                Rect::from_min_max(documents.min, pos2(documents.left() + size, documents.bottom()));
                            documents.min.x = edge.right();
                            edge
                        }
                        DockSide::Right => {
                            let edge =
                                Rect::from_min_max(pos2(documents.right() - size, documents.top()), documents.max);
                            documents.max.x = edge.left();
                            edge
                        }
                    };
                    self.inner_rects.push((*side, edge));
                }
                ui.painter()
                    .rect_filled(documents, CornerRadius::ZERO, self.tokens.color("background"));
                let mut inner = ui.new_child(
                    UiBuilder::new()
                        .max_rect(documents)
                        .layout(Layout::top_down(Align::Min)),
                );
                inner.set_clip_rect(documents.intersect(ui.clip_rect()));
                self.viewer.documents(&mut inner);
                ui.allocate_rect(room, Sense::hover());
            }
            Tab::Panel(id) => {
                ui.spacing_mut().item_spacing = egui::vec2(8.0, 0.0);
                self.viewer.panel(id, ui);
            }
        }
    }

    fn on_tab_button(&mut self, tab: &mut Tab, response: &egui::Response) {
        let Tab::Panel(id) = tab else { return };
        let Some((side, _)) = self.value.place(id) else { return };
        // named for a screen reader in the title's own case, as the web's tab says it under its
        // `uppercase` style; egui_dock names it by the capitals drawn
        if let Some(panel) = self.panels.iter().find(|p| &p.id == id) {
            let name = panel.title.clone();
            response
                .ctx
                .accesskit_node_builder(response.id, |node| node.set_label(name));
        }
        self.tab_rects.push((id.clone(), response.rect));
        // while egui_dock carries a tab, the response it gives stands beside the dragged one
        let carried = response
            .ctx
            .dragged_id()
            .is_some_and(|dragged| dragged == response.id || dragged.with("dragged") == response.id);
        if carried && response.ctx.input(|i| i.pointer.is_decidedly_dragging()) {
            self.dragged = Some(id.clone());
        }
        if self.refocus.as_deref() == Some(id.as_str()) {
            response.request_focus();
            self.refocused = true;
        }
        // Space or Enter on the shown tab picks it up to move it; on another, egui's press shows it
        let shown = self.value.pane(side).active.as_deref() == Some(id.as_str());
        if shown
            && response.has_focus()
            && !self.refocused
            && response
                .ctx
                .input_mut(|i| i.consume_key(Modifiers::NONE, Key::Space) || i.consume_key(Modifiers::NONE, Key::Enter))
        {
            self.pick_up = Some(id.clone());
        }
        if response.double_clicked() {
            let side = if self.value.maximized == Some(side) {
                None
            } else {
                Some(side)
            };
            self.actions.push(DockAction::Maximize { side });
        }
        // a tab standing as its icon: the icon, 16, in the tab's ink, its title in a tooltip
        if let Some(icon) = self.as_icon(id) {
            let shown = self.value.pane(side).active.as_deref() == Some(id.as_str());
            let ink = if shown || response.hovered() {
                "foreground"
            } else {
                "muted-foreground"
            };
            let painter = response
                .ctx
                .layer_painter(response.layer_id)
                .with_clip_rect(response.interact_rect);
            icons::paint(&painter, response.rect.center(), icon, 16.0, self.tokens.color(ink));
            if let Some(panel) = self.panels.iter().find(|p| &p.id == id) {
                let opens = if side == DockSide::Bottom {
                    RectAlign::TOP
                } else {
                    RectAlign::BOTTOM
                };
                let _ = tooltip_aside(response.clone(), &panel.title, opens);
            }
        }
        // the shown tab's line in the primary ink, 2 tall and 6 in from each side
        if self.value.pane(side).active.as_deref() == Some(id.as_str()) {
            let rect = response.rect;
            let line = Rect::from_min_max(
                pos2(rect.left() + 6.0, rect.bottom() - 2.0),
                pos2(rect.right() - 6.0, rect.bottom()),
            );
            let painter = response
                .ctx
                .layer_painter(response.layer_id)
                .with_clip_rect(response.interact_rect);
            painter.rect_filled(line, CornerRadius::ZERO, self.tokens.color("primary"));
        }
    }

    fn tab_style_override(&self, tab: &Tab, global: &egui_dock::TabStyle) -> Option<egui_dock::TabStyle> {
        let Tab::Panel(id) = tab else { return None };
        self.as_icon(id)?;
        Some(egui_dock::TabStyle {
            minimum_width: Some(ICON_TAB),
            ..global.clone()
        })
    }

    fn is_closeable(&self, _tab: &Tab) -> bool {
        false
    }

    fn allowed_in_windows(&self, _tab: &mut Tab) -> bool {
        false
    }

    fn scroll_bars(&self, tab: &Tab) -> [bool; 2] {
        match tab {
            Tab::Documents => [false, false],
            Tab::Panel(_) => [false, true],
        }
    }
}

/// A docked pane's end: the shown panel's actions, the add button with the closed panels, the more
/// button with the pane menu, and the fold button (restore, pressed, while the pane is maximized).
/// Gives the action pressed, by the panel's id and its own.
fn pane_end(
    ui: &mut Ui,
    value: &DockLayoutValue,
    side: DockSide,
    panels: &[DockPanel],
    words: &DockLayoutWords,
    actions: &mut Vec<DockAction>,
) -> Option<(String, String)> {
    let fill = value.maximized == Some(side);
    let opens = if side == DockSide::Bottom {
        RectAlign::TOP
    } else {
        RectAlign::BOTTOM
    };
    let title_of = |id: &str| {
        panels
            .iter()
            .find(|p| p.id == id)
            .map_or_else(|| id.to_owned(), |p| p.title.clone())
    };
    if fill {
        let restore = IconButton::new(Icon::Minimize2, &words.restore)
            .xs()
            .pressed(true)
            .tip(opens);
        if ui.add(restore).clicked() {
            actions.push(DockAction::Maximize { side: None });
        }
    } else if ui
        .add(IconButton::new(fold_icon(side), &words.fold).xs().tip(opens))
        .clicked()
    {
        actions.push(DockAction::Fold { side, folded: true });
    }
    // the pane menu
    let pane = value.pane(side);
    let mut items: Vec<MenuItem> = Vec::new();
    let mut does: Vec<Option<DockAction>> = Vec::new();
    if fill {
        items.push(MenuItem::action(&words.restore).icon(Icon::Minimize2));
        does.push(Some(DockAction::Maximize { side: None }));
    } else {
        items.push(MenuItem::action(&words.fold).icon(fold_icon(side)));
        does.push(Some(DockAction::Fold { side, folded: true }));
        items.push(MenuItem::action(&words.maximize).icon(Icon::Maximize2));
        does.push(Some(DockAction::Maximize { side: Some(side) }));
    }
    if let Some(active) = &pane.active {
        let name = title_of(active);
        items.push(MenuItem::Separator);
        does.push(None);
        for other in DOCK_SIDES.into_iter().filter(|s| *s != side) {
            items.push(MenuItem::action(words.move_to(other, &name)));
            does.push(Some(DockAction::Move {
                panel: active.clone(),
                to: other,
                at: None,
            }));
        }
        items.push(MenuItem::Separator);
        does.push(None);
        items.push(MenuItem::action(words.close.replace("{panel}", &name)));
        does.push(Some(DockAction::Close { panel: active.clone() }));
    }
    let up = side == DockSide::Bottom;
    let to_end = side != DockSide::Left;
    let more = ui.add(IconButton::new(Icon::Ellipsis, &words.tabs.menu).xs().tip(opens));
    if let Some(index) = DropdownMenu::new(&items).width(176.0).end(to_end).up(up).show(&more)
        && let Some(Some(action)) = does.get(index)
    {
        actions.push(action.clone());
    }
    // the add button: the closed panels, brought back into this pane
    let reopen: Vec<MenuItem> = if value.closed.is_empty() {
        vec![MenuItem::action(&words.none_closed).disabled(true)]
    } else {
        value.closed.iter().map(|id| MenuItem::action(title_of(id))).collect()
    };
    let add = ui.add(IconButton::new(Icon::Plus, &words.reopen).xs().tip(opens));
    if let Some(index) = DropdownMenu::new(&reopen).width(176.0).end(to_end).up(up).show(&add)
        && let Some(panel) = value.closed.get(index)
    {
        actions.push(DockAction::Reopen {
            panel: panel.clone(),
            to: side,
            at: None,
        });
    }
    // the shown panel's own actions, before the add button
    let shown = pane
        .active
        .as_ref()
        .and_then(|id| panels.iter().find(|p| &p.id == id))?;
    let mut pressed = None;
    for action in shown.actions.iter().rev() {
        let button = IconButton::new(action.icon, &action.label)
            .xs()
            .tip(opens)
            .enabled(!action.disabled);
        if ui.add(button).clicked() {
            pressed = Some((shown.id.clone(), action.id.clone()));
        }
    }
    pressed
}

/// The id a strip's button drags by, for its panel.
fn strip_drag_id(dock: Id, panel: &str) -> Id {
    dock.with(("strip-drag", panel))
}

/// A strip's or a drop edge's ground: the sidebar with the pane's rule toward the documents, and
/// while a carried tab is over it the hover ground with a 2 wide ring inside it.
fn edge_ground(ui: &Ui, t: &Tokens, rect: Rect, side: DockSide, lit: bool) {
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::ZERO, t.color("sidebar"));
    let rule = Stroke::new(1.0, t.color("border"));
    match side {
        DockSide::Left => painter.vline(rect.right() - 0.5, rect.y_range(), rule),
        DockSide::Right => painter.vline(rect.left() + 0.5, rect.y_range(), rule),
        DockSide::Bottom => painter.hline(rect.x_range(), rect.top() + 0.5, rule),
    };
    if lit {
        painter.rect_filled(rect, CornerRadius::ZERO, t.color("hover"));
        painter.rect_stroke(
            rect.shrink(1.0),
            CornerRadius::ZERO,
            Stroke::new(2.0, t.color("ring")),
            StrokeKind::Middle,
        );
    }
}

/// An empty pane's edge while a tab is dragged: the drop word in the muted ink, on its side in a
/// side edge.
fn draw_edge(ui: &Ui, t: &Tokens, rect: Rect, side: DockSide, word: &str, lit: bool) {
    edge_ground(ui, t, rect, side, lit);
    let galley = WidgetText::from(TextRole::Help.rich(t, word)).into_galley(
        ui,
        Some(egui::TextWrapMode::Extend),
        f32::INFINITY,
        egui::TextStyle::Body,
    );
    let (w, h) = (galley.size().x, galley.size().y);
    let c = rect.center();
    let (pos, angle) = match side {
        DockSide::Bottom => (pos2(c.x - w / 2.0, c.y - h / 2.0), 0.0),
        DockSide::Left => (pos2(c.x - h / 2.0, c.y + w / 2.0), -std::f32::consts::FRAC_PI_2),
        DockSide::Right => (pos2(c.x + h / 2.0, c.y - w / 2.0), std::f32::consts::FRAC_PI_2),
    };
    ui.painter()
        .add(egui::epaint::TextShape::new(pos, galley, t.color("muted-foreground")).with_angle(angle));
}

/// A copy of a carried panel's title on a card, following the pointer.
fn carried_card(ui: &Ui, t: &Tokens, dock: Id, at: Pos2, name: &str) {
    let painter = ui
        .ctx()
        .layer_painter(LayerId::new(Order::Tooltip, dock.with("carried")));
    let galley = title(t, name).into_galley(
        ui,
        Some(egui::TextWrapMode::Extend),
        f32::INFINITY,
        egui::TextStyle::Body,
    );
    let card = Rect::from_min_size(at + vec2(12.0, 12.0), galley.size() + vec2(16.0, 8.0));
    let corner = t.radius("sm");
    painter.add(t.shadow("elevation-pop").as_shape(card, corner));
    painter.rect(
        card,
        corner,
        t.color("popover"),
        Stroke::new(1.0, t.color("border")),
        StrokeKind::Inside,
    );
    painter.galley(card.min + vec2(8.0, 4.0), galley, t.color("popover-foreground"));
}

/// A folded pane's strip at its edge: its open button, then a button for each panel, its icon with
/// its title in a tooltip toward the documents, or its title in small capitals on its side. A press
/// opens the pane, at the panel pressed; a button drags as its panel's tab does.
#[allow(clippy::too_many_arguments)]
fn draw_strip(
    ui: &mut Ui,
    t: &Tokens,
    dock: Id,
    strip: Rect,
    side: DockSide,
    value: &DockLayoutValue,
    panels: &[DockPanel],
    words: &DockLayoutWords,
    lit: bool,
) -> Option<DockAction> {
    edge_ground(ui, t, strip, side, lit);
    let across = side == DockSide::Bottom;
    let toward = match side {
        DockSide::Left => RectAlign::RIGHT,
        DockSide::Right => RectAlign::LEFT,
        DockSide::Bottom => RectAlign::TOP,
    };
    let mut bar = ui.new_child(UiBuilder::new().max_rect(strip.shrink(4.0)).layout(if across {
        Layout::left_to_right(Align::Center)
    } else {
        Layout::top_down(Align::Center)
    }));
    bar.spacing_mut().item_spacing = vec2(2.0, 2.0);
    let named = bar.interact(strip, Id::unique(("sokkel-dock-strip", side)), Sense::hover());
    named.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Toolbar, true, words.name(side)));
    let mut action = None;
    let open = IconButton::new(open_icon(side), words.open(side)).xs().tip(toward);
    if bar.add(open).clicked() {
        action = Some(DockAction::Open { side, panel: None });
    }
    for id in &value.pane(side).panels {
        let Some(panel) = panels.iter().find(|p| &p.id == id) else {
            continue;
        };
        let button = match panel.icon {
            Some(icon) => bar.add(IconButton::new(icon, &panel.title).xs().tip(toward)),
            None => standing_title(&mut bar, t, &panel.title, side),
        };
        // the drag rides over the button, which keeps its press
        let drag = bar.interact(button.rect, strip_drag_id(dock, &panel.id), Sense::drag());
        if drag.dragged() {
            drag.ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
        }
        if button.clicked() {
            action = Some(DockAction::Open {
                side,
                panel: Some(panel.id.clone()),
            });
        }
    }
    action
}

/// A strip's button for a panel without an icon: its title in small capitals, on its side in a
/// side strip (read upward on the left, downward on the right), across in the bottom one.
fn standing_title(ui: &mut Ui, t: &Tokens, text: &str, side: DockSide) -> egui::Response {
    let galley = title(t, text).into_galley(
        ui,
        Some(egui::TextWrapMode::Extend),
        f32::INFINITY,
        egui::TextStyle::Body,
    );
    let small = t.density("control-xs");
    let long = galley.size().x + 16.0;
    let size = if side == DockSide::Bottom {
        vec2(long, small)
    } else {
        vec2(small, long)
    };
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, text));
    let hot = response.hovered();
    if hot {
        ui.painter().rect_filled(rect, t.radius("control"), t.color("hover"));
    }
    let ink = t.color(if hot { "foreground" } else { "muted-foreground" });
    let (w, h) = (galley.size().x, galley.size().y);
    let c = rect.center();
    let (pos, angle) = match side {
        DockSide::Bottom => (pos2(c.x - w / 2.0, c.y - h / 2.0), 0.0),
        // turned a quarter back, so it reads upward
        DockSide::Left => (pos2(c.x - h / 2.0, c.y + w / 2.0), -std::f32::consts::FRAC_PI_2),
        // turned a quarter on, so it reads downward
        DockSide::Right => (pos2(c.x + h / 2.0, c.y - w / 2.0), std::f32::consts::FRAC_PI_2),
    };
    ui.painter()
        .add(egui::epaint::TextShape::new(pos, galley, ink).with_angle(angle));
    response
}

/// Names each edge between a pane and the documents for a screen reader, and gives each with its
/// pane's side: egui_dock draws them as splitters without a name, so each is found among this
/// pass's widgets, a thin one spanning its split.
fn name_edges(ui: &Ui, splits: &[(DockSide, Rect, bool)], name: &str) -> Vec<(Id, DockSide)> {
    if splits.is_empty() {
        return Vec::new();
    }
    let layer = ui.layer_id();
    let edges: Vec<(Id, DockSide)> = ui.ctx().viewport(|viewport| {
        viewport
            .this_pass
            .widgets
            .get_layer(layer)
            .filter_map(|widget| {
                let r = widget.interact_rect;
                splits
                    .iter()
                    .find(|(_, split, across)| {
                        let (thin, long, span) = if *across {
                            (r.width(), r.height(), split.height())
                        } else {
                            (r.height(), r.width(), split.width())
                        };
                        (1.0..=8.0).contains(&thin) && (long - span).abs() < 1.0 && split.expand(4.0).contains_rect(r)
                    })
                    .map(|(side, _, _)| (widget.id, *side))
            })
            .collect()
    });
    for (id, _) in &edges {
        ui.ctx().accesskit_node_builder(*id, |node| node.set_label(name));
    }
    edges
}
