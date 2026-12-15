//! Nodes chosen from a tree in a popover under a trigger, after sokkel-ui's `TreeSelect`.

use std::collections::{HashMap, HashSet};

use egui::{Id, Rect, Sense, Stroke, TextWrapMode, Ui, WidgetText, pos2, vec2};

use crate::{
    Catalog, Icon, TextRole, Tree, TreeLoads, TreeNode, TreeSearch, TreeTrail, TreeUnavailable, TreeWords, icons,
    tokens, tree_children,
};

/// The words a tree select says (`treeSelect.*`).
#[derive(Clone, Debug)]
pub struct TreeSelectWords {
    /// The trigger while nothing is chosen.
    pub placeholder: String,
    /// The search's name and placeholder.
    pub search: String,
    /// The search bar's clear button, and the Clear row of an optional select.
    pub clear: String,
    /// Said when a search keeps no row.
    pub empty: String,
    /// The row under an open branch with nothing in it.
    pub empty_branch: String,
    /// The count's name, `{count}` how many are chosen: `3 chosen`.
    pub selected: String,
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
}

impl Default for TreeSelectWords {
    fn default() -> Self {
        Self {
            placeholder: "Choose".into(),
            search: "Search".into(),
            clear: "Clear".into(),
            empty: "Nothing matches.".into(),
            empty_branch: "Empty".into(),
            selected: "{count} chosen".into(),
            loading: "Loading".into(),
            failed: "This level did not load.".into(),
            retry: "Try again".into(),
            searching: "Searching".into(),
            search_failed: "The search did not answer.".into(),
        }
    }
}

impl TreeSelectWords {
    /// The words from the catalog installed on `ctx`, English where it lacks one.
    pub fn from_catalog(ctx: &egui::Context) -> Self {
        let catalog = Catalog::of(ctx);
        let english = Self::default();
        let word = |id: &str, english: &str| catalog.word(&format!("treeSelect.{id}"), english);
        Self {
            placeholder: word("placeholder", &english.placeholder),
            search: word("search", &english.search),
            clear: word("clear", &english.clear),
            empty: word("empty", &english.empty),
            empty_branch: word("emptyBranch", &english.empty_branch),
            // the catalog writes the count as ICU's `{count, number}`
            selected: word("selected", &english.selected).replace("{count, number}", "{count}"),
            loading: word("loading", &english.loading),
            failed: word("failed", &english.failed),
            retry: word("retry", &english.retry),
            searching: word("searching", &english.searching),
            search_failed: word("searchFailed", &english.search_failed),
        }
    }

    fn tree(&self) -> TreeWords {
        TreeWords {
            empty: self.empty.clone(),
            loading: self.loading.clone(),
            failed: self.failed.clone(),
            retry: self.retry.clone(),
            searching: self.searching.clone(),
            search_failed: self.search_failed.clone(),
            empty_branch: self.empty_branch.clone(),
            ..TreeWords::default()
        }
    }
}

#[derive(Clone, Default)]
struct Held {
    open: bool,
    query: Option<String>,
    unfolded: HashSet<String>,
    /// The search takes the focus on the frame the popover opens.
    fresh: bool,
}

/// What a tree select did this frame.
#[derive(Clone, Debug, Default)]
pub struct TreeSelectResponse {
    /// The choice changed: the value it was given holds it.
    pub changed: bool,
    /// Whether the popover is open after this frame, for an app holding it with
    /// [`TreeSelect::open`].
    pub open: bool,
    /// The lazy nodes whose children the tree asks for ([`TreeSelect::lazy`]), each once.
    pub load: Vec<String>,
    /// The query the app's search is asked to answer ([`TreeSelect::search`]).
    pub search: Option<String>,
}

