//! The scene add-on, after sokkel-ui's `Scene/*` stories: the harbor of the Tidevann examples in a
//! 3D viewport, the axis gizmo, the tool bars and the overlays that hold them. Every canvas starts
//! from the same camera and draws only when something changes, so each renders the same.

use std::collections::HashMap;

use eframe::egui::{self, Ui};
use sokkel_egui::{Badge, BadgeVariant, Icon, IconButton, LogLine, LogView, SplitPane};
use sokkel_egui_scene::{
    AxisGizmo, GizmoSize, SceneCamera, SceneCanvas, SceneCanvasResponse, SceneObject, SceneShape, SceneSnap, SceneTool,
    SceneView, ShapeKind, ToolSize, TransformSpace, TransformSpaceValue, TransformTools, ViewportOverlay,
    ViewportPlacement,
};

/// What the scene stories hold between frames.
pub struct SceneStories {
    /// Each canvas story's objects and selection, as the app holds them.
    held: HashMap<&'static str, (Vec<SceneObject>, Option<String>)>,
    playing: bool,
    turn: f32,
    snap: bool,
    lines: Vec<LogLine>,
}

impl Default for SceneStories {
    fn default() -> Self {
        Self {
            held: HashMap::new(),
            playing: false,
            turn: 0.0,
            snap: false,
            lines: Vec::new(),
        }
    }
}

fn shape(kind: ShapeKind, position: [f32; 3], scale: [f32; 3], color: &str) -> SceneShape {
    SceneShape::new(kind).position(position).scale(scale).color(color)
}

fn buoy(color: &str) -> Vec<SceneShape> {
    vec![
        shape(ShapeKind::Cylinder, [0.0, 0.15, 0.0], [1.0, 0.3, 1.0], "whitesmoke"),
        shape(ShapeKind::Cone, [0.0, 0.8, 0.0], [0.64, 1.0, 0.64], color),
    ]
}

/// The harbor scene of the Tidevann examples: a lighthouse on its rock, a pier, two buoys and a
/// trawler, each a group of primitives in plain CSS colors.
pub fn harbor() -> Vec<SceneObject> {
    let posts = [-4.0, -2.0, 0.0, 2.0, 4.0]
        .into_iter()
        .flat_map(|z| [-0.65, 0.65].map(|x| shape(ShapeKind::Cylinder, [x, 0.2, z], [0.18, 1.2, 0.18], "saddlebrown")));
    let bollards =
        [-3.0, 0.0, 3.0].map(|z| shape(ShapeKind::Cylinder, [0.6, 1.1, z], [0.26, 0.35, 0.26], "darkslategray"));
    let pier = std::iter::once(shape(ShapeKind::Box, [0.0, 0.8, 0.0], [1.6, 0.25, 9.0], "peru"))
        .chain(posts)
        .chain(bollards);
    vec![
        SceneObject::new(
            "lighthouse",
            "Lighthouse",
            SceneShape::group([
                shape(ShapeKind::Sphere, [0.0, -0.1, 0.0], [4.6, 1.2, 4.0], "slategray"),
                shape(ShapeKind::Cylinder, [0.0, 2.4, 0.0], [1.3, 4.2, 1.3], "ivory"),
                shape(ShapeKind::Cylinder, [0.0, 1.4, 0.0], [1.5, 0.7, 1.5], "firebrick"),
                shape(ShapeKind::Cylinder, [0.0, 3.2, 0.0], [1.4, 0.6, 1.4], "firebrick"),
                shape(
                    ShapeKind::Cylinder,
                    [0.0, 4.55, 0.0],
                    [1.56, 0.15, 1.56],
                    "darkslategray",
                ),
                shape(ShapeKind::Cylinder, [0.0, 5.0, 0.0], [0.9, 0.7, 0.9], "gold"),
                shape(ShapeKind::Cone, [0.0, 5.7, 0.0], [1.24, 0.7, 1.24], "darkslategray"),
            ])
            .position([5.0, 0.0, -3.0]),
        ),
        SceneObject::new(
            "pier",
            "Pier",
            SceneShape::group(pier)
                .position([-4.0, 0.0, 1.0])
                .rotation([0.0, 28.6, 0.0]),
        ),
        SceneObject::new(
            "buoy-red",
            "Buoy red",
            SceneShape::group(buoy("firebrick")).position([1.0, 0.0, 4.0]),
        ),
        SceneObject::new(
            "buoy-green",
            "Buoy green",
            SceneShape::group(buoy("seagreen")).position([8.0, 0.0, 2.0]),
        ),
        SceneObject::new(
            "trawler",
            "Trawler",
            SceneShape::group([
                shape(ShapeKind::Box, [0.0, 0.35, 0.0], [4.2, 0.9, 1.6], "steelblue"),
                shape(ShapeKind::Box, [0.0, 0.85, 0.0], [4.3, 0.15, 1.7], "whitesmoke"),
                shape(ShapeKind::Box, [0.5, 1.35, 0.0], [1.3, 0.9, 1.2], "lightgray"),
                shape(ShapeKind::Cylinder, [-1.2, 2.0, 0.0], [0.1, 2.4, 0.1], "darkslategray"),
            ])
            .position([-1.0, 0.0, -5.0])
            .rotation([0.0, -17.2, 0.0]),
        ),
    ]
}

