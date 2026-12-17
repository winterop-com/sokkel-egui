//! The assistant's composer, as the web's `Composer`: people suggested at an `@` move with the
//! arrows and go in as `@handle` on Enter (which then does not send), Escape closes them; the
//! app's dictation is asked to start, finish and cancel, Escape cancelling, and what it heard goes
//! in at the caret; dropped files come back taken or refused by `accept`, and files dragged over
//! the window wash the box with the drop's words.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::mentions::MentionPerson;
use sokkel_egui::{Composer, ComposerResponse, Dictation, DictationAsk, install};

#[derive(Default)]
struct Held {
    text: String,
    dictation: Dictation,
    heard: Option<String>,
    attach: bool,
    accept: Vec<String>,
    out: Vec<ComposerResponse>,
}

fn people() -> Vec<MentionPerson> {
    vec![
        MentionPerson::new("ada", "Ada Berg"),
        MentionPerson::new("grace", "Grace Lind"),
        MentionPerson::new("linus", "Linus Dahl"),
        MentionPerson::new("margaret", "Margaret Holm"),
    ]
}

fn composer(held: Held) -> Harness<'static, Held> {
    let mut harness = Harness::builder().with_size([640.0, 560.0]).build_ui_state(
        |ui, held: &mut Held| {
            install(ui.ctx(), &Default::default());
            ui.add_space(320.0);
            let people = people();
            let heard = held.heard.take();
            let dictation = held.dictation.clone();
            let out = Composer::new("composer", &mut held.text)
                .mentions(&people)
                .dictation(&dictation)
                .heard(heard.as_deref())
                .attach(held.attach)
                .accept(held.accept.clone())
                .show(ui, |_| {});
            held.out.push(out);
        },
        held,
    );
    harness.run_steps(3);
    harness
}

fn asked(harness: &Harness<'_, Held>) -> Vec<DictationAsk> {
    harness.state().out.iter().filter_map(|out| out.dictation).collect()
}

fn sent(harness: &Harness<'_, Held>) -> bool {
    harness.state().out.iter().any(|out| out.send)
}

#[test]
fn a_person_chosen_with_the_arrows_goes_in_on_enter_which_does_not_send() {
    let mut harness = composer(Held {
        text: "Ask ".into(),
        ..Held::default()
    });
    harness.get_by_label("Ask anything").click();
    harness.run_steps(2);
    harness.get_by_label("Ask anything").type_text("@");
    harness.run_steps(3);
    // every one of them at an @ alone, the first chosen; Down chooses grace, End the last, Home the first
    harness.get_by_label("Grace Lind");
    harness.key_press(egui::Key::End);
    harness.run_steps(2);
    harness.key_press(egui::Key::Home);
    harness.run_steps(2);
    harness.key_press(egui::Key::ArrowDown);
    harness.run_steps(2);
    harness.key_press(egui::Key::Enter);
    harness.run_steps(3);
    assert_eq!(harness.state().text, "Ask @grace ");
    assert!(!sent(&harness));
    let mentioned: Vec<Vec<String>> = harness
        .state()
        .out
        .iter()
        .filter_map(|out| out.mentioned.clone())
        .collect();
    assert_eq!(mentioned.last(), Some(&vec!["grace".to_owned()]));
    // the list is gone, so Enter sends
    harness.key_press(egui::Key::Enter);
    harness.run_steps(2);
    assert!(sent(&harness));
}

#[test]
fn escape_closes_the_suggestions_until_the_next_at() {
    let mut harness = composer(Held {
        text: "Ask ".into(),
        ..Held::default()
    });
    harness.get_by_label("Ask anything").click();
    harness.run_steps(2);
    harness.get_by_label("Ask anything").type_text("@li");
    harness.run_steps(3);
    assert!(harness.query_by_label("Linus Dahl").is_some());
    harness.key_press(egui::Key::Escape);
    harness.run_steps(3);
    assert!(harness.query_by_label("Linus Dahl").is_none());
    harness.get_by_label("Ask anything").type_text("n");
    harness.run_steps(3);
    assert!(harness.query_by_label("Linus Dahl").is_none());
    harness.get_by_label("Ask anything").type_text(" @a");
    harness.run_steps(3);
    assert!(harness.query_by_label("Ada Berg").is_some());
}

