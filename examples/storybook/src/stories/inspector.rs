//! An inspector's parts: property rows, vector fields, component sections, and the number, slider
//! and color fields as a dense row draws them; and the log's console bar.

use eframe::egui::{Ui, vec2};
use sokkel_egui::{
    AssetGrid, AssetGridState, AssetItem, ColorField, ComponentSection, FieldSize, FileKind, Icon, Inspector, LogLevel,
    LogLine, LogView, MenuItem, NumberField, NumberFieldIssue, PropertyGroup, PropertyRow, PropertyRowSize, Reference,
    ReferenceField, ReferenceSearch, SchemaForm, SchemaFormLayout, Select, SliderField, Switch, VectorAxes,
    VectorField,
};
use sokkel_egui::{IssueTone, TextRole, tokens};

use super::{State, section};

/// What the inspector stories hold between frames.
pub struct InspectorStory {
    pub mass: f64,
    pub drag: f64,
    pub gravity: bool,
    pub interpolate: usize,
    pub range: f64,
    pub angle: f64,
    pub rate: f64,
    pub fade: f64,
    pub visible: bool,
    pub mixed_range: f64,
    pub mixed_position: [f64; 3],
    pub position: [f64; 3],
    pub offset: [f64; 2],
    pub rotation: [f64; 3],
    pub quaternion: [f64; 4],
    pub scale: [f64; 3],
    pub intensity: f64,
    pub fog: f64,
    pub tint: Option<String>,
    pub clip: usize,
    pub interval: f64,
    pub lit: bool,
    pub sizes: [f64; 3],
    pub exposure: f64,
    pub budget: f64,
    pub reach: f64,
    pub throw: f64,
    pub throw_issue: Option<NumberFieldIssue>,
    pub volume: f64,
    pub tints: [Option<String>; 3],
    pub levels: Vec<LogLevel>,
    pub query: String,
    pub collapse: bool,
    pub cleared: bool,
    pub cookie_empty: Option<Reference>,
    pub cookie: Option<Reference>,
    pub foghorn: Option<Reference>,
    pub thing: serde_json::Value,
    pub target: Option<Reference>,
    pub target_search: ReferenceSearch,
    pub grid: AssetGridState,
    pub grid_clip: Option<Reference>,
    pub grid_target: Option<Reference>,
    pub beam: serde_json::Value,
    pub beam_inline: serde_json::Value,
    pub unchecked: serde_json::Value,
}

impl Default for InspectorStory {
    fn default() -> Self {
        Self {
            mass: 1.0,
            drag: 0.05,
            gravity: true,
            interpolate: 1,
            range: 140.0,
            angle: 30.0,
            rate: 44100.0,
            fade: 2.5,
            visible: true,
            mixed_range: 140.0,
            mixed_position: [12.4, 0.0, -3.75],
            position: [12.4, 0.0, -3.75],
            offset: [0.5, 1.0],
            rotation: [0.0, 35.0, 0.0],
            quaternion: [0.0, 0.0, 0.0, 1.0],
            scale: [1.0, 1.0, 1.0],
            intensity: 2.4,
            fog: 0.24,
            tint: Some("#f2b84bcc".into()),
            clip: 0,
            interval: 30.0,
            lit: true,
            sizes: [140.0, 140.0, 140.0],
            exposure: 0.8,
            budget: 1250.0,
            reach: 140.0,
            throw: 140.0,
            throw_issue: None,
            volume: 0.6,
            tints: [Some("#f2b84bcc".into()), Some("#2f6fb04d".into()), None],
            levels: LogLevel::ALL.to_vec(),
            query: String::new(),
            collapse: true,
            cleared: false,
            cookie_empty: None,
            cookie: Some(assets()[0].clone()),
            foghorn: Some(assets()[2].clone()),
            thing: serde_json::json!({
                "name": "Lighthouse",
                "transform": {"position": [5, 0, -3], "rotation": [0, 45, 0], "scale": [1, 1, 1]},
                "look": {"color": "#b22222", "visible": true},
                "behavior": {"script": "beam"}
            }),
            target: Some(assets()[6].clone()),
            target_search: ReferenceSearch::default(),
            grid: AssetGridState::default(),
            grid_clip: Some(harbor_assets()[0].1.clone()),
            grid_target: None,
            beam: beam_value(),
            beam_inline: beam_value(),
            unchecked: serde_json::json!({"name": "nightly-export", "schedule": "0 2 * * *"}),
        }
    }
}

