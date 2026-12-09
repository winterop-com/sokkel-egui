//! A tree of several choices chooses as an editor's hierarchy does (a press alone, Cmd one more,
//! Shift the run) or by its boxes; a row renamed in place keeps a name the app takes and says why
//! it refuses one; a row toggle hands back its new value.

use std::collections::HashSet;

use egui::{Key, Modifiers};
use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{Appearance, Icon, Tree, TreeNode, TreeRowToggle, TreeSelectionBehavior, install, rename_tree_node};

struct Scene {
    nodes: Vec<TreeNode>,
    chosen: Vec<String>,
    open: HashSet<String>,
    behavior: TreeSelectionBehavior,
    hidden: HashSet<String>,
}

fn scene(behavior: TreeSelectionBehavior) -> Harness<'static, Scene> {
    let nodes = vec![TreeNode::new("pier-scene", "Pier scene").children(vec![
        TreeNode::new("camera", "Main camera"),
        TreeNode::new("sun", "Sun light"),
        TreeNode::new("water", "Water"),
        TreeNode::new("buoys", "Buoys").renamable(false),
    ])];
    let mut harness = Harness::builder().with_size([360.0, 240.0]).build_ui_state(
        |ui, scene: &mut Scene| {
            install(ui.ctx(), &Appearance::default());
            let hidden = scene.hidden.clone();
            let is_hidden = move |node: &TreeNode| hidden.contains(&node.id);
            let toggles = [TreeRowToggle {
                id: "hidden",
                icon: Icon::EyeOff,
                icon_off: Some(Icon::Eye),
                label: "Hide",
                value: &is_hidden,
            }];
            let refuse = |_: &str, name: &str| (name == "Water").then(|| "Water is taken".to_owned());
            let answer = Tree::multiple("scene", &scene.nodes, &mut scene.chosen, &mut scene.open)
                .behavior(scene.behavior)
                .rename(&refuse)
                .row_toggles(&toggles)
                .show(ui);
            if let Some((id, name)) = answer.renamed {
                scene.nodes = rename_tree_node(&scene.nodes, &id, &name);
            }
            if let Some((id, _, on)) = answer.toggled {
                if on {
                    scene.hidden.insert(id);
                } else {
                    scene.hidden.remove(&id);
                }
            }
        },
        Scene {
            nodes,
            chosen: Vec::new(),
            open: ["pier-scene".to_owned()].into_iter().collect(),
            behavior,
            hidden: HashSet::new(),
        },
    );
    harness.run_steps(2);
    harness
}

#[test]
fn a_press_chooses_alone_cmd_adds_and_shift_takes_the_run() {
    let mut harness = scene(TreeSelectionBehavior::Replace);
    harness.get_by_label("Main camera").click();
    harness.run_steps(2);
    assert_eq!(harness.state().chosen, ["camera"]);
    harness.get_by_label("Water").click_modifiers(Modifiers::COMMAND);
    harness.run_steps(2);
    assert_eq!(harness.state().chosen, ["camera", "water"]);
    harness.get_by_label("Sun light").click();
    harness.run_steps(2);
    harness.get_by_label("Buoys").click_modifiers(Modifiers::SHIFT);
    harness.run_steps(2);
    assert_eq!(harness.state().chosen, ["sun", "water", "buoys"]);
    // Shift with Down carries the run on from the anchor
    harness.get_by_label("Main camera").click();
    harness.run_steps(2);
    harness.key_press_modifiers(Modifiers::SHIFT, Key::ArrowDown);
    harness.run_steps(2);
    assert_eq!(harness.state().chosen, ["camera", "sun"]);
}

#[test]
fn with_boxes_a_press_adds_or_takes_away_its_row() {
    let mut harness = scene(TreeSelectionBehavior::Toggle);
    harness.get_by_label("Main camera").click();
    harness.run_steps(2);
    harness.get_by_label("Water").click();
    harness.run_steps(2);
    assert_eq!(harness.state().chosen, ["camera", "water"]);
    harness.get_by_label("Main camera").click();
    harness.run_steps(2);
    assert_eq!(harness.state().chosen, ["water"]);
}

#[test]
fn a_rename_is_refused_with_its_reason_then_kept() {
    let mut harness = scene(TreeSelectionBehavior::Replace);
    harness.get_by_label("Sun light").click();
    harness.run_steps(2);
    harness.key_press(Key::F2);
    harness.run_steps(3);
    let field = harness.get_by_label("Rename Sun light");
    field.type_text("Water");
    harness.run_steps(2);
    harness.key_press(Key::Enter);
    harness.run_steps(3);
    assert!(
        harness.query_by_label("Water is taken").is_some(),
        "the refusal is said"
    );
    assert_eq!(harness.state().nodes[0].children[1].label, "Sun light");
    harness.get_by_label("Rename Sun light").type_text(" two");
    harness.run_steps(2);
    assert!(
        harness.query_by_label("Water is taken").is_none(),
        "a changed name drops the refusal"
    );
    harness.key_press(Key::Enter);
    harness.run_steps(3);
    assert_eq!(harness.state().nodes[0].children[1].label, "Water two");
}

#[test]
fn escape_drops_a_rename_and_a_kept_name_cannot_be_renamed() {
    let mut harness = scene(TreeSelectionBehavior::Replace);
    harness.get_by_label("Main camera").click();
    harness.run_steps(2);
    harness.key_press(Key::F2);
    harness.run_steps(3);
    harness.get_by_label("Rename Main camera").type_text("Deck camera");
    harness.run_steps(2);
    harness.key_press(Key::Escape);
    harness.run_steps(3);
    assert_eq!(harness.state().nodes[0].children[0].label, "Main camera");
    harness.get_by_label("Buoys").click();
    harness.run_steps(2);
    harness.key_press(Key::F2);
    harness.run_steps(3);
    assert!(harness.query_by_label("Rename Buoys").is_none());
}

#[test]
fn a_row_toggle_hands_back_its_new_value() {
    let mut harness = scene(TreeSelectionBehavior::Replace);
    harness.get_all_by_label("Hide").nth(3).expect("water's toggle").click();
    harness.run_steps(2);
    assert!(harness.state().hidden.contains("water"));
}
