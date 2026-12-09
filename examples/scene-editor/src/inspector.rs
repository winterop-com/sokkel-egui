//! The selected object's fields, as the web's `panels/Inspector.tsx`: a schema form laid out as an
//! inspector's rows (its name, its transform, its look and its script), each change one step of
//! undo; while the scene plays, what play moved is not edited.

use eframe::egui::Ui;
use serde_json::{Value, json};
use sokkel_egui::{Empty, Icon, Inspector, Reference, SchemaForm, SchemaFormLayout};

use crate::collections::Backend;
use crate::editor::Editor;
use crate::model::{Thing, round_vector};
use crate::panels::{centered, nothing_selected};

/// An object's fields as the inspector draws them: its name, its transform, its look and its script.
pub fn thing_schema() -> Value {
    let vector = |title: &str| json!({"type": "array", "items": {"type": "number"}, "minItems": 3, "maxItems": 3, "title": title});
    json!({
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
                    "script": {
                        "type": "string",
                        "title": "Script",
                        "description": "The Lua script that plays it",
                        "x-widget": "reference",
                        "x-accept": "script"
                    }
                }
            }
        }
    })
}

/// An object as the form's value.
pub fn value_of(thing: &Thing) -> Value {
    let behavior = match &thing.script {
        Some(script) => json!({"script": script}),
        None => json!({}),
    };
    json!({
        "name": thing.name,
        "transform": {"position": thing.position, "rotation": thing.rotation, "scale": thing.scale},
        "look": {"color": thing.color, "visible": thing.visible},
        "behavior": behavior,
    })
}

fn is_color(text: &str) -> bool {
    text.len() == 7 && text.starts_with('#') && text[1..].bytes().all(|b| b.is_ascii_hexdigit())
}

/// The object a value the form says makes; a half-typed vector or color leaves those fields as
/// they are.
pub fn patch_of(value: &Value, thing: &Thing) -> Thing {
    let vector = |given: &Value, was: [f64; 3]| -> [f64; 3] {
        match given.as_array() {
            Some(list) if list.len() == 3 => {
                let numbers: Vec<f64> = list
                    .iter()
                    .filter_map(Value::as_f64)
                    .filter(|n| n.is_finite())
                    .collect();
                if numbers.len() == 3 {
                    round_vector([numbers[0], numbers[1], numbers[2]])
                } else {
                    was
                }
            }
            _ => was,
        }
    };
    let name = value["name"].as_str().filter(|name| !name.trim().is_empty());
    let color = value["look"]["color"].as_str().filter(|color| is_color(color));
    Thing {
        name: name.map_or_else(|| thing.name.clone(), str::to_owned),
        position: vector(&value["transform"]["position"], thing.position),
        rotation: vector(&value["transform"]["rotation"], thing.rotation),
        scale: vector(&value["transform"]["scale"], thing.scale),
        color: color.map_or_else(|| thing.color.clone(), str::to_owned),
        visible: value["look"]["visible"].as_bool().unwrap_or(thing.visible),
        script: value["behavior"]["script"]
            .as_str()
            .filter(|script| !script.is_empty())
            .map(str::to_owned),
        ..thing.clone()
    }
}

/// The inspector's pane: the selected object's fields, or what says why there are none.
pub fn inspector(ui: &mut Ui, ed: &mut Editor, backend: &mut Backend, now: i64) {
    let Some(thing) = ed
        .shown()
        .iter()
        .find(|thing| Some(&thing.id) == ed.selected.as_ref())
        .cloned()
    else {
        nothing_selected(ui);
        return;
    };
    let playing = ed.playing();
    let height = ui.available_height();
    let width = ui.available_width();
    let references: Vec<Reference> = backend
        .scripts
        .iter()
        .map(|script| {
            Reference::new(&script.id, &script.name)
                .kind("script")
                .icon(Icon::FileCode)
        })
        .collect();
    let schema = thing_schema();
    let mut value = value_of(&thing);
    let mut changed = false;
    Inspector::new(("inspector", &thing.id), &thing.name)
        .code(thing.prefab.prefab().name)
        .width(width)
        .fit(true)
        .show(ui, height, |ui| {
            if playing {
                centered(ui, |ui| {
                    Empty::new("Playing")
                        .description(format!(
                            "Stop the scene to edit {}; what play moved goes back as it was.",
                            thing.name
                        ))
                        .show(ui, |_| {});
                });
                return;
            }
            changed = SchemaForm::new(("thing", &thing.id), &schema, &mut value)
                .layout(SchemaFormLayout::Inline)
                .marks(false)
                .references(&references)
                .show(ui)
                .changed;
        });
    if changed {
        let next = patch_of(&value, &thing);
        let merge = format!("inspector:{}", thing.id);
        ed.patch(backend, &thing.id, |one| *one = next.clone(), Some(&merge), now);
    }
}