/// As wide as the web's `max-w-sm`, or the room there is on a phone.
fn narrow<R>(ui: &mut Ui, show: impl FnOnce(&mut Ui) -> R) -> R {
    ui.allocate_ui(vec2(384.0_f32.min(ui.available_width()), ui.available_height()), show)
        .inner
}

pub fn property_row(state: &mut State, ui: &mut Ui) {
    let s = &mut state.inspector;
    narrow(ui, |ui| {
        section(ui, "Plain");
        PropertyGroup::new().show(ui, |ui| {
            PropertyRow::new("Mass").show(ui, |ui| {
                ui.add(
                    NumberField::new("row-mass", "Mass", &mut s.mass)
                        .bare(true)
                        .size(FieldSize::Sm)
                        .min(0.0)
                        .step(0.1),
                );
            });
            PropertyRow::new("Drag").show(ui, |ui| {
                ui.add(
                    NumberField::new("row-drag", "Drag", &mut s.drag)
                        .bare(true)
                        .size(FieldSize::Sm)
                        .min(0.0)
                        .step(0.01),
                );
            });
            PropertyRow::new("Use gravity").show(ui, |ui| {
                ui.add(Switch::new(&mut s.gravity, "Use gravity"));
            });
            PropertyRow::new("Interpolate").show(ui, |ui| {
                ui.add(
                    Select::new(
                        &mut s.interpolate,
                        ["None", "Interpolate", "Extrapolate"],
                        "Interpolate",
                    )
                    .small(true)
                    .width(ui.available_width()),
                );
            });
        });
        section(ui, "Scrub");
        PropertyGroup::new().show(ui, |ui| {
            PropertyRow::new("Range").show(ui, |ui| {
                ui.add(
                    NumberField::new("row-range", "Range", &mut s.range)
                        .bare(true)
                        .scrub(true)
                        .size(FieldSize::Sm)
                        .min(0.0)
                        .max(500.0)
                        .suffix("m"),
                );
            });
            PropertyRow::new("Spot angle").show(ui, |ui| {
                ui.add(
                    NumberField::new("row-angle", "Spot angle", &mut s.angle)
                        .bare(true)
                        .scrub(true)
                        .size(FieldSize::Sm)
                        .min(1.0)
                        .max(179.0)
                        .step(0.5)
                        .suffix("\u{b0}"),
                );
            });
        });
        section(ui, "Small");
        PropertyGroup::new().label_width(28.0).show(ui, |ui| {
            PropertyRow::new("Sample rate")
                .size(PropertyRowSize::Xs)
                .show(ui, |ui| {
                    ui.add(
                        NumberField::new("row-rate", "Sample rate", &mut s.rate)
                            .bare(true)
                            .scrub(true)
                            .size(FieldSize::Xs)
                            .min(0.0)
                            .step(100.0)
                            .suffix("Hz"),
                    );
                });
            PropertyRow::new("Fade out after")
                .size(PropertyRowSize::Xs)
                .show(ui, |ui| {
                    ui.add(
                        NumberField::new("row-fade", "Fade out after", &mut s.fade)
                            .bare(true)
                            .scrub(true)
                            .size(FieldSize::Xs)
                            .min(0.0)
                            .step(0.1)
                            .suffix("s"),
                    );
                });
        });
        section(ui, "Mixed");
        PropertyGroup::new().show(ui, |ui| {
            PropertyRow::new("Visible").show(ui, |ui| {
                ui.add(Switch::new(&mut s.visible, "Visible"));
            });
            PropertyRow::new("Reach").show(ui, |ui| {
                ui.add(
                    NumberField::new("mixed-reach", "Reach", &mut s.mixed_range)
                        .bare(true)
                        .scrub(true)
                        .size(FieldSize::Sm)
                        .min(0.0)
                        .max(500.0)
                        .suffix("m"),
                );
            });
            PropertyRow::new("Position").show(ui, |ui| {
                VectorField::new("mixed-position", "Position", &mut s.mixed_position)
                    .size(FieldSize::Sm)
                    .precision(2)
                    .show(ui);
            });
        });
    });
}

