//! Nodes in levels that open and shut, after sokkel-ui's `Tree`: one chosen at a time or several,
//! a search keeping the rows that match and those above them, the arrow keys walking the rows,
//! rows renamed in place and toggles at their ends.

use std::collections::HashSet;

use egui::{Id, Key, Modifiers, Sense, TextWrapMode, Ui, WidgetText, pos2, vec2};

use super::{RangePress, range_select};
use crate::{DropdownMenu, Icon, MenuItem, TextRole, icons, tokens};

/// One node of a tree, as sokkel-ui's `TreeNode`: what it answers with, what it is called, and
/// what is under it.
#[derive(Clone, Debug, Default)]
pub struct TreeNode {
    pub id: String,
    pub label: String,
    /// A short fact at the row's right end: a count, a size.
    pub meta: Option<String>,
    pub children: Vec<TreeNode>,
    /// An icon before the label, such as a folder or a file.
    pub icon: Option<Icon>,
    /// The icon an open branch shows in place of `icon`, such as an open folder.
    pub open_icon: Option<Icon>,
    /// A 6 dot at the row's end in a color, such as a file's unsaved changes, said to a screen
    /// reader with its words.
    pub dot: Option<(egui::Color32, String)>,
    /// Kept from being renamed in place where the tree lets the others be, as the web's
    /// `renamable: false`: a group that keeps its name.
    pub keeps_name: bool,
}

impl TreeNode {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            ..Default::default()
        }
    }

    pub fn meta(mut self, meta: impl Into<String>) -> Self {
        self.meta = Some(meta.into());
        self
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn open_icon(mut self, icon: Icon) -> Self {
        self.open_icon = Some(icon);
        self
    }

    pub fn dot(mut self, color: egui::Color32, said: impl Into<String>) -> Self {
        self.dot = Some((color, said.into()));
        self
    }

    /// Whether it may be renamed in place where the tree renames (`true` by default).
    pub fn renamable(mut self, renamable: bool) -> Self {
        self.keeps_name = !renamable;
        self
    }

    pub fn children(mut self, children: Vec<TreeNode>) -> Self {
        self.children = children;
        self
    }

    /// Whether it opens: it has children.
    pub fn is_branch(&self) -> bool {
        !self.children.is_empty()
    }
}

/// A visible row: the node, how deep it is (the top level is 1), and its parent.
#[derive(Clone, Debug)]
pub struct TreeRow<'a> {
    pub node: &'a TreeNode,
    pub level: usize,
    pub parent: Option<&'a str>,
}

/// The rows shown, as sokkel-ui's `visibleRows`: every top-level node and the children of each
/// open branch; with `matches`, only the nodes it holds, every branch among them open.
pub fn visible_rows<'a>(
    nodes: &'a [TreeNode],
    open: &HashSet<String>,
    matches: Option<&HashSet<String>>,
) -> Vec<TreeRow<'a>> {
    fn walk<'a>(
        list: &'a [TreeNode],
        level: usize,
        parent: Option<&'a str>,
        open: &HashSet<String>,
        matches: Option<&HashSet<String>>,
        rows: &mut Vec<TreeRow<'a>>,
    ) {
        for node in list {
            if matches.is_some_and(|m| !m.contains(&node.id)) {
                continue;
            }
            rows.push(TreeRow { node, level, parent });
            if node.is_branch() && (matches.is_some() || open.contains(&node.id)) {
                walk(&node.children, level + 1, Some(&node.id), open, matches, rows);
            }
        }
    }
    let mut rows = Vec::new();
    walk(nodes, 1, None, open, matches, &mut rows);
    rows
}

/// The ids of every node whose label, or one of whose descendants' labels, holds the query, with
/// their ancestors, as sokkel-ui's `treeMatches`.
pub fn tree_matches(nodes: &[TreeNode], query: &str) -> HashSet<String> {
    fn visit(node: &TreeNode, needle: &str, path: &mut Vec<String>, keep: &mut HashSet<String>) -> bool {
        let own = node.label.to_lowercase().contains(needle);
        path.push(node.id.clone());
        let mut below = false;
        for child in &node.children {
            below = visit(child, needle, path, keep) || below;
        }
        path.pop();
        if own || below {
            keep.insert(node.id.clone());
            keep.extend(path.iter().cloned());
        }
        own || below
    }
    let needle = query.trim().to_lowercase();
    let mut keep = HashSet::new();
    for node in nodes {
        visit(node, &needle, &mut Vec::new(), &mut keep);
    }
    keep
}

/// The ids of a node's ancestors, from the top level down to its parent, or None when the tree
/// does not hold it.
pub fn tree_ancestors(nodes: &[TreeNode], id: &str) -> Option<Vec<String>> {
    fn visit(list: &[TreeNode], id: &str, path: &mut Vec<String>) -> Option<Vec<String>> {
        for node in list {
            if node.id == id {
                return Some(path.clone());
            }
            path.push(node.id.clone());
            let found = visit(&node.children, id, path);
            path.pop();
            if found.is_some() {
                return found;
            }
        }
        None
    }
    visit(nodes, id, &mut Vec::new())
}

