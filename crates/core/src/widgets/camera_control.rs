//! A camera's turn, tilt and zoom, after sokkel-ui's `CameraControl`: a pad of eight directions
//! around home, a zoom in and out, and the places the camera keeps as presets. A direction or a
//! zoom turns the camera while it is held and stops it once it is let go.

use egui::{Event, Id, Key, Rect, Response, Sense, Stroke, StrokeKind, Ui, UiBuilder, WidgetInfo, vec2};

use super::{Button, ButtonSize, ButtonVariant, IconButton};
use crate::{Icon, tokens};

/// Which way the camera turns: pan (-1 left, 1 right) and tilt (-1 up, 1 down).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CameraMove {
    pub pan: i8,
    pub tilt: i8,
}

/// A place the camera keeps.
#[derive(Clone, Debug, PartialEq)]
pub struct CameraPreset {
    pub id: String,
    pub name: String,
}

impl CameraPreset {
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
        }
    }
}

/// The words the control says.
#[derive(Clone, Debug)]
pub struct CameraControlWords {
    pub pad: String,
    pub up: String,
    pub down: String,
    pub left: String,
    pub right: String,
    pub up_left: String,
    pub up_right: String,
    pub down_left: String,
    pub down_right: String,
    pub home: String,
    pub zoom_in: String,
    pub zoom_out: String,
    pub presets: String,
}

impl Default for CameraControlWords {
    fn default() -> Self {
        Self {
            pad: "Pan and tilt".into(),
            up: "Tilt up".into(),
            down: "Tilt down".into(),
            left: "Pan left".into(),
            right: "Pan right".into(),
            up_left: "Up and left".into(),
            up_right: "Up and right".into(),
            down_left: "Down and left".into(),
            down_right: "Down and right".into(),
            home: "Home".into(),
            zoom_in: "Zoom in".into(),
            zoom_out: "Zoom out".into(),
            presets: "Presets".into(),
        }
    }
}

/// What the viewer asked of the camera this frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraControlResponse {
    /// A direction was taken (`Some(Some(move))`) or let go (`Some(None)`).
    pub moving: Option<Option<CameraMove>>,
    /// A zoom was taken (1 in, -1 out) or let go (0).
    pub zoom: Option<i8>,
    /// Home was pressed.
    pub home: bool,
    /// A preset was pressed, by its id.
    pub preset: Option<String>,
}

/// What the pointer or a zoom button's key holds now, so one is held at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Held {
    Way(i8, i8),
    Zoom(i8),
    /// Enter or Space held on a zoom button.
    ZoomKey(i8),
}

/// The arrows held on the pad, in the order pressed, and the move they last told the camera.
#[derive(Clone, Debug, Default)]
struct Arrows {
    keys: Vec<Key>,
    told: Option<CameraMove>,
}

impl Arrows {
    /// The move the arrows held add up to (opposites cancel), told once it changes.
    fn tell(&mut self, out: &mut CameraControlResponse) {
        let sum = |way: fn(Key) -> (i8, i8)| -> (i8, i8) {
            self.keys.iter().fold((0, 0), |(pan, tilt), &key| {
                let (p, t) = way(key);
                (pan + p, tilt + t)
            })
        };
        let (pan, tilt) = sum(arrow_way);
        let next = (pan != 0 || tilt != 0).then(|| CameraMove {
            pan: pan.signum(),
            tilt: tilt.signum(),
        });
        if next != self.told {
            self.told = next;
            out.moving = Some(next);
        }
    }
}

/// Which way an arrow key turns the camera: pan and tilt.
fn arrow_way(key: Key) -> (i8, i8) {
    match key {
        Key::ArrowUp => (0, -1),
        Key::ArrowDown => (0, 1),
        Key::ArrowLeft => (-1, 0),
        Key::ArrowRight => (1, 0),
        _ => (0, 0),
    }
}

/// The key presses and releases this frame, each with whether it is a press, repeats left out.
fn key_moves(ui: &Ui) -> Vec<(Key, bool)> {
    ui.input(|i| {
        i.events
            .iter()
            .filter_map(|event| match *event {
                Event::Key {
                    key,
                    pressed,
                    repeat: false,
                    ..
                } => Some((key, pressed)),
                _ => None,
            })
            .collect()
    })
}