/// The beam light's rows, as the vector field's inspector story and the lighthouse draw them.
fn light_rows(s: &mut InspectorStory, ui: &mut Ui, id: &str) {
    PropertyGroup::new().show(ui, |ui| {
        PropertyRow::new("Position").show(ui, |ui| {
            VectorField::new((id, "position"), "Position", &mut s.position)
                .size(FieldSize::Sm)
                .precision(2)
                .show(ui);
        });
        PropertyRow::new("Rotation").show(ui, |ui| {
            VectorField::new((id, "rotation"), "Rotation", &mut s.rotation)
                .size(FieldSize::Sm)
                .step(1.0)
                .show(ui);
        });
        PropertyRow::new("Scale").show(ui, |ui| {
            VectorField::new((id, "scale"), "Scale", &mut s.scale)
                .size(FieldSize::Sm)
                .step(0.01)
                .show(ui);
        });
        PropertyRow::new("Range").show(ui, |ui| {
            ui.add(
                NumberField::new((id, "range"), "Range", &mut s.range)
                    .bare(true)
                    .scrub(true)
                    .size(FieldSize::Sm)
                    .min(0.0)
                    .max(500.0)
                    .suffix("m"),
            );
        });
        PropertyRow::new("Intensity").show(ui, |ui| {
            ui.add(
                SliderField::new("Intensity", &mut s.intensity, 8.0)
                    .step(0.1)
                    .inline(true)
                    .editable(true)
                    .size(FieldSize::Sm),
            );
        });
        PropertyRow::new("Fog").show(ui, |ui| {
            ui.add(
                SliderField::new("Fog", &mut s.fog, 1.0)
                    .step(0.01)
                    .inline(true)
                    .editable(true)
                    .size(FieldSize::Sm),
            );
        });
        PropertyRow::new("Tint").show(ui, |ui| {
            ColorField::new((id, "tint"), "Tint", &mut s.tint)
                .bare(true)
                .alpha(true)
                .size(FieldSize::Sm)
                .show(ui);
        });
    });
}

pub fn vector_field(state: &mut State, ui: &mut Ui) {
    let s = &mut state.inspector;
    narrow(ui, |ui| {
        section(ui, "Plain");
        VectorField::new("vector-position", "Position", &mut s.position)
            .precision(2)
            .show(ui);
        section(ui, "Two and four axes, small and extra small");
        VectorField::new("vector-offset", "Offset", &mut s.offset)
            .axes(VectorAxes::Xy)
            .size(FieldSize::Sm)
            .show(ui);
        ui.add_space(8.0);
        VectorField::new("vector-quaternion", "Rotation", &mut s.quaternion)
            .axes(VectorAxes::Xyzw)
            .size(FieldSize::Xs)
            .step(0.01)
            .show(ui);
        ui.add_space(8.0);
        let mut fixed = [0.0, 1.0, 0.0];
        VectorField::new("vector-up", "Up", &mut fixed).enabled(false).show(ui);
        section(ui, "In an inspector");
        light_rows(s, ui, "vector-light");
    });
}

/// The reset, copy and remove a component's menu offers.
fn component_menu() -> Vec<MenuItem> {
    vec![
        MenuItem::action("Reset").icon(Icon::RotateCcw),
        MenuItem::action("Copy values").icon(Icon::Copy),
        MenuItem::Separator,
        MenuItem::action("Remove").icon(Icon::Trash2).destructive(),
    ]
}

