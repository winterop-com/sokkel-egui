//! The tree's larger stories, as sokkel-ui's `Patterns/Tree` draws them: levels loaded as they
//! are opened and a search over the whole hierarchy, a file tree that moves its notes, labels cut
//! at their end or before their tail, and rows a form may not choose.

use std::collections::HashSet;

use eframe::egui::Ui;
use sokkel_egui::{
    Columns, Icon, MenuItem, Section, TextRole, Tree, TreeCut, TreeLoad, TreeLoads, TreeNode, TreeOrder, TreeSearch,
    TreeTrail, move_tree_node, tokens, tree_node,
};

use super::State;

/// A warehouse site, as a lazy node: its id is its path.
fn place(path: &str, label: &str, more: bool) -> TreeNode {
    let icon = if more { Icon::Warehouse } else { Icon::Box };
    TreeNode::new(path, label).icon(icon).has_children(more)
}

/// The projects at the top of the places, each with sites to load.
fn places_top() -> Vec<TreeNode> {
    vec![
        place("harbor", "Harbor", true),
        place("juniper", "Juniper", true),
        place("larkspur", "Larkspur", true),
    ]
}

/// What the places' loader brings for a node: sites under a project, docks under a site, and
/// nothing under the old pier.
fn places_under(id: &str) -> Vec<TreeNode> {
    match id {
        "harbor" => vec![
            place("harbor/north", "North quay", true),
            place("harbor/south", "South quay", true),
            place("harbor/old-pier", "Old pier", true),
        ],
        "harbor/north" => (1..=4)
            .map(|n| place(&format!("harbor/north/dock-{n}"), &format!("Dock {n}"), false))
            .collect(),
        "harbor/south" => (5..=7)
            .map(|n| place(&format!("harbor/south/dock-{n}"), &format!("Dock {n}"), false))
            .collect(),
        "juniper" | "larkspur" => vec![place(&format!("{id}/yard"), "Yard", true)],
        _ => Vec::new(),
    }
}

/// The search's answer over every place, loaded or not: each dock whose name holds the query,
/// with its project and its quay.
fn places_found(query: &str) -> Vec<TreeTrail> {
    let needle = query.to_lowercase();
    let mut found = Vec::new();
    for top in places_top() {
        for site in places_under(&top.id) {
            for dock in places_under(&site.id) {
                if dock.label.to_lowercase().contains(&needle) {
                    found.push(TreeTrail {
                        node: dock,
                        ancestors: vec![top.clone(), site.clone()],
                    });
                }
            }
        }
    }
    found
}

/// A vault's folder or note, as a flat row naming its folder.
fn folder(id: &str, label: &str, children: Vec<TreeNode>) -> TreeNode {
    TreeNode::new(id, label)
        .icon(Icon::Folder)
        .open_icon(Icon::FolderOpen)
        .has_children(true)
        .children(children)
}

fn note(id: &str, label: &str) -> TreeNode {
    TreeNode::new(id, label).icon(Icon::FileText)
}

/// The vault's folders and notes: runbooks for the jobs, daily notes, and a few loose notes.
fn vault() -> Vec<TreeNode> {
    vec![
        folder(
            "daily",
            "Daily",
            vec![note("monday", "Monday standup"), note("tuesday", "Tuesday standup")],
        ),
        folder(
            "runbooks",
            "Runbooks",
            vec![
                note("export", "nightly-export"),
                note("retry", "Retry a failed run"),
                note("sync", "sync-inventory"),
            ],
        ),
        folder("archive", "Archive", Vec::new()),
        note("inbox", "Inbox"),
        note("ideas", "Ideas"),
    ]
}

/// What the tree stories hold between frames.
pub struct TreeStories {
    pub loads: TreeLoads,
    pub loading: TreeLoads,
    pub refused: TreeLoads,
    pub loads_open: HashSet<String>,
    pub loading_open: HashSet<String>,
    pub refused_open: HashSet<String>,
    pub place: Option<String>,
    pub search: TreeSearch,
    pub searched_open: HashSet<String>,
    pub searched: Option<String>,
    pub vault: Vec<TreeNode>,
    pub vault_open: HashSet<String>,
    pub note: Option<String>,
    pub said: Option<String>,
    pub sheets_open: HashSet<String>,
    pub sheet: Option<String>,
    pub scoped: Vec<String>,
    pub scoped_open: HashSet<String>,
}

fn set(ids: &[&str]) -> HashSet<String> {
    ids.iter().map(|id| (*id).to_owned()).collect()
}