enum Value<'a> {
    One(&'a mut Option<String>),
    Many(&'a mut Vec<String>),
}

/// A field that picks from a hierarchy, after sokkel-ui's `TreeSelect`: the trigger reads like a
/// select and names the choice with its path above it, and the popover holds a search over a
/// tree. [`TreeSelect::multiple`] chooses several with checkboxes and keeps the popover open; the
/// trigger then lists the choices by name with their count at its end, and a branch holding some
/// shows a dash. The tree opens on the branches that lead to a choice.
///
/// For a large hierarchy, [`TreeSelect::lazy`] loads a level when it is first opened (the app
/// keeps the loads, so they are there the next time the popover opens), and [`TreeSelect::search`]
/// asks the app to look through the whole of it, listing each match with its path. A choice not
/// loaded yet is named by its path from `trails`, or from the search that found it.
/// `unavailable` shuts the rows it gives a reason for; `optional` starts the list with a Clear row.
pub struct TreeSelect<'a> {
    id: Id,
    nodes: &'a [TreeNode],
    value: Value<'a>,
    expanded: Vec<String>,
    invalid: bool,
    optional: bool,
    open: Option<bool>,
    default_open: bool,
    default_query: String,
    loads: Option<&'a mut TreeLoads>,
    search: Option<&'a mut TreeSearch>,
    trails: &'a [TreeTrail],
    unavailable: Option<TreeUnavailable<'a>>,
    words: Option<TreeSelectWords>,
}

impl<'a> TreeSelect<'a> {
    /// One node chosen: choosing closes the popover.
    pub fn new(id: impl egui::AsIdSalt, nodes: &'a [TreeNode], value: &'a mut Option<String>) -> Self {
        Self::holding(id, nodes, Value::One(value))
    }

    /// Several nodes chosen, with checkboxes, in the order chosen; the popover stays open.
    pub fn multiple(id: impl egui::AsIdSalt, nodes: &'a [TreeNode], value: &'a mut Vec<String>) -> Self {
        Self::holding(id, nodes, Value::Many(value))
    }

    fn holding(id: impl egui::AsIdSalt, nodes: &'a [TreeNode], value: Value<'a>) -> Self {
        Self {
            id: Id::unique(id),
            nodes,
            value,
            expanded: Vec::new(),
            invalid: false,
            optional: false,
            open: None,
            default_open: false,
            default_query: String::new(),
            loads: None,
            search: None,
            trails: &[],
            unavailable: None,
            words: None,
        }
    }

    /// The branches unfolded when the popover opens, besides those that lead to a choice.
    pub fn expanded(mut self, ids: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.expanded = ids.into_iter().map(Into::into).collect();
        self
    }

    /// The choice is refused: the trigger's critical edge.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// The question may be left unanswered: the list starts with a Clear row, chosen while nothing
    /// is, and the search bar has no clear button.
    pub fn optional(mut self, optional: bool) -> Self {
        self.optional = optional;
        self
    }

    /// Whether the popover is open, held by the app; [`TreeSelectResponse::open`] says what a press
    /// made it. `None` leaves the select to hold it.
    pub fn open(mut self, open: Option<bool>) -> Self {
        self.open = open;
        self
    }

    /// Whether the popover starts open when `open` is not given.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// The search the popover opens with, for a still view of it.
    pub fn default_query(mut self, query: impl Into<String>) -> Self {
        self.default_query = query.into();
        self
    }

    /// Lazy levels, as the web's `loadChildren`: a node marked [`TreeNode::has_children`] asks for
    /// its children the first time it is opened ([`TreeSelectResponse::load`]); the app puts what
    /// came back into `loads` and keeps them for the next time the popover opens.
    pub fn lazy(mut self, loads: &'a mut TreeLoads) -> Self {
        self.loads = Some(loads);
        self
    }

    /// The app's search over the whole hierarchy, as the web's `search`: a query asks it once
    /// ([`TreeSelectResponse::search`]) and its answers are listed with their paths.
    pub fn search(mut self, search: &'a mut TreeSearch) -> Self {
        self.search = Some(search);
        self
    }

    /// Where chosen nodes not loaded yet sit, so the trigger names them by their path and the
    /// tree opens to them.
    pub fn trails(mut self, trails: &'a [TreeTrail]) -> Self {
        self.trails = trails;
        self
    }