/// The foghorn's audio source: its clip and how often it sounds.
fn audio_source(s: &mut InspectorStory, ui: &mut Ui, id: &str, open: bool, on: bool) {
    let menu = component_menu();
    ComponentSection::new((id, "audio"), "Audio source")
        .icon(Icon::AudioLines)
        .default_open(open)
        .default_enabled(on)
        .menu(&menu)
        .show(ui, |ui| {
            PropertyGroup::new().show(ui, |ui| {
                PropertyRow::new("Clip").show(ui, |ui| {
                    ui.add(
                        Select::new(&mut s.clip, ["foghorn", "gulls"], "Clip")
                            .small(true)
                            .width(ui.available_width()),
                    );
                });
                PropertyRow::new("Interval").show(ui, |ui| {
                    ui.add(
                        NumberField::new((id, "interval"), "Interval", &mut s.interval)
                            .bare(true)
                            .scrub(true)
                            .size(FieldSize::Sm)
                            .min(0.0)
                            .suffix("s"),
                    );
                });
            });
        });
}

pub fn component_section(state: &mut State, ui: &mut Ui) {
    let s = &mut state.inspector;
    narrow(ui, |ui| {
        section(ui, "Folded");
        audio_source(s, ui, "section-folded", false, true);
        section(ui, "Open");
        audio_source(s, ui, "section-open", true, true);
        section(ui, "Off");
        audio_source(s, ui, "section-off", true, false);
    });
}

pub fn component_inspector(state: &mut State, ui: &mut Ui) {
    let s = &mut state.inspector;
    let menu = component_menu();
    Inspector::new("lighthouse", "Lighthouse")
        .code("lighthouse")
        .width(384.0)
        .show(ui, 640.0, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ComponentSection::new("lighthouse-transform", "Transform")
                .icon(Icon::Move3d)
                .menu(&menu)
                .show(ui, |ui| {
                    PropertyGroup::new().show(ui, |ui| {
                        PropertyRow::new("Position").show(ui, |ui| {
                            VectorField::new("lighthouse-position", "Position", &mut s.position)
                                .size(FieldSize::Sm)
                                .show(ui);
                        });
                        PropertyRow::new("Rotation").show(ui, |ui| {
                            VectorField::new("lighthouse-rotation", "Rotation", &mut s.rotation)
                                .size(FieldSize::Sm)
                                .step(1.0)
                                .show(ui);
                        });
                    });
                });
            let title = if s.lit { "Beam light" } else { "Beam light (off)" };
            ComponentSection::new("lighthouse-beam", title)
                .icon(Icon::Lightbulb)
                .enabled(&mut s.lit)
                .menu(&menu)
                .show(ui, |ui| {
                    PropertyGroup::new().show(ui, |ui| {
                        PropertyRow::new("Range").show(ui, |ui| {
                            ui.add(
                                NumberField::new("lighthouse-range", "Range", &mut s.range)
                                    .bare(true)
                                    .scrub(true)
                                    .size(FieldSize::Sm)
                                    .min(0.0)
                                    .max(500.0)
                                    .suffix("m"),
                            );
                        });
                        PropertyRow::new("Intensity").show(ui, |ui| {
                            ui.add(
                                SliderField::new("Intensity", &mut s.intensity, 8.0)
                                    .step(0.1)
                                    .inline(true)
                                    .editable(true)
                                    .size(FieldSize::Sm),
                            );
                        });
                    });
                });
            audio_source(s, ui, "lighthouse", true, true);
            ComponentSection::new("lighthouse-sky", "Sky")
                .icon(Icon::Sun)
                .default_open(false)
                .show(ui, |_| {});
        });
}

pub fn number_field_sizes(state: &mut State, ui: &mut Ui) {
    let s = &mut state.inspector;
    let [md, sm, xs] = &mut s.sizes;
    narrow(ui, |ui| {
        section(ui, "Medium, small and extra small");
        for (value, size, id) in [
            (md, FieldSize::Md, "size-md"),
            (sm, FieldSize::Sm, "size-sm"),
            (xs, FieldSize::Xs, "size-xs"),
        ] {
            ui.add(
                NumberField::new(id, "Range", value)
                    .size(size)
                    .min(0.0)
                    .max(500.0)
                    .suffix("m")
                    .stepper(true),
            );
            ui.add_space(12.0);
        }
        section(ui, "Scrubbed by its label");
        ui.add(
            NumberField::new("size-scrub", "Spot angle", &mut s.angle)
                .scrub(true)
                .min(1.0)
                .max(179.0)
                .step(0.5)
                .suffix("\u{b0}")
                .help(Some("Drag the label sideways; hold Shift for tenths of a step.")),
        );
        section(ui, "Prefix, and a number past its bound");
        ui.add(
            NumberField::new("size-budget", "Monthly budget", &mut s.budget)
                .prefix("$")
                .min(0.0)
                .step(50.0)
                .stepper(true),
        );
        ui.add_space(12.0);
        ui.add(
            NumberField::new("size-reach", "Beam reach", &mut s.reach)
                .min(0.0)
                .max(500.0)
                .suffix("m")
                .help(Some(
                    "A number past 500 is kept and said, with an action that puts 500 in.",
                )),
        );
    });
}

