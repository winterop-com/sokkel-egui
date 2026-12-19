//! Nodes in levels that open and shut, after sokkel-ui's `Tree`: one chosen at a time or several,
//! a search keeping the rows that match and those above them, the arrow keys walking the rows,
//! rows renamed in place and toggles at their ends; levels loaded as they are first opened, a
//! search over the whole hierarchy, and rows moved by a drag or from the keyboard.

use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::sync::Arc;

use egui::{Color32, Id, Key, Modifiers, Sense, TextWrapMode, Ui, WidgetText, pos2, vec2};

use super::{CarryAt, DragData, RangePress, carry_target, range_select};
use crate::{DropdownMenu, Icon, MenuItem, TextRole, icons, tokens};

/// One node of a tree, as sokkel-ui's `TreeNode`: what it answers with, what it is called, and
/// what is under it.
#[derive(Clone, Debug, Default)]
pub struct TreeNode {
    pub id: String,
    pub label: String,
    /// A short fact at the row's right end: a count, a size.
    pub meta: Option<String>,
    /// An icon at the row's right end in place of words, such as a script's mark, said to a
    /// screen reader with its words.
    pub meta_icon: Option<(Icon, String)>,
    pub children: Vec<TreeNode>,
    /// Has children not given in `children`, which the tree's lazy levels bring when the node is
    /// first opened ([`Tree::lazy`]), as the web's `hasChildren`; without lazy levels such a node
    /// opens on an empty level, as an empty folder does.
    pub has_children: bool,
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

    /// An icon at the row's end, 14 in the muted ink, as the web's `meta` given an icon: what the
    /// row's thing carries, such as its script, said to a screen reader with `said`.
    pub fn meta_icon(mut self, icon: Icon, said: impl Into<String>) -> Self {
        self.meta_icon = Some((icon, said.into()));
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

    /// Marks a branch whose children are not given, for the tree's lazy levels to bring.
    pub fn has_children(mut self, has: bool) -> Self {
        self.has_children = has;
        self
    }

    /// Whether it opens: it has children, given or to load.
    pub fn is_branch(&self) -> bool {
        !self.children.is_empty() || self.has_children
    }
}

/// Where a node sits, as the web's `TreeTrail`: the node and its ancestors, from the top level
/// down to its parent. A search's answer is a list of them, and so is where chosen nodes not
/// loaded yet sit.
#[derive(Clone, Debug)]
pub struct TreeTrail {
    pub node: TreeNode,
    pub ancestors: Vec<TreeNode>,
}

/// How far a lazy node's children have come, as the web's `TreeLoad`: asked for, here, or
/// refused; once ended, with the version of its children asked at ([`Tree::children_version`]).
#[derive(Clone, Debug)]
pub enum TreeLoad {
    Loading,
    Done {
        children: Vec<TreeNode>,
        version: Option<String>,
    },
    Failed {
        version: Option<String>,
    },
}

/// The children each lazy node has loaded so far, by its id: the app holds it, the tree marks
/// a level asked for ([`TreeResponse::load`]) and the app puts in what came back.
pub type TreeLoads = HashMap<String, TreeLoad>;

/// What a row under an open branch says in place of its children.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeStatus {
    /// Its children are on their way.
    Loading,
    /// Its children did not load; the row offers to try again.
    Failed,
    /// The branch holds nothing.
    Empty,
}

/// A visible row: the node, how deep it is (the top level is 1), and its parent. A row with a
/// `status` stands under its node for children still loading or refused, or for an open branch
/// with nothing in it; a row with a `trail` is a search's answer.
#[derive(Clone, Debug)]
pub struct TreeRow<'a> {
    pub node: &'a TreeNode,
    pub level: usize,
    pub parent: Option<&'a str>,
    pub status: Option<TreeStatus>,
    pub trail: Option<&'a TreeTrail>,
}

/// A node's children as far as they are known: given, loaded, or `None` while not yet.
pub fn tree_children<'a>(node: &'a TreeNode, loads: Option<&'a TreeLoads>) -> Option<&'a [TreeNode]> {
    if !node.children.is_empty() || !node.has_children {
        return Some(&node.children);
    }
    match loads {
        None => Some(&node.children),
        Some(loads) => match loads.get(&node.id) {
            Some(TreeLoad::Done { children, .. }) => Some(children),
            _ => None,
        },
    }
}

/// The rows shown, as sokkel-ui's `visibleRows`: every top-level node and the children of each
/// open branch; with `matches`, only the nodes it holds, every branch among them open.
pub fn visible_rows<'a>(
    nodes: &'a [TreeNode],
    open: &HashSet<String>,
    matches: Option<&HashSet<String>>,
) -> Vec<TreeRow<'a>> {
    visible_rows_in(nodes, open, matches, None)
}

/// The rows shown with lazy levels: an open node whose children are not loaded yet shows a
/// loading or a failed row under it, and an open branch with nothing in it an empty row.
pub fn visible_rows_in<'a>(
    nodes: &'a [TreeNode],
    open: &HashSet<String>,
    matches: Option<&HashSet<String>>,
    loads: Option<&'a TreeLoads>,
) -> Vec<TreeRow<'a>> {
    fn walk<'a>(
        list: &'a [TreeNode],
        level: usize,
        parent: Option<&'a str>,
        open: &HashSet<String>,
        matches: Option<&HashSet<String>>,
        loads: Option<&'a TreeLoads>,
        rows: &mut Vec<TreeRow<'a>>,
    ) {
        for node in list {
            if matches.is_some_and(|m| !m.contains(&node.id)) {
                continue;
            }
            rows.push(TreeRow {
                node,
                level,
                parent,
                status: None,
                trail: None,
            });
            if !node.is_branch() || (matches.is_none() && !open.contains(&node.id)) {
                continue;
            }
            let status = |status| TreeRow {
                node,
                level: level + 1,
                parent: Some(&node.id),
                status: Some(status),
                trail: None,
            };
            match tree_children(node, loads) {
                Some(children) if !children.is_empty() => {
                    walk(children, level + 1, Some(&node.id), open, matches, loads, rows)
                }
                Some(_) => {
                    if matches.is_none() {
                        rows.push(status(TreeStatus::Empty));
                    }
                }
                None => {
                    if matches.is_none() {
                        let failed = loads
                            .and_then(|l| l.get(&node.id))
                            .is_some_and(|l| matches!(l, TreeLoad::Failed { .. }));
                        rows.push(status(if failed {
                            TreeStatus::Failed
                        } else {
                            TreeStatus::Loading
                        }));
                    }
                }
            }
        }
    }
    let mut rows = Vec::new();
    walk(nodes, 1, None, open, matches, loads, &mut rows);
    rows
}

/// The ids of every node whose label, or one of whose descendants' labels, holds the query, with
/// their ancestors, as sokkel-ui's `treeMatches`.
pub fn tree_matches(nodes: &[TreeNode], query: &str) -> HashSet<String> {
    matches_in(nodes, query, None)
}

fn matches_in(nodes: &[TreeNode], query: &str, loads: Option<&TreeLoads>) -> HashSet<String> {
    fn visit(
        node: &TreeNode,
        needle: &str,
        loads: Option<&TreeLoads>,
        path: &mut Vec<String>,
        keep: &mut HashSet<String>,
    ) -> bool {
        let own = node.label.to_lowercase().contains(needle);
        path.push(node.id.clone());
        let mut below = false;
        for child in tree_children(node, loads).unwrap_or_default() {
            below = visit(child, needle, loads, path, keep) || below;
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
        visit(node, &needle, loads, &mut Vec::new(), &mut keep);
    }
    keep
}

/// The ids of a node's ancestors, from the top level down to its parent, or None when the tree
/// does not hold it.
pub fn tree_ancestors(nodes: &[TreeNode], id: &str) -> Option<Vec<String>> {
    ancestors_in(nodes, id, None)
}

fn ancestors_in(nodes: &[TreeNode], id: &str, loads: Option<&TreeLoads>) -> Option<Vec<String>> {
    fn visit(list: &[TreeNode], id: &str, loads: Option<&TreeLoads>, path: &mut Vec<String>) -> Option<Vec<String>> {
        for node in list {
            if node.id == id {
                return Some(path.clone());
            }
            path.push(node.id.clone());
            let found = visit(tree_children(node, loads).unwrap_or_default(), id, loads, path);
            path.pop();
            if found.is_some() {
                return found;
            }
        }
        None
    }
    visit(nodes, id, loads, &mut Vec::new())
}

/// The node with this id, anywhere in the tree.
pub fn tree_node<'a>(nodes: &'a [TreeNode], id: &str) -> Option<&'a TreeNode> {
    node_in(nodes, id, None)
}

fn node_in<'a>(nodes: &'a [TreeNode], id: &str, loads: Option<&'a TreeLoads>) -> Option<&'a TreeNode> {
    for node in nodes {
        if node.id == id {
            return Some(node);
        }
        if let Some(found) = node_in(tree_children(node, loads).unwrap_or_default(), id, loads) {
            return Some(found);
        }
    }
    None
}

/// The ids of every node with one of `chosen` somewhere under it, as far as the tree is loaded:
/// the branches a picker opens to.
pub(crate) fn tree_holding(nodes: &[TreeNode], chosen: &[String], loads: Option<&TreeLoads>) -> HashSet<String> {
    let chosen: HashSet<&str> = chosen.iter().map(String::as_str).collect();
    let mut out = HashSet::new();
    holding_in(nodes, &chosen, loads, &mut out);
    out
}

