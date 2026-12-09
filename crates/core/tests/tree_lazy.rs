//! A tree loads a level the first time it is opened and asks again after a refusal; the app's
//! search answers a query with trails; a shut row is never chosen; a branch opens as it is chosen
//! only with open_on_choose; Alt and the arrows move a row and say where; a right-click opens the
//! row's menu; the tree is one tab stop; and an asset carried from the keyboard lands in a folder.

use std::collections::HashSet;

use egui::{Key, Modifiers};
use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{
    Appearance, AssetGrid, AssetGridState, AssetItem, DragData, FileKind, Icon, MenuItem, Tree, TreeLoad, TreeLoads,
    TreeNode, TreeRowToggle, TreeSearch, TreeTrail, install, move_tree_node,
};

fn places() -> Vec<TreeNode> {
    vec![
        TreeNode::new("harbor", "Harbor").has_children(true),
        TreeNode::new("juniper", "Juniper").has_children(true),
    ]
}

struct Lazy {
    nodes: Vec<TreeNode>,
    loads: TreeLoads,
    open: HashSet<String>,
    chosen: Option<String>,
    asked: Vec<String>,
    refuse: bool,
}

fn lazy() -> Harness<'static, Lazy> {
    let mut harness = Harness::builder().with_size([360.0, 320.0]).build_ui_state(
        |ui, lazy: &mut Lazy| {
            install(ui.ctx(), &Appearance::default());
            let answer = Tree::new("places", &lazy.nodes, &mut lazy.chosen, &mut lazy.open)
                .lazy(&mut lazy.loads)
                .show(ui);
            lazy.asked.extend(answer.load);
        },
        Lazy {
            nodes: places(),
            loads: TreeLoads::new(),
            open: HashSet::new(),
            chosen: None,
            asked: Vec::new(),
            refuse: false,
        },
    );
    harness.run_steps(2);
    harness
}

/// The app's answer to every level asked for.
fn answer(harness: &mut Harness<'static, Lazy>) {
    let state = harness.state_mut();
    for id in std::mem::take(&mut state.asked) {
        let load = if state.refuse {
            TreeLoad::Failed { version: None }
        } else {
            TreeLoad::Done {
                children: vec![TreeNode::new(format!("{id}/north"), "North quay")],
                version: None,
            }
        };
        state.loads.insert(id, load);
    }
}

#[test]
fn a_level_loads_once_as_it_opens_and_a_refused_one_asks_again() {
    let mut harness = lazy();
    assert!(harness.state().asked.is_empty(), "nothing is asked while shut");
    harness.get_by_label("Harbor").click();
    harness.run_steps(1);
    harness.key_press(Key::ArrowRight);
    harness.run_steps(2);
    assert_eq!(harness.state().asked, ["harbor"]);
    harness.get_by_label("Loading");
    harness.run_steps(2);
    assert_eq!(harness.state().asked, ["harbor"], "asked once while it waits");
    answer(&mut harness);
    harness.run_steps(2);
    harness.get_by_label("North quay");

    harness.state_mut().refuse = true;
    harness.get_by_label("Juniper").click();
    harness.run_steps(1);
    harness.key_press(Key::ArrowRight);
    harness.run_steps(2);
    answer(&mut harness);
    harness.run_steps(2);
    harness.get_by_label("Try again").click();
    harness.run_steps(2);
    assert_eq!(harness.state().asked, ["juniper"], "Try again asks for the level again");
}

struct Searched {
    search: TreeSearch,
    query: String,
    asked: Vec<String>,
    open: HashSet<String>,
    chosen: Option<String>,
}