    /// Why a node cannot be chosen, or `None` when it can: its row is shut with the reason at its
    /// end, and its branch still opens.
    pub fn unavailable(mut self, unavailable: TreeUnavailable<'a>) -> Self {
        self.unavailable = Some(unavailable);
        self
    }

    /// The words it says; from the installed catalog when not given.
    pub fn words(mut self, words: TreeSelectWords) -> Self {
        self.words = Some(words);
        self
    }

    /// Draws the select, and answers what it did.
    pub fn show(mut self, ui: &mut Ui) -> TreeSelectResponse {
        let t = tokens(ui.ctx());
        let words = self
            .words
            .take()
            .unwrap_or_else(|| TreeSelectWords::from_catalog(ui.ctx()));
        let mut out = TreeSelectResponse::default();
        let kept: Option<Held> = ui.data(|d| d.get_temp(self.id));
        // open on the first frame (`default_open`), the popover mounts as if just opened
        let was_open = kept.as_ref().is_some_and(|held| held.open);
        let mut held = kept.unwrap_or_else(|| Held {
            open: self.default_open,
            ..Held::default()
        });
        if let Some(open) = self.open {
            held.open = open;
        }
        let mut query = held.query.take().unwrap_or_else(|| self.default_query.clone());
        let chosen: Vec<String> = match &self.value {
            Value::One(value) => value.iter().cloned().collect(),
            Value::Many(value) => (*value).clone(),
        };
        let multiple = matches!(self.value, Value::Many(_));
        // every node the select knows by id, with its ancestors' labels: the nodes, the levels
        // loaded, the trails and the search's answers
        let known: Vec<TreeTrail> = self
            .trails
            .iter()
            .chain(self.search.as_deref().into_iter().flat_map(TreeSearch::known))
            .cloned()
            .collect();
        let by_id = index(self.nodes, self.loads.as_deref(), &known);
        // the trigger, filling its row: the value, the count, then the chevrons
        let width = ui.available_width();
        let height = super::finger_tall(ui.ctx(), &t, t.density("control"));
        let (rect, trigger) = ui.allocate_exact_size(vec2(width, height), Sense::click());
        let names: Vec<String> = chosen
            .iter()
            .map(|id| by_id.get(id).map_or_else(|| id.clone(), |(label, _)| label.clone()))
            .collect();
        let summary = (chosen.len() == 1).then(|| by_id.get(&chosen[0])).flatten();
        let said = if chosen.is_empty() {
            words.placeholder.clone()
        } else {
            names.join(", ")
        };
        trigger.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, &said));
        let focused = trigger.has_focus();
        let state = match (self.invalid, focused) {
            (true, true) => "invalid+focus",
            (true, false) => "invalid",
            (false, true) => "focus",
            (false, false) => "rest",
        };
        let paint = t
            .paint(&format!("tree-select.base.{state}.trigger"))
            .unwrap_or_default();
        let corners = t.radius("control");
        let painter = ui.painter().clone();
        painter.rect(
            rect,
            corners,
            paint.ground.unwrap_or_else(|| t.color("field")),
            Stroke::new(1.0, paint.edge.unwrap_or_else(|| t.color("input"))),
            egui::StrokeKind::Inside,
        );
        if let Some((color, width)) = paint.ring {
            painter.rect_stroke(rect, corners, Stroke::new(width, color), egui::StrokeKind::Outside);
        }
        let chevron_x = rect.right() - 10.0 - 8.0;
        let mut end = rect.right() - 10.0 - 16.0 - 8.0;
        if chosen.len() > 1 {
            // how many, small, quiet and in figures that line up, named by the words
            let format = egui::TextFormat::simple(TextRole::Help.font(&t), t.color("muted-foreground"));
            let job = crate::tabular_job(ui.ctx(), &crate::numbers::locale_number(chosen.len() as f64), format);
            let galley = ui.fonts_mut(|f| f.layout_job(job));
            let at = pos2(end - galley.size().x, rect.center().y - galley.size().y / 2.0);
            end = at.x - 8.0;
            let count = Rect::from_min_size(at, galley.size());
            painter.galley(at, galley, t.color("muted-foreground"));
            let name = crate::words::say(&words.selected, &[("count", &chosen.len().to_string())]);
            let hit = ui.interact(count, self.id.with("count"), Sense::hover());
            hit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &name));
        }
        let x = rect.left() + 10.0;
        let room = (end - x).max(1.0);
        let ink = t.color("foreground");
        match (chosen.is_empty(), summary) {
            (true, _) => {
                let galley = truncated(
                    ui,
                    TextRole::Body.rich(&t, &words.placeholder),
                    room,
                    TextRole::Body.font(&t),
                );
                painter.galley(
                    pos2(x, rect.center().y - galley.size().y / 2.0),
                    galley,
                    t.color("muted-foreground"),
                );
            }
            (false, Some((label, path))) => {
                // the label, then its path 6 after it on their baseline, both cut short
                let main = truncated(ui, TextRole::Body.rich(&t, label), room, TextRole::Body.font(&t));
                let main_size = main.size();
                let base = rect.center().y + main_size.y / 2.0;
                painter.galley(pos2(x, rect.center().y - main_size.y / 2.0), main, ink);
                let left = x + main_size.x + 6.0;
                if !path.is_empty() && left < end {
                    let trail = truncated(
                        ui,
                        TextRole::Help.rich(&t, path.join(" / ")),
                        end - left,
                        TextRole::Help.font(&t),
                    );
                    let drop = trail.rows.first().map_or(0.0, |r| r.size.y);
                    // on the label's baseline: the help's line ends where the body's does
                    painter.galley(pos2(left, base - drop), trail, t.color("muted-foreground"));
                }
            }
            (false, None) => {
                let all = names.join(", ");
                let galley = truncated(ui, TextRole::Body.rich(&t, &all), room, TextRole::Body.font(&t));
                let cut = galley.size().x >= room - 1.0;
                painter.galley(pos2(x, rect.center().y - galley.size().y / 2.0), galley, ink);
                if cut && trigger.hovered() && !held.open {
                    // every choice in its title, as the web's `title`
                    trigger.clone().on_hover_text(all);
                }
            }
        }
        icons::paint(
            &painter,
            pos2(chevron_x, rect.center().y),
            Icon::ChevronsUpDown,
            16.0,
            t.color("muted-foreground"),
        );
        if trigger.clicked() {
            held.open = !held.open;
        }
        let mut next: Option<Vec<String>> = None;
        if held.open {
            if !was_open {
                // the tree mounts afresh: the branches given and those that lead to a choice open
                held.unfolded = self.expanded.iter().cloned().collect();
                held.unfolded
                    .extend(super::tree::tree_holding(self.nodes, &chosen, self.loads.as_deref()));
                for trail in &known {
                    if chosen.contains(&trail.node.id) {
                        held.unfolded.extend(trail.ancestors.iter().map(|a| a.id.clone()));
                    }
                }
                held.fresh = true;
            }
            let width = rect.width().max(288.0);
            let mut close = false;
            let mut tree_out = None;
            let area = egui::Area::new(self.id.with("popover"))
                .order(egui::Order::Foreground)
                .fixed_pos(pos2(rect.left(), rect.bottom() + 4.0))
                .show(ui.ctx(), |ui| {
                    super::popup_frame(&t).inner_margin(0.0).show(ui, |ui| {
                        ui.set_width(width);
                        ui.spacing_mut().item_spacing.y = 0.0;
                        // the search bar across the top, padded 10 across, a rule under it
                        let bar_height = super::finger_tall(ui.ctx(), &t, 36.0);
                        let (bar, _) = ui.allocate_exact_size(vec2(width, bar_height), Sense::hover());
                        icons::paint(
                            ui.painter(),
                            pos2(bar.left() + 10.0 + 8.0, bar.center().y),
                            Icon::Search,
                            16.0,
                            t.color("muted-foreground"),
                        );
                        let mut bar_end = bar.right() - 10.0;
                        if !chosen.is_empty() && !self.optional {
                            let hit = clear_button(ui, &t, &words.clear, bar_end, bar.center().y, self.id);
                            bar_end = hit.rect.left() - 8.0;
                            if hit.clicked() {
                                next = Some(Vec::new());
                            }
                        }
                        let field = Rect::from_min_max(
                            pos2(bar.left() + 10.0 + 16.0 + 8.0, bar.top()),
                            pos2(bar_end, bar.bottom()),
                        );
                        let edit = egui::TextEdit::singleline(&mut query)
                            .id(self.id.with("search"))
                            .frame(egui::Frame::NONE)
                            .margin(egui::Margin::ZERO)
                            .font(TextRole::Body.font(&t))
                            .hint_text(
                                TextRole::Body
                                    .rich(&t, &words.search)
                                    .color(t.color("muted-foreground")),
                            )
                            .align(egui::Align2::LEFT_CENTER)
                            .desired_width(field.width().max(1.0));
                        let search = ui
                            .scope_builder(
                                egui::UiBuilder::new()
                                    .max_rect(field)
                                    .layout(egui::Layout::left_to_right(egui::Align::Center)),
                                |ui| ui.add(edit),
                            )
                            .inner
                            .accessible_name(&words.search);
                        if held.fresh {
                            search.request_focus();
                            held.fresh = false;
                        }
                        ui.painter()
                            .hline(bar.x_range(), bar.bottom() - 0.5, Stroke::new(1.0, t.color("border")));
                        egui::ScrollArea::vertical()
                            .id_salt(self.id.with("rows"))
                            .max_height(320.0)
                            .show(ui, |ui| {
                                egui::Frame::new().inner_margin(4.0).show(ui, |ui| {
                                    ui.set_width(width - 8.0);
                                    if self.optional && query.trim().is_empty() {
                                        let row = clear_row(ui, &t, &words.clear, chosen.is_empty(), self.id);
                                        if row.clicked() {
                                            next = Some(Vec::new());
                                            close = true;
                                        }
                                    }
                                    let tree_words = words.tree();
                                    let tree_id = self.id.with("tree");
                                    let mut one: Option<String> = chosen.first().cloned();
                                    let mut many: Vec<String> = chosen.clone();
                                    let mut tree = if multiple {
                                        Tree::multiple(tree_id, self.nodes, &mut many, &mut held.unfolded)
                                    } else {
                                        Tree::new(tree_id, self.nodes, &mut one, &mut held.unfolded)
                                    };
                                    tree = tree.query(&query).words(tree_words).trails(self.trails);
                                    if let Some(loads) = self.loads.as_deref_mut() {
                                        tree = tree.lazy(loads);
                                    }
                                    if let Some(search) = self.search.as_deref_mut() {
                                        tree = tree.search(search);
                                    }
                                    if let Some(unavailable) = self.unavailable {
                                        tree = tree.unavailable(unavailable);
                                    }
                                    let said = tree.show(ui);
                                    if multiple {
                                        if said.changed {
                                            next = Some(many);
                                        }
                                    } else if let Some(id) = said.chosen.clone() {
                                        next = Some(vec![id]);
                                        close = true;
                                    }
                                    tree_out = Some(said);
                                });
                            });
                    });
                });
            if let Some(said) = tree_out {
                out.load = said.load;
                out.search = said.search;
            }
            let outside = ui.input(|i| i.pointer.any_pressed())
                && ui
                    .input(|i| i.pointer.interact_pos())
                    .is_some_and(|p| !area.response.rect.contains(p) && !rect.contains(p));
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                held.open = false;
                trigger.request_focus();
            } else if outside {
                held.open = false;
            }
            if close {
                held.open = false;
                if !multiple {
                    query.clear();
                }
            }
        }
        if let Some(next) = next
            && next != chosen
        {
            match &mut self.value {
                Value::One(value) => **value = next.into_iter().next(),
                Value::Many(value) => **value = next,
            }
            out.changed = true;
        }
        held.query = Some(query);
        out.open = held.open;
        ui.data_mut(|d| d.insert_temp(self.id, held));
        out
    }
}