/// The ids of every node with a chosen node somewhere under it, as far as the tree is loaded.
fn holding_in(nodes: &[TreeNode], chosen: &HashSet<&str>, loads: Option<&TreeLoads>, out: &mut HashSet<String>) {
    fn visit(node: &TreeNode, chosen: &HashSet<&str>, loads: Option<&TreeLoads>, out: &mut HashSet<String>) -> bool {
        let mut below = false;
        for child in tree_children(node, loads).unwrap_or_default() {
            below = visit(child, chosen, loads, out) || below;
        }
        if below {
            out.insert(node.id.clone());
        }
        below || chosen.contains(node.id.as_str())
    }
    for node in nodes {
        visit(node, chosen, loads, out);
    }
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
    /// The row under a level on its way.
    pub loading: String,
    /// The row under a level that did not load.
    pub failed: String,
    /// The button that asks again for a level or a search.
    pub retry: String,
    /// Under the tree while the app's search is out.
    pub searching: String,
    /// Under the tree when the app's search did not answer.
    pub search_failed: String,
    /// The row under an open branch with nothing in it.
    pub empty_branch: String,
    /// Said to a screen reader once a row is moved from the keyboard: `{item}`, `{place}` (from
    /// 1), `{count}` and `{into}`.
    pub moved: String,
    /// What `moved` calls the top level.
    pub top_level: String,
}

impl Default for TreeWords {
    fn default() -> Self {
        Self {
            empty: "Nothing matches.".into(),
            actions: "Actions".into(),
            rename: "Rename {item}".into(),
            loading: "Loading".into(),
            failed: "This level did not load.".into(),
            retry: "Try again".into(),
            searching: "Searching".into(),
            search_failed: "The search did not answer.".into(),
            empty_branch: "Empty".into(),
            moved: "{item} moved to {place} of {count} in {into}".into(),
            top_level: "the top level".into(),
        }
    }
}

/// A count as the words write it, grouped by thousands.
fn grouped(count: usize) -> String {
    crate::numbers::locale_number(count as f64)
}

/// A toggle at a row's end, such as show or lock in an editor's hierarchy, as the web's
/// `TreeRowToggle`: a quiet button with `icon` while the node's `value` is true (set) and
/// `icon_off` (else `icon`) while it is false, named by `label`. It shows while the row is pointed
/// at or has the focus, and stays in view while set. Its press comes back as the response's
/// `toggled`. Tab from the focused row reaches the toggles of that row alone.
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

/// Where a label too long for its row is cut, as the web's `cut`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TreeCut {
    /// An ellipsis at its end.
    #[default]
    End,
    /// Before its tail, the part from its last separator (": ", " - ", " / ", ", ") or its last
    /// words, so a series ("Survey: Sheet 170", "Survey: Sheet 95") stays told apart.
    Middle,
}

/// Whether a rename may keep a name: `None` keeps it, a reason refuses it, as the web's
/// `onRename` answer. Called with the node's id and the name typed.
pub type TreeRenameCheck<'a> = &'a dyn Fn(&str, &str) -> Option<String>;

/// Why a node cannot be chosen, or `None` when it can, as the web's `unavailable`.
pub type TreeUnavailable<'a> = &'a dyn Fn(&TreeNode) -> Option<String>;

/// Which version of a node's children the tree holds, as the web's `childrenVersion`.
pub type TreeChildrenVersion<'a> = &'a dyn Fn(&TreeNode) -> Option<String>;

/// Which things from another part a tree takes, as the web's `accepts`.
pub type TreeAccepts<'a> = &'a dyn Fn(&DragData) -> bool;

/// Which of the tree's own nodes a thing from another part is, as the web's `nodeOf`.
pub type TreeNodeOf<'a> = &'a dyn Fn(&DragData) -> Option<String>;

/// How the app's search over the whole hierarchy stands, as the web's `search` keeps it: the
/// tree asks once for each query ([`TreeResponse::search`]), and the app answers with
/// [`TreeSearch::found`] or [`TreeSearch::failed`].
#[derive(Clone, Debug, Default)]
pub struct TreeSearch {
    asked: Option<String>,
    answer: TreeSearchAnswer,
    trails: Vec<TreeTrail>,
    /// The answers chosen, which keep showing that the branches above them hold a choice.
    seen: Vec<TreeTrail>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum TreeSearchAnswer {
    #[default]
    Waiting,
    Found,
    Failed,
}

impl TreeSearch {
    /// The answer to `query`: each match with its ancestors. An answer to a query no longer asked
    /// is dropped.
    pub fn found(&mut self, query: &str, trails: Vec<TreeTrail>) {
        if self.asked.as_deref() == Some(query) {
            self.trails = trails;
            self.answer = TreeSearchAnswer::Found;
        }
    }

    /// The search for `query` did not answer: the tree offers to try again.
    pub fn failed(&mut self, query: &str) {
        if self.asked.as_deref() == Some(query) {
            self.answer = TreeSearchAnswer::Failed;
        }
    }

    /// The answers the tree knows of: the last query's and those chosen, for a part that names a
    /// choice by its path.
    pub(crate) fn known(&self) -> impl Iterator<Item = &TreeTrail> {
        self.seen.iter().chain(self.trails.iter())
    }

    /// Whether the tree waits on an answer to `query`.
    pub fn waiting(&self, query: &str) -> bool {
        self.asked.as_deref() == Some(query) && self.answer == TreeSearchAnswer::Waiting
    }
}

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
    /// A node dropped in a new place, by a drag or from the keyboard: its id, the branch it goes
    /// into (`None` for the top level), and its place among that branch's nodes once it has left
    /// its old one.
    pub moved: Option<(String, Option<String>, usize)>,
    /// An entry pressed in a row's menu, from its button or a right-click: the node's id and the
    /// entry's index.
    pub action: Option<(String, usize)>,
    /// The lazy nodes whose children the tree asks for, each once ([`Tree::lazy`]): the app
    /// brings them and puts them in its loads as done, or as failed.
    pub load: Vec<String>,
    /// The query the app's search is asked to answer ([`Tree::search`]).
    pub search: Option<String>,
    /// A thing from another part let go on the tree ([`Tree::drops`]): the thing, the branch it
    /// goes into (`None` for the top level) and its place among the branch's nodes.
    pub dropped: Option<(DragData, Option<String>, usize)>,
    /// What a move from the keyboard said to a screen reader.
    pub said: Option<String>,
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

/// Where a node lands: the branch it goes into (`None` for the top level) and its place among
/// the children it joins, counted without it.
type Target = (Option<String>, usize);

/// The children of a branch, or the top level for `None`, as far as they are known.
fn level_in<'a>(nodes: &'a [TreeNode], into: Option<&str>, loads: Option<&'a TreeLoads>) -> Option<&'a [TreeNode]> {
    match into {
        None => Some(nodes),
        Some(id) => tree_children(node_in(nodes, id, loads)?, loads),
    }
}

/// A node's parent (`None` for the top level) and its place among its parent's children.
fn place_in(nodes: &[TreeNode], id: &str, loads: Option<&TreeLoads>) -> Option<(Option<String>, usize)> {
    let above = ancestors_in(nodes, id, loads)?;
    let parent = above.last().cloned();
    let index = level_in(nodes, parent.as_deref(), loads)?
        .iter()
        .position(|n| n.id == id)?;
    Some((parent, index))
}

/// The rows of a level a node is counted among: the others of its band, or every other without a
/// band.
fn peers<'n>(level: &'n [TreeNode], id: Option<&str>, band: Option<&str>, order: &TreeOrder) -> Vec<&'n TreeNode> {
    level
        .iter()
        .filter(|n| Some(n.id.as_str()) != id && (band.is_none() || order.band.map(|b| b(n)) == band))
        .collect()
}

fn band_of(nodes: &[TreeNode], id: Option<&str>, order: &TreeOrder, loads: Option<&TreeLoads>) -> Option<&'static str> {
    let band = order.band?;
    node_in(nodes, id?, loads).map(band)
}

/// A node's parent and its place among its parent's children, counted among its band.
fn place_band(
    nodes: &[TreeNode],
    id: &str,
    loads: Option<&TreeLoads>,
    order: &TreeOrder,
) -> Option<(Option<String>, usize)> {
    let (parent, index) = place_in(nodes, id, loads)?;
    let Some(band) = band_of(nodes, Some(id), order, loads) else {
        return Some((parent, index));
    };
    let level = level_in(nodes, parent.as_deref(), loads).unwrap_or_default();
    let at = peers(level, None, Some(band), order).iter().position(|n| n.id == id)?;
    Some((parent, at))
}

/// Whether a node may be moved to a place, as sokkel-ui's `canMoveTo`: never into itself or
/// below itself, and never to where it already is; in a sorted tree, never within its own level.
fn can_move_to(nodes: &[TreeNode], id: &str, target: &Target, loads: Option<&TreeLoads>, order: &TreeOrder) -> bool {
    if target.0.as_deref() == Some(id) {
        return false;
    }
    let Some(place) = place_band(nodes, id, loads, order) else {
        return false;
    };
    if let Some(into) = &target.0
        && ancestors_in(nodes, into, loads).is_some_and(|above| above.iter().any(|a| a == id))
    {
        return false;
    }
    if order.sorted && place.0 == target.0 {
        return false;
    }
    !(place.0 == target.0 && place.1 == target.1)
}

/// The way a key moves a node: a place up or down its level, into the branch above it, or out
/// beside its parent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum KeyMove {
    Up,
    Down,
    In,
    Out,
}