pub fn number_field_own_issue(state: &mut State, ui: &mut Ui) {
    let s = &mut state.inspector;
    narrow(ui, |ui| {
        section(ui, "Bare, the app saying its issue");
        // the app's own words for what the field told it, given back to edge the input
        let said = s.throw_issue.as_ref().map(|issue| match issue.bound {
            Some(bound) => format!("The beam throws {bound} m at most; a longer throw needs a second light."),
            None => "Give the throw in meters, as 140.".to_string(),
        });
        PropertyGroup::new().show(ui, |ui| {
            PropertyRow::new("Throw").show(ui, |ui| {
                ui.add(
                    NumberField::new("own-issue-throw", "Throw", &mut s.throw)
                        .bare(true)
                        .size(FieldSize::Sm)
                        .min(0.0)
                        .max(500.0)
                        .suffix("m")
                        .issues(said.clone().map(|said| (IssueTone::Critical, said)))
                        .own_issue(&mut s.throw_issue),
                );
            });
        });
        let t = tokens(ui.ctx());
        ui.add_space(8.0);
        match &said {
            Some(said) => ui.label(TextRole::Help.rich(&t, said).color(t.color("critical-ink"))),
            None => ui.label(
                TextRole::Help
                    .rich(
                        &t,
                        "Type a throw past 500 m: the field tells the app, which says it here.",
                    )
                    .color(t.color("muted-foreground")),
            ),
        };
    });
}

pub fn slider_field_editable(state: &mut State, ui: &mut Ui) {
    let s = &mut state.inspector;
    narrow(ui, |ui| {
        section(ui, "Editable");
        ui.add(
            SliderField::new("Exposure", &mut s.exposure, 4.0)
                .step(0.1)
                .unit("EV")
                .editable(true)
                .help("Typed or dragged; a number past the ends is kept and not taken."),
        );
        section(ui, "Inline, filling the row");
        ui.add(SliderField::new("Volume", &mut s.volume, 1.0).step(0.01).inline(true));
        ui.add_space(8.0);
        ui.add(
            SliderField::new("Volume", &mut s.volume, 1.0)
                .step(0.01)
                .inline(true)
                .editable(true)
                .size(FieldSize::Sm),
        );
    });
}

pub fn color_field_alpha(state: &mut State, ui: &mut Ui) {
    let s = &mut state.inspector;
    let [tint, wash, empty] = &mut s.tints;
    narrow(ui, |ui| {
        section(ui, "With alpha");
        ColorField::new("alpha-tint", "Tint", tint).alpha(true).show(ui);
        ui.add_space(16.0);
        ColorField::new("alpha-wash", "Zone wash", wash)
            .alpha(true)
            .size(FieldSize::Sm)
            .show(ui);
        ui.add_space(16.0);
        ColorField::new("alpha-empty", "Highlight", empty).alpha(true).show(ui);
        section(ui, "Its picker, with the alpha strip");
        ColorField::new("alpha-open", "Tint", &mut s.tint)
            .alpha(true)
            .default_open(true)
            .show(ui);
    });
}