/// The camera every harbor story starts from, so each renders the same.
fn harbor_camera() -> SceneCamera {
    SceneCamera::new([15.0, 11.0, 17.0], [1.5, 1.0, 0.0])
}

/// The lighthouse's beam: a long thin box through the lantern, which a playing scene turns.
fn beam(turn: f32) -> SceneObject {
    SceneObject::new(
        "beam",
        "Beam",
        shape(ShapeKind::Box, [5.0, 5.0, -3.0], [9.0, 0.12, 0.12], "gold").rotation([0.0, turn, 0.0]),
    )
}

/// One of every kind of shape in a row along X, at unit size.
fn shapes() -> Vec<SceneObject> {
    let pyramid = SceneShape::mesh(
        vec![
            -0.5, 0.0, -0.5, 0.5, 0.0, -0.5, 0.5, 0.0, 0.5, -0.5, 0.0, 0.5, 0.0, 1.0, 0.0,
        ],
        Some(vec![0, 1, 2, 0, 2, 3, 0, 4, 1, 1, 4, 2, 2, 4, 3, 3, 4, 0]),
    );
    vec![
        SceneObject::new(
            "box",
            "Box",
            shape(ShapeKind::Box, [-7.0, 0.5, 0.0], [1.0; 3], "steelblue"),
        ),
        SceneObject::new(
            "sphere",
            "Sphere",
            shape(ShapeKind::Sphere, [-5.0, 0.5, 0.0], [1.0; 3], "seagreen"),
        ),
        SceneObject::new(
            "cylinder",
            "Cylinder",
            shape(ShapeKind::Cylinder, [-3.0, 0.5, 0.0], [1.0; 3], "ivory"),
        ),
        SceneObject::new(
            "cone",
            "Cone",
            shape(ShapeKind::Cone, [-1.0, 0.5, 0.0], [1.0; 3], "firebrick"),
        ),
        SceneObject::new(
            "plane",
            "Plane",
            shape(ShapeKind::Plane, [1.0, 0.01, 0.0], [1.4, 1.0, 1.4], "peru"),
        ),
        SceneObject::new(
            "torus",
            "Torus",
            shape(ShapeKind::Torus, [3.0, 0.15, 0.0], [1.4, 1.4, 1.4], "darkorange").rotation([90.0, 0.0, 0.0]),
        ),
        SceneObject::new("pyramid", "Pyramid", pyramid.position([5.0, 0.0, 0.0]).color("gold")),
        SceneObject::new(
            "buoy",
            "Buoy",
            SceneShape::group(buoy("seagreen")).position([7.0, 0.0, 0.0]),
        ),
    ]
}

/// The canvas fills the story's room, as the web's stories fill the page.
fn room(ui: &mut Ui) -> egui::Rect {
    ui.available_rect_before_wrap()
}

/// Keeps what a canvas told the app in the story's own objects and selection.
fn keep(held: &mut (Vec<SceneObject>, Option<String>), out: &SceneCanvasResponse) {
    if let Some(selected) = &out.selected_change {
        held.1 = selected.clone();
    }
    for (id, transform) in out.transform_change.iter().chain(&out.transform_commit) {
        if let Some(object) = held.0.iter_mut().find(|o| &o.id == id) {
            object.set_transform(*transform);
        }
    }
}