/// Where a node goes on a key, as sokkel-ui's `treeKeyTarget`, or `None` when it cannot go that
/// way. Under an order it steps among its band, goes in at its band's end, and out beside its
/// parent when they share a band, else to its band's start; in a sorted tree it only goes in and
/// out, at its band's end.
fn key_target(
    nodes: &[TreeNode],
    id: &str,
    by: KeyMove,
    loads: Option<&TreeLoads>,
    order: &TreeOrder,
) -> Option<Target> {
    let whole = place_in(nodes, id, loads)?;
    let place = place_band(nodes, id, loads, order)?;
    let band = band_of(nodes, Some(id), order, loads);
    let level = level_in(nodes, place.0.as_deref(), loads).unwrap_or_default();
    let count = peers(level, None, band, order).len();
    match by {
        KeyMove::Up => (!order.sorted && place.1 > 0).then(|| (place.0.clone(), place.1 - 1)),
        KeyMove::Down => (!order.sorted && place.1 + 1 < count).then(|| (place.0.clone(), place.1 + 1)),
        KeyMove::In => {
            let above = level.get(whole.1.checked_sub(1)?)?;
            if !above.is_branch() {
                return None;
            }
            let inside = tree_children(above, loads)?;
            Some((Some(above.id.clone()), peers(inside, Some(id), band, order).len()))
        }
        KeyMove::Out => {
            let parent_id = place.0.clone()?;
            let parent = place_band(nodes, &parent_id, loads, order)?;
            if order.sorted {
                let outer = level_in(nodes, parent.0.as_deref(), loads).unwrap_or_default();
                return Some((parent.0, peers(outer, Some(id), band, order).len()));
            }
            let above = node_in(nodes, &parent_id, loads);
            let together = band.is_none() || above.and_then(|a| order.band.map(|b| b(a))) == band;
            Some((parent.0, if together { parent.1 + 1 } else { 0 }))
        }
    }
}

/// The separators a label's end is kept from with a middle cut, the last one found.
const TAIL_SEPARATORS: [&str; 7] = [": ", " - ", " \u{2013} ", " \u{2014} ", " / ", ", ", " | "];
/// The longest end kept whole from a separator or a word; past it, the end keeps its last
/// `TAIL_CHARS` characters.
const TAIL_MAX: usize = 24;
const TAIL_CHARS: usize = 12;
/// The head's least room in a middle cut, in px: a row too narrow to keep the whole tail beside it
/// cuts at the end.
const HEAD_MIN: f32 = 24.0;
/// The fewest characters of the head a middle cut keeps.
const HEAD_MIN_CHARS: usize = 4;

/// Where a middle cut splits a label, as sokkel-ui's `labelTail`, in bytes: the part from its last
/// separator on, when that is short; else its last words. 0 keeps it whole.
pub fn label_tail(label: &str) -> usize {
    let chars: Vec<(usize, char)> = label.char_indices().collect();
    let length = chars.len();
    let char_at = |byte: usize| chars.iter().position(|(b, _)| *b == byte).unwrap_or(length);
    let at = TAIL_SEPARATORS
        .iter()
        .filter_map(|separator| label.rfind(separator))
        .max();
    if let Some(at) = at
        && at > 0
        && length - char_at(at) <= TAIL_MAX
    {
        return at;
    }
    // from the start of the word the last TAIL_CHARS characters begin in, so no word is split
    let cut = length.saturating_sub(TAIL_CHARS);
    let cut_byte = chars.get(cut).map_or(label.len(), |(b, _)| *b);
    let word = if label[cut_byte..].starts_with(' ') {
        Some(cut_byte)
    } else {
        label[..cut_byte].rfind(' ')
    }
    .filter(|w| *w > 0);
    match word {
        None => label.rfind(' ').unwrap_or(0),
        Some(word) if length - char_at(word) <= TAIL_MAX => word,
        Some(_) => cut_byte,
    }
}

/// Where a middle cut may start its tail, longest first, as sokkel-ui's `tailStarts`: the split,
/// then each word after it.
pub fn tail_starts(label: &str, from: usize) -> Vec<usize> {
    let mut starts = vec![from];
    let mut at = from + 1;
    while at < label.len() {
        match label[at..].find(' ') {
            Some(found) if at + found < label.len() - 1 => {
                starts.push(at + found);
                at += found + 1;
            }
            _ => break,
        }
    }
    starts
}

/// Every case-blind occurrence of the query in a text, as byte ranges, as the web's
/// `literalRanges`.
fn literal_ranges(text: &str, query: &str) -> Vec<Range<usize>> {
    let needle = query.trim().to_lowercase();
    let lower = text.to_lowercase();
    if needle.is_empty() || lower.len() != text.len() {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(at) = lower[from..].find(&needle).map(|at| at + from) {
        out.push(at..at + needle.len());
        from = at + needle.len();
    }
    out
}

/// A node's menu, or `None` for a node without one.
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

/// What is being dragged over the tree: one of its own nodes, or a thing from another part.
#[derive(Clone, Debug)]
enum Moving {
    Node(String),
    Thing(DragData),
}

/// A closed branch a row is dragged over opens after this long, so a row can be moved deep in one
/// drag.
const OPEN_AFTER: f64 = 0.6;

/// A note under the tree: the app's search out or refused, or nothing matching.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Note {
    Searching,
    SearchFailed,
    Empty,
}

