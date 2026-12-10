//! A schema form drawn as an inspector's rows (`SchemaFormLayout::Inline`) with its built-in
//! widgets, as the web's scene editor draws an object: its name, its transform as three vectors,
//! its look (a color and a switch) and its script as a reference. And what each does: a vector,
//! a color and a reference write into the value, and a reference is cleared.

use egui::accesskit::Role;
use egui_kittest::{Harness, kittest::Queryable};
use serde_json::{Value, json};
use sokkel_egui::{
    Appearance, Icon, Reference, SchemaForm, SchemaFormLayout, SchemaWidget, install, vector_length, widget_of,
};

/// The web's `THING_SCHEMA` in `examples/scene-editor/web/src/panels/Inspector.tsx`.
fn thing_schema() -> Value {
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
                    "script": {"type": "string", "title": "Script", "description": "The Lua script that plays it", "x-widget": "reference", "x-accept": "script"}
                }
            }
        }
    })
}

fn lighthouse() -> Value {
    json!({
        "name": "Lighthouse",
        "transform": {"position": [5, 0, -3], "rotation": [0, 0, 0], "scale": [1, 1, 1]},
        "look": {"color": "#b22222", "visible": true},
        "behavior": {"script": "beam.lua"}
    })
}

fn scripts() -> Vec<Reference> {
    ["beam.lua", "buoy_bob.lua", "sail.lua"]
        .into_iter()
        .map(|name| Reference::new(name, name).kind("script").icon(Icon::FileCode))
        .chain([Reference::new("harbor.png", "harbor.png").kind("texture")])
        .collect()
}

struct Page {
    schema: Value,
    value: Value,
    references: Vec<Reference>,
}

fn harness(value: Value) -> Harness<'static, Page> {
    let page = Page {
        schema: thing_schema(),
        value,
        references: scripts(),
    };
    let mut harness = Harness::builder().with_size([800.0, 420.0]).build_ui_state(
        |ui, page: &mut Page| {
            install(ui.ctx(), &Appearance::default());
            // a column as wide as the web's inspector, in a window wide enough not to be a phone's
            egui::Frame::new().inner_margin(12.0).show(ui, |ui| {
                ui.set_max_width(316.0);
                let _ = SchemaForm::new("thing", &page.schema, &mut page.value)
                    .layout(SchemaFormLayout::Inline)
                    .marks(false)
                    .references(&page.references)
                    .show(ui);
            });
        },
        page,
    );
    harness.run_steps(4);
    harness
}

#[test]
fn widgets_are_picked_from_the_schema_as_the_web_picks_them() {
    let schema = thing_schema();
    let at = |path: &[&str]| {
        let mut at = &schema;
        for part in path {
            at = &at["properties"][part];
        }
        at.clone()
    };
    assert_eq!(
        widget_of(&at(&["transform", "position"]), &schema),
        Some(SchemaWidget::Vector)
    );
    assert_eq!(vector_length(&at(&["transform", "position"]), &schema), Some(3));
    assert_eq!(widget_of(&at(&["look", "color"]), &schema), Some(SchemaWidget::Color));
    assert_eq!(
        widget_of(&at(&["behavior", "script"]), &schema),
        Some(SchemaWidget::Reference)
    );
    assert_eq!(widget_of(&at(&["name"]), &schema), None);
    // a widget the schema does not fit is not drawn, and a list of five numbers is no vector
    assert_eq!(
        widget_of(&json!({"type": "number", "x-widget": "color"}), &schema),
        None
    );
    let five = json!({"type": "array", "items": {"type": "number"}, "minItems": 5, "maxItems": 5});
    assert_eq!(widget_of(&five, &schema), None);
    assert_eq!(widget_of(&json!({"type": "string", "x-widget": "dial"}), &schema), None);
}

#[test]
fn an_object_as_an_inspectors_rows() {
    let mut harness = harness(lighthouse());
    harness.snapshot("schema_inline_thing");
    // the script's list open under its field, the chosen one checked
    harness.get_by_label("Pick").click();
    harness.run_steps(3);
    harness.snapshot("schema_inline_reference_list");
}

#[test]
fn a_vector_typed_into_writes_its_list() {
    let mut harness = harness(lighthouse());
    let field = harness.get_by_role_and_label(Role::TextInput, "Position Y");
    field.click();
    harness.run_steps(1);
    harness
        .get_by_role_and_label(Role::TextInput, "Position Y")
        .type_text("2.5");
    harness.run_steps(3);
    assert_eq!(harness.state().value["transform"]["position"], json!([5, 2.5, -3]));
}