/// The node with this id, anywhere in the tree.
pub fn tree_node<'a>(nodes: &'a [TreeNode], id: &str) -> Option<&'a TreeNode> {
    for node in nodes {
        if node.id == id {
            return Some(node);
        }
        if let Some(found) = tree_node(&node.children, id) {
            return Some(found);
        }
    }
    None
}

/// A node's copy with one node's label changed, wherever it sits: what an app keeps once a
/// rename comes back as the response's `renamed`.
pub fn rename_tree_node(nodes: &[TreeNode], id: &str, label: &str) -> Vec<TreeNode> {
    nodes
        .iter()
        .map(|node| {
            let mut node = node.clone();
            if node.id == id {
                node.label = label.to_owned();
            } else {
                node.children = rename_tree_node(&node.children, id, label);
            }
            node
        })
        .collect()
}

/// The words a tree says.
#[derive(Clone, Debug)]
pub struct TreeWords {
    /// Said when a search keeps no row.
    pub empty: String,
    /// A row's menu button.
    pub actions: String,
    /// The rename field's name; `{item}` the row's label.
    pub rename: String,
}

impl Default for TreeWords {
    fn default() -> Self {
        Self {
            empty: "Nothing matches.".into(),
            actions: "Actions".into(),
            rename: "Rename {item}".into(),
        }
    }
}

/// A toggle at a row's end, such as show or lock in an editor's hierarchy, as the web's
/// `TreeRowToggle`: a quiet button with `icon` while the node's `value` is true (set) and
/// `icon_off` (else `icon`) while it is false, named by `label`. It shows while the row is pointed
/// at or has the focus, and stays in view while set. Its press comes back as the response's
/// `toggled`.
pub struct TreeRowToggle<'a> {
    pub id: &'a str,
    pub icon: Icon,
    pub icon_off: Option<Icon>,
    pub label: &'a str,
    pub value: &'a dyn Fn(&TreeNode) -> bool,
}

/// How a press chooses in a tree of several choices, as the web's `selectionBehavior`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TreeSelectionBehavior {
    /// A checkbox on each row; a press adds or takes away its row, as the box does.
    #[default]
    Toggle,
    /// No boxes: the chosen rows washed as one chosen row is, a press choosing its row alone, as an
    /// editor's hierarchy does.
    Replace,
}

/// Whether a rename may keep a name: `None` keeps it, a reason refuses it, as the web's
/// `onRename` answer. Called with the node's id and the name typed.
pub type TreeRenameCheck<'a> = &'a dyn Fn(&str, &str) -> Option<String>;

/// What a tree did this frame: the node chosen, if one was, and a node moved by dragging.
#[derive(Clone, Debug, Default)]
pub struct TreeResponse {
    /// The row chosen by this frame's press or key; in a tree of several choices, the row pressed.
    pub chosen: Option<String>,
    /// The choice of a tree of several changed: the list it was given holds it.
    pub changed: bool,
    /// A name kept by a rename: the node's id and its new label, for the app to keep
    /// ([`rename_tree_node`]).
    pub renamed: Option<(String, String)>,
    /// A row toggle pressed: the node's id, the toggle's id, and the value it turns to.
    pub toggled: Option<(String, String, bool)>,
    /// A node dropped in a new place: its id, the branch it goes into (`None` for the top level),
    /// and its place among that branch's nodes once it has left its old one.
    pub moved: Option<(String, Option<String>, usize)>,
    /// An entry pressed in a row's menu: the node's id and the entry's index.
    pub action: Option<(String, usize)>,
}

/// A copy of `nodes` with `id` taken from its place and put into `into` (the top level for
/// `None`) at `index`, as sokkel-ui's `moveTreeNode`.
pub fn move_tree_node(nodes: &[TreeNode], id: &str, into: Option<&str>, index: usize) -> Vec<TreeNode> {
    fn take(list: &mut Vec<TreeNode>, id: &str) -> Option<TreeNode> {
        if let Some(at) = list.iter().position(|n| n.id == id) {
            return Some(list.remove(at));
        }
        list.iter_mut().find_map(|n| take(&mut n.children, id))
    }
    fn find<'a>(list: &'a mut [TreeNode], id: &str) -> Option<&'a mut TreeNode> {
        for node in list {
            if node.id == id {
                return Some(node);
            }
            if let Some(found) = find(&mut node.children, id) {
                return Some(found);
            }
        }
        None
    }
    let mut out = nodes.to_vec();
    let Some(node) = take(&mut out, id) else { return out };
    let list = match into {
        None => &mut out,
        Some(parent) => match find(&mut out, parent) {
            Some(parent) => &mut parent.children,
            None => return nodes.to_vec(),
        },
    };
    let at = index.min(list.len());
    list.insert(at, node);
    out
}

/// Whether a node may go into a branch (`None` for the top level).
pub type CanMove<'a> = &'a dyn Fn(&str, Option<&str>) -> bool;

/// The run of rows a node keeps to in its level, such as `folder` before `note`.
pub type TreeBand<'a> = &'a dyn Fn(&TreeNode) -> &'static str;

/// The order an app keeps a tree's levels in, as sokkel-ui's `TreeOrder`: `band` names the run of
/// rows a node keeps to in its level (a node goes only among its band, and every place is counted
/// among its band alone); `sorted` says the app sorts each band itself, so a node goes only into a
/// branch or the top level, never beside a row.
#[derive(Clone, Copy, Default)]
pub struct TreeOrder<'a> {
    pub band: Option<TreeBand<'a>>,
    pub sorted: bool,
}

