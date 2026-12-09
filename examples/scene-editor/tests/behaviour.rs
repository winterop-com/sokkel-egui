//! What the editor does as the web's `Editor.tsx` does it: duplicate, delete, rename and hide with
//! undo and redo over them, play, pause, step and stop with what play moved put back, a script's
//! edit in the same history, and the save a moment after the last change.

use scene_editor::app::DEMO_START;
use scene_editor::collections::Backend;
use scene_editor::editor::{Editor, SAVE_AFTER};
use scene_editor::play::PlayState;

fn editor() -> (Editor, Backend) {
    let backend = Backend::seeded();
    let editor = Editor::new(&backend, DEMO_START).expect("the scene is there");
    (editor, backend)
}

#[test]
fn duplicate_delete_rename_and_hide_undo_and_redo() {
    let (mut ed, mut backend) = editor();
    let now = DEMO_START + 5_000;
    assert_eq!(ed.things().len(), 7);
    ed.duplicate(&mut backend, "lighthouse", now);
    assert_eq!(ed.things().len(), 8);
    let copy = ed.selected.clone().expect("the copy is selected");
    assert_eq!(ed.things()[7].name, "Lighthouse 2");
    ed.remove(&mut backend, &copy, now + 2_000);
    assert_eq!(ed.things().len(), 7);
    assert_eq!(ed.toasts.len(), 1);
    ed.undo(&mut backend);
    assert_eq!(ed.things().len(), 8);
    ed.redo(&mut backend);
    assert_eq!(ed.things().len(), 7);

    ed.patch(
        &mut backend,
        "rock",
        |thing| thing.name = "Skerry".into(),
        None,
        now + 4_000,
    );
    ed.patch(&mut backend, "rock", |thing| thing.visible = false, None, now + 6_000);
    let rock = |ed: &Editor| ed.things().iter().find(|t| t.id == "rock").cloned().expect("the rock");
    assert_eq!(rock(&ed).name, "Skerry");
    assert!(!rock(&ed).visible);
    ed.undo(&mut backend);
    assert!(rock(&ed).visible);
    ed.undo(&mut backend);
    assert_eq!(rock(&ed).name, "Rock");

    // hide all from the scene's row, and show them again
    ed.show_all(&mut backend, false, now + 8_000);
    assert!(ed.things().iter().all(|t| !t.visible));
    ed.show_all(&mut backend, true, now + 10_000);
    assert!(ed.things().iter().all(|t| t.visible));
}

#[test]
fn play_pause_step_and_stop_put_the_scene_back() {
    let (mut ed, mut backend) = editor();
    let now = DEMO_START + 1_000;
    let before = ed.things().to_vec();
    ed.play(&backend, now);
    assert_eq!(ed.player.state, PlayState::Playing);
    ed.frame(0.5, backend.prefs.time_scale, now + 500);
    assert!(ed.player.time > 0.0);
    assert_ne!(ed.shown(), before.as_slice(), "play moves the scripted objects");
    // edits wait while playing
    ed.duplicate(&mut backend, "lighthouse", now + 600);
    assert_eq!(ed.things().len(), 7);
    ed.play_or_pause(&backend, now + 700);
    assert_eq!(ed.player.state, PlayState::Paused);
    let paused_at = ed.player.time;
    ed.step(&backend, now + 800);
    assert!(ed.player.time > paused_at);
    ed.stop(now + 900);
    assert_eq!(ed.player.state, PlayState::Stopped);
    assert_eq!(ed.shown(), before.as_slice(), "stop puts back what play moved");
    assert!(ed.lines.len() > 1, "the console was told");
}

#[test]
fn a_scripts_edit_is_a_step_of_the_same_history() {
    let (mut ed, mut backend) = editor();
    let now = DEMO_START + 1_000;
    let was = backend.script("beam.lua").expect("beam.lua").source.clone();
    let next = was.replace("local speed = 40", "local speed = 90");
    ed.save_script(&mut backend, "beam.lua", &next, Some("script:beam.lua"), now);
    assert_eq!(backend.script("beam.lua").expect("beam.lua").source, next);
    ed.patch(
        &mut backend,
        "rock",
        |thing| thing.name = "Skerry".into(),
        None,
        now + 5_000,
    );
    ed.undo(&mut backend);
    ed.undo(&mut backend);
    assert_eq!(backend.script("beam.lua").expect("beam.lua").source, was);
    ed.redo(&mut backend);
    assert_eq!(backend.script("beam.lua").expect("beam.lua").source, next);
}

#[test]
fn the_scene_is_saved_a_moment_after_its_last_change() {
    let (mut ed, mut backend) = editor();
    let now = DEMO_START + 1_000;
    ed.patch(&mut backend, "rock", |thing| thing.name = "Skerry".into(), None, now);
    ed.tick(&mut backend, now);
    assert!(ed.waiting());
    assert_eq!(backend.scene().expect("the scene").things[6].name, "Rock");
    ed.tick(&mut backend, now + SAVE_AFTER);
    assert!(!ed.waiting());
    assert_eq!(backend.scene().expect("the scene").things[6].name, "Skerry");
}