/// A camera's controls: a pad of three by three buttons on muted/60 (the eight directions, each
/// turning the camera while held, around home), a zoom in over a zoom out beside it with `zoom`,
/// and the presets under both, the one the camera stands at as secondary and pressed. Tab reaches
/// the pad, home, the zoom and each preset; the directions are the pointer's, the pad taking the
/// arrow keys while it has the focus, turning the camera while they are held (two together on the
/// diagonal between them) and Home sending it home. Enter or Space held on a zoom button zooms.
/// `enabled(false)` turns every control off.
pub struct CameraControl<'a> {
    id_salt: Id,
    zoom: bool,
    home: bool,
    presets: &'a [CameraPreset],
    preset: Option<&'a str>,
    enabled: bool,
    words: CameraControlWords,
}

impl<'a> CameraControl<'a> {
    pub fn new(id_salt: impl egui::AsIdSalt) -> Self {
        Self {
            id_salt: Id::unique(id_salt),
            zoom: false,
            home: false,
            presets: &[],
            preset: None,
            enabled: true,
            words: CameraControlWords::default(),
        }
    }

    /// Offers the zoom in and out.
    pub fn zoom(mut self, zoom: bool) -> Self {
        self.zoom = zoom;
        self
    }

    /// Offers home, in the pad's middle; without it the button stands off.
    pub fn home(mut self, home: bool) -> Self {
        self.home = home;
        self
    }

