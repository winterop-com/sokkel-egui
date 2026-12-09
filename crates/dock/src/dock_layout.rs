//! An editor's workspace of panes around the documents, after sokkel-ui's `DockLayout`, its panes
//! docked by egui_dock.

use egui::{
    Align, Color32, CornerRadius, Id, Key, Layout, Margin, Rect, RectAlign, Sense, Stroke, Ui, UiBuilder, WidgetText,
    pos2, vec2,
};
use egui_dock::{
    AllowedSplits, DockArea, DockState, LeafNode, Node, NodeIndex, OverlayType, Style, TabInteractionStyle, TabViewer,
};
use sokkel_egui::{
    DropdownMenu, Icon, IconButton, MenuItem, PaneTab, PaneTabs, PaneTabsSize, PaneTabsWords, Tokens, Weight, tokens,
};

use crate::layout::{DOCK_SIDES, DockAction, DockLayoutValue, DockSide, dock_pane_min};

/// One panel a dock layout can hold: its tab's title and icon; the [`DockViewer`] draws what it shows.
#[derive(Clone, Debug)]
pub struct DockPanel {
    pub id: String,
    pub title: String,
    /// Stands for the panel in a folded pane's strip.
    pub icon: Option<Icon>,
}

impl DockPanel {
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            icon: None,
        }
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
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
#[derive(Clone, Copy, Debug, Default)]
pub struct DockLayoutResponse {
    /// The layout changed, whoever changed it, as `onValueChange`; the held value is already the new one.
    pub value_change: bool,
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

/// An editor's workspace, after sokkel-ui's `DockLayout`: panes on the left, the right and the
/// bottom around the documents, each a pane's tab strip of panels at `sm`.
///
/// The panes are egui_dock's: a tab drags onto another pane's tabs, an edge between a pane and
/// the documents drags to resize it (the arrows move it too), and a double click on a tab gives its
/// pane the whole workspace until Escape or the restore button. At each strip's end the add button
/// lists the closed panels to bring back, the more button opens the pane menu (fold, maximize, a
/// move to each other side and close, every move without dragging), and the fold button folds the
/// pane to a strip of its panels at its edge. On a phone the side panes stand as their strips, and
/// a press on one opens the pane over the documents.
///
/// The layout is plain data the app holds ([`DockLayoutValue`]), made whole by
/// [`crate::dock_layout`]; every change, whoever made it, is in it after [`DockLayout::show`].
pub struct DockLayout<'a> {
    id: Id,
    panels: &'a [DockPanel],
    value: &'a mut DockLayoutValue,
    words: DockLayoutWords,
}

impl<'a> DockLayout<'a> {
    pub fn new(id: impl egui::AsIdSalt, panels: &'a [DockPanel], value: &'a mut DockLayoutValue) -> Self {
        Self {
            id: Id::unique(id),
            panels,
            value,
            words: DockLayoutWords::default(),
        }
    }

    pub fn words(mut self, words: DockLayoutWords) -> Self {
        self.words = words;
        self
    }

