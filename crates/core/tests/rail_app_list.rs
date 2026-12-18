//! The rail as a list of an app's own things: titles as written, a parent's open icon (its fold
//! button on a parent with a page of its own, a press on the row on one without), an entry's menu
//! from its more button and a secondary click, and the place shown on its wash alone.

use egui::accesskit::Role;
use egui::{Key, Rect, UiBuilder, pos2, vec2};
use egui_kittest::{
    Harness, SnapshotResults,
    kittest::{NodeT, Queryable},
};
use sokkel_egui::{
    Appearance, Icon, MenuItem, Rail, RailAction, RailActiveStyle, RailEntry, RailGroup, RailTitleStyle, Scheme,
    install,
};

#[derive(Default)]
struct List {
    place: String,
    collapsed: bool,
    chosen: Vec<RailAction>,
}

fn groups() -> Vec<RailGroup> {
    vec![
        RailGroup::new(
            None,
            [
                RailEntry::new("overview", "Overview", Icon::LayoutDashboard),
                RailEntry::new("runs", "Runs", Icon::Play).count(4),
            ],
        ),
        RailGroup::new(
            Some("Projects"),
            [
                RailEntry::new("harbor", "harbor", Icon::Folder)
                    .open_icon(Icon::FolderOpen)
                    .page(false)
                    .entries([
                        RailEntry::text("harbor/sync", "sync-inventory over the weekend"),
                        RailEntry::text("harbor/index", "rebuild-index timings"),
                    ]),
                RailEntry::new("juniper", "juniper", Icon::Folder)
                    .open_icon(Icon::FolderOpen)
                    .entries([RailEntry::text("juniper/digest", "send-digest wording")]),
            ],
        )
        .title_style(RailTitleStyle::Sentence),
        RailGroup::new(
            Some("Recent"),
            [
                RailEntry::text("drift", "Scheduler clock drift"),
                RailEntry::text("limits", "Rate limits on the api").unread(true),
            ],
        )
        .title_style(RailTitleStyle::Sentence),
    ]
}

fn menu(entry: &RailEntry) -> Option<Vec<MenuItem>> {
    match entry.id.as_str() {
        // a menu of separators alone is no menu
        "overview" => Some(vec![MenuItem::Separator]),
        _ => Some(vec![
            MenuItem::action("Rename").icon(Icon::PencilLine),
            MenuItem::Separator,
            MenuItem::action("Delete").icon(Icon::Trash2).destructive(),
        ]),
    }
}

fn rail(scheme: Scheme, collapsed: bool) -> Harness<'static, List> {
    let appearance = Appearance {
        scheme,
        ..Appearance::default()
    };
    let mut harness = Harness::builder().with_size(vec2(480.0, 560.0)).build_ui_state(
        move |ui, list: &mut List| {
            install(ui.ctx(), &appearance);
            let groups = groups();
            let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(Rail::width(list.collapsed), 560.0));
            let mut chosen = None;
            ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
                ui.add(
                    Rail::new("Tidevann", &groups, &mut list.place)
                        .collapsed(list.collapsed)
                        .active_style(RailActiveStyle::Wash)
                        .actions(&menu, &mut chosen),
                );
            });
            list.chosen.extend(chosen);
        },
        List {
            place: "harbor/sync".into(),
            collapsed,
            ..Default::default()
        },
    );
    harness.run_steps(3);
    harness
}

fn expanded(harness: &Harness<'_, List>, role: Role, label: &str) -> Option<bool> {
    harness
        .get_all_by_role_and_label(role, label)
        .find_map(|node| node.accesskit_node().data().is_expanded())
}

fn focused(harness: &Harness<'_, List>, label: &str) -> bool {
    harness.get_by_label(label).accesskit_node().is_focused()
}

#[test]
fn a_folder_without_a_page_folds_on_its_row() {
    let mut harness = rail(Scheme::Light, false);
    // harbor holds the place shown: open, its conversations under it
    assert_eq!(expanded(&harness, Role::Button, "harbor"), Some(true));
    assert!(harness.query_by_label("rebuild-index timings").is_some());
    harness.get_by_role_and_label(Role::Button, "harbor").click();
    harness.run_steps(2);
    assert_eq!(expanded(&harness, Role::Button, "harbor"), Some(false));
    assert!(harness.query_by_label("rebuild-index timings").is_none());
    // folding it chose no place
    assert_eq!(harness.state().place, "harbor/sync");
}

#[test]
fn a_folder_with_a_page_folds_by_its_icon() {
    let mut harness = rail(Scheme::Light, false);
    // juniper is its row, which leads to its page, and its fold button over its icon
    let both: Vec<_> = harness.get_all_by_role_and_label(Role::Button, "juniper").collect();
    assert_eq!(both.len(), 2);
    assert_eq!(expanded(&harness, Role::Button, "juniper"), Some(false));
    assert!(harness.query_by_label("send-digest wording").is_none());
    let fold = harness
        .get_all_by_role_and_label(Role::Button, "juniper")
        .find(|node| node.accesskit_node().data().is_expanded().is_some())
        .expect("a fold button");
    fold.click();
    harness.run_steps(2);
    assert_eq!(expanded(&harness, Role::Button, "juniper"), Some(true));
    assert!(harness.query_by_label("send-digest wording").is_some());
    assert_eq!(harness.state().place, "harbor/sync", "the fold button leads nowhere");
    // the row itself leads to the page
    harness
        .get_all_by_role_and_label(Role::Button, "juniper")
        .find(|node| node.accesskit_node().data().is_expanded().is_none())
        .expect("the row")
        .click();
    harness.run_steps(2);
    assert_eq!(harness.state().place, "juniper");
}