/// Which part of a row a point is in, as sokkel-ui's `dropPart`: a branch takes its middle half as
/// inside and its quarters as before and after; a leaf splits at its middle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeDropPart {
    Before,
    After,
    Inside,
}

pub fn drop_part(y: f32, top: f32, height: f32, branch: bool) -> TreeDropPart {
    let at = if height > 0.0 { (y - top) / height } else { 0.5 };
    if !branch {
        return if at < 0.5 {
            TreeDropPart::Before
        } else {
            TreeDropPart::After
        };
    }
    if at < 0.25 {
        TreeDropPart::Before
    } else if at > 0.75 {
        TreeDropPart::After
    } else {
        TreeDropPart::Inside
    }
}

/// What a node's menu offers, or `None` for a node without one.
pub type NodeActions<'a> = &'a dyn Fn(&TreeNode) -> Option<Vec<MenuItem>>;

/// The choice a tree holds: one row (or none), or several.
enum Chosen<'a> {
    One(&'a mut Option<String>),
    Many(&'a mut Vec<String>),
}

impl Chosen<'_> {
    fn has(&self, id: &str) -> bool {
        match self {
            Chosen::One(one) => one.as_deref() == Some(id),
            Chosen::Many(many) => many.iter().any(|each| each == id),
        }
    }
}

/// A rename under way: the row, the name as typed, and the reason the last name kept was refused.
#[derive(Clone, Debug, Default)]
struct Renaming {
    id: String,
    text: String,
    refusal: Option<String>,
    /// The field has not been drawn yet: it takes the focus with its text chosen.
    fresh: bool,
}

/// A tree of nodes. A branch opens from its chevron, from Right on it, or by choosing it; Left
/// shuts it or goes to its parent; Up, Down, Home and End walk the rows. With a query the rows
/// matching it and those above them show, every branch among them open.
///
/// [`Tree::new`] chooses one row at a time; [`Tree::multiple`] several, with a checkbox on each
/// row, or, with [`TreeSelectionBehavior::Replace`], as an editor's hierarchy does: a press
/// chooses its row alone, Cmd (Ctrl) adds or takes away one, and Shift (with a press or the arrows)
/// chooses the run from the last row pressed, in the order shown. `rename` renames a row in place
/// by a double-click or F2 (or [`Tree::begin_rename`] from a menu), and `row_toggles` puts toggles
/// such as show and lock at each row's end.
pub struct Tree<'a> {
    id: Id,
    nodes: &'a [TreeNode],
    selected: Chosen<'a>,
    behavior: TreeSelectionBehavior,
    open: &'a mut HashSet<String>,
    query: &'a str,
    words: TreeWords,
    movable: Option<CanMove<'a>>,
    order: TreeOrder<'a>,
    actions: Option<NodeActions<'a>>,
    choosing: bool,
    rename: Option<TreeRenameCheck<'a>>,
    toggles: &'a [TreeRowToggle<'a>],
}

impl<'a> Tree<'a> {
    pub fn new(
        id: impl std::hash::Hash + std::fmt::Debug,
        nodes: &'a [TreeNode],
        selected: &'a mut Option<String>,
        open: &'a mut HashSet<String>,
    ) -> Self {
        Self::holding(id, nodes, Chosen::One(selected), open)
    }

    /// A tree that chooses several rows, as the web's `selectionMode="multiple"`: `selected` holds
    /// them in the order chosen.
    pub fn multiple(
        id: impl std::hash::Hash + std::fmt::Debug,
        nodes: &'a [TreeNode],
        selected: &'a mut Vec<String>,
        open: &'a mut HashSet<String>,
    ) -> Self {
        Self::holding(id, nodes, Chosen::Many(selected), open)
    }

    fn holding(
        id: impl std::hash::Hash + std::fmt::Debug,
        nodes: &'a [TreeNode],
        selected: Chosen<'a>,
        open: &'a mut HashSet<String>,
    ) -> Self {
        Self {
            id: Id::unique(id),
            nodes,
            selected,
            behavior: TreeSelectionBehavior::default(),
            open,
            query: "",
            words: TreeWords::default(),
            movable: None,
            order: TreeOrder::default(),
            actions: None,
            choosing: true,
            rename: None,
            toggles: &[],
        }
    }

    /// How a press chooses in a tree of several: checkboxes (the default) or as an editor's
    /// hierarchy does.
    pub fn behavior(mut self, behavior: TreeSelectionBehavior) -> Self {
        self.behavior = behavior;
        self
    }

    /// Rows renamed in place, by a double-click, F2 or [`Tree::begin_rename`]: Enter or leaving the
    /// field keeps the name, Escape drops it, and an unchanged or empty name is dropped. `check`
    /// says whether a name may be kept: a reason refuses it, and the field stays open with the name
    /// in the `critical` edge and the reason under it until the name is changed and kept, or
    /// dropped. A kept name comes back as the response's `renamed`.
    pub fn rename(mut self, check: TreeRenameCheck<'a>) -> Self {
        self.rename = Some(check);
        self
    }

