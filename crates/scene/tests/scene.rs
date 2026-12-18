//! A scene canvas under the pointer and the keyboard, drawn on wgpu under kittest: what it tells
//! the app, and how it looks.

use egui::{Key, Modifiers, PointerButton, Pos2, Ui, pos2, vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::wgpu::{WgpuTestRenderer, create_render_state, default_wgpu_setup};
use egui_kittest::{Harness, SnapshotResults};
use sokkel_egui::{Appearance, Scheme};
use sokkel_egui_scene::{
    AxisGizmo, SceneCamera, SceneCanvas, SceneObject, SceneShape, SceneStatus, SceneTool, SceneTransform, SceneView,
    ShapeKind, TransformSpace, TransformTools, ViewportOverlay, ViewportPlacement, install,
};

const SIZE: [f32; 2] = [900.0, 520.0];

/// What the canvas told the app, kept as the app keeps it.
#[derive(Default)]
struct App {
    objects: Vec<SceneObject>,
    selected: Option<String>,
    tool: Option<SceneTool>,
    view: Option<SceneView>,
    changes: Vec<SceneTransform>,
    commits: Vec<(String, SceneTransform)>,
    frames: Vec<f32>,
    inspected: Vec<String>,
    status: SceneStatus,
    retries: usize,
    playing: bool,
    dark: bool,
}

fn objects() -> Vec<SceneObject> {
    vec![
        SceneObject::new(
            "crate",
            "Crate",
            SceneShape::new(ShapeKind::Box)
                .position([-2.0, 0.5, 0.0])
                .color("steelblue"),
        ),
        SceneObject::new(
            "buoy",
            "Buoy",
            SceneShape::group([
                SceneShape::new(ShapeKind::Cylinder)
                    .position([0.0, 0.15, 0.0])
                    .scale([1.0, 0.3, 1.0])
                    .color("whitesmoke"),
                SceneShape::new(ShapeKind::Cone)
                    .position([0.0, 0.8, 0.0])
                    .scale([0.64, 1.0, 0.64])
                    .color("firebrick"),
            ])
            .position([2.0, 0.0, 0.0]),
        ),
    ]
}

fn camera() -> SceneCamera {
    SceneCamera::new([0.0, 6.0, 12.0], [0.0, 0.5, 0.0])
}

fn harness(app: App, mut draw: impl FnMut(&mut Ui, &mut App) + 'static) -> Harness<'static, App> {
    let state = create_render_state(default_wgpu_setup(), egui_wgpu::RendererOptions::PREDICTABLE);
    install(&state);
    let mut harness = Harness::builder()
        .with_size(SIZE)
        .renderer(WgpuTestRenderer::from_render_state(state))
        .build_ui_state(
            move |ui, app: &mut App| {
                let appearance = Appearance {
                    scheme: if app.dark { Scheme::Dark } else { Scheme::Light },
                    ..Default::default()
                };
                sokkel_egui::install(ui.ctx(), &appearance);
                draw(ui, app);
            },
            app,
        );
    harness.run_steps(3);
    harness
}

/// The canvas as an app holds it: the selection, the tool and the view its own, each change kept.
fn held(ui: &mut Ui, app: &mut App) {
    let objects = app.objects.clone();
    let mut canvas = SceneCanvas::new("viewport", &objects)
        .default_camera(camera())
        .selected(app.selected.as_deref())
        .status(app.status)
        .playing(app.playing);
    if let Some(tool) = app.tool {
        canvas = canvas.tool(tool);
    }
    if let Some(view) = app.view {
        canvas = canvas.view(view);
    }
    let out = canvas.show_with(ui, |ui| {
        ViewportOverlay::new("tools", ViewportPlacement::TopLeft)
            .bar(true)
            .show(ui, |ui| TransformTools::new("tools").show(ui));
        ViewportOverlay::new("gizmo", ViewportPlacement::TopRight).show(ui, |ui| AxisGizmo::new("gizmo").show(ui));
        ViewportOverlay::new("view", ViewportPlacement::Bottom)
            .bar(true)
            .label("View")
            .show(ui, |ui| TransformSpace::new("space").show(ui));
    });
    if let Some(selected) = out.selected_change {
        app.selected = selected;
    }
    if let Some(tool) = out.tool_change {
        app.tool = Some(tool);
    }
    if let Some(view) = out.view_change {
        app.view = Some(view);
    }
    if let Some((id, transform)) = out.transform_change {
        app.changes.push(transform);
        if let Some(object) = app.objects.iter_mut().find(|o| o.id == id) {
            object.set_transform(transform);
        }
    }
    if let Some(commit) = out.transform_commit {
        app.commits.push(commit);
    }
    if let Some(seconds) = out.frame {
        app.frames.push(seconds);
    }
    if let Some(id) = out.inspect {
        app.inspected.push(id);
    }
    if out.retry {
        app.retries += 1;
    }
}

fn press_at(harness: &mut Harness<'_, App>, at: Pos2) {
    harness.hover_at(at);
    harness.run();
    harness.event(egui::Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::NONE,
    });
    harness.run();
}

fn release_at(harness: &mut Harness<'_, App>, at: Pos2) {
    harness.event(egui::Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::NONE,
    });
    harness.run();
}