#[test]
fn a_color_typed_writes_its_hex() {
    let mut harness = harness(lighthouse());
    harness.get_by_role_and_label(Role::TextInput, "Color").focus();
    harness.run_steps(1);
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    harness.event(egui::Event::Text("#2e8b57".into()));
    harness.run_steps(3);
    assert_eq!(harness.state().value["look"]["color"], json!("#2e8b57"));
}

#[test]
fn a_switch_in_its_row_writes_the_boolean() {
    let mut harness = harness(lighthouse());
    harness.get_by_role_and_label(Role::CheckBox, "Visible").click();
    harness.run_steps(3);
    assert_eq!(harness.state().value["look"]["visible"], json!(false));
}

#[test]
fn a_reference_is_chosen_from_its_list_of_the_kinds_it_takes_and_cleared() {
    let mut harness = harness(lighthouse());
    harness.get_by_label("Pick").click();
    harness.run_steps(3);
    // the texture is not a script, so it is not offered
    assert!(harness.query_by_label("harbor.png").is_none());
    harness.get_by_label("sail.lua").click();
    harness.run_steps(3);
    assert_eq!(harness.state().value["behavior"]["script"], json!("sail.lua"));
    assert!(harness.query_by_label("buoy_bob.lua").is_none(), "the list closes");

    // the color's clear button stands first, the script's after it
    harness
        .get_all_by_label("Clear")
        .last()
        .expect("the reference clears")
        .click();
    harness.run_steps(3);
    assert_eq!(harness.state().value["behavior"].get("script"), None);
}

#[test]
fn a_reference_list_is_searched_and_chosen_from_the_keyboard() {
    let mut harness = harness(lighthouse());
    harness.get_by_label("Pick").click();
    harness.run_steps(3);
    harness.get_by_role_and_label(Role::TextInput, "Search").type_text("bo");
    harness.run_steps(2);
    assert!(harness.query_by_label("sail.lua").is_none());
    harness.key_press(egui::Key::Enter);
    harness.run_steps(3);
    assert_eq!(harness.state().value["behavior"]["script"], json!("buoy_bob.lua"));

    harness.get_by_label("Pick").click();
    harness.run_steps(3);
    harness.key_press(egui::Key::ArrowDown);
    harness.run_steps(1);
    harness.key_press(egui::Key::Escape);
    harness.run_steps(3);
    assert!(harness.query_by_label("sail.lua").is_none(), "Escape closes the list");
    assert_eq!(harness.state().value["behavior"]["script"], json!("buoy_bob.lua"));
}

#[test]
fn a_bounded_number_asked_for_as_a_slider_is_an_editable_slider() {
    let schema = json!({
        "type": "object",
        "properties": {
            "intensity": {"type": "number", "title": "Intensity", "minimum": 0, "maximum": 8, "multipleOf": 0.1, "x-widget": "slider"}
        }
    });
    let at = schema["properties"]["intensity"].clone();
    assert_eq!(widget_of(&at, &schema), Some(SchemaWidget::Slider));
    // only for a number with both bounds, as the web's `widgetOf`
    assert_eq!(
        widget_of(&json!({"type": "number", "minimum": 0, "x-widget": "slider"}), &schema),
        None
    );
    assert_eq!(
        widget_of(
            &json!({"type": "integer", "minimum": 0, "maximum": 4, "x-widget": "slider"}),
            &schema
        ),
        Some(SchemaWidget::Slider)
    );
    assert_eq!(
        widget_of(
            &json!({"type": "string", "minimum": 0, "maximum": 4, "x-widget": "slider"}),
            &schema
        ),
        None
    );

    struct Beam {
        schema: Value,
        value: Value,
    }
    let mut harness = Harness::builder().with_size([800.0, 200.0]).build_ui_state(
        |ui, beam: &mut Beam| {
            install(ui.ctx(), &Appearance::default());
            egui::Frame::new().inner_margin(12.0).show(ui, |ui| {
                ui.set_max_width(316.0);
                let _ = SchemaForm::new("beam", &beam.schema, &mut beam.value)
                    .layout(SchemaFormLayout::Inline)
                    .marks(false)
                    .show(ui);
            });
        },
        Beam {
            schema,
            value: json!({"intensity": 2.4}),
        },
    );
    harness.run_steps(4);
    harness.get_by_role(Role::Slider);
    // its value typed into the box beside it
    harness.get_by_role_and_label(Role::TextInput, "Intensity").focus();
    harness.run_steps(1);
    harness.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    harness.event(egui::Event::Text("5".into()));
    harness.key_press(egui::Key::Enter);
    harness.run_steps(3);
    assert_eq!(harness.state().value["intensity"], json!(5));
}