    /// Toggles at each row's end, such as show and lock, shown on hover and kept in view while set.
    pub fn row_toggles(mut self, toggles: &'a [TreeRowToggle<'a>]) -> Self {
        self.toggles = toggles;
        self
    }

    /// Opens a row's label as the rename field, as the web's `row.rename()` does from a menu: the
    /// tree drawn with `id` renames `node` on its next frame.
    pub fn begin_rename(ctx: &egui::Context, id: impl std::hash::Hash + std::fmt::Debug, node: &TreeNode) {
        let key = Id::unique(id).with("renaming");
        ctx.data_mut(|d| {
            d.insert_temp(
                key,
                Renaming {
                    id: node.id.clone(),
                    text: node.label.clone(),
                    refusal: None,
                    fresh: true,
                },
            );
        });
    }

    /// Rows dragged to another place, where `can_move` lets them go; the drop comes back as the
    /// response's `moved`, for the caller to keep.
    pub fn movable(mut self, can_move: CanMove<'a>) -> Self {
        self.movable = Some(can_move);
        self
    }

    /// A menu on each row that has one, as the web's `actions`: a 24 button at the row's end, 4
    /// from it, seen while the row is pointed at or its menu is open; the press comes back as the
    /// response's `action`.
    pub fn actions(mut self, actions: NodeActions<'a>) -> Self {
        self.actions = Some(actions);
        self
    }

    /// The order the app keeps each level in, which a drop keeps to and counts its place by.
    pub fn order(mut self, order: TreeOrder<'a>) -> Self {
        self.order = order;
        self
    }

    /// Rows that are not chosen, as the web's `selection="none"`: a press opens a branch.
    pub fn choosing(mut self, choosing: bool) -> Self {
        self.choosing = choosing;
        self
    }

    /// Keep the rows whose label holds these words, and those above them.
    pub fn query(mut self, query: &'a str) -> Self {
        self.query = query;
        self
    }

    pub fn words(mut self, words: TreeWords) -> Self {
        self.words = words;
        self
    }

    pub fn show(mut self, ui: &mut Ui) -> TreeResponse {
        let t = tokens(ui.ctx());
        let matches = (!self.query.trim().is_empty()).then(|| tree_matches(self.nodes, self.query));
        let rows = visible_rows(self.nodes, self.open, matches.as_ref());
        let mut response = TreeResponse::default();
        if rows.is_empty() {
            ui.add_space(24.0);
            ui.vertical_centered(|ui| {
                ui.label(
                    TextRole::Body
                        .rich(&t, &self.words.empty)
                        .color(t.color("muted-foreground")),
                );
            });
            ui.add_space(24.0);
            return response;
        }
        let many = matches!(self.selected, Chosen::Many(_));
        let boxed = many && self.behavior == TreeSelectionBehavior::Toggle;
        // the branches holding a choice below them, whose box shows a dash
        let holding: HashSet<String> = match &self.selected {
            Chosen::Many(many) if boxed => many
                .iter()
                .filter_map(|id| tree_ancestors(self.nodes, id))
                .flatten()
                .collect(),
            _ => HashSet::new(),
        };
        let rename_key = self.id.with("renaming");
        let mut renaming: Option<Renaming> = ui.data(|d| d.get_temp(rename_key));
        let anchor_key = self.id.with("anchor");
        let mut anchor: Option<String> = ui.data(|d| d.get_temp(anchor_key));
        let height = 32.0;
        let width = ui.available_width();
        let radius = t.radius("md");
        let mut toggles: Vec<String> = Vec::new();
        let mut focus_row: Option<usize> = None;
        let mut any_focus = None;
        // a press on a row: its index and how it was pressed
        let mut pressed: Option<(usize, RangePress)> = None;
        let mut rename_row: Option<usize> = None;
        let mut refusal_at: Option<(egui::Rect, String)> = None;
        let spacing = ui.spacing().item_spacing.y;
        ui.spacing_mut().item_spacing.y = 0.0;
        let drag_id = self.id.with("dragging");
        let mut dragging: Option<String> = ui.data(|d| d.get_temp(drag_id));
        let mut rects: Vec<egui::Rect> = Vec::with_capacity(rows.len());
        for (index, row) in rows.iter().enumerate() {
            let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
            rects.push(rect);
            let id = self.id.with(&row.node.id);
            let sense = if self.movable.is_some() {
                Sense::click_and_drag()
            } else {
                Sense::click()
            };
            let hit = ui.interact(rect, id, sense);
            if hit.drag_started() && self.movable.is_some() {
                dragging = Some(row.node.id.clone());
            }
            let branch = row.node.is_branch();
            let expanded = branch && (matches.is_some() || self.open.contains(&row.node.id));
            let chosen = self.selected.has(&row.node.id);
            // a chosen row is washed save in a tree of boxes, where its box is ticked
            let washed = chosen && !boxed;
            hit.widget_info(|| {
                let mut info = egui::WidgetInfo::selected(egui::Role::TreeItem, true, chosen, &row.node.label);
                info.selected = Some(chosen);
                info
            });
            if hit.has_focus() {
                // the arrows are the tree's own, never egui's move to the widget beside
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
                any_focus = Some(index);
            }
            let painter = ui.painter();
            if washed {
                let wash = if hit.hovered() { 0.18 } else { 0.12 };
                painter.rect_filled(rect, radius, t.color_at("primary", wash));
            } else if hit.hovered() {
                painter.rect_filled(rect, radius, t.color("hover"));
            }
            super::focus_ring_inset(painter, &t, rect, radius, &hit);
            let indent = rect.left() + (row.level - 1) as f32 * 16.0 + 4.0;
            let mut x = indent;
            let center = rect.center().y;
            let muted = t.color("muted-foreground");
            if branch {
                let chevron = egui::Rect::from_center_size(pos2(x + 10.0, center), vec2(20.0, 20.0));
                let tap = ui.interact(chevron, id.with("chevron"), Sense::click());
                let color = if tap.hovered() { t.color("foreground") } else { muted };
                let icon = if expanded {
                    Icon::ChevronDown
                } else {
                    Icon::ChevronRight
                };
                icons::paint(ui.painter(), chevron.center(), icon, 14.0, color);
                if tap.clicked() && matches.is_none() {
                    toggles.push(row.node.id.clone());
                }
            }
            x += 20.0 + 6.0;
            let painter = ui.painter();
            let icon = if expanded {
                row.node.open_icon.or(row.node.icon)
            } else {
                row.node.icon
            };
            if let Some(icon) = icon {
                icons::paint(painter, pos2(x + 8.0, center), icon, 16.0, muted);
                x += 16.0 + 6.0;
            }
            // the box: a press on it flips it, as Cmd (Ctrl) does
            let mut box_hit = false;
            if boxed {
                let mark = egui::Rect::from_min_size(pos2(x, center - 8.0), vec2(16.0, 16.0));
                let mixed = !chosen && holding.contains(&row.node.id);
                super::choice::paint_check_box(painter, &t, mark, chosen || mixed, mixed, true);
                box_hit = hit.clicked() && hit.interact_pointer_pos().is_some_and(|p| mark.expand(2.0).contains(p));
                x += 16.0 + 6.0;
            }
            let menu = self.actions.and_then(|actions| actions(row.node));
            let mut right = rect.right() - if menu.is_some() { 4.0 } else { 8.0 };
            let row_lit = hit.hovered() || hit.has_focus();
            if let Some(items) = &menu {
                let button = egui::Rect::from_center_size(pos2(right - 12.0, center), vec2(24.0, 24.0));
                let trigger = ui.interact(button, id.with("actions"), Sense::click());
                trigger.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &self.words.actions));
                let open = egui::Popup::is_id_open(ui.ctx(), trigger.id.with("menu"));
                if hit.hovered() || trigger.hovered() || open {
                    if trigger.hovered() || open {
                        ui.painter().rect_filled(button, t.radius("sm"), t.color("hover"));
                    }
                    icons::paint(ui.painter(), button.center(), Icon::Ellipsis, 16.0, muted);
                }
                if let Some(chosen) = DropdownMenu::new(items).end(true).width(192.0).show(&trigger) {
                    response.action = Some((row.node.id.clone(), chosen));
                }
                right -= 24.0 + 6.0;
            }
            // the row's toggles, last first from its end: an unset one only while the row is lit
            let side = t.density("control-xs");
            for toggle in self.toggles.iter().rev() {
                let on = (toggle.value)(row.node);
                let place = egui::Rect::from_min_size(pos2(right - side, center - side / 2.0), vec2(side, side));
                right -= side;
                let tap = ui.interact(place, id.with(("toggle", toggle.id)), Sense::click());
                tap.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, toggle.label));
                if on || row_lit || tap.hovered() || tap.has_focus() {
                    if tap.hovered() {
                        ui.painter().rect_filled(place, t.radius("md"), t.color("hover"));
                    }
                    let glyph = if on {
                        toggle.icon
                    } else {
                        toggle.icon_off.unwrap_or(toggle.icon)
                    };
                    let ink = if tap.hovered() { t.color("foreground") } else { muted };
                    icons::paint(ui.painter(), place.center(), glyph, 14.0, ink);
                    super::focus_ring(ui.painter(), &t, place, t.radius("md"), &tap);
                }
                if tap.clicked() {
                    response.toggled = Some((row.node.id.clone(), toggle.id.to_owned(), !on));
                }
            }
            if !self.toggles.is_empty() {
                right -= 6.0;
            }
            if let Some((color, _)) = &row.node.dot {
                right -= 6.0;
                ui.painter().circle_filled(pos2(right + 3.0, center), 3.0, *color);
                right -= 6.0;
            }
            if let Some(meta) = &row.node.meta {
                let galley = WidgetText::from(TextRole::Help.rich(&t, meta)).into_galley(
                    ui,
                    Some(TextWrapMode::Extend),
                    f32::INFINITY,
                    TextRole::Help.font(&t),
                );
                right -= galley.size().x;
                ui.painter()
                    .galley(pos2(right, center - galley.size().y / 2.0), galley, muted);
                right -= 6.0;
            }
            let is_renaming = renaming.as_ref().is_some_and(|r| r.id == row.node.id);
            if is_renaming && let Some(state) = renaming.as_mut() {
                let field = egui::Rect::from_min_max(pos2(x, center - 12.0), pos2(right.max(x + 48.0), center + 12.0));
                let name = self.words.rename.replace("{item}", &row.node.label);
                let (kept, dropped) = rename_field(ui, &t, field, id.with("rename"), state, &name);
                if let Some(reason) = &state.refusal {
                    refusal_at = Some((
                        egui::Rect::from_min_max(
                            pos2(indent, rect.bottom() - 2.0),
                            pos2(rect.right() - 4.0, rect.bottom()),
                        ),
                        reason.clone(),
                    ));
                }
                if dropped {
                    renaming = None;
                    focus_row = Some(index);
                } else if kept {
                    let next = state.text.trim().to_owned();
                    if next.is_empty() || next == row.node.label {
                        renaming = None;
                        focus_row = Some(index);
                    } else {
                        match self.rename.and_then(|check| check(&row.node.id, &next)) {
                            Some(reason) if !reason.is_empty() => {
                                // the field stays open with the name, and keeps the focus
                                state.refusal = Some(reason);
                                ui.memory_mut(|m| m.request_focus(id.with("rename")));
                            }
                            _ => {
                                response.renamed = Some((row.node.id.clone(), next));
                                renaming = None;
                                focus_row = Some(index);
                            }
                        }
                    }
                }
            } else {
                let mut label = TextRole::Body.rich(&t, &row.node.label);
                if washed {
                    label = label.variation("wght", t.weight(crate::Weight::Medium));
                }
                let galley = WidgetText::from(label).into_galley(
                    ui,
                    Some(TextWrapMode::Truncate),
                    (right - x).max(1.0),
                    TextRole::Body.font(&t),
                );
                // a label cut short gives its whole text on hover; one that fits gives none
                if galley.elided {
                    super::tooltip(hit.clone(), &row.node.label);
                }
                let ink = if washed {
                    t.color("primary-ink")
                } else {
                    t.color("foreground")
                };
                ui.painter()
                    .galley(pos2(x, center - galley.size().y / 2.0), galley, ink);
            }
            if hit.double_clicked() && !is_renaming {
                rename_row = Some(index);
            }
            if hit.clicked() && !is_renaming {
                if self.choosing {
                    let how = if box_hit {
                        RangePress {
                            range: false,
                            toggle: true,
                        }
                    } else {
                        RangePress::of(ui.input(|i| i.modifiers))
                    };
                    pressed = Some((index, how));
                    if branch && !expanded && matches.is_none() && !many {
                        toggles.push(row.node.id.clone());
                    }
                } else if branch && matches.is_none() {
                    toggles.push(row.node.id.clone());
                }
                hit.request_focus();
            }
        }
        // a refused name's reason under its field, over the rows below
        if let Some((under, reason)) = refusal_at {
            let painter = ui
                .ctx()
                .layer_painter(egui::LayerId::new(egui::Order::Foreground, self.id.with("refusal")));
            let galley = WidgetText::from(TextRole::Help.rich(&t, &reason)).into_galley(
                ui,
                Some(TextWrapMode::Wrap),
                (under.width() - 12.0).max(1.0),
                TextRole::Help.font(&t),
            );
            let place = egui::Rect::from_min_size(under.min, vec2(under.width(), galley.size().y + 8.0));
            painter.add(t.shadow("elevation-pop").as_shape(place, t.radius("sm")));
            painter.rect(
                place,
                t.radius("sm"),
                t.color("popover"),
                egui::Stroke::new(1.0, t.color("critical")),
                egui::StrokeKind::Inside,
            );
            painter.galley(place.min + vec2(6.0, 4.0), galley, t.color("critical-ink"));
            let said = ui.interact(place, self.id.with("refusal"), Sense::hover());
            said.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Alert, true, &reason));
        }
        // a row dragged: where it would land, drawn as a line, and kept on release
        if let (Some(from), Some(can_move)) = (dragging.clone(), self.movable) {
            let pointer = ui.input(|i| i.pointer.interact_pos());
            let band_of = |node: &TreeNode| self.order.band.map(|band| band(node));
            let dragged = tree_node(self.nodes, &from);
            let band = dragged.and_then(band_of);
            // the rows of a level the dragged node is counted among: its band's, itself left out
            let peers = |into: Option<&str>| -> Vec<&TreeNode> {
                let level: Vec<&TreeNode> = match into {
                    None => self.nodes.iter().collect(),
                    Some(p) => tree_node(self.nodes, p)
                        .map(|n| n.children.iter().collect())
                        .unwrap_or_default(),
                };
                level
                    .into_iter()
                    .filter(|n| n.id != from && (band.is_none() || band_of(n) == band))
                    .collect()
            };
            // where it lands: into a branch at its end, beside a row in that row's level, or at the
            // top level's end on the tree's own ground under the rows
            let landing = pointer.and_then(|p| {
                let Some(at) = rects.iter().position(|r| r.contains(p)) else {
                    let last = rects.last()?;
                    let ground = p.y > last.bottom() && p.x >= last.left() && p.x <= last.right();
                    return (ground && can_move(&from, None)).then(|| (None, peers(None).len(), None));
                };
                let onto = &rows[at];
                if onto.node.id == from {
                    return None;
                }
                // a row the dragged one may go into takes a drop inside, as a branch does
                let branch = onto.node.is_branch() || can_move(&from, Some(&onto.node.id));
                let part = drop_part(p.y, rects[at].top(), rects[at].height(), branch);
                let into = if part == TreeDropPart::Inside {
                    Some(onto.node.id.clone())
                } else {
                    onto.parent.map(str::to_owned)
                };
                if !can_move(&from, into.as_deref()) {
                    return None;
                }
                let others = peers(into.as_deref());
                let index = if part == TreeDropPart::Inside {
                    others.len()
                } else {
                    if self.order.sorted {
                        return None;
                    }
                    let place = others.iter().position(|n| n.id == onto.node.id)?;
                    if part == TreeDropPart::Before { place } else { place + 1 }
                };
                Some((into, index, Some((at, part))))
            });
            match landing.as_ref().map(|l| l.2) {
                Some(Some((at, TreeDropPart::Inside))) => {
                    ui.painter().rect_stroke(
                        rects[at],
                        radius,
                        egui::Stroke::new(2.0, t.color("ring")),
                        egui::StrokeKind::Inside,
                    );
                }
                Some(Some((at, part))) => {
                    let left = rects[at].left() + (rows[at].level as f32 - 1.0) * 16.0 + 4.0;
                    let y = if part == TreeDropPart::Before {
                        rects[at].top()
                    } else {
                        rects[at].bottom()
                    };
                    ui.painter()
                        .hline(left..=rects[at].right(), y, egui::Stroke::new(2.0, t.color("primary")));
                }
                Some(None) => {
                    if let (Some(first), Some(last)) = (rects.first(), rects.last()) {
                        let ground = egui::Rect::from_min_max(first.min, last.max);
                        ui.painter().rect_stroke(
                            ground,
                            radius,
                            egui::Stroke::new(2.0, t.color("ring")),
                            egui::StrokeKind::Inside,
                        );
                    }
                }
                None => {}
            }
            if ui.input(|i| i.pointer.any_released()) {
                if let Some((into, place, _)) = landing {
                    response.moved = Some((from, into, place));
                }
                dragging = None;
            }
        }
        ui.data_mut(|d| match &dragging {
            Some(id) => {
                d.insert_temp(drag_id, id.clone());
            }
            None => d.remove::<String>(drag_id),
        });
        // the keys walk the row with the focus; a renaming row's field takes them
        let renaming_now = renaming.as_ref().map(|r| r.id.clone());
        if let Some(index) = any_focus.filter(|i| renaming_now.as_deref() != Some(rows[*i].node.id.as_str())) {
            let row = &rows[index];
            let branch = row.node.is_branch();
            let expanded = branch && (matches.is_some() || self.open.contains(&row.node.id));
            ui.input_mut(|i| {
                let none = Modifiers::NONE;
                let shift = Modifiers::SHIFT;
                if many && i.consume_key(shift, Key::ArrowDown) && index + 1 < rows.len() {
                    focus_row = Some(index + 1);
                    pressed = Some((
                        index + 1,
                        RangePress {
                            range: true,
                            toggle: false,
                        },
                    ));
                    if anchor.as_deref().is_none_or(|a| !rows.iter().any(|r| r.node.id == a)) {
                        anchor = Some(row.node.id.clone());
                    }
                } else if many && i.consume_key(shift, Key::ArrowUp) && index > 0 {
                    focus_row = Some(index - 1);
                    pressed = Some((
                        index - 1,
                        RangePress {
                            range: true,
                            toggle: false,
                        },
                    ));
                    if anchor.as_deref().is_none_or(|a| !rows.iter().any(|r| r.node.id == a)) {
                        anchor = Some(row.node.id.clone());
                    }
                } else if i.consume_key(none, Key::ArrowDown) && index + 1 < rows.len() {
                    focus_row = Some(index + 1);
                } else if i.consume_key(none, Key::ArrowUp) && index > 0 {
                    focus_row = Some(index - 1);
                } else if i.consume_key(none, Key::Home) {
                    focus_row = Some(0);
                } else if i.consume_key(none, Key::End) {
                    focus_row = Some(rows.len() - 1);
                } else if i.consume_key(none, Key::ArrowRight) {
                    if branch && !expanded {
                        toggles.push(row.node.id.clone());
                    } else if expanded && index + 1 < rows.len() {
                        focus_row = Some(index + 1);
                    }
                } else if i.consume_key(none, Key::ArrowLeft) {
                    if expanded && matches.is_none() {
                        toggles.push(row.node.id.clone());
                    } else if let Some(parent) = row.parent {
                        focus_row = rows.iter().position(|r| r.node.id == parent);
                    }
                } else if i.consume_key(none, Key::F2) {
                    rename_row = Some(index);
                } else if many && i.consume_key(none, Key::Space) {
                    pressed = Some((
                        index,
                        RangePress {
                            range: false,
                            toggle: true,
                        },
                    ));
                } else if i.consume_key(none, Key::Enter) || i.consume_key(none, Key::Space) {
                    pressed = Some((index, RangePress::default()));
                }
            });
        }
        if let Some((index, how)) = pressed.filter(|_| self.choosing) {
            let id = rows[index].node.id.clone();
            match &mut self.selected {
                Chosen::One(one) => **one = Some(id.clone()),
                Chosen::Many(many) => {
                    let order: Vec<&str> = rows.iter().map(|r| r.node.id.as_str()).collect();
                    let how = if boxed {
                        RangePress {
                            range: how.range,
                            toggle: true,
                        }
                    } else {
                        how
                    };
                    let (next, kept) = range_select(&order, many, anchor.as_deref(), &id, how);
                    anchor = kept;
                    if next != **many {
                        **many = next;
                        response.changed = true;
                    }
                }
            }
            response.chosen = Some(id);
        }
        if let Some(index) = rename_row
            && self.rename.is_some()
            && !rows[index].node.keeps_name
        {
            renaming = Some(Renaming {
                id: rows[index].node.id.clone(),
                text: rows[index].node.label.clone(),
                refusal: None,
                fresh: true,
            });
        }
        ui.data_mut(|d| {
            match &renaming {
                Some(state) => {
                    d.insert_temp(rename_key, state.clone());
                }
                None => d.remove::<Renaming>(rename_key),
            }
            match &anchor {
                Some(id) => {
                    d.insert_temp(anchor_key, id.clone());
                }
                None => d.remove::<String>(anchor_key),
            }
        });
        if let Some(to) = focus_row {
            ui.memory_mut(|m| m.request_focus(self.id.with(&rows[to].node.id)));
        }
        ui.spacing_mut().item_spacing.y = spacing;
        for id in toggles {
            if !self.open.remove(&id) {
                self.open.insert(id);
            }
        }
        response
    }
}