    /// Fills the room it is given, never scrolling, `viewer` drawing the documents and the panels.
    pub fn show(self, ui: &mut Ui, viewer: &mut impl DockViewer) -> DockLayoutResponse {
        let t = tokens(ui.ctx());
        let rect = ui.available_rect_before_wrap();
        ui.allocate_rect(rect, Sense::hover());
        ui.painter()
            .rect_filled(rect, CornerRadius::ZERO, t.color("background"));
        let before = self.value.clone();
        let mut actions: Vec<DockAction> = Vec::new();
        let phone = sokkel_egui::is_phone(ui.ctx());
        let overlay_key = self.id.with("overlay");
        let mut overlay = if phone {
            ui.data(|d| d.get_temp::<Option<DockSide>>(overlay_key)).flatten()
        } else {
            None
        };
        let menu_open = egui::Popup::is_any_open(ui.ctx());
        if !menu_open && ui.input(|i| i.key_pressed(Key::Escape)) {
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
                None if pane.panels.is_empty() => Look::Hidden,
                None if pane.folded || (phone && side != DockSide::Bottom) => Look::Strip,
                None => Look::Open,
            }
        };
        // the side strips stand outside the docked area; the bottom one under the documents
        let thick = strip_thickness(&t);
        let mut area = rect;
        let mut strips: Vec<(DockSide, Rect)> = Vec::new();
        if look(DockSide::Left) == Look::Strip {
            strips.push((
                DockSide::Left,
                Rect::from_min_max(area.min, pos2(area.left() + thick, area.bottom())),
            ));
            area.min.x += thick;
        }
        if look(DockSide::Right) == Look::Strip {
            strips.push((
                DockSide::Right,
                Rect::from_min_max(pos2(area.right() - thick, area.top()), area.max),
            ));
            area.max.x -= thick;
        }
        let bottom_strip = look(DockSide::Bottom) == Look::Strip;
        let (width, height) = (area.width().max(1.0), area.height().max(1.0));
        // each pane held so the documents keep at least 160
        let held = |side: DockSide| {
            let most = match side {
                DockSide::Bottom => height - 160.0,
                _ => width / 2.0 - 80.0,
            };
            before.pane(side).size.min(most).max(dock_pane_min(side))
        };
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
            if look(DockSide::Bottom) == Look::Open {
                let (tabs, active) = tabs_of(DockSide::Bottom);
                let size = held(DockSide::Bottom);
                let [_, new] = tree.split_below(NodeIndex::root(), fraction((height - size) / height), tabs);
                set_active(tree, new, active);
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
        }
        let style = dock_style(ui, &t);
        let end_room = 3.0 * t.density("control-xs") + 2.0 * 2.0 + 4.0;
        let mut style = style;
        style.tab_bar.inner_margin = Margin {
            left: 4,
            right: end_room as i8,
            top: 0,
            bottom: 0,
        };
        let mut tabs = Tabs {
            viewer: &mut *viewer,
            panels: self.panels,
            value: &before,
            tokens: &t,
            actions: Vec::new(),
            bottom_strip,
            strip_id: self.id.with(("strip", "bottom")),
        };
        let mut docked = ui.new_child(UiBuilder::new().max_rect(area).layout(Layout::top_down(Align::Min)));
        DockArea::new(&mut state)
            .id(self.id.with("dock"))
            .style(style)
            .show_add_buttons(false)
            .show_close_buttons(false)
            .tab_context_menus(false)
            .draggable_tabs(true)
            .hidable_tab_bars(true)
            .allowed_splits(AllowedSplits::None)
            .show_leaf_collapse_buttons(false)
            .show_leaf_close_all_buttons(false)
            .show_inside(&mut docked, &mut tabs);
        actions.append(&mut tabs.actions);
        drop(tabs);

        name_edges(ui, &state, &self.words.resize);