#[test]
fn the_apps_search_is_asked_once_and_its_answer_listed_with_trails() {
    let mut harness = Harness::builder().with_size([360.0, 320.0]).build_ui_state(
        |ui, s: &mut Searched| {
            install(ui.ctx(), &Appearance::default());
            let nodes = places();
            let answer = Tree::new("places", &nodes, &mut s.chosen, &mut s.open)
                .query(&s.query)
                .search(&mut s.search)
                .show(ui);
            s.asked.extend(answer.search);
        },
        Searched {
            search: TreeSearch::default(),
            query: "dock".into(),
            asked: Vec::new(),
            open: HashSet::new(),
            chosen: None,
        },
    );
    harness.run_steps(3);
    assert_eq!(harness.state().asked, ["dock"]);
    harness.get_by_label("Searching");
    let trail = TreeTrail {
        node: TreeNode::new("harbor/north/dock-3", "Dock 3"),
        ancestors: vec![
            TreeNode::new("harbor", "Harbor").has_children(true),
            TreeNode::new("harbor/north", "North quay").has_children(true),
        ],
    };
    harness.state_mut().search.found("dock", vec![trail]);
    harness.run_steps(2);
    harness.get_by_label("Dock 3").click();
    harness.run_steps(2);
    assert_eq!(harness.state().chosen.as_deref(), Some("harbor/north/dock-3"));
    assert!(harness.state().open.contains("harbor") && harness.state().open.contains("harbor/north"));

    harness.state_mut().query = "quay".into();
    harness.run_steps(2);
    assert_eq!(harness.state().asked, ["dock", "quay"]);
    harness.state_mut().search.failed("quay");
    harness.run_steps(2);
    harness.get_by_label("Try again").click();
    harness.run_steps(3);
    assert_eq!(harness.state().asked, ["dock", "quay", "quay"]);
}

struct Files {
    nodes: Vec<TreeNode>,
    open: HashSet<String>,
    chosen: Option<String>,
    open_on_choose: bool,
    action: Option<(String, usize)>,
    said: Option<String>,
}

fn files(open_on_choose: bool) -> Harness<'static, Files> {
    let nodes = vec![
        TreeNode::new("daily", "Daily").children(vec![TreeNode::new("monday", "Monday standup")]),
        TreeNode::new("runbooks", "Runbooks").children(vec![
            TreeNode::new("export", "nightly-export"),
            TreeNode::new("sync", "sync-inventory"),
        ]),
        TreeNode::new("inbox", "Inbox"),
    ];
    let mut harness = Harness::builder().with_size([360.0, 320.0]).build_ui_state(
        |ui, f: &mut Files| {
            install(ui.ctx(), &Appearance::default());
            let menu = |_: &TreeNode| Some(vec![MenuItem::action("Rename"), MenuItem::action("Delete")]);
            let anywhere = |_: &str, _: Option<&str>| true;
            let shut = |node: &TreeNode| (node.id == "inbox").then(|| "Read only".to_owned());
            let hidden = |_: &TreeNode| false;
            let toggles = [TreeRowToggle {
                id: "hidden",
                icon: Icon::EyeOff,
                icon_off: Some(Icon::Eye),
                label: "Hide",
                value: &hidden,
            }];
            let answer = Tree::new("files", &f.nodes, &mut f.chosen, &mut f.open)
                .open_on_choose(f.open_on_choose)
                .actions(&menu)
                .movable(&anywhere)
                .unavailable(&shut)
                .row_toggles(&toggles)
                .show(ui);
            if let Some((id, into, index)) = answer.moved {
                f.nodes = move_tree_node(&f.nodes, &id, into.as_deref(), index);
            }
            if answer.action.is_some() {
                f.action = answer.action;
            }
            if answer.said.is_some() {
                f.said = answer.said;
            }
        },
        Files {
            nodes,
            open: ["runbooks".to_owned()].into_iter().collect(),
            chosen: None,
            open_on_choose,
            action: None,
            said: None,
        },
    );
    harness.run_steps(2);
    harness
}

#[test]
fn a_branch_opens_as_it_is_chosen_only_with_open_on_choose() {
    let mut harness = files(false);
    harness.get_by_label("Daily").click();
    harness.run_steps(2);
    assert_eq!(harness.state().chosen.as_deref(), Some("daily"));
    assert!(!harness.state().open.contains("daily"));
    let mut harness = files(true);
    harness.get_by_label("Daily").click();
    harness.run_steps(2);
    assert!(harness.state().open.contains("daily"));
}

#[test]
fn a_shut_row_is_never_chosen() {
    let mut harness = files(false);
    harness.get_by_label("Inbox").click();
    harness.run_steps(2);
    assert_eq!(harness.state().chosen, None);
}

