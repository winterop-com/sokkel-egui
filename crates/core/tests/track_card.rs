//! The track card: an article under its name, the glyph named by its affiliation and kind, the
//! head's pieces 8 apart with the freshness at its end, the chips 6 apart under it, the id left
//! out where it is the name, a selectable card one control that Tab reaches before the
//! affiliation chip's menu and Enter presses, the menu reporting only a new affiliation, the
//! unframed row without its padding, and the words.

use egui::Key;
use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use sokkel_egui::{
    ChipTone, TrackAffiliation, TrackCard, TrackCardWords, TrackKind, TrackNameWords, TrackState, install,
};

const NOW: i64 = 1_795_185_000_000;

/// What the harness holds: the card's presses and the affiliations chosen.
struct Seen {
    pressed: usize,
    affiliation: TrackAffiliation,
    chosen: Vec<TrackAffiliation>,
}

struct Setup {
    code: &'static str,
    framed: bool,
    interactive: bool,
    words: TrackCardWords,
}

impl Default for Setup {
    fn default() -> Self {
        Self {
            code: "contact-14",
            framed: true,
            interactive: false,
            words: TrackCardWords::default(),
        }
    }
}

fn harness(setup: Setup) -> Harness<'static, Seen> {
    // tall enough for the affiliation menu's five rows, which past the room below would scroll
    let mut harness = Harness::builder().with_size([420.0, 360.0]).build_ui_state(
        move |ui, seen: &mut Seen| {
            install(ui.ctx(), &Default::default());
            ui.add_space(8.0);
            let shown = TrackCard::new("track", "Contact 14", TrackKind::Vessel, seen.affiliation)
                .code(setup.code)
                .heading(110.0)
                .states([TrackState::new("Tasked").tone(ChipTone::Info), "Simulated".into()])
                .detail("16 kn · 110°")
                .updated_at(NOW - 4_000)
                .now(NOW)
                .framed(setup.framed)
                .selectable(setup.interactive)
                .affiliation_menu(setup.interactive)
                .words(setup.words.clone())
                .show(ui);
            if shown.pressed {
                seen.pressed += 1;
            }
            if let Some(affiliation) = shown.affiliation {
                seen.chosen.push(affiliation);
                seen.affiliation = affiliation;
            }
        },
        Seen {
            pressed: 0,
            affiliation: TrackAffiliation::Hostile,
            chosen: Vec::new(),
        },
    );
    harness.run_steps(3);
    harness
}

#[test]
fn the_card_is_an_article_with_its_head_on_one_line() {
    let harness = harness(Setup::default());
    let card = harness.get_by_role_and_label(Role::Article, "Contact 14").rect();
    let glyph = harness.get_by_role_and_label(Role::Image, "Hostile vessel").rect();
    let name = harness.get_by_role_and_label(Role::Label, "Contact 14").rect();
    let code = harness.get_by_role_and_label(Role::Label, "contact-14").rect();
    // the freshness says itself as a time, which carries no bounds of its own
    assert!(harness.query_by_role_and_label(Role::Time, "Live").is_some());
    assert!(
        (glyph.left() - card.left() - 11.0).abs() < 0.5,
        "padded 10 inside the edge"
    );
    assert!((glyph.width() - 16.0).abs() < 0.5, "the glyph at md");
    assert!(
        (name.left() - glyph.right() - 8.0).abs() < 0.5,
        "the name 8 after the glyph"
    );
    assert!(
        (code.left() - name.right() - 8.0).abs() < 0.5,
        "the id 8 after the name"
    );
    assert!((name.center().y - glyph.center().y).abs() < 1.0, "one line");
}

#[test]
fn the_chips_are_6_apart_under_the_head() {
    let harness = harness(Setup::default());
    let name = harness.get_by_role_and_label(Role::Label, "Contact 14").rect();
    let affiliation = harness.get_by_role_and_label(Role::Label, "Hostile").rect();
    let tasked = harness.get_by_role_and_label(Role::Label, "Tasked").rect();
    let simulated = harness.get_by_role_and_label(Role::Label, "Simulated").rect();
    let detail = harness.get_by_role_and_label(Role::Label, "16 kn · 110°").rect();
    assert!(affiliation.top() > name.bottom(), "under the head");
    assert!((tasked.left() - affiliation.right() - 6.0).abs() < 0.5);
    assert!((simulated.left() - tasked.right() - 6.0).abs() < 0.5);
    assert!((detail.left() - simulated.right() - 6.0).abs() < 0.5);
    assert!((affiliation.center().y - detail.center().y).abs() < 1.0, "one line");
}

