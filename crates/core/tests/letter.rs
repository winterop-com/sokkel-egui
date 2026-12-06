//! The letter: folded it shows the sender, the time and its first words; a press, or Enter on its
//! head reached by Tab, opens it to the address, the recipients and the body, saying whether it is
//! expanded, and no focus ring after a press; held from outside it writes back; foldable false keeps
//! it open with a head that is no button; below 640 the address is left out.

use egui::Key;
use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use sokkel_egui::{Letter, LetterSender, install};

struct Book {
    open: Option<bool>,
    foldable: bool,
    toggles: usize,
}

fn book() -> Book {
    Book {
        open: None,
        foldable: true,
        toggles: 0,
    }
}

fn harness(state: Book, width: f32) -> Harness<'static, Book> {
    let mut harness = Harness::builder().with_size([width, 400.0]).build_ui_state(
        |ui, book: &mut Book| {
            install(ui.ctx(), &sokkel_egui::Appearance::default());
            let grace = LetterSender::new("grace").address("grace@example.org");
            let letter = Letter::new("letter", &grace, "Today, 09:42")
                .to(["me", "linus", "margaret"])
                .attached(true)
                .snippet("The plan for Saturday")
                .foldable(book.foldable);
            let letter = match &mut book.open {
                Some(open) => letter.open(open),
                None => letter,
            };
            let response = letter.show(ui, |ui| {
                ui.label("The plan for Saturday, step by step.");
            });
            book.toggles += usize::from(response.toggled);
        },
        state,
    );
    harness.run_steps(3);
    harness
}

const FOLDED: &str = "grace Has attachments Today, 09:42 The plan for Saturday";
const OPEN: &str = "grace grace@example.org Has attachments Today, 09:42 to me, linus, margaret";

fn expanded(harness: &Harness<'_, Book>, label: &str) -> Option<bool> {
    harness.get_by_label(label).accesskit_node().data().is_expanded()
}

#[test]
fn folded_it_shows_the_first_words_and_no_body() {
    let harness = harness(book(), 720.0);
    let head = harness.get_by_label(FOLDED);
    assert_eq!(head.accesskit_node().role(), Role::Button);
    assert_eq!(expanded(&harness, FOLDED), Some(false));
    assert!(harness.query_by_label("The plan for Saturday, step by step.").is_none());
}

#[test]
fn a_press_opens_it_without_a_focus_ring() {
    let mut harness = harness(book(), 720.0);
    harness.get_by_label(FOLDED).click();
    harness.run();
    assert_eq!(harness.state().toggles, 1);
    assert_eq!(expanded(&harness, OPEN), Some(true));
    harness.get_by_label("The plan for Saturday, step by step.");
    assert!(harness.ctx.memory(|m| m.focused()).is_none(), "a press gives no focus");
    // pressed again it folds
    harness.get_by_label(OPEN).click();
    harness.run();
    harness.get_by_label(FOLDED);
}

#[test]
fn tab_reaches_the_head_and_enter_or_space_folds_it() {
    let mut harness = harness(book(), 720.0);
    harness.key_press(Key::Tab);
    harness.run();
    assert!(harness.get_by_label(FOLDED).is_focused());
    harness.key_press(Key::Enter);
    harness.run();
    assert!(harness.get_by_label(OPEN).is_focused());
    harness.snapshot("letter_focus");
    harness.key_press(Key::Space);
    harness.run();
    harness.get_by_label(FOLDED);
    assert_eq!(harness.state().toggles, 2);
}

#[test]
fn held_from_outside_a_press_writes_it_back() {
    let mut state = book();
    state.open = Some(true);
    let mut harness = harness(state, 720.0);
    harness.get_by_label(OPEN).click();
    harness.run();
    assert_eq!(harness.state().open, Some(false));
    harness.get_by_label(FOLDED);
}

#[test]
fn not_foldable_it_stays_open_with_a_head_that_is_no_button() {
    let mut state = book();
    state.foldable = false;
    let mut harness = harness(state, 720.0);
    let head = harness.get_by_label(OPEN);
    assert_eq!(head.accesskit_node().role(), Role::Label);
    assert!(harness.query_all_by_role(Role::Button).next().is_none());
    harness.key_press(Key::Tab);
    harness.run();
    assert!(harness.ctx.memory(|m| m.focused()).is_none(), "no key reaches it");
    harness.get_by_label("The plan for Saturday, step by step.");
}

#[test]
fn below_640_the_address_is_left_out() {
    let mut state = book();
    state.open = Some(true);
    let harness = harness(state, 600.0);
    harness.get_by_label("grace Has attachments Today, 09:42 to me, linus, margaret");
}