#[test]
fn alt_and_the_arrows_move_a_row_and_say_where() {
    let mut harness = files(false);
    harness.get_by_label("nightly-export").click();
    harness.run_steps(1);
    harness.key_press_modifiers(Modifiers::ALT, Key::ArrowDown);
    harness.run_steps(2);
    let runbooks: Vec<&str> = harness.state().nodes[1]
        .children
        .iter()
        .map(|n| n.id.as_str())
        .collect();
    assert_eq!(runbooks, ["sync", "export"]);
    assert_eq!(
        harness.state().said.as_deref(),
        Some("nightly-export moved to 2 of 2 in Runbooks")
    );
    // out beside its parent, then into the branch above it
    harness.key_press_modifiers(Modifiers::ALT, Key::ArrowLeft);
    harness.run_steps(2);
    let top: Vec<&str> = harness.state().nodes.iter().map(|n| n.id.as_str()).collect();
    assert_eq!(top, ["daily", "runbooks", "export", "inbox"]);
    harness.key_press_modifiers(Modifiers::ALT, Key::ArrowRight);
    harness.run_steps(2);
    let runbooks: Vec<&str> = harness.state().nodes[1]
        .children
        .iter()
        .map(|n| n.id.as_str())
        .collect();
    assert_eq!(runbooks, ["sync", "export"]);
}

#[test]
fn a_right_click_opens_the_rows_menu() {
    let mut harness = files(false);
    harness.get_by_label("Inbox").click_secondary();
    harness.run_steps(2);
    harness.get_by_label("Delete").click();
    harness.run_steps(2);
    assert_eq!(harness.state().action, Some(("inbox".to_owned(), 1)));
    assert_eq!(harness.state().chosen, None, "a right-click chooses nothing");
}

#[test]
fn the_tree_is_one_tab_stop_then_the_focused_rows_toggles() {
    let mut harness = files(false);
    harness.key_press(Key::Tab);
    harness.run_steps(2);
    assert!(harness.get_by_label("Daily").is_focused(), "Tab reaches the first row");
    harness.key_press(Key::ArrowDown);
    harness.run_steps(2);
    assert!(harness.get_by_label("Runbooks").is_focused());
    harness.key_press(Key::Tab);
    harness.run_steps(2);
    let hides: Vec<_> = harness.get_all_by_label("Hide").collect();
    assert_eq!(
        hides.iter().filter(|h| h.is_focused()).count(),
        1,
        "the focused row's toggle comes next"
    );
    harness.key_press(Key::Tab);
    harness.run_steps(2);
    assert!(
        harness.get_all_by_label("Hide").all(|h| !h.is_focused())
            && !harness.get_by_label("nightly-export").is_focused(),
        "no other row or toggle is a stop"
    );
}

struct Carry {
    items: Vec<AssetItem>,
    grid: AssetGridState,
    nodes: Vec<TreeNode>,
    open: HashSet<String>,
    chosen: Option<String>,
    dropped: Option<(DragData, Option<String>, usize)>,
}

#[test]
fn an_asset_carried_from_the_keyboard_lands_in_a_folder() {
    let mut harness = Harness::builder().with_size([420.0, 420.0]).build_ui_state(
        |ui, c: &mut Carry| {
            install(ui.ctx(), &Appearance::default());
            let takes = |data: &DragData| data.kind == sokkel_egui::ASSET_DRAG_KIND;
            let answer = Tree::new("folders", &c.nodes, &mut c.chosen, &mut c.open)
                .drops(Some(&takes), None)
                .show(ui);
            if answer.dropped.is_some() {
                c.dropped = answer.dropped;
            }
            AssetGrid::new("assets", &c.items, "Harbor", &mut c.grid)
                .draggable(true)
                .show(ui);
        },
        Carry {
            items: vec![
                AssetItem::new("beam", "beam.lua", FileKind::Script),
                AssetItem::new("planks", "Planks", FileKind::Material),
            ],
            grid: AssetGridState::default(),
            nodes: vec![
                TreeNode::new("materials", "Materials").has_children(true),
                TreeNode::new("scripts", "Scripts").has_children(true),
            ],
            open: HashSet::new(),
            chosen: None,
            dropped: None,
        },
    );
    harness.run_steps(2);
    harness.get_by_label("beam.lua").focus();
    harness.run_steps(2);
    harness.key_press(Key::Tab);
    harness.run_steps(2);
    assert!(
        harness.get_by_label("Drag beam.lua").is_focused(),
        "Tab from the tile reaches its grip"
    );
    harness.key_press(Key::Space);
    harness.run_steps(2);
    // the tree's ground first, then Materials, then Scripts
    harness.key_press(Key::ArrowDown);
    harness.run_steps(2);
    harness.key_press(Key::ArrowDown);
    harness.run_steps(2);
    harness.snapshot("tree_carry_over_scripts");
    harness.key_press(Key::Space);
    harness.run_steps(3);
    let (data, into, index) = harness.state().dropped.clone().expect("dropped");
    assert_eq!(data.value, "beam");
    assert_eq!(into.as_deref(), Some("scripts"));
    assert_eq!(index, 0);
}