/// A harbor canvas holding its own objects and selection.
fn harbor_story(
    state: &mut SceneStories,
    ui: &mut Ui,
    key: &'static str,
    selected: Option<&str>,
    build: impl FnOnce(SceneCanvas<'_>) -> SceneCanvas<'_>,
    overlays: impl FnOnce(&mut Ui),
) {
    let _ = room(ui);
    let held = state
        .held
        .entry(key)
        .or_insert_with(|| (harbor(), selected.map(str::to_owned)));
    let objects = held.0.clone();
    let canvas = SceneCanvas::new(key, &objects)
        .default_camera(harbor_camera())
        .selected(held.1.as_deref());
    let out = build(canvas).show_with(ui, overlays);
    keep(held, &out);
}

/// No objects: the ground grid with the X axis and the Z axis drawn on it, in the theme's colors.
pub fn empty(_state: &mut super::State, ui: &mut Ui) {
    let _ = SceneCanvas::new("empty", &[]).default_camera(harbor_camera()).show(ui);
}

/// The harbor scene with nothing selected: a click picks an object, a drag turns the camera, the
/// wheel zooms.
pub fn harbor_canvas(state: &mut super::State, ui: &mut Ui) {
    harbor_story(&mut state.scene, ui, "harbor", None, |c| c, |_| {});
}

/// The harbor with the ground grid and its axes turned off.
pub fn no_grid(state: &mut super::State, ui: &mut Ui) {
    harbor_story(&mut state.scene, ui, "no-grid", None, |c| c.grid(false), |_| {});
}

/// Every kind of shape, left to right: box, sphere, cylinder, cone, a plane lying flat, a torus, a
/// mesh the app gives as triangles (a pyramid) and a group of shapes.
pub fn shapes_canvas(state: &mut super::State, ui: &mut Ui) {
    let held = state.scene.held.entry("shapes").or_insert_with(|| (shapes(), None));
    let objects = held.0.clone();
    let out = SceneCanvas::new("shapes", &objects)
        .default_camera(SceneCamera::new([0.0, 6.0, 12.0], [0.0, 0.5, 0.0]))
        .selected(held.1.as_deref())
        .show(ui);
    keep(held, &out);
}

/// The lighthouse selected, in its box and wearing the move handles; Q, W, E and R switch the tool.
pub fn selected(state: &mut super::State, ui: &mut Ui) {
    harbor_story(&mut state.scene, ui, "selected", Some("lighthouse"), |c| c, |_| {});
}

/// Looking down from above with the trawler selected and the rotate tool picked.
pub fn top_view(state: &mut super::State, ui: &mut Ui) {
    harbor_story(
        &mut state.scene,
        ui,
        "top-view",
        Some("trawler"),
        |c| c.default_view(SceneView::Top).default_tool(SceneTool::Rotate),
        |ui| {
            ViewportOverlay::new("gizmo", ViewportPlacement::TopRight).show(ui, |ui| AxisGizmo::new("gizmo").show(ui));
        },
    );
}

/// Snapping on, with steps of a whole unit for move and 45 degrees for rotate; drag the buoy's
/// handles.
pub fn snapping(state: &mut super::State, ui: &mut Ui) {
    harbor_story(
        &mut state.scene,
        ui,
        "snapping",
        Some("buoy-red"),
        |c| {
            c.snap(true).snap_steps(SceneSnap {
                move_by: 1.0,
                rotate_by: 45.0,
                scale_by: 0.25,
            })
        },
        |ui| {
            ViewportOverlay::new("tools", ViewportPlacement::TopLeft)
                .bar(true)
                .show(ui, |ui| TransformTools::new("tools").show(ui));
        },
    );
}

/// The beam turned while playing; it starts paused, so the story renders the same, and Play runs it.
pub fn playing(state: &mut super::State, ui: &mut Ui) {
    let scene = &mut state.scene;
    let mut objects = harbor();
    objects.push(beam(scene.turn));
    let mut toggle = false;
    let out = SceneCanvas::new("playing", &objects)
        .default_camera(harbor_camera())
        .playing(scene.playing)
        .show_with(ui, |ui| {
            ViewportOverlay::new("play", ViewportPlacement::Top)
                .bar(true)
                .show(ui, |ui| {
                    let (icon, label) = if scene.playing {
                        (Icon::Pause, "Pause")
                    } else {
                        (Icon::Play, "Play")
                    };
                    toggle = ui.add(IconButton::new(icon, label).pressed(scene.playing)).clicked();
                });
        });
    if let Some(seconds) = out.frame {
        scene.turn = (scene.turn + seconds * 90.0) % 360.0;
    }
    if toggle {
        scene.playing = !scene.playing;
    }
}

fn fixed(values: &[f32; 3]) -> String {
    values.iter().map(|v| format!("{v:.2}")).collect::<Vec<_>>().join(" ")
}

/// The fullest: the harbor in an editor's viewport, with the tool bar, the axis gizmo and a view
/// bar (space, snap, frame) over it, and beside it the events the canvas sends the app. Drag a
/// handle to see a transform change on every frame and a commit once at the end.
pub fn viewport(state: &mut super::State, ui: &mut Ui) {
    let scene = &mut state.scene;
    let held = scene
        .held
        .entry("viewport")
        .or_insert_with(|| (harbor(), Some("lighthouse".to_owned())));
    let shown = scene.lines.clone();
    let lines = &mut scene.lines;
    let snap = &mut scene.snap;
    let mut cleared = false;
    SplitPane::new("scene-viewport")
        .default_share(0.72)
        .min_share(0.4)
        .show(
            ui,
            |ui| {
                let objects = held.0.clone();
                let name_of = |id: &str| {
                    objects
                        .iter()
                        .find(|o| o.id == id)
                        .map(|o| o.name.clone())
                        .unwrap_or_default()
                };
                let mut frame = false;
                let mut flip = false;
                let out = SceneCanvas::new("viewport", &objects)
                    .default_camera(harbor_camera())
                    .selected(held.1.as_deref())
                    .snap(*snap)
                    .show_with(ui, |ui| {
                        ViewportOverlay::new("tools", ViewportPlacement::TopLeft)
                            .bar(true)
                            .show(ui, |ui| TransformTools::new("tools").show(ui));
                        ViewportOverlay::new("gizmo", ViewportPlacement::TopRight)
                            .show(ui, |ui| AxisGizmo::new("gizmo").show(ui));
                        ViewportOverlay::new("view", ViewportPlacement::Bottom)
                            .bar(true)
                            .label("View")
                            .show(ui, |ui| {
                                let _ = TransformSpace::new("space").show(ui);
                                flip = ui.add(IconButton::new(Icon::Magnet, "Snap").pressed(*snap)).clicked();
                                frame = ui.add(IconButton::new(Icon::Focus, "Frame selection")).clicked();
                            });
                    });
                let mut tell = |source: &str, text: String| {
                    let mut line = LogLine::new(text);
                    line.source = Some(source.into());
                    lines.push(line);
                };
                if let Some(next) = &out.selected_change {
                    tell(
                        "onSelectedChange",
                        next.as_deref().map_or("[]".into(), |id| format!("[{}]", name_of(id))),
                    );
                }
                if let Some(tool) = out.tool_change {
                    tell("onToolChange", tool.name().into());
                }
                if let Some(space) = out.space_change {
                    tell("onSpaceChange", space.name().into());
                }
                if let Some(view) = out.view_change {
                    tell("onViewChange", view.name().into());
                }
                if let Some((id, _)) = &out.transform_change {
                    tell("onTransformChange", name_of(id));
                }
                if let Some((id, transform)) = &out.transform_commit {
                    tell(
                        "onTransformCommit",
                        format!("{} position {}", name_of(id), fixed(&transform.position)),
                    );
                }
                keep(held, &out);
                if flip {
                    *snap = !*snap;
                }
                if frame {
                    SceneCanvas::frame(ui.ctx(), "viewport");
                }
            },
            |ui| {
                cleared = LogView::new("scene-events", &shown)
                    .clear(true)
                    .follow(true)
                    .show(ui)
                    .cleared;
            },
        );
    if cleared {
        scene.lines.clear();
    }
}

/// In perspective, X, Y and Z toward the viewer and their far ends faint; press an end to look
/// down it.
pub fn gizmo(_state: &mut super::State, ui: &mut Ui) {
    let _ = AxisGizmo::new("perspective").show(ui);
}

/// Looking down from above, front and back, and from the right: the view's name stands under each.
pub fn gizmo_views(_state: &mut super::State, ui: &mut Ui) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 24.0;
        for view in [SceneView::Top, SceneView::Front, SceneView::Back, SceneView::Right] {
            let _ = AxisGizmo::new(view.name()).default_view(view).show(ui);
        }
    });
}