    /// The places the camera keeps, and the one it stands at.
    pub fn presets(mut self, presets: &'a [CameraPreset], at: Option<&'a str>) -> Self {
        self.presets = presets;
        self.preset = at;
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn words(mut self, words: CameraControlWords) -> Self {
        self.words = words;
        self
    }

    pub fn show(self, ui: &mut Ui) -> CameraControlResponse {
        let t = tokens(ui.ctx());
        let id = ui.make_persistent_id(self.id_salt);
        let held_id = id.with("held");
        let mut held: Option<Held> = ui.data(|d| d.get_temp(held_id)).flatten();
        let arrows_id = id.with("arrows");
        let mut arrows: Arrows = ui.data(|d| d.get_temp(arrows_id)).unwrap_or_default();
        let mut out = CameraControlResponse::default();
        let side = super::finger_tall(ui.ctx(), &t, t.density("control"));
        let pad_side = 6.0 + side * 3.0 + 4.0 * 2.0 + 6.0;

        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing = vec2(12.0, 12.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                let (pad, _) = ui.allocate_exact_size(vec2(pad_side, pad_side), Sense::hover());
                // the pad itself takes the focus, and with it the arrow keys
                let focus = ui.interact(
                    pad,
                    id.with("pad"),
                    if self.enabled { Sense::FOCUSABLE } else { Sense::hover() },
                );
                focus.widget_info(|| WidgetInfo::labeled(egui::Role::Group, self.enabled, &self.words.pad));
                ui.painter()
                    .rect_filled(pad, t.radius("surface"), t.color_at("muted", 0.6));
                let ways = [
                    (-1, -1, Icon::ArrowUpLeft, &self.words.up_left),
                    (0, -1, Icon::ArrowUp, &self.words.up),
                    (1, -1, Icon::ArrowUpRight, &self.words.up_right),
                    (-1, 0, Icon::ArrowLeft, &self.words.left),
                    (0, 0, Icon::House, &self.words.home),
                    (1, 0, Icon::ArrowRight, &self.words.right),
                    (-1, 1, Icon::ArrowDownLeft, &self.words.down_left),
                    (0, 1, Icon::ArrowDown, &self.words.down),
                    (1, 1, Icon::ArrowDownRight, &self.words.down_right),
                ];
                for (index, (pan, tilt, icon, said)) in ways.into_iter().enumerate() {
                    let cell = Rect::from_min_size(
                        pad.min
                            + vec2(
                                6.0 + (index % 3) as f32 * (side + 4.0),
                                6.0 + (index / 3) as f32 * (side + 4.0),
                            ),
                        vec2(side, side),
                    );
                    let mut child = ui.new_child(UiBuilder::new().max_rect(cell).id_salt(("camera-way", index)));
                    if pan == 0 && tilt == 0 {
                        let home = child.add(IconButton::new(icon, said).md().enabled(self.enabled && self.home));
                        out.home |= home.clicked();
                    } else {
                        // the directions are the pointer's: the keyboard turns the camera on the pad
                        let way = child.add(
                            IconButton::new(icon, said)
                                .md()
                                .secondary()
                                .enabled(self.enabled)
                                .focusable(false),
                        );
                        hold(&way, Held::Way(pan, tilt), &mut held, &mut out);
                    }
                }
                // the arrow keys while the pad has the focus, kept from moving the focus away:
                // each held adds its way, two together a diagonal, and the move is told as it
                // changes; a press of the pointer holds the camera on its own, the keys waiting
                // for it to be let go. Home sends the camera home.
                if focus.has_focus() {
                    ui.memory_mut(|m| {
                        m.set_focus_lock_filter(
                            focus.id,
                            egui::EventFilter {
                                horizontal_arrows: true,
                                vertical_arrows: true,
                                ..Default::default()
                            },
                        );
                    });
                    for (key, pressed) in key_moves(ui) {
                        if key == Key::Home {
                            if pressed && self.enabled && self.home {
                                out.home = true;
                            }
                            continue;
                        }
                        if arrow_way(key) == (0, 0) {
                            continue;
                        }
                        if pressed {
                            if !self.enabled || held.is_some() || arrows.keys.contains(&key) {
                                continue;
                            }
                            arrows.keys.push(key);
                        } else if arrows.keys.contains(&key) {
                            arrows.keys.retain(|&one| one != key);
                        } else {
                            continue;
                        }
                        arrows.tell(&mut out);
                    }
                    ui.painter().rect_stroke(
                        pad,
                        t.radius("surface"),
                        Stroke::new(t.length("focus-ring-width"), t.color_at("ring", 0.5)),
                        StrokeKind::Outside,
                    );
                } else if !arrows.keys.is_empty() {
                    // the focus gone, the arrows held are let go
                    arrows.keys.clear();
                    arrows.tell(&mut out);
                }
                if self.zoom {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        for (by, icon, said) in [
                            (1, Icon::ZoomIn, &self.words.zoom_in),
                            (-1, Icon::ZoomOut, &self.words.zoom_out),
                        ] {
                            let zoom = ui.add(IconButton::new(icon, said).md().secondary().enabled(self.enabled));
                            hold(&zoom, Held::Zoom(by), &mut held, &mut out);
                            // Enter or Space held on it zooms as a press does, until let go
                            if zoom.has_focus() {
                                for (key, pressed) in key_moves(ui) {
                                    if !matches!(key, Key::Enter | Key::Space) {
                                        continue;
                                    }
                                    if pressed && self.enabled && held.is_none() {
                                        held = Some(Held::ZoomKey(by));
                                        out.zoom = Some(by);
                                    } else if !pressed && held == Some(Held::ZoomKey(by)) {
                                        held = None;
                                        out.zoom = Some(0);
                                    }
                                }
                            } else if held == Some(Held::ZoomKey(by)) {
                                held = None;
                                out.zoom = Some(0);
                            }
                        }
                    });
                }
            });
            if !self.presets.is_empty() {
                // the presets' group, named for a screen reader
                let presets = UiBuilder::new()
                    .accessibility_role(egui::Role::Group)
                    .accessibility_label(self.words.presets.clone());
                ui.scope_builder(presets, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                        for one in self.presets {
                            let at = self.preset == Some(one.id.as_str());
                            let variant = if at {
                                ButtonVariant::Secondary
                            } else {
                                ButtonVariant::Outline
                            };
                            let pressed = ui
                                .add(
                                    Button::new(&one.name)
                                        .variant(variant)
                                        .size(ButtonSize::Sm)
                                        .pressed_quietly(at)
                                        .enabled(self.enabled),
                                )
                                .clicked();
                            if pressed {
                                out.preset = Some(one.id.clone());
                            }
                        }
                    })
                });
            }
        });
        ui.data_mut(|d| {
            d.insert_temp(held_id, held);
            d.insert_temp(arrows_id, arrows);
        });
        out
    }
}

/// Holding: the press starts it, the release (or the pointer gone) stops it; one at a time.
fn hold(response: &Response, key: Held, held: &mut Option<Held>, out: &mut CameraControlResponse) {
    let down = response.is_pointer_button_down_on() && response.enabled();
    if down && held.is_none() {
        *held = Some(key);
        start(key, out);
    } else if !down && *held == Some(key) {
        *held = None;
        stop(key, out);
    }
}

fn start(key: Held, out: &mut CameraControlResponse) {
    match key {
        Held::Way(pan, tilt) => out.moving = Some(Some(CameraMove { pan, tilt })),
        Held::Zoom(by) | Held::ZoomKey(by) => out.zoom = Some(by),
    }
}

fn stop(key: Held, out: &mut CameraControlResponse) {
    match key {
        Held::Way(..) => out.moving = Some(None),
        Held::Zoom(_) | Held::ZoomKey(_) => out.zoom = Some(0),
    }
}