pub fn log_console(state: &mut State, ui: &mut Ui) {
    let s = &mut state.inspector;
    let line = |at: &str, level: LogLevel, text: &str, source: &str| LogLine {
        at: Some(at.into()),
        level: Some(level),
        source: Some(source.into()),
        text: text.into(),
        fields: Vec::new(),
    };
    let lines = if s.cleared {
        Vec::new()
    } else {
        vec![
            line("09:00:01", LogLevel::Info, "nightly-export started", "harbor"),
            line("09:00:02", LogLevel::Debug, "reading the manifest", "harbor"),
            line("09:00:03", LogLevel::Warning, "retrying the upload", "harbor"),
            line("09:00:04", LogLevel::Warning, "retrying the upload", "harbor"),
            line("09:00:05", LogLevel::Warning, "retrying the upload", "harbor"),
            line("09:00:06", LogLevel::Info, "sync-inventory wrote 1,204 rows", "juniper"),
            line(
                "09:00:08",
                LogLevel::Error,
                "nightly-export failed at upload: connection reset",
                "harbor",
            ),
            line("09:00:10", LogLevel::Info, "rebuild-index queued", "larkspur"),
        ]
    };
    ui.set_max_width(720.0);
    section(ui, "A console: clear, collapse, filter and levels");
    let response = LogView::new("story-console", &lines)
        .clear(true)
        .collapse(&mut s.collapse)
        .query(&mut s.query)
        .filter(true)
        .levels(&mut s.levels)
        .height(200.0)
        .show(ui);
    if response.cleared {
        s.cleared = true;
    }
    section(ui, "Errors only, none matching");
    let mut errors = vec![LogLevel::Error];
    let mut query = "timeout".to_owned();
    LogView::new("story-console-none", &lines)
        .query(&mut query)
        .filter(true)
        .levels(&mut errors)
        .height(96.0)
        .show(ui);
}

/// The assets of the harbor scene a reference field points at, as the web's story's `ASSETS`, each
/// with its kind's icon.
fn assets() -> Vec<Reference> {
    [
        ("beam-cookie", "beam_cookie", "texture"),
        ("wood-albedo", "wood_albedo", "texture"),
        ("foghorn", "foghorn", "audio"),
        ("gulls", "gulls", "audio"),
        ("beam", "beam.lua", "script"),
        ("skiff", "Skiff", "prefab"),
        ("trawler", "Trawler", "prefab"),
        ("buoy", "Buoy", "prefab"),
    ]
    .into_iter()
    .map(|(id, label, kind)| {
        let icon = match kind {
            "texture" => Icon::Image,
            "audio" => Icon::AudioLines,
            "script" => Icon::FileCode,
            _ => Icon::Box,
        };
        Reference::new(id, label).kind(kind).icon(icon)
    })
    .collect()
}

/// A field that points at one asset, as the web's `Patterns/Reference field`: one that points at
/// nothing, a texture chosen, a clip in an extra small row, and one turned off.
pub fn reference_field(state: &mut State, ui: &mut Ui) {
    let s = &mut state.inspector;
    let options = assets();
    let textures = ["texture".to_owned()];
    let audio = ["audio".to_owned()];
    ui.vertical(|ui| {
        ui.set_max_width(320.0);
        PropertyGroup::new().show(ui, |ui| {
            // two rows named alike, told apart by their place
            for (row, (id, value)) in [("cookie-empty", &mut s.cookie_empty), ("cookie-chosen", &mut s.cookie)]
                .into_iter()
                .enumerate()
            {
                PropertyRow::new("Cookie").id_salt(row).show(ui, |ui| {
                    let _ = ReferenceField::new(id, "Cookie", value, &options)
                        .accept(&textures)
                        .size(FieldSize::Sm)
                        .show(ui);
                });
            }
            PropertyRow::new("Clip").size(PropertyRowSize::Xs).show(ui, |ui| {
                let _ = ReferenceField::new("foghorn-clip", "Clip", &mut s.foghorn, &options)
                    .accept(&audio)
                    .size(FieldSize::Xs)
                    .show(ui);
            });
            PropertyRow::new("Prefab").show(ui, |ui| {
                let mut skiff = Some(options[5].clone());
                let _ = ReferenceField::new("prefab-off", "Prefab", &mut skiff, &options)
                    .size(FieldSize::Sm)
                    .enabled(false)
                    .show(ui);
            });
        });
    });
}

