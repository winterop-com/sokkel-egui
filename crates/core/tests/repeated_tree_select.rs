//! A repeated group moves its rows with Move up and Move down, shut at the ends, and leaves out Add
//! at its most rows and every button read only; a tree select of several keeps its popover open
//! and counts its choices, an optional one clears from its Clear row; an emoji picker that is not
//! given its recent emoji keeps them itself.

use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{
    Appearance, EmojiPicker, RepeatedGroup, RepeatedOutcome, TreeNode, TreeSelect, emoji_recent_storage_id, install,
    recent_after,
};

struct Group {
    rows: Vec<&'static str>,
    read_only: bool,
    last: Option<(usize, usize)>,
}

fn group(read_only: bool) -> Harness<'static, Group> {
    let mut harness = Harness::builder().with_size([480.0, 420.0]).build_ui_state(
        |ui, group: &mut Group| {
            install(ui.ctx(), &Appearance::default());
            let out: RepeatedOutcome = RepeatedGroup::new("Steps", group.rows.len())
                .max(Some(3))
                .moves(true)
                .read_only(group.read_only)
                .show(ui, |ui, index| {
                    ui.label(group.rows[index]);
                });
            if let Some((from, to)) = out.moved {
                let row = group.rows.remove(from);
                group.rows.insert(to, row);
                group.last = Some((from, to));
            }
        },
        Group {
            rows: vec!["export", "sync", "rebuild"],
            read_only,
            last: None,
        },
    );
    harness.run_steps(2);
    harness
}

#[test]
fn move_up_and_down_answer_the_move_and_are_shut_at_the_ends() {
    let mut harness = group(false);
    assert!(
        harness.query_by_label("Add").is_none(),
        "no Add at the group's most rows"
    );
    harness.get_by_label("Move down: Item 1").click();
    harness.run_steps(2);
    assert_eq!(harness.state().rows, ["sync", "export", "rebuild"]);
    harness.get_by_label("Move up: Item 3").click();
    harness.run_steps(2);
    assert_eq!(harness.state().rows, ["sync", "rebuild", "export"]);
    harness.state_mut().last = None;
    // the first row's Move up is shut, but still reached and said
    harness.get_by_label("Move up: Item 1").click();
    harness.run_steps(2);
    assert_eq!(harness.state().last, None);
    assert_eq!(harness.state().rows, ["sync", "rebuild", "export"]);
    assert!(harness.query_by_label("Remove: Item 2").is_some());
}

#[test]
fn a_read_only_group_has_no_buttons() {
    let harness = group(true);
    assert!(harness.query_by_label("Move up: Item 2").is_none());
    assert!(harness.query_by_label("Remove: Item 2").is_none());
}

fn places() -> Vec<TreeNode> {
    vec![TreeNode::new("harbor", "Harbor").children(vec![
        TreeNode::new("dock-1", "Dock 1"),
        TreeNode::new("dock-2", "Dock 2"),
        TreeNode::new("dock-3", "Dock 3"),
    ])]
}

#[test]
fn several_chosen_keep_the_popover_open_and_are_counted() {
    let nodes = places();
    let mut harness = Harness::builder().with_size([480.0, 480.0]).build_ui_state(
        |ui, chosen: &mut Vec<String>| {
            install(ui.ctx(), &Appearance::default());
            TreeSelect::multiple("docks", &nodes, chosen)
                .expanded(["harbor"])
                .default_open(true)
                .show(ui);
        },
        vec!["dock-1".to_owned()],
    );
    harness.run_steps(2);
    harness.get_by_label("Dock 3").click();
    harness.run_steps(2);
    assert_eq!(harness.state(), &["dock-1", "dock-3"]);
    assert!(harness.query_by_label("Dock 2").is_some(), "the popover stays open");
    assert!(
        harness.query_by_label("2 chosen").is_some(),
        "the count named by its words"
    );
}

#[test]
fn an_optional_select_clears_from_its_clear_row_and_closes() {
    let nodes = places();
    let mut harness = Harness::builder().with_size([480.0, 480.0]).build_ui_state(
        |ui, chosen: &mut Option<String>| {
            install(ui.ctx(), &Appearance::default());
            TreeSelect::new("dock", &nodes, chosen)
                .optional(true)
                .default_open(true)
                .show(ui);
        },
        Some("dock-2".to_owned()),
    );
    harness.run_steps(2);
    harness.get_by_label("Clear").click();
    harness.run_steps(2);
    assert_eq!(harness.state(), &None);
    assert!(harness.query_by_label("Dock 2").is_none(), "the popover closed");
}

#[test]
fn the_recent_list_puts_the_pick_first_and_keeps_to_its_limit() {
    let recent: Vec<String> = ["a", "b", "c"].map(String::from).to_vec();
    assert_eq!(recent_after(&recent, "c", 3), ["c", "a", "b"]);
    assert_eq!(recent_after(&recent, "d", 3), ["d", "a", "b"]);
}

#[test]
fn a_picker_not_given_its_recent_emoji_keeps_them() {
    let mut harness = Harness::builder().with_size([400.0, 480.0]).build_ui_state(
        |ui, picked: &mut Option<Vec<String>>| {
            install(ui.ctx(), &Appearance::default());
            let out = EmojiPicker::new("keeps").store_key("story").show(ui);
            if out.recent.is_some() {
                *picked = out.recent;
            }
        },
        None,
    );
    harness.run_steps(2);
    // the grid's first emoji, under the first heading
    harness.get_by_label("grinning face").click();
    harness.run_steps(2);
    assert_eq!(harness.state().as_deref(), Some(&["\u{1F600}".to_owned()][..]));
    assert!(
        harness.query_all_by_label("Recent").next().is_some(),
        "the kept emoji head the list"
    );
    // kept in egui's persisted memory, which eframe saves between runs
    let kept = harness
        .ctx
        .data_mut(|d| d.get_persisted::<Vec<String>>(emoji_recent_storage_id("story")));
    assert_eq!(kept.as_deref(), Some(&["\u{1F600}".to_owned()][..]));
}