/// A tree of nodes. A branch opens from its chevron or from Right on it (and, with
/// [`Tree::open_on_choose`], by choosing it); Left shuts it or goes to its parent; Up, Down, Home
/// and End walk the rows. With a query the rows matching it and those above them show, every
/// branch among them open, the match marked.
///
/// [`Tree::new`] chooses one row at a time; [`Tree::multiple`] several, with a checkbox on each
/// row, or, with [`TreeSelectionBehavior::Replace`], as an editor's hierarchy does: a press
/// chooses its row alone, Cmd (Ctrl) adds or takes away one, and Shift (with a press or the arrows)
/// chooses the run from the last row pressed, in the order shown. `rename` renames a row in place
/// by a double-click or F2 (or [`Tree::begin_rename`] from a menu), and `row_toggles` puts toggles
/// such as show and lock at each row's end.
///
/// The tree is one stop in the tab order (the focused row, else the first), then that row's
/// toggles. For a hierarchy too large to hand over at once, [`Tree::lazy`] loads a level when it
/// is first opened and [`Tree::search`] asks the app to answer a query over the whole of it.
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
    loads: Option<&'a mut TreeLoads>,
    version: Option<TreeChildrenVersion<'a>>,
    search: Option<&'a mut TreeSearch>,
    trails: &'a [TreeTrail],
    unavailable: Option<TreeUnavailable<'a>>,
    open_on_choose: bool,
    cut: TreeCut,
    drops: bool,
    accepts: Option<TreeAccepts<'a>>,
    node_of: Option<TreeNodeOf<'a>>,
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
            loads: None,
            version: None,
            search: None,
            trails: &[],
            unavailable: None,
            open_on_choose: false,
            cut: TreeCut::End,
            drops: false,
            accepts: None,
            node_of: None,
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

    /// Rows dragged to another place, where `can_move` lets them go, or moved from the keyboard
    /// with Alt (Option) and the arrows: Up and Down a place in the level, Right into the branch
    /// above, Left out beside the parent. The move comes back as the response's `moved`, for the
    /// caller to keep; a move from the keyboard is said in `words.moved`.
    pub fn movable(mut self, can_move: CanMove<'a>) -> Self {
        self.movable = Some(can_move);
        self
    }

    /// A menu on each row that has one, as the web's `actions`: a 24 button at the row's end, 4
    /// from it, seen while the row is pointed at or its menu is open, and the same menu on a
    /// right-click on the row; the press comes back as the response's `action`.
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

    /// Lazy levels, as the web's `loadChildren`: a node marked [`TreeNode::has_children`] asks for
    /// its children the first time it is opened ([`TreeResponse::load`]), a loading row under it
    /// meanwhile; the app puts what came back into `loads` as [`TreeLoad::Done`], or
    /// [`TreeLoad::Failed`] for a row that offers to try again.
    pub fn lazy(mut self, loads: &'a mut TreeLoads) -> Self {
        self.loads = Some(loads);
        self
    }

    /// Which version of a node's children the tree holds, as the web's `childrenVersion`: once
    /// it is another than the one a level was loaded at, the level is dropped and loads again.
    pub fn children_version(mut self, version: TreeChildrenVersion<'a>) -> Self {
        self.version = Some(version);
        self
    }

    /// The app's search over the whole hierarchy, as the web's `search`: a query asks it once
    /// ([`TreeResponse::search`]), and its answers are listed each with its trail; choosing one
    /// opens the tree down to it once the query is cleared.
    pub fn search(mut self, search: &'a mut TreeSearch) -> Self {
        self.search = Some(search);
        self
    }

    /// Where chosen nodes not loaded yet sit, so the branches above them show that they hold a
    /// choice, as the web's `trails`.
    pub fn trails(mut self, trails: &'a [TreeTrail]) -> Self {
        self.trails = trails;
        self
    }

    /// Why a node cannot be chosen, as the web's `unavailable`: its row is shut, quiet with the
    /// reason at its end, never chosen; its branch still opens.
    pub fn unavailable(mut self, unavailable: TreeUnavailable<'a>) -> Self {
        self.unavailable = Some(unavailable);
        self
    }

    /// Choosing a closed branch opens it, by a press or Enter, as a file tree opens the folder it
    /// shows; its chevron still closes it.
    pub fn open_on_choose(mut self, open: bool) -> Self {
        self.open_on_choose = open;
        self
    }

    /// Where a label too long for its row is cut.
    pub fn cut(mut self, cut: TreeCut) -> Self {
        self.cut = cut;
        self
    }

    /// Takes things from other parts, as the web's `onDrop`: a [`DragData`] dragged by the pointer
    /// (egui's drag payload) or carried from the keyboard, let go into a branch or beside a row,
    /// comes back as the response's `dropped`. `accepts` says which things it takes (every one
    /// without it), and `node_of` which of the tree's own nodes a thing is, which then moves as a
    /// dragged row does.
    pub fn drops(mut self, accepts: Option<TreeAccepts<'a>>, node_of: Option<TreeNodeOf<'a>>) -> Self {
        self.drops = true;
        self.accepts = accepts;
        self.node_of = node_of;
        self
    }

    pub fn show(mut self, ui: &mut Ui) -> TreeResponse {
        let t = tokens(ui.ctx());
        let mut response = TreeResponse::default();
        let needle = self.query.trim().to_owned();
        let remote = self.search.is_some() && !needle.is_empty();
        // the app's search is asked once for each query
        if remote
            && let Some(search) = self.search.as_deref_mut()
            && search.asked.as_deref() != Some(needle.as_str())
        {
            search.asked = Some(needle.clone());
            search.answer = TreeSearchAnswer::Waiting;
            response.search = Some(needle.clone());
        }
        // children loaded at a version the node has since moved on from are dropped, and load again
        if let (Some(loads), Some(version)) = (self.loads.as_deref_mut(), self.version) {
            let view: &TreeLoads = loads;
            let stale: Vec<String> = view
                .iter()
                .filter_map(|(id, load)| {
                    let held = match load {
                        TreeLoad::Loading => return None,
                        TreeLoad::Done { version, .. } | TreeLoad::Failed { version } => version,
                    };
                    let node = node_in(self.nodes, id, Some(view))?;
                    (version(node) != *held).then(|| id.clone())
                })
                .collect();
            for id in stale {
                loads.remove(&id);
            }
        }
        // the first choice, and one that changes from outside, opens the levels above it and is
        // scrolled to, once the tree holds the node: a choice not loaded yet is opened to when it
        // arrives
        let choice_key = self.id.with("choice");
        let shown_key = self.id.with("choice-shown");
        let choice = match &self.selected {
            Chosen::One(one) => one.as_deref().map(str::to_owned),
            Chosen::Many(_) => None,
        };
        let last_choice: Option<String> = ui.data(|d| d.get_temp(choice_key));
        if choice != last_choice {
            match &choice {
                None => ui.data_mut(|d| d.remove::<String>(choice_key)),
                Some(id) => {
                    if let Some(above) = ancestors_in(self.nodes, id, self.loads.as_deref()) {
                        self.open.extend(above);
                        ui.data_mut(|d| {
                            d.insert_temp(choice_key, id.clone());
                            d.insert_temp(shown_key, id.clone());
                        });
                    }
                }
            }
        }
        let loads: Option<&TreeLoads> = self.loads.as_deref();
        let search: Option<&TreeSearch> = self.search.as_deref();
        let matches = (!needle.is_empty() && !remote).then(|| matches_in(self.nodes, &needle, loads));
        let rows: Vec<TreeRow> = if remote {
            search
                .map(|s| {
                    s.trails
                        .iter()
                        .map(|trail| TreeRow {
                            node: &trail.node,
                            level: 1,
                            parent: None,
                            status: None,
                            trail: Some(trail),
                        })
                        .collect()
                })
                .unwrap_or_default()
        } else {
            visible_rows_in(self.nodes, self.open, matches.as_ref(), loads)
        };
        // every open lazy node in view asks for its children once
        let ask: Vec<String> = rows
            .iter()
            .filter(|r| r.status == Some(TreeStatus::Loading) && loads.is_some_and(|l| !l.contains_key(&r.node.id)))
            .map(|r| r.node.id.clone())
            .collect();
        let note = if remote {
            match search.map(|s| (s.answer, s.trails.is_empty())) {
                Some((TreeSearchAnswer::Waiting, true)) => Some(Note::Searching),
                Some((TreeSearchAnswer::Failed, _)) => Some(Note::SearchFailed),
                Some((TreeSearchAnswer::Found, true)) => Some(Note::Empty),
                _ => None,
            }
        } else if !needle.is_empty() && rows.is_empty() {
            Some(Note::Empty)
        } else {
            None
        };
        // the rows that are nodes, which the keys walk; a status row stands between them
        let items: Vec<usize> = (0..rows.len()).filter(|i| rows[*i].status.is_none()).collect();
        // the tree's one tab stop: the row focused last while it is drawn, else the first
        let current_key = self.id.with("current");
        let current: Option<String> = ui.data(|d| d.get_temp(current_key));
        let stop = items
            .iter()
            .copied()
            .find(|i| current.as_deref() == Some(rows[*i].node.id.as_str()))
            .or(items.first().copied());
        let many = matches!(self.selected, Chosen::Many(_));
        let boxed = many && self.behavior == TreeSelectionBehavior::Toggle;
        // the branches holding a choice below them, whose box shows a dash
        let holding: HashSet<String> = match &self.selected {
            Chosen::Many(many) if boxed => {
                let chosen: HashSet<&str> = many.iter().map(String::as_str).collect();
                let mut out = HashSet::new();
                holding_in(self.nodes, &chosen, loads, &mut out);
                let seen = search.map(|s| s.seen.as_slice()).unwrap_or_default();
                for trail in self.trails.iter().chain(seen) {
                    if chosen.contains(trail.node.id.as_str()) {
                        out.extend(trail.ancestors.iter().map(|a| a.id.clone()));
                    }
                }
                out
            }
            _ => HashSet::new(),
        };
        let rename_key = self.id.with("renaming");
        let mut renaming: Option<Renaming> = ui.data(|d| d.get_temp(rename_key));
        let anchor_key = self.id.with("anchor");
        let mut anchor: Option<String> = ui.data(|d| d.get_temp(anchor_key));
        let reveal_key = self.id.with("reveal");
        let mut reveal: Option<String> = ui.data(|d| d.get_temp(reveal_key));
        let height = 32.0;
        let width = ui.available_width();
        let radius = t.radius("md");
        let mut toggles: Vec<String> = Vec::new();
        let mut opens: Vec<String> = Vec::new();
        let mut retries: Vec<String> = Vec::new();
        let mut focus_row: Option<usize> = None;
        let mut any_focus = None;
        // a press on a row: its index, how it was pressed, and whether it chooses (a press, Enter or
        // Space) rather than extends a run from the keys
        let mut pressed: Option<(usize, RangePress, bool)> = None;
        let mut rename_row: Option<usize> = None;
        let mut refusal_at: Option<(egui::Rect, String)> = None;
        let spacing = ui.spacing().item_spacing.y;
        ui.spacing_mut().item_spacing.y = 0.0;
        let drag_id = self.id.with("dragging");
        let mut dragging: Option<String> = ui.data(|d| d.get_temp(drag_id));
        let mut rects: Vec<egui::Rect> = Vec::with_capacity(rows.len());
        let muted = t.color("muted-foreground");
        for (index, row) in rows.iter().enumerate() {
            let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
            rects.push(rect);
            let indent = rect.left() + (row.level - 1) as f32 * 16.0 + 4.0;
            let center = rect.center().y;
            if let Some(status) = row.status {
                let place = self.id.with(("status", &row.node.id));
                if status_row(ui, &t, &self.words, rect, indent, status, place) {
                    retries.push(row.node.id.clone());
                }
                continue;
            }
            let id = self.id.with(&row.node.id);
            let movable = self.movable.is_some() && row.trail.is_none();
            // one stop in the tab order: the focused row, else the first
            let focusable = stop == Some(index) || ui.memory(|m| m.has_focus(id));
            // only the rows in view, and a few rows round it, are drawn, as the web's window:
            // the others hold their place, save the tree's stop, a row being renamed or dragged
            if !ui.is_rect_visible(rect.expand(height * 4.0))
                && !focusable
                && dragging.as_deref() != Some(row.node.id.as_str())
                && renaming.as_ref().is_none_or(|r| r.id != row.node.id)
            {
                continue;
            }
            let mut sense = if movable {
                Sense::CLICK | Sense::DRAG
            } else {
                Sense::CLICK
            };
            if focusable {
                sense |= Sense::FOCUSABLE;
            }
            let hit = ui.interact(rect, id, sense);
            if hit.drag_started() && movable {
                dragging = Some(row.node.id.clone());
            }
            let branch = row.trail.is_none() && row.node.is_branch();
            let expanded = branch && (matches.is_some() || self.open.contains(&row.node.id));
            let chosen = self.selected.has(&row.node.id);
            let shut = self.unavailable.and_then(|why| why(row.node));
            // a chosen row is washed save in a tree of boxes, where its box is ticked
            let washed = chosen && !boxed;
            hit.widget_info(|| {
                let mut info =
                    egui::WidgetInfo::selected(egui::Role::TreeItem, shut.is_none(), chosen, &row.node.label);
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
            // the dragged row fades in its place
            let mut painter = ui.painter().clone();
            if dragging.as_deref() == Some(row.node.id.as_str()) && ui.input(|i| i.pointer.is_decidedly_dragging()) {
                painter.set_opacity(0.4);
            }
            if washed {
                let wash = if hit.hovered() { 0.18 } else { 0.12 };
                painter.rect_filled(rect, radius, t.color_at("primary", wash));
            } else if hit.hovered() {
                painter.rect_filled(rect, radius, t.color("hover"));
            }
            super::focus_ring_inset(&painter, &t, rect, radius, &hit);
            let mut x = indent;
            if branch {
                let chevron = egui::Rect::from_center_size(pos2(x + 10.0, center), vec2(20.0, 20.0));
                // out of the tab order: the row's Right and Left open and shut it
                let tap = ui.interact(chevron, id.with("chevron"), Sense::CLICK);
                let color = if tap.hovered() || hit.hovered() {
                    t.color("foreground")
                } else {
                    muted
                };
                let icon = if expanded {
                    Icon::ChevronDown
                } else {
                    Icon::ChevronRight
                };
                icons::paint(&painter, chevron.center(), icon, 14.0, color);
                if tap.clicked() && matches.is_none() {
                    toggles.push(row.node.id.clone());
                }
            }
            x += 20.0 + 6.0;
            let icon = if expanded {
                row.node.open_icon.or(row.node.icon)
            } else {
                row.node.icon
            };
            if let Some(icon) = icon {
                icons::paint(&painter, pos2(x + 8.0, center), icon, 16.0, muted);
                x += 16.0 + 6.0;
            }
            // the box: a press on it flips it, as Cmd (Ctrl) does
            let mut box_hit = false;
            if boxed {
                let mark = egui::Rect::from_min_size(pos2(x, center - 8.0), vec2(16.0, 16.0));
                let mixed = !chosen && holding.contains(&row.node.id);
                super::choice::paint_check_box(&painter, &t, mark, chosen || mixed, mixed, shut.is_none() || chosen);
                box_hit = hit.clicked() && hit.interact_pointer_pos().is_some_and(|p| mark.expand(2.0).contains(p));
                x += 16.0 + 6.0;
            }
            let menu = if row.trail.is_none() {
                self.actions.and_then(|actions| actions(row.node))
            } else {
                None
            };
            // the menu's button stands over the row's end, 4 in; it takes room (the toggles moved
            // 24 over for it, as the web's `mr-6`) only while it shows
            let mut right = rect.right() - 8.0;
            let row_lit = hit.hovered() || hit.has_focus();
            let mut fading = false;
            if let Some(items) = &menu {
                let button = egui::Rect::from_center_size(pos2(rect.right() - 4.0 - 12.0, center), vec2(24.0, 24.0));
                // out of the tab order, as the web's; a right-click on the row opens the same menu
                let trigger = super::finger_hit(ui, button, id.with("actions"), Sense::CLICK);
                trigger.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &self.words.actions));
                let open = egui::Popup::is_id_open(ui.ctx(), trigger.id.with("menu"));
                if hit.hovered() || trigger.hovered() || open || hit.has_focus() {
                    if trigger.hovered() || open {
                        painter.rect_filled(button, t.radius("sm"), t.color("hover"));
                    }
                    icons::paint(&painter, button.center(), Icon::Ellipsis, 16.0, muted);
                }
                if let Some(chosen) = DropdownMenu::new(items).end(true).width(192.0).show(&trigger) {
                    response.action = Some((row.node.id.clone(), chosen));
                }
                if let Some(chosen) = DropdownMenu::new(items).width(192.0).context(true).show(&hit) {
                    response.action = Some((row.node.id.clone(), chosen));
                }
                // while it shows it moves the toggles 24 over for it; without toggles the row's
                // words keep their whole width and fade out under it, as the web's mask
                if hit.hovered() || trigger.hovered() || open || hit.has_focus() {
                    if self.toggles.is_empty() || row.trail.is_some() {
                        fading = true;
                    } else {
                        right -= 24.0;
                    }
                }
            }
            // the row's toggles, last first from its end: an unset one only while the row is lit;
            // in the tab order on the focused row alone
            let side = t.density("control-xs");
            if row.trail.is_none() {
                for toggle in self.toggles.iter().rev() {
                    let on = (toggle.value)(row.node);
                    let place = egui::Rect::from_min_size(pos2(right - side, center - side / 2.0), vec2(side, side));
                    right -= side;
                    let tap_id = id.with(("toggle", toggle.id));
                    let sense = if focusable || ui.memory(|m| m.has_focus(tap_id)) {
                        Sense::click()
                    } else {
                        Sense::CLICK
                    };
                    let tap = ui.interact(place, tap_id, sense);
                    tap.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, toggle.label));
                    if on || row_lit || tap.hovered() || tap.has_focus() {
                        if tap.hovered() {
                            painter.rect_filled(place, t.radius("md"), t.color("hover"));
                        }
                        let glyph = if on {
                            toggle.icon
                        } else {
                            toggle.icon_off.unwrap_or(toggle.icon)
                        };
                        let ink = if tap.hovered() { t.color("foreground") } else { muted };
                        icons::paint(&painter, place.center(), glyph, 14.0, ink);
                        super::focus_ring(&painter, &t, place, t.radius("md"), &tap);
                    }
                    if tap.clicked() {
                        response.toggled = Some((row.node.id.clone(), toggle.id.to_owned(), !on));
                    }
                }
                if !self.toggles.is_empty() {
                    right -= 6.0;
                }
            }
            // the row's words, from here to the label, fade out at their end while its menu shows
            let words_end = right;
            let words_from = painter.add(egui::Shape::Noop);
            if let Some((color, _)) = &row.node.dot {
                right -= 6.0;
                painter.circle_filled(pos2(right + 3.0, center), 3.0, *color);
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
                painter.galley(pos2(right, center - galley.size().y / 2.0), galley, muted);
                right -= 6.0;
            }
            if let Some((icon, said)) = &row.node.meta_icon {
                let place = egui::Rect::from_min_size(pos2(right - 14.0, center - 7.0), vec2(14.0, 14.0));
                icons::paint(&painter, place.center(), *icon, 14.0, muted);
                ui.interact(place, id.with(("meta", &row.node.id)), Sense::hover())
                    .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, said));
                right -= 14.0 + 6.0;
            }
            // a shut row's reason at its end, at most half the row
            if let Some(reason) = &shut {
                let room = ((right - x) / 2.0).max(1.0);
                let galley = WidgetText::from(TextRole::Help.rich(&t, reason)).into_galley(
                    ui,
                    Some(TextWrapMode::Truncate),
                    room,
                    TextRole::Help.font(&t),
                );
                right -= galley.size().x;
                painter.galley(pos2(right, center - galley.size().y / 2.0), galley, muted);
                right -= 6.0;
            }
            // the label's ink and weight: the chosen row's primary ink and medium weight, which the
            // rename field keeps too, as the web's input inherits its row's color and font
            let ink = if washed {
                t.color("primary-ink")
            } else if shut.is_some() && !chosen {
                muted
            } else {
                t.color("foreground")
            };
            let weight = washed.then(|| t.weight(crate::Weight::Medium));
            let is_renaming = renaming.as_ref().is_some_and(|r| r.id == row.node.id);
            if is_renaming && let Some(state) = renaming.as_mut() {
                let field = egui::Rect::from_min_max(pos2(x, center - 12.0), pos2(right.max(x + 48.0), center + 12.0));
                let name = self.words.rename.replace("{item}", &row.node.label);
                let face = (ink, weight.unwrap_or(400.0));
                let (kept, dropped) = rename_field(ui, &t, field, id.with("rename"), state, &name, face);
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
                let trail = row.trail.map(|trail| {
                    trail
                        .ancestors
                        .iter()
                        .map(|a| a.label.as_str())
                        .collect::<Vec<_>>()
                        .join(" / ")
                });
                let room = (right - x).max(1.0);
                let label_room = if trail.is_some() { room * 2.0 / 3.0 } else { room };
                let label = Label {
                    text: &row.node.label,
                    needle: &needle,
                    weight,
                    ink,
                };
                let (drawn, mut short) = label.paint(ui, &t, &painter, pos2(x, center), label_room, self.cut);
                if let Some(trail) = &trail {
                    let left = x + drawn + 6.0;
                    let galley = WidgetText::from(TextRole::Help.rich(&t, trail)).into_galley(
                        ui,
                        Some(TextWrapMode::Truncate),
                        (right - left).max(1.0),
                        TextRole::Help.font(&t),
                    );
                    short |= galley.elided;
                    painter.galley(pos2(left, center - galley.size().y / 2.0), galley, muted);
                }
                // a label cut short gives its whole text on hover and keyboard focus; one that fits
                // gives none
                if short {
                    let whole = match &trail {
                        Some(trail) => format!("{} \u{2014} {trail}", row.node.label),
                        None => row.node.label.clone(),
                    };
                    super::tooltip(hit.clone(), whole);
                }
                if fading {
                    let words_to = painter.add(egui::Shape::Noop);
                    fade_out(
                        ui.ctx(),
                        &painter,
                        (words_from, words_to),
                        egui::Rangef::new(words_end - 48.0, words_end - 28.0),
                    );
                }
            }
            if hit.double_clicked() && !is_renaming && row.trail.is_none() {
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
                    pressed = Some((index, how, true));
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
        // the note under the rows: the search out or refused, or nothing matching
        let search_again = note.is_some_and(|note| note_row(ui, &t, &self.words, note, self.id.with("note")));
        let searching = matches.is_some() || remote;
        let order = self.order;
        let nodes = self.nodes;
        // what is dragged over the tree: one of its rows, or a thing from another part
        let outside = if self.drops && dragging.is_none() && !searching {
            egui::DragAndDrop::payload::<DragData>(ui.ctx())
                .map(|data| (*data).clone())
                .filter(|data| self.accepts.is_none_or(|takes| takes(data)))
        } else {
            None
        };
        let moving: Option<Moving> = if let Some(from) = dragging.clone() {
            Some(Moving::Node(from))
        } else if let Some(data) = outside.clone() {
            match self.node_of.and_then(|of| of(&data)) {
                Some(id) if self.movable.is_some() && node_in(nodes, &id, loads).is_some() => Some(Moving::Node(id)),
                Some(_) => None,
                None => Some(Moving::Thing(data)),
            }
        } else {
            None
        };
        let over_tree = |p: egui::Pos2| {
            let (Some(first), Some(last)) = (rects.first(), rects.last()) else {
                return false;
            };
            p.x >= first.left() && p.x <= first.right() && p.y >= first.top() && p.y <= last.bottom() + height
        };
        if let Some(moving) = moving.filter(|_| !searching) {
            let pointer = ui.input(|i| i.pointer.interact_pos());
            let from: Option<&str> = match &moving {
                Moving::Node(id) => Some(id.as_str()),
                Moving::Thing(_) => None,
            };
            let band = band_of(nodes, from, &order, loads);
            let allowed = |into: Option<&str>| match (from, self.movable) {
                (Some(id), Some(can_move)) => can_move(id, into),
                (Some(_), None) => false,
                (None, _) => true,
            };
            // where it lands: into a branch at its end, beside a row in that row's level, or at the
            // top level's end on the tree's own ground under the rows
            let landing = pointer.filter(|p| over_tree(*p)).and_then(|p| {
                let Some(at) = rects.iter().position(|r| r.contains(p)) else {
                    let last = rects.last()?;
                    let target = (None, peers(nodes, from, band, &order).len());
                    let fits = from.is_none_or(|id| can_move_to(nodes, id, &target, loads, &order));
                    return (p.y > last.bottom() && allowed(None) && fits).then_some((target, None));
                };
                let onto = &rows[at];
                if onto.status.is_some() || from == Some(onto.node.id.as_str()) {
                    return None;
                }
                // a row the dragged one may go into takes a drop inside, as a branch does
                let branch = onto.node.is_branch() || (from.is_some() && allowed(Some(&onto.node.id)));
                let part = drop_part(p.y, rects[at].top(), rects[at].height(), branch);
                let into = if part == TreeDropPart::Inside {
                    Some(onto.node.id.clone())
                } else {
                    onto.parent.map(str::to_owned)
                };
                if !allowed(into.as_deref()) {
                    return None;
                }
                let others = level_in(nodes, into.as_deref(), loads)
                    .map(|level| peers(level, from, band, &order))
                    .unwrap_or_default();
                let index = if part == TreeDropPart::Inside {
                    others.len()
                } else {
                    if order.sorted {
                        return None;
                    }
                    let place = others.iter().position(|n| n.id == onto.node.id)?;
                    if part == TreeDropPart::Before { place } else { place + 1 }
                };
                let target = (into, index);
                if let Some(id) = from
                    && !can_move_to(nodes, id, &target, loads, &order)
                {
                    return None;
                }
                Some((target, Some((at, part))))
            });
            // a closed branch held inside opens after a moment
            let hold_key = self.id.with("hold");
            match landing.as_ref().and_then(|l| l.1) {
                Some((at, TreeDropPart::Inside)) if !self.open.contains(&rows[at].node.id) => {
                    let now = ui.input(|i| i.time);
                    let held: Option<(String, f64)> = ui.data(|d| d.get_temp(hold_key));
                    match held {
                        Some((id, since)) if id == rows[at].node.id => {
                            if now - since >= OPEN_AFTER {
                                opens.push(id);
                                ui.data_mut(|d| d.remove::<(String, f64)>(hold_key));
                            } else {
                                ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(
                                    OPEN_AFTER - (now - since),
                                ));
                            }
                        }
                        _ => {
                            ui.data_mut(|d| d.insert_temp(hold_key, (rows[at].node.id.clone(), now)));
                            ui.ctx()
                                .request_repaint_after(std::time::Duration::from_secs_f64(OPEN_AFTER));
                        }
                    }
                }
                _ => ui.data_mut(|d| d.remove::<(String, f64)>(hold_key)),
            }
            match landing.as_ref().map(|l| l.1) {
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
                if let Some(((into, place), _)) = landing {
                    match moving {
                        Moving::Node(id) => response.moved = Some((id, into, place)),
                        Moving::Thing(data) => response.dropped = Some((data, into, place)),
                    }
                    if outside.is_some() {
                        egui::DragAndDrop::clear_payload(ui.ctx());
                    }
                }
                dragging = None;
            }
        } else if dragging.is_some() && ui.input(|i| i.pointer.any_released()) {
            dragging = None;
        }
        ui.data_mut(|d| match &dragging {
            Some(id) => {
                d.insert_temp(drag_id, id.clone());
            }
            None => d.remove::<String>(drag_id),
        });
        // a thing carried from the keyboard lands in a branch, or at the top level's end: the
        // tree's own ground first, then each branch shown
        if (self.drops || self.node_of.is_some()) && !searching && !rects.is_empty() {
            let takes = |data: &DragData| self.accepts.is_none_or(|takes| takes(data));
            let mut places: Vec<(Option<usize>, CarryAt)> =
                vec![(None, carry_target(ui.ctx(), self.id.with("carry"), takes))];
            for (index, row) in rows.iter().enumerate() {
                if row.status.is_none() && row.node.is_branch() {
                    places.push((
                        Some(index),
                        carry_target(ui.ctx(), self.id.with(("carry", &row.node.id)), takes),
                    ));
                }
            }
            for (at, carry) in places {
                let into = at.map(|i| rows[i].node.id.clone());
                if carry.over {
                    let place = match at {
                        Some(i) => rects[i],
                        None => egui::Rect::from_min_max(rects[0].min, rects[rects.len() - 1].max),
                    };
                    ui.painter().rect_stroke(
                        place,
                        radius,
                        egui::Stroke::new(2.0, t.color("ring")),
                        egui::StrokeKind::Inside,
                    );
                }
                if let Some(data) = carry.dropped {
                    let mine = self
                        .node_of
                        .and_then(|of| of(&data))
                        .filter(|id| self.movable.is_some() && node_in(nodes, id, loads).is_some());
                    let from = mine.as_deref();
                    let band = band_of(nodes, from, &order, loads);
                    let count = level_in(nodes, into.as_deref(), loads)
                        .map(|level| peers(level, from, band, &order).len())
                        .unwrap_or(0);
                    let target = (into.clone(), count);
                    match mine {
                        Some(id) => {
                            if can_move_to(nodes, &id, &target, loads, &order)
                                && self.movable.is_some_and(|can| can(&id, into.as_deref()))
                            {
                                response.moved = Some((id, target.0, target.1));
                            }
                        }
                        None if self.drops => response.dropped = Some((data, target.0, target.1)),
                        None => {}
                    }
                }
            }
        }
        // the keys walk the row with the focus; a renaming row's field takes them
        let renaming_now = renaming.as_ref().map(|r| r.id.clone());
        let mut key_move: Option<(usize, KeyMove)> = None;
        if let Some(index) = any_focus.filter(|i| renaming_now.as_deref() != Some(rows[*i].node.id.as_str())) {
            let row = &rows[index];
            let at = items.iter().position(|i| *i == index).unwrap_or(0);
            let next = items.get(at + 1).copied();
            let before = at.checked_sub(1).map(|b| items[b]);
            let branch = row.trail.is_none() && row.node.is_branch();
            let expanded = branch && (matches.is_some() || self.open.contains(&row.node.id));
            let moves = self.movable.is_some() && row.trail.is_none() && !searching;
            ui.input_mut(|i| {
                let none = Modifiers::NONE;
                let shift = Modifiers::SHIFT;
                let run = RangePress {
                    range: true,
                    toggle: false,
                };
                let alt = [
                    (Key::ArrowUp, KeyMove::Up),
                    (Key::ArrowDown, KeyMove::Down),
                    (Key::ArrowRight, KeyMove::In),
                    (Key::ArrowLeft, KeyMove::Out),
                ]
                .into_iter()
                .find(|(key, _)| moves && i.consume_key(Modifiers::ALT, *key));
                if let Some((_, by)) = alt {
                    key_move = Some((index, by));
                } else if many && i.consume_key(shift, Key::ArrowDown) {
                    if let Some(to) = next {
                        focus_row = Some(to);
                        pressed = Some((to, run, false));
                        if anchor.as_deref().is_none_or(|a| !rows.iter().any(|r| r.node.id == a)) {
                            anchor = Some(row.node.id.clone());
                        }
                    }
                } else if many && i.consume_key(shift, Key::ArrowUp) {
                    if let Some(to) = before {
                        focus_row = Some(to);
                        pressed = Some((to, run, false));
                        if anchor.as_deref().is_none_or(|a| !rows.iter().any(|r| r.node.id == a)) {
                            anchor = Some(row.node.id.clone());
                        }
                    }
                } else if i.consume_key(none, Key::ArrowDown) {
                    focus_row = next.or(focus_row);
                } else if i.consume_key(none, Key::ArrowUp) {
                    focus_row = before.or(focus_row);
                } else if i.consume_key(none, Key::Home) {
                    focus_row = items.first().copied();
                } else if i.consume_key(none, Key::End) {
                    focus_row = items.last().copied();
                } else if i.consume_key(none, Key::ArrowRight) {
                    if branch && !expanded {
                        opens.push(row.node.id.clone());
                    } else if expanded && let Some(to) = next.filter(|to| rows[*to].parent == Some(&row.node.id)) {
                        focus_row = Some(to);
                    }
                } else if i.consume_key(none, Key::ArrowLeft) {
                    if expanded && matches.is_none() {
                        toggles.push(row.node.id.clone());
                    } else if let Some(parent) = row.parent {
                        focus_row = items.iter().copied().find(|i| rows[*i].node.id == parent);
                    }
                } else if i.consume_key(none, Key::F2) {
                    if row.trail.is_none() {
                        rename_row = Some(index);
                    }
                } else if many && i.consume_key(none, Key::Space) {
                    pressed = Some((
                        index,
                        RangePress {
                            range: false,
                            toggle: true,
                        },
                        true,
                    ));
                } else if i.consume_key(none, Key::Enter) || i.consume_key(none, Key::Space) {
                    pressed = Some((index, RangePress::default(), true));
                }
            });
        }
        // a move from the keyboard: the row keeps the focus, and where it went is said
        if let Some((index, by)) = key_move
            && let Some(can_move) = self.movable
        {
            let row = &rows[index];
            let id = row.node.id.as_str();
            if let Some(target) = key_target(nodes, id, by, loads, &order)
                && can_move_to(nodes, id, &target, loads, &order)
                && can_move(id, target.0.as_deref())
            {
                if let Some(into) = &target.0 {
                    opens.push(into.clone());
                }
                let band = order.band.map(|b| b(row.node));
                let level: Vec<&TreeNode> = level_in(nodes, target.0.as_deref(), loads)
                    .unwrap_or_default()
                    .iter()
                    .filter(|n| band.is_none() || order.band.map(|b| b(n)) == band)
                    .collect();
                let count = if level.iter().any(|n| n.id == id) {
                    level.len()
                } else {
                    level.len() + 1
                };
                let into = match &target.0 {
                    None => self.words.top_level.clone(),
                    Some(into) => node_in(nodes, into, loads).map_or_else(|| into.clone(), |n| n.label.clone()),
                };
                response.said = Some(
                    self.words
                        .moved
                        .replace("{item}", &row.node.label)
                        .replace("{place}", &grouped(target.1 + 1))
                        .replace("{count}", &grouped(count))
                        .replace("{into}", &into),
                );
                response.moved = Some((id.to_owned(), target.0, target.1));
                focus_row = Some(index);
            }
        }
        // what a screen reader hears after a move from the keyboard: a polite live region
        if let Some(words) = &response.said
            && let Some(first) = rects.first()
        {
            let status = ui.interact(
                egui::Rect::from_min_size(first.min, vec2(0.0, 0.0)),
                self.id.with("said"),
                Sense::hover(),
            );
            status.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Status, true, words));
            ui.ctx().accesskit_node_builder(status.id, |node| {
                node.set_live(egui::accesskit::Live::Polite);
            });
        }
        let mut reveal_trail: Option<TreeTrail> = None;
        if let Some((index, how, choose)) = pressed.filter(|_| self.choosing) {
            let row = &rows[index];
            let id = row.node.id.clone();
            if choose && let Some(trail) = row.trail {
                reveal_trail = Some(trail.clone());
            }
            if choose
                && self.open_on_choose
                && matches.is_none()
                && row.trail.is_none()
                && row.node.is_branch()
                && !self.open.contains(&id)
            {
                opens.push(id.clone());
            }
            let shut = |node: &TreeNode| self.unavailable.and_then(|why| why(node)).is_some();
            // a shut row is never chosen
            if !(shut(row.node) && !self.selected.has(&id)) {
                match &mut self.selected {
                    Chosen::One(one) => **one = Some(id.clone()),
                    Chosen::Many(many) => {
                        let order: Vec<&str> = items.iter().map(|i| rows[*i].node.id.as_str()).collect();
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
                        // a run passes over the rows that cannot be chosen
                        let next: Vec<String> = next
                            .into_iter()
                            .filter(|each| {
                                many.contains(each)
                                    || items
                                        .iter()
                                        .find(|i| rows[**i].node.id == *each)
                                        .is_none_or(|i| !shut(rows[*i].node))
                            })
                            .collect();
                        if next != **many {
                            **many = next;
                            response.changed = true;
                        }
                    }
                }
                response.chosen = Some(id);
            }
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
        // a search answer chosen, once the search is cleared and the tree has opened down to it,
        // takes the focus
        if !remote
            && let Some(id) = reveal.clone()
            && let Some(at) = items.iter().copied().find(|i| rows[*i].node.id == id)
        {
            focus_row = Some(at);
            ui.scroll_to_rect(rects[at], None);
            reveal = None;
        }
        // a choice opened down to is scrolled to and made the tree's stop, the focus left where it is
        let mut stop_at: Option<String> = None;
        if !remote
            && let Some(id) = ui.data(|d| d.get_temp::<String>(shown_key))
            && let Some(at) = items.iter().copied().find(|i| rows[*i].node.id == id)
        {
            ui.scroll_to_rect(rects[at], None);
            ui.data_mut(|d| d.remove::<String>(shown_key));
            stop_at = Some(id);
        }
        let focus_id = focus_row.map(|to| rows[to].node.id.clone());
        let focused_id = any_focus.map(|at| rows[at].node.id.clone()).or(stop_at);
        // what follows changes the loads, the search and the open set the rows were drawn from
        drop(rows);
        if let Some(trail) = reveal_trail {
            reveal = Some(trail.node.id.clone());
            self.open.extend(trail.ancestors.iter().map(|a| a.id.clone()));
            if let Some(search) = self.search.as_deref_mut() {
                search.seen.retain(|seen| seen.node.id != trail.node.id);
                search.seen.push(trail);
            }
        }
        if search_again {
            if let Some(search) = self.search.as_deref_mut() {
                search.asked = None;
            }
            ui.ctx().request_repaint();
        }
        if let Some(loads) = self.loads.as_deref_mut() {
            for id in retries {
                loads.remove(&id);
            }
            for id in ask {
                loads.insert(id.clone(), TreeLoad::Loading);
                response.load.push(id);
            }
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
            match &reveal {
                Some(id) => {
                    d.insert_temp(reveal_key, id.clone());
                }
                None => d.remove::<String>(reveal_key),
            }
            if let Some(id) = focus_id.as_ref().or(focused_id.as_ref()) {
                d.insert_temp(current_key, id.clone());
            }
        });
        if let Some(to) = focus_id {
            ui.memory_mut(|m| m.request_focus(self.id.with(&to)));
        }
        ui.spacing_mut().item_spacing.y = spacing;
        for id in toggles {
            if !self.open.remove(&id) {
                self.open.insert(id.clone());
            } else if let Some(loads) = self.loads.as_deref_mut()
                && matches!(loads.get(&id), Some(TreeLoad::Failed { .. }))
            {
                // a level that did not load, once closed, asks again when opened
                loads.remove(&id);
            }
        }
        self.open.extend(opens);
        response
    }
}