/// A row's label as a field while it is renamed, as the web's `RenameField`: 24 tall on `field`,
/// padded 4, its edge `primary`, or `critical` while its name is refused. It takes the focus with
/// its text chosen as it opens. Whether Enter (or leaving the field without a refusal) kept the
/// name, and whether Escape dropped it.
fn rename_field(
    ui: &mut Ui,
    t: &crate::Tokens,
    rect: egui::Rect,
    id: Id,
    state: &mut Renaming,
    name: &str,
) -> (bool, bool) {
    let edge = if state.refusal.is_some() { "critical" } else { "primary" };
    ui.painter().rect(
        rect,
        t.radius("sm"),
        t.color("field"),
        egui::Stroke::new(1.0, t.color(edge)),
        egui::StrokeKind::Inside,
    );
    let before = state.text.clone();
    let edit = egui::TextEdit::singleline(&mut state.text)
        .id(id)
        .frame(egui::Frame::NONE)
        .margin(egui::Margin::symmetric(4, 0))
        .font(TextRole::Body.font(t))
        .text_color(t.color("foreground"))
        .desired_width(rect.width() - 8.0)
        .align(egui::Align2::LEFT_CENTER);
    let mut inner = ui.put(rect, edit);
    inner.widget_info(|| {
        let mut info = egui::WidgetInfo::text_edit(true, before.as_str(), state.text.as_str(), "");
        info.label = Some(name.to_owned());
        info
    });
    if state.fresh {
        state.fresh = false;
        inner.request_focus();
        if let Some(mut edit) = egui::TextEdit::load_state(ui.ctx(), id) {
            let all = egui::text::CCursorRange::two(
                egui::text::CCursor::new(0),
                egui::text::CCursor::new(state.text.chars().count()),
            );
            edit.cursor.set_char_range(Some(all));
            edit.store(ui.ctx(), id);
        }
    }
    if state.text != before {
        // a name changed after a refusal takes the refusal away
        state.refusal = None;
        inner.mark_changed();
    }
    let dropped = inner.lost_focus() && ui.input(|i| i.key_pressed(Key::Escape));
    let entered = inner.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
    let left = inner.lost_focus() && !dropped && !entered && state.refusal.is_none();
    (entered || left, dropped)
}