#[test]
fn the_id_is_left_out_where_it_is_the_name() {
    let harness = harness(Setup {
        code: "Contact 14",
        ..Default::default()
    });
    assert_eq!(
        harness.query_all_by_label("Contact 14").count(),
        2,
        "the article and its name"
    );
}

#[test]
fn without_a_press_it_is_no_control() {
    let harness = harness(Setup::default());
    assert!(harness.query_by_role(Role::Button).is_none());
}

#[test]
fn tab_reaches_the_card_then_the_affiliation_menu_and_enter_presses_it() {
    let mut harness = harness(Setup {
        interactive: true,
        ..Default::default()
    });
    harness.key_press(Key::Tab);
    harness.run_steps(2);
    let card = harness.get_by_role_and_label(Role::Button, "Contact 14");
    assert!(card.is_focused());
    assert_eq!(card.accesskit_node().toggled(), Some(egui::accesskit::Toggled::False));
    harness.key_press(Key::Enter);
    harness.run_steps(2);
    assert_eq!(harness.state().pressed, 1);
    harness.key_press(Key::Tab);
    harness.run_steps(2);
    assert!(
        harness
            .get_by_role_and_label(Role::Button, "Affiliation: Hostile. Change")
            .is_focused()
    );
}

#[test]
fn a_click_on_its_words_presses_the_card_and_the_chip_stands_over_it() {
    let mut harness = harness(Setup {
        interactive: true,
        ..Default::default()
    });
    harness.get_by_role_and_label(Role::Label, "Tasked").click();
    harness.run_steps(2);
    assert_eq!(harness.state().pressed, 1);
    harness
        .get_by_role_and_label(Role::Button, "Affiliation: Hostile. Change")
        .click();
    harness.run_steps(2);
    assert_eq!(harness.state().pressed, 1, "the chip's press is its own");
    // the menu offers the five; the one it has changes nothing, another is reported
    for name in ["Friend", "Hostile", "Neutral", "Unknown", "Pending"] {
        assert!(harness.query_by_role_and_label(Role::Button, name).is_some(), "{name}");
    }
    harness.get_by_role_and_label(Role::Button, "Hostile").click();
    harness.run_steps(3);
    assert!(harness.state().chosen.is_empty());
    harness
        .get_by_role_and_label(Role::Button, "Affiliation: Hostile. Change")
        .click();
    harness.run_steps(2);
    harness.get_by_role_and_label(Role::Button, "Neutral").click();
    harness.run_steps(3);
    assert_eq!(harness.state().chosen, [TrackAffiliation::Neutral]);
    assert!(harness.query_by_role_and_label(Role::Image, "Neutral vessel").is_some());
}

#[test]
fn unframed_it_drops_its_padding() {
    let harness = harness(Setup {
        framed: false,
        ..Default::default()
    });
    let card = harness.get_by_role_and_label(Role::Article, "Contact 14").rect();
    let glyph = harness.get_by_role_and_label(Role::Image, "Hostile vessel").rect();
    assert!((glyph.left() - card.left()).abs() < 0.5);
}

#[test]
fn the_words_are_the_apps_to_give() {
    let words = TrackCardWords {
        change_affiliation: "Tilhørighet: {affiliation}. Endre".into(),
        names: TrackNameWords {
            hostile: "Fiendtlig".into(),
            vessel: "Fartøy".into(),
            ..Default::default()
        },
        ..Default::default()
    };
    assert_eq!(
        TrackCardWords::default().change_affiliation("Hostile"),
        "Affiliation: Hostile. Change"
    );
    let harness = harness(Setup {
        interactive: true,
        words,
        ..Default::default()
    });
    assert!(harness.query_by_label("Tilhørighet: Fiendtlig. Endre").is_some());
    assert!(
        harness
            .query_by_role_and_label(Role::Image, "Fiendtlig fartøy")
            .is_some()
    );
}
