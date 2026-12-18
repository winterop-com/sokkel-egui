//! sokkel-ui's `SceneCanvas`: a 3D viewport of the app's objects on a ground grid.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use egui::{Align2, Context, Id, Modifiers, Pos2, Response, Sense, Ui, UiBuilder};
use glam::Vec3;
use sokkel_egui::{Button, ButtonSize, ButtonVariant, Catalog, TextRole, tokens};

use crate::context::{Shared, with_scene};
use crate::gpu::SceneCallback;
use crate::handles::{Drag, Handle, Handles, SceneSnap, TransformSpaceValue};
use crate::scene::{SceneObject, SceneTransform};
use crate::tools::SceneTool;
use crate::view::{Camera, SceneCamera, SceneView};
use crate::world::{Look, Meshes, World, picture};

/// How far a pointer may travel between press and release and still count as a click that picks.
pub const CLICK_SLOP: f32 = 4.0;

/// How long the camera takes to turn to a view, in seconds, as the web's `flyDuration`.
const FLY_SECONDS: f64 = 0.32;

pub(crate) static INSTALLED: AtomicBool = AtomicBool::new(false);

/// The words a scene canvas says (`sceneCanvas.*`).
#[derive(Clone, Debug, PartialEq)]
pub struct SceneCanvasWords {
    /// What the viewport is called: `3D viewport`.
    pub label: String,
    /// Names the spinner while the scene loads (`SceneStatus::Loading`).
    pub loading: String,
    /// Said in place of the scene where it cannot be drawn: without wgpu, or before `install`.
    pub unavailable: String,
    /// Said in place of the scene where it did not load (`SceneStatus::Failed`).
    pub failed: String,
    /// The button that asks the app to load it again.
    pub retry: String,
}

impl Default for SceneCanvasWords {
    fn default() -> Self {
        Self {
            label: "3D viewport".into(),
            loading: "Loading the 3D view".into(),
            unavailable: "This view cannot draw the scene.".into(),
            failed: "The 3D engine could not be loaded.".into(),
            retry: "Try again".into(),
        }
    }
}

impl SceneCanvasWords {
    pub fn from_catalog(catalog: &Catalog) -> Self {
        let english = Self::default();
        Self {
            label: catalog.word("sceneCanvas.label", &english.label),
            loading: catalog.word("sceneCanvas.loading", &english.loading),
            unavailable: catalog.word("sceneCanvas.unavailable", &english.unavailable),
            failed: catalog.word("sceneCanvas.failed", &english.failed),
            retry: catalog.word("sceneCanvas.retry", &english.retry),
        }
    }
}

/// Where the scene the app draws stands, as the app knows it: the web's engine loads inside the
/// canvas, while here the engine is compiled in and what loads is the app's (its meshes, its
/// scene from a file or a server), so the app says.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SceneStatus {
    /// The scene is drawn.
    #[default]
    Ready,
    /// Loading: the scene as it stands, a spinner centered over it named by the loading word.
    Loading,
    /// It did not load: the failed word and a Try again button in place of the scene, the bars
    /// over it not drawn; the button says `retry`.
    Failed,
}

/// What a canvas told the app this frame, as the web's callbacks: each `Some` once, the frame it
/// happened.
#[derive(Debug)]
pub struct SceneCanvasResponse {
    pub response: Response,
    /// A click picked an object (its id) or nothing (`None`), or Esc dropped the selection:
    /// `onSelectedChange`.
    pub selected_change: Option<Option<String>>,
    /// Q, W, E or R picked a tool, or a `TransformTools` inside did: `onToolChange`.
    pub tool_change: Option<SceneTool>,
    /// A `TransformSpace` inside switched the space: `onSpaceChange`.
    pub space_change: Option<TransformSpaceValue>,
    /// An `AxisGizmo` inside looked down an axis, or a person turned the camera off it (`Persp`):
    /// `onViewChange`.
    pub view_change: Option<SceneView>,
    /// A handle moved an object, on every frame of a drag: `onTransformChange`.
    pub transform_change: Option<(String, SceneTransform)>,
    /// A drag ended with its object changed, once: `onTransformCommit`.
    pub transform_commit: Option<(String, SceneTransform)>,
    /// While playing, the seconds since the frame before: `onFrame`.
    pub frame: Option<f32>,
    /// Enter on the selected object, its id, for the app's inspector to take: `onInspect`.
    pub inspect: Option<String>,
    /// Try again was pressed on a canvas whose scene failed to load (`SceneStatus::Failed`).
    pub retry: bool,
}