#[cfg(test)]
mod moving {
    use super::{TreeDropPart, TreeNode, drop_part, move_tree_node};

    #[test]
    fn a_branch_takes_its_middle_half_as_inside_and_a_leaf_splits_at_its_middle() {
        assert_eq!(drop_part(4.0, 0.0, 32.0, true), TreeDropPart::Before);
        assert_eq!(drop_part(16.0, 0.0, 32.0, true), TreeDropPart::Inside);
        assert_eq!(drop_part(28.0, 0.0, 32.0, true), TreeDropPart::After);
        assert_eq!(drop_part(15.0, 0.0, 32.0, false), TreeDropPart::Before);
        assert_eq!(drop_part(17.0, 0.0, 32.0, false), TreeDropPart::After);
    }

    #[test]
    fn a_node_moves_into_another_branch_and_within_its_own() {
        let nodes = vec![
            TreeNode::new("a", "A").children(vec![TreeNode::new("a1", "A1"), TreeNode::new("a2", "A2")]),
            TreeNode::new("b", "B").children(vec![TreeNode::new("b1", "B1")]),
        ];
        let moved = move_tree_node(&nodes, "a2", Some("b"), 0);
        assert_eq!(
            moved[1].children.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(),
            ["a2", "b1"]
        );
        let moved = move_tree_node(&nodes, "a1", Some("a"), 1);
        assert_eq!(
            moved[0].children.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(),
            ["a2", "a1"]
        );
        let moved = move_tree_node(&nodes, "b", None, 0);
        assert_eq!(moved.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), ["b", "a"]);
    }
}