impl Default for TreeStories {
    fn default() -> Self {
        Self {
            loads: TreeLoads::new(),
            loading: TreeLoads::new(),
            refused: TreeLoads::new(),
            loads_open: set(&["harbor", "harbor/north", "harbor/old-pier"]),
            loading_open: set(&["juniper"]),
            refused_open: set(&["larkspur"]),
            place: Some("harbor/north/dock-3".into()),
            search: TreeSearch::default(),
            searched_open: HashSet::new(),
            searched: None,
            vault: vault(),
            vault_open: set(&["daily", "runbooks"]),
            note: Some("retry".into()),
            said: None,
            sheets_open: set(&["count"]),
            sheet: Some("count/170".into()),
            scoped: vec!["harbor/north/dock-2".into()],
            scoped_open: set(&["harbor", "harbor/north", "harbor/south"]),
        }
    }
}

/// A section's quiet title over a part.
fn heading(ui: &mut Ui, text: &str) {
    let t = tokens(ui.ctx());
    ui.add_space(8.0);
    ui.label(TextRole::Help.rich(&t, text).color(t.color("muted-foreground")));
    ui.add_space(4.0);
}

/// A hierarchy too large to hand over at once: each level loads the first time it is opened, a
/// loading row under it meanwhile, a refused level offers to try again, and an empty one says so;
/// a search over the whole hierarchy answers with each match and its trail.
pub fn lazy(state: &mut State, ui: &mut Ui) {
    let stories = &mut state.trees;
    ui.set_max_width(780.0);
    let nodes = places_top();
    Columns::new(2).min(320.0).show(ui, 2, |ui, column, _| {
        if column == 0 {
            heading(ui, "Loaded as opened");
            let answer = Tree::new("story-lazy", &nodes, &mut stories.place, &mut stories.loads_open)
                .lazy(&mut stories.loads)
                .show(ui);
            // the loader answers at once; an app would answer when its request comes back
            for id in answer.load {
                stories.loads.insert(
                    id.clone(),
                    TreeLoad::Done {
                        children: places_under(&id),
                        version: None,
                    },
                );
            }
            heading(ui, "Still loading");
            let mut none = None;
            Tree::new("story-lazy-loading", &nodes, &mut none, &mut stories.loading_open)
                .lazy(&mut stories.loading)
                .choosing(false)
                .show(ui);
            heading(ui, "Refused");
            let answer = Tree::new("story-lazy-refused", &nodes, &mut none, &mut stories.refused_open)
                .lazy(&mut stories.refused)
                .choosing(false)
                .show(ui);
            for id in answer.load {
                stories.refused.insert(id, TreeLoad::Failed { version: None });
            }
        } else {
            heading(ui, "Searched over every place: dock");
            let answer = Tree::new(
                "story-lazy-search",
                &nodes,
                &mut stories.searched,
                &mut stories.searched_open,
            )
            .query("dock")
            .search(&mut stories.search)
            .show(ui);
            if let Some(query) = answer.search {
                stories.search.found(&query, places_found(&query));
            }
        }
    });
}

/// A vault's folders and notes, as a file tree: a press on a folder opens it, each row has a menu
/// from its button or a right-click, and a note moves into another folder by a drag or with Alt
/// (Option) and the arrows, the vault keeping each folder sorted with its folders first.
pub fn files(state: &mut State, ui: &mut Ui) {
    let stories = &mut state.trees;
    ui.set_max_width(380.0);
    let count = {
        let mut stack: Vec<&TreeNode> = stories.vault.iter().collect();
        let mut notes = 0;
        while let Some(node) = stack.pop() {
            if node.has_children {
                stack.extend(node.children.iter());
            } else {
                notes += 1;
            }
        }
        notes
    };
    let band = |node: &TreeNode| if node.has_children { "folder" } else { "note" };
    let menu = |node: &TreeNode| {
        let mut items = Vec::new();
        if node.has_children {
            items.push(MenuItem::action("New folder").icon(Icon::FolderPlus));
        }
        items.push(MenuItem::action("Rename").icon(Icon::Pencil));
        items.push(MenuItem::Separator);
        items.push(MenuItem::action("Delete").icon(Icon::Trash2).destructive());
        Some(items)
    };
    let vault = stories.vault.clone();
    // a note goes only into a folder or to the top level
    let can_move =
        move |_: &str, into: Option<&str>| into.is_none_or(|id| tree_node(&vault, id).is_some_and(|n| n.has_children));
    let meta = stories.said.clone().unwrap_or_else(|| format!("{count} notes"));
    Section::new("Vault").meta(meta).flush(true).show(ui, |ui| {
        eframe::egui::Frame::NONE.inner_margin(4.0).show(ui, |ui| {
            let answer = Tree::new(
                "story-vault",
                &stories.vault,
                &mut stories.note,
                &mut stories.vault_open,
            )
            .open_on_choose(true)
            .actions(&menu)
            .movable(&can_move)
            .order(TreeOrder {
                band: Some(&band),
                sorted: false,
            })
            .show(ui);
            if let Some((id, into, index)) = answer.moved {
                stories.vault = move_tree_node(&stories.vault, &id, into.as_deref(), index);
            }
            if answer.said.is_some() {
                stories.said = answer.said;
            }
        });
    });
}