#[derive(Clone, Copy, Debug)]
struct Fly {
    from: Camera,
    to: Camera,
    began: f64,
    seconds: f64,
}

#[derive(Clone, Copy, Debug)]
struct Press {
    at: Pos2,
    primary: bool,
    handle: bool,
}

#[derive(Clone)]
struct State {
    camera: Camera,
    selected: Option<String>,
    tool: SceneTool,
    space: TransformSpaceValue,
    view: SceneView,
    /// The view the camera was last turned to.
    applied: SceneView,
    fly: Option<Fly>,
    press: Option<Press>,
    /// A drag on a handle, the object it moves and where it has it now.
    drag: Option<(Drag, String, SceneTransform)>,
    hot: Option<Handle>,
    last_frame: Option<f64>,
    /// The canvas took the focus from a press, so draws no focus ring.
    pressed_focus: bool,
    frame_asked: bool,
    /// The name of the object an arrow key picked, said politely.
    said: String,
    meshes: Meshes,
}

/// A 3D viewport drawn on wgpu through egui's paint callback: the app's `objects` on a ground
/// grid, in the theme's colors (the `canvas` ground, the grid in `border-strong` at 45 percent, the
/// X and Z axes and the handles in the axis colors, the selection's box in `primary`, the handle
/// under the pointer in `warning`).
///
/// A click picks the object under the pointer and a click on nothing clears the selection; a press
/// on a handle goes to the handle. With the move, rotate or scale tool the selected object wears
/// handles, in world or local space, snapping with `snap`; a drag says `transform_change` on every
/// frame and `transform_commit` once at its end. Dragging the ground turns the camera, a right drag
/// pans and the wheel (or a pinch) zooms; the camera holds still while a handle is dragged. With
/// focus, Q, W, E and R pick the tool, F frames the selection and Esc drops it; the arrows pick the
/// objects in turn, each name said in a polite live region, and Enter hands the selected one to the
/// app's inspector (`inspect`). The app says where its scene stands with `status`.
///
/// It draws only when something changes (egui's own repaints aside, the GPU picture is drawn again
/// only when it differs), and every frame while `playing`. The bars over it, drawn by `show_with`,
/// follow its tool, space, view and camera when given no value of their own. It needs [`install`]
/// once on the GPU egui draws with; without it the canvas says it cannot draw the scene.
///
/// [`install`]: crate::install
#[must_use = "draw it with `show` or `show_with`"]
pub struct SceneCanvas<'a> {
    id: Id,
    objects: &'a [SceneObject],
    selected: Option<Option<String>>,
    default_selected: Option<String>,
    tool: Option<SceneTool>,
    default_tool: SceneTool,
    space: Option<TransformSpaceValue>,
    default_space: TransformSpaceValue,
    view: Option<SceneView>,
    default_view: SceneView,
    camera: SceneCamera,
    snap: bool,
    snap_steps: SceneSnap,
    playing: bool,
    grid: bool,
    status: SceneStatus,
    words: Option<SceneCanvasWords>,
}

impl<'a> SceneCanvas<'a> {
    /// A canvas of `objects`, which it keeps its drawing in step with by id every frame.
    pub fn new(id: impl egui::AsIdSalt, objects: &'a [SceneObject]) -> Self {
        Self {
            id: Id::unique(("sokkel-scene-canvas", id)),
            objects,
            selected: None,
            default_selected: None,
            tool: None,
            default_tool: SceneTool::Move,
            space: None,
            default_space: TransformSpaceValue::World,
            view: None,
            default_view: SceneView::Persp,
            camera: SceneCamera::default(),
            snap: false,
            snap_steps: SceneSnap::default(),
            playing: false,
            grid: true,
            status: SceneStatus::Ready,
            words: None,
        }
    }

    /// The selected object's id, held by the app, which hears `selected_change`.
    pub fn selected(mut self, selected: Option<&str>) -> Self {
        self.selected = Some(selected.map(str::to_owned));
        self
    }