/// A row's label on one line, the query's match marked in `primary/15` under `primary-ink`.
struct Label<'t> {
    text: &'t str,
    needle: &'t str,
    weight: Option<f32>,
    ink: Color32,
}

impl Label<'_> {
    /// The label's part from `range`, cut with an ellipsis at `width` when given.
    fn galley(&self, ui: &Ui, t: &crate::Tokens, range: Range<usize>, width: Option<f32>) -> Arc<egui::Galley> {
        let mut job = egui::text::LayoutJob::default();
        let mut add = |piece: &str, on: bool| {
            if piece.is_empty() {
                return;
            }
            let mut rich = TextRole::Body.rich(t, piece);
            if let Some(weight) = self.weight {
                rich = rich.variation("wght", weight);
            }
            rich = if on {
                rich.color(t.color("primary-ink"))
                    .background_color(t.color_at("primary", 0.15))
            } else {
                rich.color(self.ink)
            };
            rich.append_to(&mut job, ui.style(), egui::FontSelection::Default, egui::Align::Center);
        };
        let mut at = range.start;
        for mark in literal_ranges(self.text, self.needle) {
            let (start, end) = (mark.start.max(range.start), mark.end.min(range.end));
            if end <= start {
                continue;
            }
            add(&self.text[at..start], false);
            add(&self.text[start..end], true);
            at = end;
        }
        add(&self.text[at..range.end], false);
        job.wrap = match width {
            Some(width) => egui::text::TextWrapping::truncate_at_width(width),
            None => egui::text::TextWrapping::no_max_width(),
        };
        ui.fonts_mut(|fonts| fonts.layout_job(job))
    }

    /// Paints the label from `at` (its start, centered on the row's middle) within `room`, cut at
    /// its end or before its tail; how wide it was drawn, and whether it was cut short.
    fn paint(
        &self,
        ui: &Ui,
        t: &crate::Tokens,
        painter: &egui::Painter,
        at: egui::Pos2,
        room: f32,
        cut: TreeCut,
    ) -> (f32, bool) {
        let all = 0..self.text.len();
        let whole = self.galley(ui, t, all.clone(), None);
        let place = |painter: &egui::Painter, x: f32, galley: Arc<egui::Galley>| {
            let size = galley.size();
            painter.galley(pos2(x, at.y - size.y / 2.0), galley, self.ink);
            size.x
        };
        if whole.size().x <= room {
            return (place(painter, at.x, whole), false);
        }
        let split = if cut == TreeCut::Middle {
            label_tail(self.text)
        } else {
            0
        };
        if split > 0 {
            for from in tail_starts(self.text, split) {
                let tail = self.galley(ui, t, from..self.text.len(), None);
                if room < tail.size().x + HEAD_MIN {
                    continue;
                }
                let head = self.galley(ui, t, 0..from, Some(room - tail.size().x));
                // the head keeps at least a few characters, its ellipsis right before the tail
                let kept = head.rows.first().map_or(0, |row| row.glyphs.len());
                if head.elided && kept.saturating_sub(1) < HEAD_MIN_CHARS {
                    continue;
                }
                let drawn = place(painter, at.x, head);
                let tail_width = place(painter, at.x + drawn, tail);
                return (drawn + tail_width, true);
            }
        }
        let cut_end = self.galley(ui, t, all, Some(room));
        let elided = cut_end.elided;
        (place(painter, at.x, cut_end), elided)
    }
}