fn click_at(harness: &mut Harness<'_, App>, at: Pos2) {
    press_at(harness, at);
    release_at(harness, at);
}

/// Where the canvas draws a point of the world, for the default camera on the harness's size.
fn screen(point: [f32; 3]) -> Pos2 {
    let camera = camera();
    let eye = glam::Vec3::from(camera.position);
    let view = glam::camera::rh::view::look_at_mat4(eye, glam::Vec3::from(camera.target), glam::Vec3::Y);
    let projection =
        glam::camera::rh::proj::directx::perspective(camera.fov.to_radians(), SIZE[0] / SIZE[1], 0.1, 1000.0);
    let ndc = (projection * view).project_point3(glam::Vec3::from(point));
    pos2((ndc.x + 1.0) / 2.0 * SIZE[0], (1.0 - ndc.y) / 2.0 * SIZE[1])
}

#[test]
fn a_click_picks_an_object_and_a_click_on_nothing_clears_it() {
    let app = App {
        objects: objects(),
        ..Default::default()
    };
    let mut harness = harness(app, held);
    click_at(&mut harness, screen([-2.0, 0.5, 0.0]));
    assert_eq!(harness.state().selected.as_deref(), Some("crate"));
    click_at(&mut harness, screen([2.0, 0.5, 0.0]));
    assert_eq!(harness.state().selected.as_deref(), Some("buoy"));
    // the ground far off, beside both
    click_at(&mut harness, pos2(SIZE[0] / 2.0, SIZE[1] - 30.0));
    assert_eq!(harness.state().selected, None);
}

#[test]
fn a_drag_on_a_handle_moves_the_object_every_frame_and_commits_once() {
    let app = App {
        objects: objects(),
        selected: Some("crate".into()),
        ..Default::default()
    };
    let mut harness = harness(app, held);
    // the X arrow runs right from the crate's middle: press along it and drag right
    let middle = screen([-2.0, 0.5, 0.0]);
    let along = screen([-1.0, 0.5, 0.0]);
    let on_arrow = middle + (along - middle).normalized() * 40.0;
    press_at(&mut harness, on_arrow);
    for step in 1..=4 {
        harness.hover_at(on_arrow + vec2(15.0 * step as f32, 0.0));
        harness.run();
    }
    release_at(&mut harness, on_arrow + vec2(60.0, 0.0));
    let app = harness.state();
    assert!(app.changes.len() >= 2, "a change a frame: {:?}", app.changes);
    assert_eq!(app.commits.len(), 1);
    let (id, moved) = &app.commits[0];
    assert_eq!(id, "crate");
    assert!(moved.position[0] > -1.5, "moved along X: {moved:?}");
    assert!((moved.position[1] - 0.5).abs() < 1e-3 && moved.position[2].abs() < 1e-3);
    // still selected: a press on a handle picks nothing
    assert_eq!(app.selected.as_deref(), Some("crate"));
}

#[test]
fn a_drag_on_the_ground_turns_the_camera_off_its_view() {
    let app = App {
        objects: objects(),
        view: Some(SceneView::Front),
        ..Default::default()
    };
    let mut harness = harness(app, held);
    let start = pos2(SIZE[0] / 2.0, SIZE[1] - 40.0);
    press_at(&mut harness, start);
    for step in 1..=3 {
        harness.hover_at(start + vec2(30.0 * step as f32, 0.0));
        harness.run();
    }
    release_at(&mut harness, start + vec2(90.0, 0.0));
    assert_eq!(harness.state().view, Some(SceneView::Persp));
    assert_eq!(harness.state().selected, None, "a drag picks nothing");
}

#[test]
fn keys_pick_tools_and_escape_drops_the_selection() {
    let app = App {
        objects: objects(),
        selected: Some("buoy".into()),
        ..Default::default()
    };
    let mut harness = harness(app, held);
    // a press on the canvas gives it the focus
    click_at(&mut harness, screen([2.0, 0.5, 0.0]));
    harness.key_press(Key::E);
    harness.run();
    assert_eq!(harness.state().tool, Some(SceneTool::Rotate));
    harness.key_press(Key::R);
    harness.run();
    assert_eq!(harness.state().tool, Some(SceneTool::Scale));
    harness.key_press(Key::Escape);
    harness.run();
    assert_eq!(harness.state().selected, None);
}