    /// The selection at the start when `selected` is not given.
    pub fn default_selected(mut self, selected: impl Into<String>) -> Self {
        self.default_selected = Some(selected.into());
        self
    }

    /// The tool, held by the app, which hears `tool_change`.
    pub fn tool(mut self, tool: SceneTool) -> Self {
        self.tool = Some(tool);
        self
    }

    /// The tool at the start when `tool` is not given: move by default.
    pub fn default_tool(mut self, tool: SceneTool) -> Self {
        self.default_tool = tool;
        self
    }

    /// The axes the handles use, held by the app, which hears `space_change`.
    pub fn space(mut self, space: TransformSpaceValue) -> Self {
        self.space = Some(space);
        self
    }

    pub fn default_space(mut self, space: TransformSpaceValue) -> Self {
        self.default_space = space;
        self
    }

    /// The view, held by the app, which hears `view_change`. Setting an axis's view turns the camera
    /// to look down it from the same distance, over 320 ms (at once with motion off).
    pub fn view(mut self, view: SceneView) -> Self {
        self.view = Some(view);
        self
    }

    /// The view at the start when `view` is not given; the camera starts looking down it.
    pub fn default_view(mut self, view: SceneView) -> Self {
        self.default_view = view;
        self
    }

    /// Where the camera starts, read once: (15, 11, 17) looking at the origin without it.
    pub fn default_camera(mut self, camera: SceneCamera) -> Self {
        self.camera = camera;
        self
    }

    /// Snaps the handles to the snap steps.
    pub fn snap(mut self, snap: bool) -> Self {
        self.snap = snap;
        self
    }

    pub fn snap_steps(mut self, steps: SceneSnap) -> Self {
        self.snap_steps = steps;
        self
    }

    /// Draws every frame, saying the seconds since the one before in `frame`, rather than only when
    /// something changed.
    pub fn playing(mut self, playing: bool) -> Self {
        self.playing = playing;
        self
    }

    /// Draws the ground grid with the X and Z axes on it; on by default.
    pub fn grid(mut self, grid: bool) -> Self {
        self.grid = grid;
        self
    }

    /// Where the app's scene stands: ready by default, loading (a spinner over the scene) or
    /// failed (the failed word and Try again in place of it).
    pub fn status(mut self, status: SceneStatus) -> Self {
        self.status = status;
        self
    }

    pub fn words(mut self, words: SceneCanvasWords) -> Self {
        self.words = Some(words);
        self
    }

    /// Asks the canvas `id` to bring the selected object, or the whole scene, into view, as F does:
    /// the web's `ref.frame()`.
    pub fn frame(ctx: &Context, id: impl egui::AsIdSalt) {
        let id = Id::unique(("sokkel-scene-canvas", id));
        ctx.data_mut(|d| {
            if let Some(state) = d.get_temp_mut_or_default::<Option<State>>(id).as_mut() {
                state.frame_asked = true;
            }
        });
        ctx.request_repaint();
    }

    /// Draws the canvas filling the room left.
    pub fn show(self, ui: &mut Ui) -> SceneCanvasResponse {
        self.show_with(ui, |_| {})
    }