/// A row under an open branch in place of its children: loading with a spinner, failed with a
/// button to try again, or empty. The branch's id when its retry was pressed.
/// The words painted between `shapes` fade out from `fade.min` to nothing at `fade.max`, as a
/// mask's gradient: each text becomes its glyphs' mesh with every corner's ink weighed by where it
/// stands.
pub(super) fn fade_out(
    ctx: &egui::Context,
    painter: &egui::Painter,
    shapes: (egui::layers::ShapeIdx, egui::layers::ShapeIdx),
    fade: egui::Rangef,
) {
    let weigh = |x: f32| ((fade.max - x) / (fade.max - fade.min).max(1.0)).clamp(0.0, 1.0);
    // a galley's rows keep their glyphs' places in the font atlas in texels; a mesh takes them
    // over the atlas's size, as the tessellator divides them
    let [wide, tall] = ctx.fonts(|fonts| fonts.font_image_resolution());
    let texel = egui::vec2(1.0 / wide.max(1) as f32, 1.0 / tall.max(1) as f32);
    ctx.graphics_mut(|layers| {
        let list = layers.entry(painter.layer_id());
        for at in shapes.0.0 + 1..shapes.1.0 {
            list.mutate_shape(egui::layers::ShapeIdx(at), |clipped| {
                let egui::Shape::Text(text) = &clipped.shape else {
                    return;
                };
                let mut meshes = Vec::new();
                for row in &text.galley.rows {
                    let mut mesh = row.row.visuals.mesh.clone();
                    let offset = text.pos.to_vec2() + row.pos.to_vec2();
                    for vertex in &mut mesh.vertices {
                        vertex.pos += offset;
                        vertex.uv = (vertex.uv.to_vec2() * texel).to_pos2();
                        let ink = match text.override_text_color {
                            Some(ink) => ink,
                            None if vertex.color == egui::Color32::PLACEHOLDER => text.fallback_color,
                            None => vertex.color,
                        };
                        vertex.color = ink.gamma_multiply(text.opacity_factor * weigh(vertex.pos.x));
                    }
                    meshes.push(egui::Shape::mesh(mesh));
                }
                clipped.shape = egui::Shape::Vec(meshes);
            });
        }
    });
}

