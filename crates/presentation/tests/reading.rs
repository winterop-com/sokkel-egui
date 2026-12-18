//! What a screen reader hears of a slide: each layout's words given to AccessKit in the order the
//! web's markup reads them, inside the stage's group (headings, lines, a figure with its quote, an
//! ordered list with the current step marked, the comparison's sections), nothing of a preview, and
//! a deck saying each move in a polite live region.

use egui::Key;
use egui::accesskit::{AriaCurrent, Live, Role};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::{Harness, Node};
use sokkel_egui::{Appearance, install};
use sokkel_egui_presentation::{
    ComparisonSlide, Deck, DeckSlide, QuoteSlide, Slide, SlideView, Stage, StatementSlide, StepsLater, StepsSlide,
    TitleSlide,
};

/// A harness drawing `slide` on a stage named "Slide 1 of 1", at `step` of `steps`.
fn staged(step: usize, steps: usize, slide: impl Fn(&mut egui::Ui, &SlideView) + 'static) -> Harness<'static> {
    let mut harness = Harness::builder().with_size([640.0, 380.0]).build_ui(move |ui| {
        install(ui.ctx(), &Appearance::default());
        let _ = Stage::new("reading")
            .step(step, steps)
            .label("Slide 1 of 1")
            .show(ui, |ui, view| slide(ui, view));
    });
    harness.run_steps(2);
    harness
}

/// What a node says: its label, or a line's value.
fn says(node: &Node<'_>) -> String {
    let node = node.accesskit_node();
    let said = if node.role() == Role::Label {
        node.value()
    } else {
        node.label()
    };
    said.unwrap_or_default()
}

/// The roles and words under the stage's group, in the order a screen reader reads them, less the
/// containers it passes through without a word (each `Ui`'s) and a label's runs of text.
fn read(harness: &Harness<'_>) -> Vec<(Role, String)> {
    harness
        .get_by_role_and_label(Role::Group, "Slide 1 of 1")
        .children_recursive()
        .map(|node| (node.accesskit_node().role(), says(&node)))
        .filter(|(role, _)| !matches!(role, Role::GenericContainer | Role::TextRun))
        .collect()
}

fn line(words: &str) -> (Role, String) {
    (Role::Label, words.to_owned())
}

#[test]
fn a_title_slide_reads_its_kicker_its_heading_and_its_subtitle() {
    let harness = staged(0, 1, |ui, view| {
        TitleSlide::new("Nightly-export moves")
            .kicker("Harbor · Q3")
            .subtitle("What changed, and why")
            .show(ui, view);
    });
    assert_eq!(
        read(&harness),
        [
            line("Harbor · Q3"),
            (Role::Heading, "Nightly-export moves".into()),
            line("What changed, and why"),
        ]
    );
    let heading = harness.get_by_role_and_label(Role::Heading, "Nightly-export moves");
    assert_eq!(heading.accesskit_node().level(), Some(2));
}

#[test]
fn a_free_slide_reads_its_header_and_then_the_apps_own() {
    let harness = staged(0, 1, |ui, view| {
        Slide::new()
            .kicker("Runs")
            .headline("Failures by night")
            .body(|ui, _| {
                ui.label("The chart");
            })
            .show(ui, view);
    });
    assert_eq!(
        read(&harness),
        [
            line("Runs"),
            (Role::Heading, "Failures by night".into()),
            line("The chart"),
        ]
    );
}

#[test]
fn a_statement_slide_reads_its_lines_in_order() {
    let harness = staged(0, 1, |ui, view| {
        StatementSlide::new("of nightly runs finish on time")
            .figure("99.8%")
            .kicker("Since March")
            .detail("Up from 91% a year ago")
            .show(ui, view);
    });
    assert_eq!(
        read(&harness),
        [
            line("Since March"),
            line("99.8%"),
            line("of nightly runs finish on time"),
            line("Up from 91% a year ago"),
        ]
    );
}

#[test]
fn a_quote_slide_reads_a_figure_with_its_quote_and_who_said_it() {
    let harness = staged(0, 1, |ui, view| {
        QuoteSlide::new("It just runs now.")
            .name("Grace")
            .role("On call, juniper")
            .kicker("From the team")
            .show(ui, view);
    });
    // the opening mark is drawn for the eye alone
    assert_eq!(
        read(&harness),
        [
            (Role::Figure, String::new()),
            line("From the team"),
            (Role::Blockquote, String::new()),
            line("It just runs now."),
            (Role::FigureCaption, String::new()),
            line("Grace"),
            line("On call, juniper"),
        ]
    );
    // the words are in the blockquote, past the container its `Ui` gives
    let mut holder = harness.get_by_label("It just runs now.").parent();
    while let Some(node) = holder.filter(|node| node.accesskit_node().role() == Role::GenericContainer) {
        holder = node.parent();
    }
    assert_eq!(holder.map(|node| node.accesskit_node().role()), Some(Role::Blockquote));
}

#[test]
fn a_steps_slide_reads_a_list_with_the_current_step_marked() {
    let harness = staged(1, 4, |ui, view| {
        StepsSlide::new(["Fetch", "Transform", "Validate", "Upload"])
            .headline("Four steps")
            .show(ui, view);
    });
    assert_eq!(
        read(&harness),
        [
            (Role::Heading, "Four steps".into()),
            (Role::List, String::new()),
            (Role::ListItem, "Fetch".into()),
            (Role::ListItem, "Transform".into()),
            (Role::ListItem, "Validate".into()),
            (Role::ListItem, "Upload".into()),
        ]
    );
    let current = |label: &str| {
        harness
            .get_by_role_and_label(Role::ListItem, label)
            .accesskit_node()
            .aria_current()
    };
    assert_eq!(current("Transform"), Some(AriaCurrent::Step));
    assert_eq!(current("Fetch"), None);
    assert_eq!(current("Validate"), None);
}

#[test]
fn the_steps_to_come_hidden_in_their_places_are_left_out() {
    let harness = staged(1, 4, |ui, view| {
        StepsSlide::new(["Fetch", "Transform", "Validate", "Upload"])
            .later(StepsLater::Hidden)
            .show(ui, view);
    });
    assert_eq!(
        read(&harness),
        [
            (Role::List, String::new()),
            (Role::ListItem, "Fetch".into()),
            (Role::ListItem, "Transform".into()),
        ]
    );
}

#[test]
fn a_comparison_slide_reads_each_side_once_it_shows() {
    let slide = |ui: &mut egui::Ui, view: &SlideView| {
        ComparisonSlide::new("Run by hand at two", "Runs itself at two")
            .headline("Nightly-export")
            .show(ui, view);
    };
    let before = staged(0, 2, slide);
    assert_eq!(
        read(&before),
        [
            (Role::Heading, "Nightly-export".into()),
            (Role::Section, String::new()),
            (Role::Heading, "Before".into()),
            line("Run by hand at two"),
        ]
    );
    let after = staged(1, 2, slide);
    assert_eq!(
        read(&after)[4..],
        [
            (Role::Section, String::new()),
            (Role::Heading, "After".into()),
            line("Runs itself at two"),
        ]
    );
    assert_eq!(
        after
            .get_by_role_and_label(Role::Heading, "After")
            .accesskit_node()
            .level(),
        Some(3)
    );
}

#[test]
fn a_preview_says_nothing() {
    let mut harness = Harness::builder().with_size([640.0, 380.0]).build_ui(|ui| {
        install(ui.ctx(), &Appearance::default());
        let _ = Stage::new("next").preview(true).show(ui, |ui, view| {
            TitleSlide::new("Nightly-export moves").show(ui, view);
        });
    });
    harness.run_steps(2);
    assert!(
        harness
            .query_by_role_and_label(Role::Heading, "Nightly-export moves")
            .is_none()
    );
}

#[test]
fn a_deck_says_each_move_in_a_live_region() {
    let slides = vec![
        DeckSlide::new().title("Nightly-export moves"),
        DeckSlide::new().title("Steps").steps(2),
    ];
    let mut harness = Harness::builder().with_size([640.0, 420.0]).build_ui(move |ui| {
        install(ui.ctx(), &Appearance::default());
        let _ = Deck::new("said", &slides).show(ui, |ui, view, index| match index {
            0 => TitleSlide::new("Nightly-export moves").show(ui, view),
            _ => StepsSlide::new(["Fetch", "Upload"]).show(ui, view),
        });
    });
    harness.run_steps(2);
    let spoken = |harness: &Harness<'_>| {
        let live: Vec<_> = harness
            .get_all_by_role(Role::Label)
            .filter(|node| node.accesskit_node().live() == Live::Polite)
            .map(|node| says(&node))
            .collect();
        live
    };
    assert_eq!(spoken(&harness), ["Slide 1 of 2: Nightly-export moves"]);
    harness
        .get_by_role_and_label(Role::Group, "Slide 1 of 2: Nightly-export moves")
        .click();
    harness.run_steps(2);
    harness.key_press(Key::ArrowRight);
    harness.run_steps(2);
    assert_eq!(spoken(&harness), ["Slide 2 of 2: Steps. Step 1 of 2"]);
    harness.get_by_label("Next").click();
    harness.run_steps(2);
    assert_eq!(spoken(&harness), ["Slide 2 of 2: Steps. Step 2 of 2"]);
}