/// One line of text cut short with an ellipsis at `room`.
fn truncated(ui: &Ui, text: egui::RichText, room: f32, font: egui::FontId) -> std::sync::Arc<egui::Galley> {
    WidgetText::from(text).into_galley(ui, Some(TextWrapMode::Truncate), room.max(1.0), font)
}

/// Every node by id with its ancestors' labels, as the web's `index`: the trails first, then the
/// nodes and the levels loaded so far.
fn index(
    nodes: &[TreeNode],
    loads: Option<&TreeLoads>,
    trails: &[TreeTrail],
) -> HashMap<String, (String, Vec<String>)> {
    let mut out = HashMap::new();
    for trail in trails {
        out.insert(
            trail.node.id.clone(),
            (
                trail.node.label.clone(),
                trail.ancestors.iter().map(|a| a.label.clone()).collect(),
            ),
        );
    }
    fn walk(
        list: &[TreeNode],
        loads: Option<&TreeLoads>,
        path: &mut Vec<String>,
        out: &mut HashMap<String, (String, Vec<String>)>,
    ) {
        for node in list {
            out.insert(node.id.clone(), (node.label.clone(), path.clone()));
            let children = tree_children(node, loads).unwrap_or_default();
            if !children.is_empty() {
                path.push(node.label.clone());
                walk(children, loads, path, out);
                path.pop();
            }
        }
    }
    walk(nodes, loads, &mut Vec::new(), &mut out);
    out
}