    /// Draws the canvas filling the room left, and `overlays` over it: its `ViewportOverlay`s.
    pub fn show_with(self, ui: &mut Ui, overlays: impl FnOnce(&mut Ui)) -> SceneCanvasResponse {
        let t = tokens(ui.ctx());
        let ctx = ui.ctx().clone();
        let words = self
            .words
            .clone()
            .unwrap_or_else(|| SceneCanvasWords::from_catalog(&Catalog::of(&ctx)));
        let (rect, response) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Application, true, &words.label));
        let mut out = SceneCanvasResponse {
            response: response.clone(),
            selected_change: None,
            tool_change: None,
            space_change: None,
            view_change: None,
            transform_change: None,
            transform_commit: None,
            frame: None,
            inspect: None,
            retry: false,
        };
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 0.0, t.color("canvas"));
        if !INSTALLED.load(Ordering::Relaxed) {
            message(ui, self.id, rect, &words.unavailable, None);
            return out;
        }
        if self.status == SceneStatus::Failed {
            out.retry = message(ui, self.id, rect, &words.failed, Some(&words.retry));
            return out;
        }

        let mut state = ctx
            .data_mut(|d| d.get_temp_mut_or_default::<Option<State>>(self.id).clone())
            .unwrap_or_else(|| {
                let camera = Camera::from(self.camera);
                let view = self.view.unwrap_or(self.default_view);
                State {
                    // a canvas that starts down an axis starts there, without the turn
                    camera: if view == SceneView::Persp {
                        camera
                    } else {
                        camera.looking(view)
                    },
                    selected: self.default_selected.clone(),
                    tool: self.default_tool,
                    space: self.default_space,
                    view: self.default_view,
                    applied: view,
                    fly: None,
                    press: None,
                    drag: None,
                    hot: None,
                    last_frame: None,
                    pressed_focus: false,
                    frame_asked: false,
                    said: String::new(),
                    meshes: Meshes::default(),
                }
            });
        let now = ctx.input(|i| i.time);
        let selected = self.selected.clone().unwrap_or_else(|| state.selected.clone());
        let tool = self.tool.unwrap_or(state.tool);
        let space = self.space.unwrap_or(state.space);
        let view = self.view.unwrap_or(state.view);
        let snap = self.snap.then_some(self.snap_steps);

        // the object under a drag keeps the drag's transform, whatever the app made of it
        let dragged: Vec<SceneObject>;
        let objects = match &state.drag {
            Some((_, id, now)) => {
                dragged = self
                    .objects
                    .iter()
                    .map(|o| {
                        if &o.id == id {
                            o.clone().with_transform(*now)
                        } else {
                            o.clone()
                        }
                    })
                    .collect();
                &dragged[..]
            }
            None => self.objects,
        };
        let index = selected
            .as_deref()
            .and_then(|id| objects.iter().position(|o| o.id == id));

        // focus: a press focuses the canvas; the keys work while it has it
        let pointer = response.hover_pos().or(response.interact_pointer_pos());
        let (primary_pressed, secondary_pressed, released, modifiers) = ctx.input(|i| {
            (
                i.pointer.primary_pressed(),
                i.pointer.secondary_pressed(),
                i.pointer.any_released(),
                i.modifiers,
            )
        });
        let handles = index.and_then(|i| Handles::new(tool, space, &objects[i].transform(), &state.camera, rect));
        if state.drag.is_none() {
            state.hot = match (&handles, pointer) {
                (Some(handles), Some(pointer)) if response.hovered() => handles.hit(&state.camera, rect, pointer),
                _ => None,
            };
        }
        if response.hovered() && (primary_pressed || secondary_pressed) {
            response.request_focus();
            state.pressed_focus = true;
            if let Some(at) = ctx.input(|i| i.pointer.press_origin()) {
                state.press = Some(Press {
                    at,
                    primary: primary_pressed,
                    handle: primary_pressed && state.hot.is_some(),
                });
                if primary_pressed && let (Some(handle), Some(handles), Some(i)) = (state.hot, &handles, index) {
                    let start = objects[i].transform();
                    let drag = handles.begin(handle, &state.camera, rect, at, start);
                    state.drag = Some((drag, objects[i].id.clone(), start));
                    state.fly = None;
                }
            }
        }
        if !response.has_focus() {
            state.pressed_focus = false;
        }

        let height = rect.height().max(1.0);
        let mut turned = false;
        if let Some((drag, id, current)) = state.drag.as_mut() {
            if response.dragged()
                && let Some(pointer) = response.interact_pointer_pos()
            {
                let next = drag.update(tool, space, snap, &state.camera, rect, pointer);
                if next != *current {
                    *current = next;
                    out.transform_change = Some((id.clone(), next));
                }
            }
        } else if response.dragged_by(egui::PointerButton::Primary) {
            let delta = response.drag_delta();
            if delta != egui::Vec2::ZERO {
                state.camera.orbit(delta, height);
                turned = true;
            }
        } else if response.dragged_by(egui::PointerButton::Secondary) {
            let delta = response.drag_delta();
            if delta != egui::Vec2::ZERO {
                state.camera.pan(delta, height);
                turned = true;
            }
        } else if response.dragged_by(egui::PointerButton::Middle) {
            let delta = response.drag_delta().y;
            if delta != 0.0 {
                state.camera.dolly(0.95_f32.powf(-delta * 0.1));
                turned = true;
            }
        }
        if response.hovered() {
            // the wheel as a browser counts it: pixels, positive toward the viewer
            let (dom, zoom) = ctx.input(|i| {
                let dom: f32 = i
                    .events
                    .iter()
                    .filter_map(|event| match event {
                        egui::Event::MouseWheel {
                            unit, delta, modifiers, ..
                        } if !(modifiers.ctrl || modifiers.command) => Some(
                            -delta.y
                                * match unit {
                                    egui::MouseWheelUnit::Point => 1.0,
                                    egui::MouseWheelUnit::Line => 100.0,
                                    egui::MouseWheelUnit::Page => 800.0,
                                },
                        ),
                        _ => None,
                    })
                    .sum();
                (dom, i.zoom_delta())
            });
            if dom != 0.0 {
                let scale = 0.95_f32.powf((dom * 0.01).abs());
                state.camera.dolly(if dom < 0.0 { scale } else { 1.0 / scale });
                turned = true;
            }
            if zoom != 1.0 {
                state.camera.dolly(1.0 / zoom);
                turned = true;
            }
        }
        // a person moving the camera leaves the view it was looking down, as the web's orbit does
        if turned {
            state.fly = None;
            if view != SceneView::Persp {
                out.view_change = Some(SceneView::Persp);
            }
        }

        if released {
            if let Some((drag, id, current)) = state.drag.take() {
                // a drag that ends where it began changed nothing, and commits nothing
                if !drag.start.same(&current) {
                    out.transform_commit = Some((id, current));
                }
            } else if let (Some(press), Some(at)) = (state.press, ctx.input(|i| i.pointer.interact_pos()))
                && press.primary
                && !press.handle
                && (at - press.at).length() <= CLICK_SLOP
                && rect.contains(at)
            {
                let world = World::new(objects, &t, &mut state.meshes);
                let (start, direction) = state.camera.ray(rect, at);
                let picked = world.pick(start, direction).map(|i| objects[i].id.clone());
                if picked != selected {
                    out.selected_change = Some(picked);
                }
            }
            state.press = None;
        }

        // the keys, while the canvas itself has the focus and no command key is held
        if response.has_focus() {
            ctx.memory_mut(|m| {
                m.set_focus_lock_filter(
                    response.id,
                    egui::EventFilter {
                        escape: true,
                        horizontal_arrows: true,
                        vertical_arrows: true,
                        ..Default::default()
                    },
                )
            });
            // the arrows pick the objects in turn, as a click does, wrapping; the name is said
            let (on, back, inspect) = ctx.input_mut(|i| {
                let on = i.consume_key(Modifiers::NONE, egui::Key::ArrowRight)
                    | i.consume_key(Modifiers::NONE, egui::Key::ArrowDown);
                let back = i.consume_key(Modifiers::NONE, egui::Key::ArrowLeft)
                    | i.consume_key(Modifiers::NONE, egui::Key::ArrowUp);
                (on, back, i.consume_key(Modifiers::NONE, egui::Key::Enter))
            });
            let count = objects.len();
            if (on || back) && count > 0 {
                let next = match (index, on) {
                    (None, true) => 0,
                    (None, false) => count - 1,
                    (Some(i), true) => (i + 1) % count,
                    (Some(i), false) => (i + count - 1) % count,
                };
                let picked = &objects[next];
                if selected.as_deref() != Some(picked.id.as_str()) {
                    out.selected_change = Some(Some(picked.id.clone()));
                }
                state.said = picked.name.clone();
            }
            // Enter hands the selected object to the app's inspector
            if inspect && let Some(id) = &selected {
                out.inspect = Some(id.clone());
            }
            let plain = |m: Modifiers| !(m.command || m.ctrl || m.alt || m.mac_cmd);
            if plain(modifiers) {
                let key = ctx.input_mut(|i| {
                    [
                        egui::Key::Q,
                        egui::Key::W,
                        egui::Key::E,
                        egui::Key::R,
                        egui::Key::F,
                        egui::Key::Escape,
                    ]
                    .into_iter()
                    .find(|&key| i.consume_key(Modifiers::NONE, key) || i.consume_key(Modifiers::SHIFT, key))
                });
                match key {
                    Some(egui::Key::Escape) => {
                        if selected.is_some() {
                            out.selected_change = Some(None);
                        }
                    }
                    Some(egui::Key::F) => state.frame_asked = true,
                    Some(key) => {
                        let picked = SceneTool::of_key(key.name());
                        if let Some(picked) = picked.filter(|&p| p != tool) {
                            out.tool_change = Some(picked);
                        }
                    }
                    None => {}
                }
            }
        }

        let motion = ui.style().animation_time > 0.0;
        let fly_seconds = if motion { FLY_SECONDS } else { 0.0 };
        // a view set from outside (or by the gizmo) turns the camera down it
        let shown_view = out.view_change.unwrap_or(view);
        if shown_view != state.applied {
            if shown_view != SceneView::Persp {
                state.fly = Some(Fly {
                    from: state.camera,
                    to: state.camera.looking(shown_view),
                    began: now,
                    seconds: fly_seconds,
                });
            }
            state.applied = shown_view;
        }
        if std::mem::take(&mut state.frame_asked) {
            let world = World::new(objects, &t, &mut state.meshes);
            if let Some(to) = framed(&world, index, &state.camera) {
                state.fly = Some(Fly {
                    from: state.camera,
                    to,
                    began: now,
                    seconds: fly_seconds,
                });
            }
        }
        if let Some(fly) = state.fly {
            let k = if fly.seconds <= 0.0 {
                1.0
            } else {
                ((now - fly.began) / fly.seconds).clamp(0.0, 1.0) as f32
            };
            let eased = 1.0 - (1.0 - k).powi(3);
            state.camera = fly.from.lerp(&fly.to, eased);
            if k >= 1.0 {
                state.fly = None;
            } else {
                ctx.request_repaint();
            }
        }
        if self.playing {
            out.frame = Some(state.last_frame.map_or(0.0, |last| (now - last) as f32));
            state.last_frame = Some(now);
            ctx.request_repaint();
        } else {
            state.last_frame = None;
        }

        // the scene: drawn into its own picture on the GPU and laid over the rect
        let world = World::new(objects, &t, &mut state.meshes);
        let look = Look {
            grid: self.grid,
            outline: index.and_then(|i| world.bounds(Some(i))),
        };
        let ppp = ctx.pixels_per_point();
        let size = [
            (rect.width() * ppp).round() as u32,
            (rect.height() * ppp).round() as u32,
        ];
        let picture = picture(&world, &state.camera, rect.aspect_ratio(), &t, &look);
        painter.add(egui_wgpu::Callback::new_paint_callback(
            rect,
            SceneCallback {
                canvas: self.id,
                size,
                picture: Arc::new(picture),
            },
        ));
        let handles = index.and_then(|i| Handles::new(tool, space, &objects[i].transform(), &state.camera, rect));
        if let Some(handles) = &handles {
            let hot = state.drag.as_ref().map(|(drag, _, _)| drag.handle).or(state.hot);
            handles.paint(&painter, &t, &state.camera, rect, hot);
        }
        if response.has_focus() && !state.pressed_focus {
            let width = t.length("focus-ring-width");
            painter.rect_stroke(
                rect.shrink(width / 2.0),
                0.0,
                egui::Stroke::new(width, t.color("ring")),
                egui::StrokeKind::Middle,
            );
        }

        // loading: the spinner centered over the scene, named by the loading word
        if self.status == SceneStatus::Loading {
            let spin = egui::Rect::from_center_size(rect.center(), egui::Vec2::splat(16.0));
            sokkel_egui::spinner(ui, &painter, spin.center(), 6.0, t.color("muted-foreground"));
            let status = ui.interact(spin, self.id.with("loading"), Sense::hover());
            status.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Status, true, &words.loading));
        }

        // a polite live region, unseen: the name of the object an arrow key picked
        let live = ui.interact(
            egui::Rect::from_min_size(rect.min, egui::Vec2::ZERO),
            self.id.with("said"),
            Sense::hover(),
        );
        live.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &state.said));
        ctx.accesskit_node_builder(live.id, |node| node.set_live(egui::accesskit::Live::Polite));

        // the bars over it, sharing its tool, space, view and camera
        let shared = Shared {
            tool: out.tool_change.unwrap_or(tool),
            space,
            view: out.view_change.unwrap_or(view),
            orientation: state.camera.orientation(),
            asked: Default::default(),
        };
        let mut layer = ui.new_child(UiBuilder::new().max_rect(rect).id_salt(self.id.with("overlays")));
        layer.set_clip_rect(rect.intersect(ui.clip_rect()));
        let ((), asked) = with_scene(&ctx, self.id, shared, || overlays(&mut layer));
        if let Some(asked_tool) = asked.tool.filter(|&a| a != tool) {
            out.tool_change = Some(asked_tool);
        }
        if let Some(asked_space) = asked.space.filter(|&a| a != space) {
            out.space_change = Some(asked_space);
        }
        if let Some(asked_view) = asked.view.filter(|&a| a != shown_view) {
            out.view_change = Some(asked_view);
        }
        if asked.frame {
            state.frame_asked = true;
        }

        // the changes held here when the app holds none of its own
        if let Some(next) = &out.selected_change {
            state.selected = next.clone();
        }
        if let Some(next) = out.tool_change {
            state.tool = next;
        }
        if let Some(next) = out.space_change {
            state.space = next;
        }
        if let Some(next) = out.view_change {
            state.view = next;
        }
        let changed = out.selected_change.is_some()
            || out.tool_change.is_some()
            || out.space_change.is_some()
            || out.view_change.is_some()
            || asked.frame;
        if changed {
            ctx.request_repaint();
        }
        if state.hot.is_some() || state.drag.is_some() {
            ctx.set_cursor_icon(if state.drag.is_some() {
                egui::CursorIcon::Grabbing
            } else {
                egui::CursorIcon::Grab
            });
        }
        ctx.data_mut(|d| d.insert_temp(self.id, Some(state)));
        out
    }
}