/// Turned by an orientation, a camera's turn as a quaternion, as an app gives it for a viewport the
/// gizmo does not stand in: here a quarter turn about Y and a tilt down.
pub fn gizmo_turned(_state: &mut super::State, ui: &mut Ui) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 24.0;
        let _ = AxisGizmo::new("quarter")
            .orientation([0.0, 0.3827, 0.0, 0.9239])
            .show(ui);
        let _ = AxisGizmo::new("tilted")
            .orientation([-0.2391, 0.3696, 0.099, 0.8924])
            .show(ui);
    });
}

/// The small size, with the view's name hidden.
pub fn gizmo_small(_state: &mut super::State, ui: &mut Ui) {
    let _ = AxisGizmo::new("small").size(GizmoSize::Sm).hide_label(true).show(ui);
}

/// All five tools down a column, move picked; each names itself and its key in a tooltip.
pub fn tools(_state: &mut super::State, ui: &mut Ui) {
    let _ = TransformTools::new("tools").show(ui);
}

/// Fewer tools across a row: move, rotate and scale, with rotate picked.
pub fn tools_fewer(_state: &mut super::State, ui: &mut Ui) {
    let _ = TransformTools::new("fewer")
        .tools([SceneTool::Move, SceneTool::Rotate, SceneTool::Scale])
        .default_value(SceneTool::Rotate)
        .vertical(false)
        .show(ui);
}