/// The scene editor's inspector schema, as the web's `THING_SCHEMA`.
fn thing_schema() -> serde_json::Value {
    let vector = |title: &str| serde_json::json!({"type": "array", "items": {"type": "number"}, "minItems": 3, "maxItems": 3, "title": title});
    serde_json::json!({
        "type": "object",
        "properties": {
            "name": {"type": "string", "title": "Name", "minLength": 1},
            "transform": {
                "type": "object",
                "title": "Transform",
                "properties": {"position": vector("Position"), "rotation": vector("Rotation"), "scale": vector("Scale")}
            },
            "look": {
                "type": "object",
                "title": "Look",
                "properties": {
                    "color": {"type": "string", "title": "Color", "format": "color", "pattern": "^#[0-9a-fA-F]{6}$"},
                    "visible": {"type": "boolean", "title": "Visible"}
                }
            },
            "behavior": {
                "type": "object",
                "title": "Script",
                "properties": {
                    "script": {"type": "string", "title": "Script", "x-widget": "reference", "x-accept": "script"}
                }
            }
        }
    })
}

/// A schema form drawn as an inspector's rows, as the scene editor's inspector draws the object it
/// has selected: its name, its transform as vectors, its look's color and switch, its script as a
/// reference to the scripts.
pub fn schema_form_inline(state: &mut State, ui: &mut Ui) {
    let schema = thing_schema();
    let options = assets();
    ui.vertical(|ui| {
        ui.set_max_width(320.0);
        let _ = SchemaForm::new("thing", &schema, &mut state.inspector.thing)
            .layout(SchemaFormLayout::Inline)
            .marks(false)
            .references(&options)
            .show(ui);
    });
}

/// A form whose pattern the checker's engine cannot read (a look-ahead): the value is left
/// unchecked, said in the banner over the fields with the pattern as its detail, and the form is
/// not sent, however the value reads.
pub fn schema_form_unchecked(state: &mut State, ui: &mut Ui) {
    let schema = serde_json::json!({
        "type": "object",
        "required": ["name"],
        "properties": {
            "name": {"title": "Name", "type": "string", "pattern": "^(?!tmp-)[a-z][a-z0-9-]*$"},
            "schedule": {"title": "Schedule", "type": "string"}
        }
    });
    ui.vertical(|ui| {
        ui.set_max_width(672.0);
        let _ = SchemaForm::new("unchecked", &schema, &mut state.inspector.unchecked).show(ui);
    });
}

/// Points at a prefab from a search the app answers, as the web's `Patterns/Reference field/Search`:
/// the story answers each question at once from the fixed list, the label holding what is typed.
pub fn reference_field_search(state: &mut State, ui: &mut Ui) {
    let s = &mut state.inspector;
    if let Some(query) = s.target_search.question() {
        let found = assets()
            .into_iter()
            .filter(|asset| asset.label.to_lowercase().contains(&query.to_lowercase()))
            .collect();
        s.target_search.found(&query, found);
    }
    let prefabs = ["prefab".to_owned()];
    ui.vertical(|ui| {
        ui.set_max_width(320.0);
        PropertyGroup::new().show(ui, |ui| {
            PropertyRow::new("Target").show(ui, |ui| {
                let _ = ReferenceField::new("target-search", "Target", &mut s.target, &[])
                    .accept(&prefabs)
                    .search(&mut s.target_search)
                    .size(FieldSize::Sm)
                    .show(ui);
            });
        });
    });
}

/// The harbor's assets in a grid, and the references they stand for, each with its kind's icon.
fn harbor_assets() -> Vec<(AssetItem, Reference)> {
    [
        ("foghorn", "foghorn", FileKind::Audio),
        ("gulls", "gulls", FileKind::Audio),
        ("beam", "beam.lua", FileKind::Script),
        ("skiff", "Skiff", FileKind::Prefab),
        ("trawler", "Trawler", FileKind::Prefab),
        ("planks", "Planks", FileKind::Material),
    ]
    .into_iter()
    .map(|(id, name, kind)| {
        let reference = Reference::new(id, name).kind(kind.name()).icon(kind.icon());
        (AssetItem::new(id, name, kind), reference)
    })
    .collect()
}