fn status_row(
    ui: &mut Ui,
    t: &crate::Tokens,
    words: &TreeWords,
    rect: egui::Rect,
    indent: f32,
    status: TreeStatus,
    id: Id,
) -> bool {
    let muted = t.color("muted-foreground");
    let center = rect.center().y;
    let text_at = indent + 20.0 + 6.0;
    let line = |ui: &Ui, text: &str, color: Color32, room: f32| {
        let galley = WidgetText::from(TextRole::Body.rich(t, text)).into_galley(
            ui,
            Some(TextWrapMode::Truncate),
            room.max(1.0),
            TextRole::Body.font(t),
        );
        let width = galley.size().x;
        ui.painter()
            .galley(pos2(text_at, center - galley.size().y / 2.0), galley, color);
        width
    };
    match status {
        TreeStatus::Loading => {
            super::spinner(ui, ui.painter(), pos2(indent + 10.0, center), 5.5, muted);
            line(ui, &words.loading, muted, rect.right() - 8.0 - text_at);
            let said = ui.interact(rect, id, Sense::hover());
            said.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &words.loading));
            false
        }
        TreeStatus::Empty => {
            line(ui, &words.empty_branch, muted, rect.right() - 8.0 - text_at);
            false
        }
        TreeStatus::Failed => {
            let (again, pressed) = retry_button(ui, t, words, rect.right() - 8.0, center, id.with("retry"));
            line(ui, &words.failed, t.color("critical"), again.left() - 6.0 - text_at);
            pressed
        }
    }
}