/// The two sizes side by side: sm, the default a viewport's bar takes, and md.
pub fn tools_sizes(_state: &mut super::State, ui: &mut Ui) {
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 24.0;
        let _ = TransformTools::new("sm").size(ToolSize::Sm).show(ui);
        let _ = TransformTools::new("md").size(ToolSize::Md).show(ui);
        let _ = TransformSpace::new("sm").size(ToolSize::Sm).show(ui);
        let _ = TransformSpace::new("md").size(ToolSize::Md).show(ui);
    });
}

/// The space switch in world and in local, which a press flips.
pub fn space(_state: &mut super::State, ui: &mut Ui) {
    ui.horizontal(|ui| {
        let _ = TransformSpace::new("world").show(ui);
        let _ = TransformSpace::new("local")
            .default_value(TransformSpaceValue::Local)
            .show(ui);
    });
}

/// The canvas's ground under the overlays' stories, as the web's `bg-canvas` box.
fn ground(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    let t = sokkel_egui::tokens(ui.ctx());
    let rect = room(ui);
    ui.painter().rect_filled(rect, 0.0, t.color("canvas"));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect));
    add(&mut child);
    ui.allocate_rect(rect, egui::Sense::hover());
}

/// Every placement in one box: the four corners and the middle of each edge, each naming itself.
pub fn placements(_state: &mut super::State, ui: &mut Ui) {
    ground(ui, |ui| {
        for placement in ViewportPlacement::ALL {
            ViewportOverlay::new(placement.name(), placement).show(ui, |ui| {
                ui.add(Badge::new(placement.name()).variant(BadgeVariant::Secondary));
            });
        }
    });
}

/// Pieces drawn as floating bars: a toolbar down the left edge with a label for screen readers, and
/// one turned down across the bottom edge, against the way that edge would run them.
pub fn bars(_state: &mut super::State, ui: &mut Ui) {
    ground(ui, |ui| {
        ViewportOverlay::new("left", ViewportPlacement::Left)
            .bar(true)
            .label("Layers")
            .show(ui, |ui| {
                ui.add(Badge::new("Ground").variant(BadgeVariant::Secondary));
                ui.add(Badge::new("Props").variant(BadgeVariant::Secondary));
            });
        ViewportOverlay::new("bottom", ViewportPlacement::Bottom)
            .bar(true)
            .vertical(true)
            .label("Layers")
            .show(ui, |ui| {
                ui.add(Badge::new("Lights").variant(BadgeVariant::Secondary));
                ui.add(Badge::new("Cameras").variant(BadgeVariant::Secondary));
            });
    });
}