#[test]
fn dictation_is_asked_to_start_finish_and_cancel() {
    let mut harness = composer(Held {
        text: "Why did".into(),
        ..Held::default()
    });
    harness.get_by_label("Dictate").click();
    harness.run_steps(2);
    assert_eq!(asked(&harness), [DictationAsk::Start]);
    harness.state_mut().dictation = Dictation::Recording {
        seconds: 2.0,
        heard: Some("it fail".into()),
        levels: Vec::new(),
    };
    harness.state_mut().out.clear();
    harness.run_steps(2);
    // while it hears, attach is its cancel and Enter sends nothing
    harness.get_by_label("Ask anything").click();
    harness.run_steps(2);
    harness.key_press(egui::Key::Enter);
    harness.run_steps(2);
    assert!(!sent(&harness));
    harness.get_by_label("Finish dictating").click();
    harness.run_steps(2);
    harness.get_by_label("Cancel dictation").click();
    harness.run_steps(2);
    harness.get_by_label("Ask anything").click();
    harness.run_steps(2);
    harness.key_press(egui::Key::Escape);
    harness.run_steps(2);
    assert_eq!(
        asked(&harness),
        [DictationAsk::Finish, DictationAsk::Cancel, DictationAsk::Cancel]
    );
}

#[test]
fn what_was_heard_goes_in_at_the_caret_with_a_space_kept() {
    let mut harness = composer(Held {
        text: "Why did".into(),
        ..Held::default()
    });
    harness.state_mut().heard = Some(" it fail ".into());
    harness.run_steps(2);
    assert_eq!(harness.state().text, "Why did it fail");
    assert_eq!(
        sokkel_egui::insert_transcript("rows  left", "stopped", Some(5)),
        ("rows stopped left".to_owned(), 12)
    );
}

#[derive(Debug)]
struct Dropped(PathBuf);

impl egui::DroppedFile for Dropped {
    fn path(&self) -> &Path {
        &self.0
    }

    fn bytes(&self) -> Result<Vec<u8>, String> {
        Ok(b"run,state\n4120,failed\n".to_vec())
    }
}

#[test]
fn dropped_files_come_back_taken_or_refused() {
    let mut harness = composer(Held {
        attach: true,
        accept: vec![".csv".into(), "image/*".into()],
        ..Held::default()
    });
    harness.input_mut().dropped_files = vec![
        Arc::new(Dropped("failed-rows.csv".into())),
        Arc::new(Dropped("harbor-dusk.png".into())),
        Arc::new(Dropped("export.zip".into())),
    ];
    harness.run_steps(1);
    let taken: Vec<String> = harness
        .state()
        .out
        .iter()
        .flat_map(|out| out.dropped.iter().map(|file| file.name.clone()))
        .collect();
    let refused: Vec<String> = harness
        .state()
        .out
        .iter()
        .flat_map(|out| out.refused.iter().map(|file| file.name.clone()))
        .collect();
    assert_eq!(taken, ["failed-rows.csv", "harbor-dusk.png"]);
    assert_eq!(refused, ["export.zip"]);
}

#[test]
fn files_over_the_window_wash_the_box_with_the_drop_words() {
    let mut harness = Harness::builder().with_size([520.0, 160.0]).build_ui(|ui| {
        install(ui.ctx(), &Default::default());
        ui.add_space(24.0);
        let mut text = "What do these rows have in common?".to_owned();
        let _ = Composer::new("over", &mut text).attach(true).show(ui, |_| {});
    });
    harness.input_mut().hovered_files = vec![egui::HoveredFile {
        path: Some("failed-rows.csv".into()),
        mime: String::new(),
    }];
    harness.run_steps(3);
    harness.snapshot("composer_drop_over");
}