/// "Try again" with its turning arrow, its end at `right`: text.xs in `foreground`, underlined
/// on hover, the focus outline on keyboard focus. Its rect, and whether it was pressed.
fn retry_button(
    ui: &mut Ui,
    t: &crate::Tokens,
    words: &TreeWords,
    right: f32,
    center: f32,
    id: Id,
) -> (egui::Rect, bool) {
    let galley = WidgetText::from(TextRole::Help.rich(t, &words.retry)).into_galley(
        ui,
        Some(TextWrapMode::Extend),
        f32::INFINITY,
        TextRole::Help.font(t),
    );
    let width = 14.0 + 4.0 + galley.size().x;
    let rect = egui::Rect::from_min_size(pos2(right - width, center - 10.0), vec2(width, 20.0));
    let hit = ui.interact(rect, id, Sense::click());
    hit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &words.retry));
    let ink = t.color("foreground");
    icons::paint(ui.painter(), pos2(rect.left() + 7.0, center), Icon::RotateCw, 14.0, ink);
    let text_at = pos2(rect.left() + 18.0, center - galley.size().y / 2.0);
    let text_rect = egui::Rect::from_min_size(text_at, galley.size());
    ui.painter().galley(text_at, galley, ink);
    if hit.hovered() {
        ui.painter()
            .hline(text_rect.x_range(), text_rect.bottom(), egui::Stroke::new(1.0, ink));
    }
    super::focus_ring(ui.painter(), t, rect, t.radius("sm"), &hit);
    (rect, hit.clicked())
}

/// The note under the rows; true when its retry was pressed.
fn note_row(ui: &mut Ui, t: &crate::Tokens, words: &TreeWords, note: Note, id: Id) -> bool {
    let muted = t.color("muted-foreground");
    match note {
        Note::Empty => {
            ui.add_space(24.0);
            ui.vertical_centered(|ui| {
                ui.label(TextRole::Body.rich(t, &words.empty).color(muted));
            });
            ui.add_space(24.0);
            false
        }
        Note::Searching => {
            let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::hover());
            let center = rect.center().y;
            super::spinner(ui, ui.painter(), pos2(rect.left() + 8.0 + 7.0, center), 5.5, muted);
            let galley = WidgetText::from(TextRole::Body.rich(t, &words.searching)).into_galley(
                ui,
                Some(TextWrapMode::Truncate),
                (rect.width() - 40.0).max(1.0),
                TextRole::Body.font(t),
            );
            ui.painter().galley(
                pos2(rect.left() + 8.0 + 14.0 + 8.0, center - galley.size().y / 2.0),
                galley,
                muted,
            );
            let said = ui.interact(rect, id, Sense::hover());
            said.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Status, true, &words.searching));
            false
        }
        Note::SearchFailed => {
            let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::hover());
            let center = rect.center().y;
            let (again, pressed) = retry_button(ui, t, words, rect.right() - 8.0, center, id.with("retry"));
            let galley = WidgetText::from(TextRole::Body.rich(t, &words.search_failed)).into_galley(
                ui,
                Some(TextWrapMode::Truncate),
                (again.left() - 8.0 - rect.left() - 8.0).max(1.0),
                TextRole::Body.font(t),
            );
            ui.painter().galley(
                pos2(rect.left() + 8.0, center - galley.size().y / 2.0),
                galley,
                t.color("critical"),
            );
            pressed
        }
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
    (ink, weight): (egui::Color32, f32),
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
    // the name in the row's own ink and weight
    let font = TextRole::Body.font(t);
    let mut layouter = |ui: &Ui, text: &dyn egui::TextBuffer, _wrap: f32| {
        let mut job = egui::text::LayoutJob::simple_singleline(text.as_str().to_owned(), font.clone(), ink);
        for section in &mut job.sections {
            section.format.coords = egui::epaint::text::VariationCoords::new([("wght", weight)]);
        }
        ui.fonts_mut(|f| f.layout_job(job))
    };
    // the text 4 in from the field's edge, as the web's `border px-1`: given with the frame, since
    // a frame given takes the place of the margin
    let edit = egui::TextEdit::singleline(&mut state.text)
        .id(id)
        .frame(egui::Frame::NONE.inner_margin(egui::Margin::symmetric(5, 0)))
        .font(font.clone())
        .text_color(ink)
        .layouter(&mut layouter)
        .desired_width(rect.width() - 10.0)
        .align(egui::Align2::LEFT_CENTER);
    // the field stands in the row's own height: egui's least height for something to press would
    // stand it taller, its text lower and the rows under it pushed down
    let mut field = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    field.spacing_mut().interact_size.y = rect.height();
    let mut inner = field.add_sized(rect.size(), edit);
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

#[cfg(test)]
mod cutting_and_keys {
    use super::{KeyMove, TreeNode, TreeOrder, key_target, label_tail, tail_starts};

    #[test]
    fn a_middle_cut_keeps_the_part_after_the_last_separator_or_the_last_words() {
        let label = "Harbor inventory count: Sheet 170";
        assert_eq!(&label[label_tail(label)..], ": Sheet 170");
        let words = "Quarterly stock count of every warehouse";
        assert_eq!(&words[label_tail(words)..], " every warehouse");
        assert_eq!(label_tail("Inbox"), 0);
        assert_eq!(tail_starts(label, label_tail(label)), [22, 23, 29]);
    }

    #[test]
    fn a_key_moves_a_node_a_place_in_and_out() {
        let nodes = vec![
            TreeNode::new("a", "A").children(vec![TreeNode::new("a1", "A1"), TreeNode::new("a2", "A2")]),
            TreeNode::new("b", "B"),
        ];
        let order = TreeOrder::default();
        assert_eq!(
            key_target(&nodes, "a1", KeyMove::Down, None, &order),
            Some((Some("a".into()), 1))
        );
        assert_eq!(key_target(&nodes, "a1", KeyMove::Up, None, &order), None);
        assert_eq!(key_target(&nodes, "a2", KeyMove::Out, None, &order), Some((None, 1)));
        assert_eq!(
            key_target(&nodes, "b", KeyMove::In, None, &order),
            Some((Some("a".into()), 2))
        );
        assert_eq!(key_target(&nodes, "a", KeyMove::In, None, &order), None);
    }
}