/// Where the camera stands to bring the selected object, or the whole scene, into view from the
/// side it looks from now, as the web's `frame()`.
fn framed(world: &World, selected: Option<usize>, camera: &Camera) -> Option<Camera> {
    let (lo, hi) = world.bounds(selected).or_else(|| world.bounds(None))?;
    let target = (lo + hi) / 2.0;
    let radius = ((hi - lo).length() / 2.0).max(0.5);
    let distance = radius / (camera.fov.to_radians() / 2.0).sin() * 1.1;
    let direction = (camera.position - camera.target).normalize_or(Vec3::Z);
    Some(Camera {
        position: target + direction * distance,
        target,
        fov: camera.fov,
    })
}

/// The words in place of the scene, centered in muted-foreground, with Try again 12 under them when
/// `retry` names it: whether it was pressed.
fn message(ui: &mut Ui, id: Id, rect: egui::Rect, words: &str, retry: Option<&str>) -> bool {
    let t = tokens(ui.ctx());
    let galley = ui.painter().layout(
        words.to_owned(),
        TextRole::Body.font(&t),
        t.color("muted-foreground"),
        (rect.width() - 48.0).max(0.0),
    );
    let button = retry.map(|retry| Button::new(retry).variant(ButtonVariant::Outline).size(ButtonSize::Sm));
    let gap = 12.0;
    let button_height = if button.is_some() {
        t.density("control-sm") + gap
    } else {
        0.0
    };
    let top = rect.center().y - (galley.size().y + button_height) / 2.0;
    let at = Align2::CENTER_TOP
        .anchor_size(egui::pos2(rect.center().x, top), galley.size())
        .min;
    let said = egui::Rect::from_min_size(at, galley.size());
    ui.painter_at(rect).galley(at, galley, t.color("muted-foreground"));
    let label = ui.interact(said, id.with("message"), Sense::hover());
    label.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, words));
    let Some(button) = button else {
        return false;
    };
    let room = egui::Rect::from_min_max(egui::pos2(rect.left(), said.bottom() + gap), rect.max);
    let mut child = ui.new_child(
        UiBuilder::new()
            .id_salt(id.with("retry"))
            .max_rect(room)
            .layout(egui::Layout::top_down(egui::Align::Center)),
    );
    child.add(button).clicked()
}
