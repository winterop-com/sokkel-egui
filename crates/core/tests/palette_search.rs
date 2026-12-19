//! The palette's own search as the web's `PaletteSearch`: the first query asked at once and a
//! changed one after its pause (`debounce`), a failed search's words and Retry, and the row to the
//! full results page (`onSeeAll`).

use std::cell::RefCell;

use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{
    CommandGroup, CommandPalette, MenuItem, PaletteOutcome, PaletteSearch, SearchGroup, SearchResult, install,
};

struct Held {
    groups: Vec<CommandGroup>,
    query: String,
    highlight: usize,
    failed: Option<String>,
    asked: RefCell<Vec<String>>,
    last: PaletteOutcome,
}

fn harness(query: &str, failed: Option<&str>) -> Harness<'static, Held> {
    let held = Held {
        groups: vec![CommandGroup::new("Runs", [MenuItem::action("Rerun nightly-export")])],
        query: query.into(),
        highlight: 0,
        failed: failed.map(Into::into),
        asked: RefCell::new(Vec::new()),
        last: PaletteOutcome::default(),
    };
    Harness::builder()
        .with_size([800.0, 600.0])
        .with_step_dt(0.05)
        .build_ui_state(
            |ui, held: &mut Held| {
                install(ui.ctx(), &Default::default());
                let asked = &held.asked;
                let search = |query: &str| {
                    asked.borrow_mut().push(query.to_owned());
                    vec![SearchGroup {
                        kind: "jobs".into(),
                        title: "Jobs".into(),
                        results: vec![SearchResult {
                            id: "harbor-sync".into(),
                            title: format!("{query} job"),
                            ..Default::default()
                        }],
                        total: None,
                    }]
                };
                let outcome = CommandPalette::new("palette", &held.groups, &mut held.query, &mut held.highlight)
                    .search(PaletteSearch::new(&search).see_all(true).failed(held.failed.clone()))
                    .show(ui.ctx());
                if outcome != PaletteOutcome::default() {
                    held.last = outcome;
                }
            },
            held,
        )
}

fn last_asked(harness: &Harness<'static, Held>) -> Option<String> {
    harness.state().asked.borrow().last().cloned()
}

#[test]
fn the_first_query_is_asked_at_once_and_a_change_after_its_pause() {
    let mut harness = harness("har", None);
    harness.step();
    assert_eq!(last_asked(&harness).as_deref(), Some("har"));
    harness.state_mut().query = "harbor".into();
    // a twentieth of a second a step: before 150 ms the earlier query is still the one asked
    harness.run_steps(2);
    assert_eq!(last_asked(&harness).as_deref(), Some("har"));
    harness.run_steps(3);
    assert_eq!(last_asked(&harness).as_deref(), Some("harbor"));
}

#[test]
fn a_failed_search_says_so_over_retry_and_lists_no_result() {
    let mut harness = harness("harbor", Some("down"));
    harness.run_steps(3);
    assert!(harness.query_by_label("The search did not answer.").is_some());
    assert!(harness.query_by_label("harbor job").is_none());
    assert!(harness.query_by_label("No command matches.").is_none());
    harness.get_by_label("Retry").click();
    harness.run_steps(2);
    assert!(harness.state().last.retry);
}

#[test]
fn the_list_ends_in_the_row_to_every_result_which_enter_takes() {
    let mut harness = harness("harbor", None);
    harness.run_steps(3);
    assert!(
        harness
            .query_by_label("See all results for \u{201c}harbor\u{201d}")
            .is_some()
    );
    harness.key_press(egui::Key::End);
    harness.step();
    harness.key_press(egui::Key::Enter);
    harness.step();
    assert_eq!(harness.state().last.see_all.as_deref(), Some("harbor"));
    assert!(harness.state().last.close);
}
