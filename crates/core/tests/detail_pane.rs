//! The detail pane: each section's terms share one column (as wide as its longest term, or as
//! set), section actions sit in the heading's row without moving what follows, the sentence is
//! said, the sections' verbs follow them, and the pane takes no keys of its own: Tab walks its
//! controls in order.

use std::sync::{Arc, Mutex};

use egui::{Key, Rect};
use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{
    Button, ButtonSize, DescriptionList, DetailPane, DetailSection, Icon, IconButton, TextRole, install, tokens,
};

/// Where things were drawn, by name.
type Drawn = Arc<Mutex<Vec<(&'static str, Rect)>>>;

fn mark(drawn: &Drawn, name: &'static str, ui: &mut egui::Ui) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(8.0, 8.0), egui::Sense::hover());
    drawn.lock().unwrap().push((name, rect));
}

fn at(drawn: &Drawn, name: &str) -> Rect {
    drawn
        .lock()
        .unwrap()
        .iter()
        .find(|(n, _)| *n == name)
        .unwrap_or_else(|| panic!("nothing drawn as {name}"))
        .1
}

fn harness(pane: impl Fn(&mut egui::Ui, &Drawn) + 'static, drawn: Drawn) -> Harness<'static> {
    let mut harness = Harness::builder().with_size([360.0, 600.0]).build_ui(move |ui| {
        install(ui.ctx(), &Default::default());
        pane(ui, &drawn);
    });
    harness.run_steps(3);
    harness
}

#[test]
fn a_sections_terms_share_a_column_as_wide_as_its_longest_term() {
    let drawn: Drawn = Arc::default();
    let _h = harness(
        |ui, drawn| {
            let (a, b, c) = (drawn.clone(), drawn.clone(), drawn.clone());
            let left = ui.max_rect().left();
            drawn
                .lock()
                .unwrap()
                .push(("left", Rect::from_min_size(egui::pos2(left, 0.0), egui::Vec2::ZERO)));
            DetailPane::new()
                .section(
                    DetailSection::new("run", "Run").facts(
                        DescriptionList::new()
                            .item("Job", move |ui| mark(&a, "job", ui))
                            .item("Started by", move |ui| mark(&b, "started", ui)),
                    ),
                )
                .section(
                    DetailSection::new("owner", "Owner")
                        .facts(DescriptionList::new().item("Job", move |ui| mark(&c, "short", ui))),
                )
                .show(ui);
        },
        drawn.clone(),
    );
    let (job, started, short) = (at(&drawn, "job"), at(&drawn, "started"), at(&drawn, "short"));
    assert_eq!(job.left(), started.left(), "one column in a section");
    assert!(
        short.left() < job.left(),
        "a section of short terms has a narrower column of its own"
    );
}

#[test]
fn a_set_term_width_puts_every_value_after_it() {
    let drawn: Drawn = Arc::default();
    let _h = harness(
        |ui, drawn| {
            let (a, b) = (drawn.clone(), drawn.clone());
            let left = ui.max_rect().left();
            drawn
                .lock()
                .unwrap()
                .push(("left", Rect::from_min_size(egui::pos2(left, 0.0), egui::Vec2::ZERO)));
            DetailPane::new()
                .term_width(64.0)
                .section(
                    DetailSection::new("run", "Run")
                        .facts(DescriptionList::new().item("Started by", move |ui| mark(&a, "one", ui))),
                )
                .section(
                    DetailSection::new("owner", "Owner")
                        .facts(DescriptionList::new().item("Job", move |ui| mark(&b, "two", ui))),
                )
                .show(ui);
        },
        drawn.clone(),
    );
    let left = at(&drawn, "left").left();
    // 16 in, the 64 column, 12 between a term and its value
    assert_eq!(at(&drawn, "one").left(), left + 16.0 + 64.0 + 12.0);
    assert_eq!(at(&drawn, "two").left(), left + 16.0 + 64.0 + 12.0);
}

#[test]
fn section_actions_stand_in_the_headings_row_and_move_nothing() {
    let drawn: Drawn = Arc::default();
    let _h = harness(
        |ui, drawn| {
            let (a, b, c) = (drawn.clone(), drawn.clone(), drawn.clone());
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(160.0);
                    DetailPane::new()
                        .section(DetailSection::new("plain", "Plain").content(move |ui| mark(&a, "plain", ui)))
                        .show(ui);
                });
                ui.vertical(|ui| {
                    ui.set_width(160.0);
                    DetailPane::new()
                        .section(
                            DetailSection::new("acted", "Acted")
                                .actions(move |ui| {
                                    let response = ui.add(IconButton::new(Icon::Pencil, "Edit").xs());
                                    c.lock().unwrap().push(("action", response.rect));
                                })
                                .content(move |ui| mark(&b, "acted", ui)),
                        )
                        .show(ui);
                });
            });
        },
        drawn.clone(),
    );
    let (plain, acted, action) = (at(&drawn, "plain"), at(&drawn, "acted"), at(&drawn, "action"));
    assert_eq!(
        plain.top(),
        acted.top(),
        "the heading's row is 20 in the flow either way"
    );
    // the row: 12 down, 28 tall reaching 4 over the 20 in the flow; the action in its middle
    let row_middle = acted.top() - 8.0 - 10.0;
    assert!(
        (action.center().y - row_middle).abs() < 0.5,
        "the action sits in the row's middle"
    );
    assert!(
        action.left() > acted.left() + 100.0,
        "the action stands at the row's end"
    );
}

#[test]
fn the_sentence_is_said_and_tab_walks_the_controls_in_order() {
    let mut harness = Harness::builder().with_size([360.0, 600.0]).build_ui(|ui| {
        install(ui.ctx(), &Default::default());
        let t = tokens(ui.ctx());
        DetailPane::new()
            .section(
                DetailSection::new("event", "Event")
                    .summary("grace changed the schedule of nightly-export")
                    .actions(|ui| {
                        ui.add(IconButton::new(Icon::Pencil, "Edit the schedule").xs());
                    })
                    .facts(
                        DescriptionList::new()
                            .code("Action", "job.update")
                            .maybe("Next", None::<String>),
                    ),
            )
            .section(DetailSection::new("note", "Note").content(move |ui| {
                ui.label(TextRole::Body.rich(&t, "Kept for 30 days"));
            }))
            .actions(|ui| {
                ui.add(Button::new("Run again").size(ButtonSize::Sm));
                ui.add(Button::new("Rename").size(ButtonSize::Sm));
            })
            .show(ui);
    });
    harness.run_steps(3);
    assert!(
        harness
            .query_by_label("grace changed the schedule of nightly-export")
            .is_some()
    );
    assert!(harness.query_by_label("EVENT").is_some(), "the heading in capitals");
    assert!(
        harness.query_by_label("Kept for 30 days").is_some(),
        "the content after the facts"
    );
    harness.key_press(Key::Tab);
    harness.run_steps(2);
    assert!(harness.get_by_label("Edit the schedule").is_focused());
    harness.key_press(Key::Tab);
    harness.run_steps(2);
    assert!(
        harness.get_by_label("Run again").is_focused(),
        "the verbs after the sections"
    );
    harness.key_press(Key::Tab);
    harness.run_steps(2);
    assert!(harness.get_by_label("Rename").is_focused());
}