#[test]
fn the_more_button_is_a_tab_stop_after_its_entry() {
    let mut harness = rail(Scheme::Light, false);
    // every entry with items has its button, named for it, even while unseen; separators alone are
    // no menu
    assert!(harness.query_by_label("Actions for Overview").is_none());
    assert!(harness.query_by_label("Actions for Runs").is_some());
    assert!(harness.query_by_label("Actions for harbor").is_some());
    assert!(
        harness
            .query_by_label("Actions for sync-inventory over the weekend")
            .is_some()
    );
    harness.get_by_role_and_label(Role::Button, "Runs").focus();
    harness.run_steps(2);
    harness.key_press(Key::Tab);
    harness.run_steps(2);
    assert!(focused(&harness, "Actions for Runs"));
    // focused, the button shows over the count
    harness.snapshot("rail_app_list_more_focused");
}

#[test]
fn the_keys_open_the_menu_and_escape_gives_the_focus_back() {
    for key in [Key::Enter, Key::Space, Key::ArrowDown] {
        let mut harness = rail(Scheme::Light, false);
        harness.get_by_label("Actions for Runs").focus();
        harness.run_steps(2);
        harness.key_press(key);
        harness.run_steps(3);
        assert!(focused(&harness, "Rename"), "{key:?} opens the menu on its first item");
        harness.key_press(Key::Escape);
        harness.run_steps(3);
        assert!(harness.query_by_label("Rename").is_none(), "Escape closes the menu");
        assert!(
            focused(&harness, "Actions for Runs"),
            "the focus goes back to the button"
        );
    }
}

#[test]
fn an_item_chosen_lands_with_its_entry() {
    let mut harness = rail(Scheme::Light, false);
    harness.get_by_label("Actions for Scheduler clock drift").click();
    harness.run_steps(3);
    harness.snapshot("rail_app_list_menu");
    harness.get_by_label("Delete").click();
    harness.run_steps(3);
    assert_eq!(
        harness.state().chosen,
        [RailAction {
            entry: "drift".into(),
            item: 2
        }]
    );
    assert!(harness.query_by_label("Delete").is_none(), "an item closes the menu");
}

#[test]
fn a_secondary_click_on_the_row_opens_the_same_menu() {
    let mut harness = rail(Scheme::Light, false);
    harness.get_by_role_and_label(Role::Button, "Runs").click_secondary();
    harness.run_steps(3);
    harness.get_by_label("Rename").click();
    harness.run_steps(3);
    assert_eq!(
        harness.state().chosen,
        [RailAction {
            entry: "runs".into(),
            item: 0
        }]
    );
    assert_eq!(harness.state().place, "harbor/sync", "the right-click chose no place");
}

#[test]
fn a_collapsed_rail_has_no_entry_menus() {
    let harness = rail(Scheme::Light, true);
    assert!(harness.query_by_label("Actions for Runs").is_none());
    // a conversation without a mark stands as its initial, named in its tooltip
    assert!(
        harness
            .query_by_role_and_label(Role::Button, "Scheduler clock drift")
            .is_some()
    );
}

#[test]
fn the_list_in_both_schemes() {
    let mut results = SnapshotResults::new();
    for (scheme, name) in [(Scheme::Light, "rail_app_list"), (Scheme::Dark, "rail_app_list_dark")] {
        let mut harness = rail(scheme, false);
        // the pointer over the conversation shown: its more button shows on the wash and its words
        // fade out under it
        let over = harness
            .get_by_role_and_label(Role::Button, "sync-inventory over the weekend")
            .rect()
            .center();
        harness.hover_at(pos2(over.x, over.y));
        harness.run_steps(2);
        results.add(harness.try_snapshot(name));
        results.extend_harness(&mut harness);
    }
    for (scheme, name) in [
        (Scheme::Light, "rail_app_list_collapsed"),
        (Scheme::Dark, "rail_app_list_collapsed_dark"),
    ] {
        let mut harness = rail(scheme, true);
        results.add(harness.try_snapshot(name));
        results.extend_harness(&mut harness);
    }
}

#[test]
fn the_arrows_fold_a_parent_from_its_row_and_from_its_entries() {
    let mut harness = rail(Scheme::Light, false);
    // juniper folded: ArrowRight on its row unfolds it, ArrowLeft folds it again
    harness
        .get_all_by_role_and_label(Role::Button, "juniper")
        .find(|node| node.accesskit_node().data().is_expanded().is_none())
        .expect("the row")
        .focus();
    harness.run_steps(2);
    harness.key_press(Key::ArrowRight);
    harness.run_steps(2);
    assert_eq!(expanded(&harness, Role::Button, "juniper"), Some(true));
    harness.key_press(Key::ArrowLeft);
    harness.run_steps(2);
    assert_eq!(expanded(&harness, Role::Button, "juniper"), Some(false));
    // from one of harbor's conversations, ArrowLeft folds harbor and its row takes the focus
    harness
        .get_by_role_and_label(Role::Button, "rebuild-index timings")
        .focus();
    harness.run_steps(2);
    harness.key_press(Key::ArrowLeft);
    harness.run_steps(2);
    assert_eq!(expanded(&harness, Role::Button, "harbor"), Some(false));
    assert!(
        harness
            .get_by_role_and_label(Role::Button, "harbor")
            .accesskit_node()
            .is_focused()
    );
    assert_eq!(harness.state().place, "harbor/sync", "the keys chose no place");
}