        // read the layout back from what egui_dock holds now
        let tree = state.main_surface();
        let mut leaves: Vec<(Option<DockSide>, &LeafNode<Tab>)> = Vec::new();
        let mut sizes: [Option<f32>; 3] = [None; 3];
        walk(tree, NodeIndex::root(), before.maximized, &mut leaves, &mut sizes);
        if before.maximized.is_some() {
            sizes = [None; 3];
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
        if whole && placed(&read) == placed(&before) {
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

        // each docked pane's end: the add button, the more button and the fold button
        for (side, leaf) in &leaves {
            let Some(side) = *side else { continue };
            if !docked_sides.contains(&side) {
                continue;
            }
            let bar = Rect::from_min_size(leaf.rect.min, vec2(leaf.rect.width(), PaneTabsSize::Sm.height()));
            ui.painter()
                .hline(bar.x_range(), bar.bottom() - 0.5, Stroke::new(1.0, t.color("border")));
            let mut end = ui.new_child(
                UiBuilder::new()
                    .max_rect(bar.shrink2(vec2(4.0, 0.0)))
                    .layout(Layout::right_to_left(Align::Center)),
            );
            end.spacing_mut().item_spacing.x = 2.0;
            pane_end(&mut end, &before, side, self.panels, &self.words, &mut actions);
        }

        // the folded panes' strips
        let mut strip_rects = strips.clone();
        if bottom_strip && let Some(rect) = ui.data(|d| d.get_temp::<Rect>(self.id.with(("strip", "bottom")))) {
            strip_rects.push((DockSide::Bottom, rect));
        }
        for (side, strip) in &strip_rects {
            let Some(action) = draw_strip(ui, &t, *strip, *side, &before, self.panels, &self.words) else {
                continue;
            };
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

        // on a phone, a side pane opened from its strip stands over the documents
        if let Some(side) = overlay.filter(|s| *s != DockSide::Bottom && !before.pane(*s).panels.is_empty()) {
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
                DockSide::Left => rect.left() + thick,
                _ => rect.right() - thick - size,
            };
            let place = Rect::from_min_size(pos2(left, rect.top()), vec2(size, rect.height()));
            let tabs: Vec<PaneTab> = before
                .pane(side)
                .panels
                .iter()
                .filter_map(|id| self.panels.iter().find(|p| &p.id == id))
                .map(|p| match p.icon {
                    Some(icon) => PaneTab::new(&p.id, &p.title).icon(icon),
                    None => PaneTab::new(&p.id, &p.title),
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
                        .is_some_and(|p| !place.contains(p) && !strip_rects.iter().any(|(_, r)| r.contains(p)))
            });
            if fold || outside {
                overlay = None;
            }
        }
        ui.data_mut(|d| d.insert_temp(overlay_key, overlay));

        for action in &actions {
            next = next.reduce(action);
        }
        let changed = next != before;
        if changed {
            *self.value = next;
        }
        DockLayoutResponse { value_change: changed }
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

/// Each leaf under `index` with the side it stands on (none for the documents), and each pane's
/// size as its split now gives it: a side pane's width, the bottom pane's height.
fn walk<'t>(
    tree: &'t egui_dock::Tree<Tab>,
    index: NodeIndex,
    side: Option<DockSide>,
    leaves: &mut Vec<(Option<DockSide>, &'t LeafNode<Tab>)>,
    sizes: &mut [Option<f32>; 3],
) {
    if index.0 >= tree.len() {
        return;
    }
    let (first, second) = (NodeIndex(2 * index.0 + 1), NodeIndex(2 * index.0 + 2));
    match &tree[index] {
        Node::Leaf(leaf) => leaves.push((side, leaf)),
        Node::Horizontal(split) | Node::Vertical(split) if side.is_some() => {
            let _ = split;
            walk(tree, first, side, leaves, sizes);
            walk(tree, second, side, leaves, sizes);
        }
        Node::Horizontal(split) => {
            if holds_documents(tree, first) {
                sizes[side_index(DockSide::Right)] = Some((1.0 - split.fraction) * split.rect.width());
                walk(tree, first, None, leaves, sizes);
                walk(tree, second, Some(DockSide::Right), leaves, sizes);
            } else {
                sizes[side_index(DockSide::Left)] = Some(split.fraction * split.rect.width());
                walk(tree, first, Some(DockSide::Left), leaves, sizes);
                walk(tree, second, None, leaves, sizes);
            }
        }
        Node::Vertical(split) => {
            sizes[side_index(DockSide::Bottom)] = Some((1.0 - split.fraction) * split.rect.height());
            walk(tree, first, None, leaves, sizes);
            walk(tree, second, Some(DockSide::Bottom), leaves, sizes);
        }
        Node::Empty => {}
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
    // where a dragged tab would land: the hover ground with a 2 wide ring inside it
    style.overlay.overlay_type = OverlayType::HighlightedAreas;
    style.overlay.selection_color = t.color("hover");
    style.overlay.selection_stroke_width = 2.0;
    style.overlay.hovered_leaf_highlight.color = Color32::TRANSPARENT;
    style.overlay.hovered_leaf_highlight.stroke = Stroke::new(2.0, t.color("ring"));
    style.overlay.hovered_leaf_highlight.corner_radius = CornerRadius::ZERO;
    style.overlay.hovered_leaf_highlight.expansion = -1.0;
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

/// What egui_dock asks of a dock layout's tabs.
struct Tabs<'v, V: DockViewer> {
    viewer: &'v mut V,
    panels: &'v [DockPanel],
    value: &'v DockLayoutValue,
    tokens: &'v Tokens,
    actions: Vec<DockAction>,
    bottom_strip: bool,
    strip_id: Id,
}

impl<V: DockViewer> TabViewer for Tabs<'_, V> {
    type Tab = Tab;

    fn id(&mut self, tab: &mut Tab) -> Id {
        Id::unique(("sokkel-dock-tab", &*tab))
    }

    fn title(&mut self, tab: &mut Tab) -> WidgetText {
        match tab {
            Tab::Documents => WidgetText::default(),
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
                let documents = if self.bottom_strip {
                    let strip = Rect::from_min_max(
                        pos2(room.left(), room.bottom() - strip_thickness(self.tokens)),
                        room.max,
                    );
                    ui.data_mut(|d| d.insert_temp(self.strip_id, strip));
                    Rect::from_min_max(room.min, pos2(room.right(), strip.top()))
                } else {
                    room
                };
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
        if response.double_clicked() {
            let side = if self.value.maximized == Some(side) {
                None
            } else {
                Some(side)
            };
            self.actions.push(DockAction::Maximize { side });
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

/// A docked pane's end: the add button with the closed panels, the more button with the pane menu,
/// and the fold button (restore, pressed, while the pane is maximized).
fn pane_end(
    ui: &mut Ui,
    value: &DockLayoutValue,
    side: DockSide,
    panels: &[DockPanel],
    words: &DockLayoutWords,
    actions: &mut Vec<DockAction>,
) {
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
}

/// A folded pane's strip at its edge: its open button, then a button for each panel, its icon with
/// its title in a tooltip toward the documents, or its title in small capitals on its side. A press
/// opens the pane, at the panel pressed.
fn draw_strip(
    ui: &mut Ui,
    t: &Tokens,
    strip: Rect,
    side: DockSide,
    value: &DockLayoutValue,
    panels: &[DockPanel],
    words: &DockLayoutWords,
) -> Option<DockAction> {
    let painter = ui.painter();
    painter.rect_filled(strip, CornerRadius::ZERO, t.color("sidebar"));
    let rule = Stroke::new(1.0, t.color("border"));
    match side {
        DockSide::Left => painter.vline(strip.right() - 0.5, strip.y_range(), rule),
        DockSide::Right => painter.vline(strip.left() + 0.5, strip.y_range(), rule),
        DockSide::Bottom => painter.hline(strip.x_range(), strip.top() + 0.5, rule),
    };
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
        let pressed = match panel.icon {
            Some(icon) => bar.add(IconButton::new(icon, &panel.title).xs().tip(toward)).clicked(),
            None => standing_title(&mut bar, t, &panel.title, side).clicked(),
        };
        if pressed {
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

/// Names each edge between the panes for a screen reader: egui_dock draws them as splitters
/// without a name, so each is found among this pass's widgets, a thin one spanning its split.
fn name_edges(ui: &Ui, state: &DockState<Tab>, name: &str) {
    let tree = state.main_surface();
    let splits: Vec<(bool, Rect)> = tree
        .iter()
        .filter_map(|node| match node {
            Node::Horizontal(split) => Some((true, split.rect)),
            Node::Vertical(split) => Some((false, split.rect)),
            _ => None,
        })
        .collect();
    if splits.is_empty() {
        return;
    }
    let layer = ui.layer_id();
    let edges: Vec<Id> = ui.ctx().viewport(|viewport| {
        viewport
            .this_pass
            .widgets
            .get_layer(layer)
            .filter(|widget| {
                let r = widget.interact_rect;
                splits.iter().any(|(across, split)| {
                    let (thin, long, span) = if *across {
                        (r.width(), r.height(), split.height())
                    } else {
                        (r.height(), r.width(), split.width())
                    };
                    thin <= 8.0 && (long - span).abs() < 1.0 && split.expand(4.0).contains_rect(r)
                })
            })
            .map(|widget| widget.id)
            .collect()
    });
    for id in edges {
        ui.ctx().accesskit_node_builder(id, |node| node.set_label(name));
    }
}
