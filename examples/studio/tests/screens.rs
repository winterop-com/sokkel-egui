//! The studio's screens at the web's routes, at 1440 by 900 on the parity day:
//! `bun scripts/parity.ts board studio` puts them beside the web's.

use egui_kittest::kittest::Queryable;
use egui_kittest::{Harness, SnapshotResults};
use sokkel_egui::Appearance;
use studio::StudioApp;
use studio::app::DEMO_START;

pub fn render(path: &str) -> Harness<'static, StudioApp> {
    let mut app = StudioApp::at(DEMO_START, Appearance::default());
    app.go(path);
    let mut harness = Harness::builder().with_size([1440.0, 900.0]).build_ui_state(
        |ui, app: &mut StudioApp| {
            eframe::egui::CentralPanel::default()
                .frame(eframe::egui::Frame::NONE)
                .show(ui, |ui| app.show(ui));
        },
        app,
    );
    harness.run_steps(4);
    harness
}

#[test]
fn every_screen() {
    let mut results = SnapshotResults::new();
    for (name, path) in [
        ("studio_pipeline", "file/harbor-nightly-export"),
        ("studio_schema", "file/harbor-order-schema"),
        ("studio_query", "file/juniper-slow-steps"),
        ("studio_table", "table/runs"),
        ("studio_runs", "runs"),
    ] {
        let mut harness = render(path);
        results.add(harness.try_snapshot(name));
    }
}

/// The validate step chosen on the graph and its settings shown under it, the text scrolled to put
/// its line in the middle with the caret at its start; and the file renamed in its tree row to a
/// name another pipeline has, refused.
#[test]
fn a_step_and_a_rename() {
    let mut results = SnapshotResults::new();
    let mut harness = render("file/harbor-nightly-export");
    let text = harness
        .state_mut()
        .backend
        .doc_for("harbor-nightly-export")
        .unwrap_or_default()
        .to_owned();
    let pipeline = studio::pipeline::read_pipeline(&text);
    let from = pipeline
        .steps
        .iter()
        .find(|step| step.id == "validate")
        .map(|step| step.from)
        .expect("the validate step");
    let view = harness
        .state_mut()
        .views
        .entry("harbor-nightly-export".into())
        .or_default();
    view.selected = Some("validate".into());
    view.reveal_range = Some((from, from));
    harness.run_steps(4);
    // the Step tab pressed, as the web's screen is shot: the editor lets go of the keyboard
    harness.get_by_label("Step").click();
    harness.run_steps(1);
    harness.event(eframe::egui::Event::PointerGone);
    harness.run_steps(4);
    results.add(harness.try_snapshot("studio_pipeline_step"));
    let mut harness = render("file/harbor-nightly-export");
    let node = sokkel_egui::TreeNode::new("harbor-nightly-export", "nightly-export.yaml");
    sokkel_egui::Tree::begin_rename(&harness.ctx, "workspace-tree", &node);
    harness.run_steps(2);
    harness.event(eframe::egui::Event::Text("import-orders".into()));
    harness.run_steps(1);
    harness.key_press(eframe::egui::Key::Enter);
    harness.run_steps(4);
    results.add(harness.try_snapshot("studio_rename"));
}

#[test]
fn settings_dialogs_and_palettes() {
    use studio::backend::Asking;
    use studio::model::{FileKind, Project};
    let mut results = SnapshotResults::new();
    let mut harness = render("settings");
    results.add(harness.try_snapshot("studio_settings"));
    let mut harness = render("file/harbor-nightly-export");
    harness.state_mut().backend.asking = Some(Asking::New {
        project: Project::Juniper,
        kind: FileKind::Query,
    });
    harness.run_steps(4);
    results.add(harness.try_snapshot("studio_new_file"));
    let mut harness = render("file/harbor-nightly-export");
    harness.state_mut().palette = Some(Default::default());
    harness.run_steps(4);
    results.add(harness.try_snapshot("studio_palette"));
}

#[test]
fn a_run_going() {
    use studio::app::DEMO_START;
    let mut results = SnapshotResults::new();
    let mut harness = render("file/harbor-nightly-export");
    let started = harness.state_mut().backend.run("harbor-nightly-export", DEMO_START);
    let id = match started {
        Some(Ok(run)) => run.id,
        other => panic!("the pipeline did not start: {other:?}"),
    };
    harness.state_mut().wait(2_500);
    harness.run_steps(4);
    results.add(harness.try_snapshot("studio_pipeline_running"));
    harness.state_mut().wait(30_000);
    // the run ended, its graph and its log shown as Run shows them
    let view = harness
        .state_mut()
        .views
        .entry("harbor-nightly-export".into())
        .or_default();
    view.graph = 1;
    view.below = 2;
    harness.run_steps(4);
    results.add(harness.try_snapshot("studio_pipeline_log"));
    harness.state_mut().go(&format!("runs/{id}"));
    harness.run_steps(4);
    results.add(harness.try_snapshot("studio_run"));
    harness.state_mut().go("runs");
    harness.run_steps(4);
    results.add(harness.try_snapshot("studio_runs_one"));
}