/// A tile of an asset grid dropped onto a field, as the web's `Patterns/Reference field/From an
/// asset grid`: drag `gulls` onto the clip or `Skiff` onto the target; each field takes only its
/// own kind.
pub fn reference_field_from_assets(state: &mut State, ui: &mut Ui) {
    let s = &mut state.inspector;
    let (items, references): (Vec<AssetItem>, Vec<Reference>) = harbor_assets().into_iter().unzip();
    let audio = ["audio".to_owned()];
    let prefabs = ["prefab".to_owned()];
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 24.0;
        AssetGrid::new("harbor-assets", &items, "Harbor", &mut s.grid)
            .draggable(true)
            .tile_size(76.0)
            .height(200.0)
            .show(ui);
        ui.allocate_ui(vec2(320.0_f32.min(ui.available_width()), ui.available_height()), |ui| {
            PropertyGroup::new().show(ui, |ui| {
                PropertyRow::new("Clip").show(ui, |ui| {
                    let _ = ReferenceField::new("clip-grid", "Clip", &mut s.grid_clip, &references)
                        .accept(&audio)
                        .size(FieldSize::Sm)
                        .show(ui);
                });
                PropertyRow::new("Target").show(ui, |ui| {
                    let _ = ReferenceField::new("target-grid", "Target", &mut s.grid_target, &references)
                        .accept(&prefabs)
                        .size(FieldSize::Sm)
                        .show(ui);
                });
            });
        });
    });
}

/// The lighthouse's beam light, as the web's `BEAM`: a vector, a color with its alpha, a slider, a
/// number with bounds, a reference and a switch, each picked by the schema.
fn beam_schema() -> serde_json::Value {
    serde_json::json!({
        "type": "object",
        "properties": {
            "position": {"type": "array", "title": "Position", "items": {"type": "number"}, "minItems": 3, "maxItems": 3},
            "color": {"type": "string", "title": "Color", "format": "color", "x-alpha": true, "description": "The beam\u{2019}s color and how much it shows"},
            "intensity": {"type": "number", "title": "Intensity", "minimum": 0, "maximum": 8, "multipleOf": 0.1, "x-widget": "slider"},
            "range": {"type": "number", "title": "Range", "minimum": 0, "maximum": 500, "description": "How far the beam reaches, in meters"},
            "cookie": {"type": "string", "title": "Cookie", "x-widget": "reference", "x-accept": "texture"},
            "flicker": {"type": "boolean", "title": "Flicker"}
        }
    })
}

/// The beam light's value, as the web's `BEAM_VALUE`.
fn beam_value() -> serde_json::Value {
    serde_json::json!({
        "position": [12.4, 0, -3.75],
        "color": "#ffd166cc",
        "intensity": 2.4,
        "range": 140,
        "cookie": "beam_cookie"
    })
}

/// The textures the beam's cookie points at, as the web's `COOKIES`.
fn cookies() -> Vec<Reference> {
    ["beam_cookie", "ripple"]
        .into_iter()
        .map(|id| Reference::new(id, id).kind("texture"))
        .collect()
}

/// The built-in widgets in the form's grid, as the web's `Patterns/Schema form/Widgets`: a vector,
/// a color with its alpha, an editable slider and a reference.
pub fn schema_form_widgets(state: &mut State, ui: &mut Ui) {
    let schema = beam_schema();
    let options = cookies();
    ui.vertical(|ui| {
        ui.set_max_width(672.0);
        let _ = SchemaForm::new("beam", &schema, &mut state.inspector.beam)
            .references(&options)
            .show(ui);
    });
}

/// The same fields as an inspector's rows, as the web's `Patterns/Schema form/Inline`'s beam light.
pub fn schema_form_widgets_inline(state: &mut State, ui: &mut Ui) {
    let schema = beam_schema();
    let options = cookies();
    ui.vertical(|ui| {
        ui.set_max_width(320.0);
        let _ = SchemaForm::new("beam-inline", &schema, &mut state.inspector.beam_inline)
            .layout(SchemaFormLayout::Inline)
            .references(&options)
            .show(ui);
    });
}