/// The search bar's clear button ending at `end`: an x and the word, small and quiet, the
/// foreground ink under the pointer, the frame's focus outline.
fn clear_button(ui: &mut Ui, t: &crate::Tokens, word: &str, end: f32, center: f32, id: Id) -> egui::Response {
    let galley = truncated(ui, TextRole::Help.rich(t, word), f32::INFINITY, TextRole::Help.font(t));
    let size = vec2(14.0 + 4.0 + galley.size().x, galley.size().y.max(14.0));
    let rect = Rect::from_min_size(pos2(end - size.x, center - size.y / 2.0), size);
    let hit = ui.interact(rect, id.with("clear"), Sense::click());
    hit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, word));
    let ink = if hit.hovered() {
        t.color("foreground")
    } else {
        t.color("muted-foreground")
    };
    icons::paint(
        ui.painter(),
        pos2(rect.left() + 7.0, rect.center().y),
        Icon::X,
        14.0,
        ink,
    );
    ui.painter().galley(
        pos2(rect.left() + 18.0, rect.center().y - galley.size().y / 2.0),
        galley,
        ink,
    );
    super::focus_ring(ui.painter(), t, rect, t.radius("sm"), &hit);
    hit
}

/// An optional select's Clear row over the tree, as its rows are drawn: 32 tall, an x in the
/// chevron's room, the word quiet; washed in the primary while nothing is chosen.
fn clear_row(ui: &mut Ui, t: &crate::Tokens, word: &str, chosen: bool, id: Id) -> egui::Response {
    let (rect, hit) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::click());
    hit.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, chosen, word));
    let _ = id;
    let ground = match (chosen, hit.hovered()) {
        (true, true) => Some(t.color_at("primary", 0.18)),
        (true, false) => Some(t.color_at("primary", 0.12)),
        (false, true) => Some(t.color("hover")),
        (false, false) => None,
    };
    if let Some(ground) = ground {
        ui.painter().rect_filled(rect, t.radius("md"), ground);
    }
    let ink = if chosen {
        t.color("primary-ink")
    } else {
        t.color("muted-foreground")
    };
    icons::paint(
        ui.painter(),
        pos2(rect.left() + 4.0 + 10.0, rect.center().y),
        Icon::X,
        14.0,
        ink,
    );
    let mut text = TextRole::Body.rich(t, word);
    if chosen {
        text = text.variation("wght", t.weight(crate::Weight::Medium));
    }
    let galley = truncated(ui, text, rect.width() - 30.0 - 8.0, TextRole::Body.font(t));
    ui.painter().galley(
        pos2(rect.left() + 4.0 + 20.0 + 6.0, rect.center().y - galley.size().y / 2.0),
        galley,
        ink,
    );
    super::focus_ring_inset(ui.painter(), t, rect, t.radius("md"), &hit);
    hit
}