/// A series of sheets whose names run past the row: cut at their end, and before their tail so
/// the sheets stay told apart.
pub fn long_labels(state: &mut State, ui: &mut Ui) {
    let stories = &mut state.trees;
    let sheets = |id: &str, label: &str| {
        TreeNode::new(id, label).icon(Icon::Folder).children(
            [95, 147, 170, 1204]
                .iter()
                .map(|n| {
                    TreeNode::new(format!("{id}/{n}"), format!("Harbor inventory count: Sheet {n}"))
                        .icon(Icon::FileText)
                })
                .collect(),
        )
    };
    let nodes = vec![sheets("count", "Harbor inventory count, spring")];
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 32.0;
        for (salt, title, cut) in [
            ("story-cut-end", "Cut at the end", TreeCut::End),
            ("story-cut-middle", "Cut before the tail", TreeCut::Middle),
        ] {
            ui.allocate_ui(eframe::egui::vec2(220.0, 240.0), |ui| {
                ui.vertical(|ui| {
                    ui.set_width(220.0);
                    heading(ui, title);
                    let mut open = stories.sheets_open.clone();
                    Tree::new(salt, &nodes, &mut stories.sheet, &mut open).cut(cut).show(ui);
                });
            });
        }
    });
}

/// The places a form may be filled in for: those outside its assignment are shut, quiet with the
/// reason at their end and never chosen, though their branches still open.
pub fn scoped(state: &mut State, ui: &mut Ui) {
    let stories = &mut state.trees;
    ui.set_max_width(420.0);
    let mut nodes = places_top();
    for top in &mut nodes {
        let mut sites = places_under(&top.id);
        for site in &mut sites {
            site.children = places_under(&site.id);
            site.has_children = !site.children.is_empty();
        }
        top.children = sites;
    }
    let assigned = |node: &TreeNode| {
        (node.id.starts_with("harbor/south") || node.id.starts_with("juniper") || node.id.starts_with("larkspur"))
            .then(|| "Not assigned to the north quay".to_owned())
    };
    Section::new("Sites")
        .meta(format!("{} chosen", stories.scoped.len()))
        .flush(true)
        .show(ui, |ui| {
            eframe::egui::Frame::NONE.inner_margin(4.0).show(ui, |ui| {
                Tree::multiple("story-scoped", &nodes, &mut stories.scoped, &mut stories.scoped_open)
                    .unavailable(&assigned)
                    .show(ui);
            });
        });
}

/// The places with every level given, for the tree select stories.
fn places_all() -> Vec<TreeNode> {
    let mut nodes = places_top();
    for top in &mut nodes {
        let mut sites = places_under(&top.id);
        for site in &mut sites {
            site.children = places_under(&site.id);
            site.has_children = !site.children.is_empty();
        }
        top.children = sites;
    }
    nodes
}

/// One place chosen, the popover open: its search, the Clear row and the tree at the choice.
pub fn tree_select_open(state: &mut State, ui: &mut Ui) {
    let nodes = places_all();
    let assigned = |node: &TreeNode| {
        node.id
            .starts_with("harbor/south")
            .then(|| "Not in this form's assignment".to_owned())
    };
    ui.allocate_ui(eframe::egui::vec2(420.0, 0.0), |ui| {
        sokkel_egui::Field::new("Where the count was made").show(ui, |ui| {
            sokkel_egui::TreeSelect::new("story-tree-select-one", &nodes, &mut state.tree_place)
                .optional(true)
                .unavailable(&assigned)
                .default_open(true)
                .show(ui);
        });
    });
}

/// Several places chosen, the popover open with checkboxes and the branches holding choices dashed.
pub fn tree_select_several(state: &mut State, ui: &mut Ui) {
    let nodes = places_all();
    ui.allocate_ui(eframe::egui::vec2(420.0, 0.0), |ui| {
        sokkel_egui::Field::new("Docks to count").show(ui, |ui| {
            sokkel_egui::TreeSelect::multiple("story-tree-select-many", &nodes, &mut state.tree_places)
                .default_open(true)
                .show(ui);
        });
    });
}