/// What the canvas's live region says now.
fn said(harness: &Harness<'_, App>) -> String {
    harness
        .get_all_by_role(egui::accesskit::Role::Label)
        .find(|node| node.accesskit_node().live() == egui::accesskit::Live::Polite)
        .and_then(|node| node.accesskit_node().value())
        .unwrap_or_default()
}

#[test]
fn the_arrows_pick_the_objects_in_turn_and_enter_inspects() {
    let app = App {
        objects: objects(),
        ..Default::default()
    };
    let mut harness = harness(app, held);
    harness.get_by_label("3D viewport").focus();
    harness.run();
    // nothing selected: the first on, the last back
    harness.key_press(Key::ArrowLeft);
    harness.run();
    assert_eq!(harness.state().selected.as_deref(), Some("buoy"));
    assert_eq!(said(&harness), "Buoy");
    // wrapping from the last to the first
    harness.key_press(Key::ArrowDown);
    harness.run();
    assert_eq!(harness.state().selected.as_deref(), Some("crate"));
    assert_eq!(said(&harness), "Crate");
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(harness.state().inspected, ["crate"]);
}

#[test]
fn loading_spins_over_the_scene_and_failed_offers_to_try_again() {
    let mut results = SnapshotResults::new();
    let app = App {
        objects: objects(),
        status: SceneStatus::Loading,
        ..Default::default()
    };
    let mut harness = harness(app, held);
    harness.get_by_role_and_label(egui::accesskit::Role::Status, "Loading the 3D view");
    harness.step();
    results.add(harness.try_snapshot("canvas_loading"));

    harness.state_mut().status = SceneStatus::Failed;
    harness.run_steps(2);
    harness.get_by_label("The 3D engine could not be loaded.");
    assert!(
        harness
            .query_by_role_and_label(egui::accesskit::Role::RadioButton, "Move")
            .is_none(),
        "no bars over a failed scene"
    );
    results.add(harness.try_snapshot("canvas_failed"));
    harness
        .get_by_role_and_label(egui::accesskit::Role::Button, "Try again")
        .click();
    harness.run();
    assert_eq!(harness.state().retries, 1);
}

#[test]
fn the_tools_are_one_tab_stop() {
    let app = App {
        objects: objects(),
        ..Default::default()
    };
    let mut harness = harness(app, held);
    let focused = |harness: &Harness<'_, App>, tool: &str| {
        harness
            .get_by_role_and_label(egui::accesskit::Role::RadioButton, tool)
            .accesskit_node()
            .is_focused()
    };
    harness.get_by_label("3D viewport").focus();
    harness.run();
    harness.key_press(Key::Tab);
    harness.run();
    assert!(focused(&harness, "Move"), "Tab reaches the pressed tool");
    harness.key_press(Key::ArrowDown);
    harness.run();
    assert!(focused(&harness, "Rotate"));
    harness.key_press(Key::Tab);
    harness.run();
    for tool in ["Select", "Move", "Rotate", "Scale", "Rect"] {
        assert!(!focused(&harness, tool), "Tab leaves the bar, not for {tool}");
    }
}

#[test]
fn the_bars_follow_and_set_the_canvas() {
    let app = App {
        objects: objects(),
        ..Default::default()
    };
    let mut harness = harness(app, held);
    harness.get_by_label("Rotate").click();
    harness.run();
    assert_eq!(harness.state().tool, Some(SceneTool::Rotate));
    // the view's name under the gizmo: Perspective, then the view an end looks down
    assert_eq!(harness.query_all_by_label("Perspective").count(), 1);
    harness.get_by_label("Top").click();
    harness.run_steps(30);
    assert_eq!(harness.state().view, Some(SceneView::Top));
    assert_eq!(harness.query_all_by_label("Top").count(), 2);
    assert_eq!(harness.query_all_by_label("Perspective").count(), 0);
}

#[test]
fn playing_says_each_frame() {
    let app = App {
        objects: objects(),
        playing: true,
        ..Default::default()
    };
    let mut harness = harness(app, held);
    harness.run_steps(3);
    let frames = &harness.state().frames;
    assert!(frames.len() >= 3);
    assert_eq!(frames[0], 0.0);
}

#[test]
fn pictures() {
    let mut results = SnapshotResults::new();
    for dark in [false, true] {
        let app = App {
            objects: objects(),
            selected: Some("crate".into()),
            dark,
            ..Default::default()
        };
        let mut harness = harness(app, held);
        harness.run_steps(2);
        results.add(harness.try_snapshot(if dark { "canvas_dark" } else { "canvas" }));
    }
    // the rotate tool's rings, the view ring about the line of sight around the axes'
    let app = App {
        objects: objects(),
        selected: Some("crate".into()),
        tool: Some(SceneTool::Rotate),
        ..Default::default()
    };
    let mut harness = harness(app, held);
    harness.run_steps(2);
    results.add(harness.try_snapshot("canvas_rotate"));
}
