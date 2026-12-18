//! The code editor: drawn in light and dark (a YAML pipeline checked against its schema with a
//! mark and folding, a markdown note, a jq line), and its keys: Tab indents, Enter keeps the
//! indent, Mod-Enter runs, the app's own keys come back by name, jq's words can be turned off, the
//! schema's problems are reported (YAML 1.1 read as 1.1, a schema the document names resolved
//! once typing pauses), and a word offered goes in.

use egui::{Key, Modifiers};
use egui_kittest::{Harness, kittest::Queryable};
use serde_json::{Value, json};
use sokkel_egui::{
    ActiveLine, Appearance, CodeCompletion, CodeEditor, CodeLanguage, CodeMark, CodeSize, CodeVariant, MarkTone,
    SchemaLookup, Scheme, YamlVersion, install,
};

fn schema() -> Value {
    json!({
        "type": "object",
        "required": ["name", "steps"],
        "additionalProperties": false,
        "properties": {
            "name": {"type": "string", "pattern": "^[a-z][a-z0-9-]*$", "description": "The pipeline's name."},
            "schedule": {"type": "string"},
            "steps": {"type": "array", "minItems": 1, "items": {"$ref": "#/$defs/step"}}
        },
        "$defs": {
            "step": {
                "type": "object",
                "required": ["id", "kind"],
                "additionalProperties": false,
                "properties": {
                    "id": {"type": "string"},
                    "kind": {"enum": ["fetch", "transform", "upload"]},
                    "retries": {"type": "integer", "minimum": 0, "maximum": 5}
                }
            }
        }
    })
}

struct Pages {
    pipeline: String,
    note: String,
    query: String,
    schema: Value,
    marks: Vec<CodeMark>,
}

fn pages() -> Pages {
    Pages {
        pipeline: "# nightly-export\nname: nightly-export\nschedule: \"0 2 * * *\"\nsteps:\n  - id: fetch\n    kind: fetch\n    retries: 9\n  - id: upload\n    kind: upload\n    with: { bucket: harbor }\n".into(),
        note: "# Nightly export\n\nRuns at **02:00** for [[Harbor]] and #juniper.\n- [x] check `sync-inventory`\n".into(),
        query: ".runs[] | select(.state == \"failed\") | .id".into(),
        schema: schema(),
        marks: vec![CodeMark {
            line: Some(5),
            range: None,
            path: None,
            tone: MarkTone::Warning,
            message: Some("fetch ran slow last night".into()),
        }],
    }
}

fn draw(scheme: Scheme) -> Harness<'static, Pages> {
    let notes = vec!["Harbor".to_owned(), "Juniper".to_owned()];
    let mut harness = Harness::builder().with_size([640.0, 520.0]).build_ui_state(
        move |ui, pages: &mut Pages| {
            install(
                ui.ctx(),
                &Appearance {
                    scheme,
                    ..Default::default()
                },
            );
            ui.spacing_mut().item_spacing.y = 12.0;
            CodeEditor::new("pipeline", &mut pages.pipeline)
                .label("nightly-export.yaml")
                .language(CodeLanguage::Yaml)
                .schema(&pages.schema)
                .marks(&pages.marks)
                .folding(true)
                .indent_guides(true)
                .active_line(ActiveLine::Always)
                .height(236.0)
                .show(ui);
            CodeEditor::new("note", &mut pages.note)
                .label("Nightly export as markdown")
                .language(CodeLanguage::Markdown)
                .links(&notes)
                .size(CodeSize::Sm)
                .show(ui);
            CodeEditor::new("query", &mut pages.query)
                .label("Query")
                .language(CodeLanguage::Jq)
                .variant(CodeVariant::Line)
                .bracket_colors(true)
                .show(ui);
        },
        pages(),
    );
    harness.run_steps(4);
    harness
}

#[test]
fn the_editor_in_light() {
    let mut harness = draw(Scheme::Light);
    harness.snapshot("code_editor_light");
}

#[test]
fn the_editor_in_dark() {
    let mut harness = draw(Scheme::Dark);
    harness.snapshot("code_editor_dark");
}

struct One {
    text: String,
    language: CodeLanguage,
    words: Vec<CodeCompletion>,
    schema: Option<Value>,
    run: bool,
    problems: Vec<String>,
    keys: &'static [&'static str],
    pressed: Vec<String>,
    language_words: bool,
    yaml_version: YamlVersion,
}

fn one(text: &str, language: CodeLanguage) -> Harness<'static, One> {
    let mut harness = Harness::builder().with_size([480.0, 200.0]).build_ui_state(
        |ui, one: &mut One| {
            install(ui.ctx(), &Appearance::default());
            let mut editor = CodeEditor::new("one", &mut one.text)
                .label("Script")
                .language(one.language)
                .completions(&one.words)
                .keys(one.keys)
                .language_words(one.language_words)
                .yaml_version(one.yaml_version);
            if let Some(schema) = &one.schema {
                editor = editor.schema(schema);
            }
            let shown = editor.show(ui);
            one.run |= shown.run;
            one.pressed.extend(shown.keys);
            one.problems = shown.problems.into_iter().map(|p| p.message).collect();
        },
        One {
            text: text.into(),
            language,
            words: Vec::new(),
            schema: None,
            run: false,
            problems: Vec::new(),
            keys: &[],
            pressed: Vec::new(),
            language_words: true,
            yaml_version: YamlVersion::V1_2,
        },
    );
    harness.run_steps(2);
    harness
}

fn focus(harness: &mut Harness<'static, One>) {
    harness.get_by_label("Script").click();
    harness.run_steps(2);
}

#[test]
fn tab_indents_the_line_and_enter_keeps_its_indent() {
    let mut harness = one("steps:", CodeLanguage::Yaml);
    focus(&mut harness);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
    harness.key_press(Key::ArrowRight);
    harness.key_press(Key::Enter);
    harness.run_steps(2);
    harness.get_by_label("Script").type_text("- id: fetch");
    harness.run_steps(2);
    assert_eq!(harness.state().text, "steps:\n  - id: fetch");
    harness.key_press(Key::Tab);
    harness.run_steps(2);
    assert_eq!(harness.state().text, "steps:\n    - id: fetch");
    harness.key_press_modifiers(Modifiers::SHIFT, Key::Tab);
    harness.run_steps(2);
    assert_eq!(harness.state().text, "steps:\n  - id: fetch");
}

#[test]
fn mod_enter_runs() {
    let mut harness = one(".runs", CodeLanguage::Jq);
    focus(&mut harness);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::Enter);
    harness.run_steps(2);
    assert!(harness.state().run);
    assert_eq!(harness.state().text, ".runs", "and breaks no line");
}

#[test]
fn the_schema_s_problems_are_reported() {
    let mut harness = one("name: Nightly\n", CodeLanguage::Yaml);
    harness.state_mut().schema = Some(schema());
    harness.run_steps(2);
    assert_eq!(
        harness.state().problems,
        ["Missing the property steps", "Must match ^[a-z][a-z0-9-]*$"]
    );
}

#[test]
fn a_word_offered_goes_in_with_enter() {
    let mut harness = one("", CodeLanguage::Text);
    harness.state_mut().words = vec![CodeCompletion {
        label: "nightly-export".into(),
        kind: Some("variable".into()),
        detail: Some("job".into()),
        ..Default::default()
    }];
    focus(&mut harness);
    harness.get_by_label("Script").type_text("nig");
    harness.run_steps(3);
    assert!(harness.query_by_label("nightly-export").is_some(), "the list is open");
    harness.key_press(Key::Enter);
    harness.run_steps(2);
    assert_eq!(harness.state().text, "nightly-export");
}

struct Find {
    text: String,
    schema: Value,
}

#[test]
fn the_find_bar_and_the_caret_s_line() {
    let mut harness = Harness::builder().with_size([640.0, 260.0]).build_ui_state(
        |ui, find: &mut Find| {
            install(ui.ctx(), &Appearance::default());
            CodeEditor::new("find", &mut find.text)
                .label("nightly-export.json")
                .language(CodeLanguage::Json)
                .schema(&find.schema)
                .search(true)
                .bracket_colors(true)
                .folding(true)
                .height(240.0)
                .show(ui);
        },
        Find {
            text: "{\n  \"name\": \"nightly-export\",\n  \"steps\": [\n    {\"id\": \"fetch\", \"kind\": \"fetch\"},\n    {\"id\": \"upload\", \"kind\": \"upload\"}\n  ]\n}".into(),
            schema: schema(),
        },
    );
    harness.run_steps(2);
    harness.get_by_label("nightly-export.json").click();
    harness.run_steps(2);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::F);
    harness.run_steps(2);
    harness.get_by_label("Find").type_text("fetch");
    harness.run_steps(2);
    harness.key_press(Key::Enter);
    harness.run_steps(3);
    harness.snapshot("code_editor_find");
}

#[test]
fn the_words_offered_while_typing() {
    let mut harness = one("{\"id\": \"fetch\", ", CodeLanguage::Json);
    harness.state_mut().schema = Some(schema()["$defs"]["step"].clone());
    harness.run_steps(2);
    focus(&mut harness);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::A);
    harness.key_press(Key::ArrowRight);
    harness.run_steps(2);
    harness.get_by_label("Script").type_text("\"");
    harness.run_steps(3);
    harness.snapshot("code_editor_completion");
    harness.key_press(Key::Enter);
    harness.run_steps(2);
    assert_eq!(
        harness.state().text,
        "{\"id\": \"fetch\", \"kind\": ",
        "the required key first, its quotes whole, opened for its value"
    );
}

#[test]
fn a_problem_says_itself_on_hover() {
    let mut harness = one(
        "name: Nightly\nsteps:\n  - id: fetch\n    kind: fetch\n",
        CodeLanguage::Yaml,
    );
    harness.state_mut().schema = Some(schema());
    harness.run_steps(2);
    // the pointer rests on the name's value, past the hover's wait
    let at = harness.get_by_label("Script").rect().min + egui::vec2(56.0 + 12.0 + 9.0 * 8.0, 8.0 + 11.0);
    harness.input_mut().events.push(egui::Event::PointerMoved(at));
    for _ in 0..30 {
        harness.step();
    }
    harness.snapshot("code_editor_hover");
}

/// An editable editor and a button after it, for leaving the editor by the keyboard.
fn with_next(text: &str) -> Harness<'static, String> {
    let mut harness = Harness::builder().with_size([480.0, 240.0]).build_ui_state(
        |ui, text: &mut String| {
            install(ui.ctx(), &Appearance::default());
            CodeEditor::new("leaving", text).label("Script").show(ui);
            let _ = ui.button("After");
        },
        text.to_owned(),
    );
    harness.run_steps(2);
    harness
}

#[test]
fn escape_then_tab_moves_on_and_the_text_says_how() {
    use egui_kittest::kittest::NodeT;
    let mut harness = with_next("steps:");
    let script = harness.get_by_label("Script");
    assert_eq!(
        script.accesskit_node().description(),
        Some("Tab indents. Press Escape, then Tab, to move on.".to_owned())
    );
    script.click();
    harness.run_steps(2);
    harness.key_press(Key::Escape);
    harness.run_steps(1);
    assert!(harness.get_by_label("Script").is_focused(), "Escape keeps the editor");
    harness.key_press(Key::Tab);
    harness.run_steps(3);
    assert_eq!(harness.state(), "steps:", "the Tab indented nothing");
    assert!(harness.get_by_label("After").is_focused(), "the focus moved on");
}

#[test]
fn a_key_between_escape_and_tab_keeps_tab_indenting() {
    let mut harness = with_next("a");
    harness.get_by_label("Script").click();
    harness.run_steps(2);
    harness.key_press(Key::Escape);
    harness.run_steps(1);
    harness.key_press(Key::ArrowLeft);
    harness.run_steps(1);
    harness.key_press(Key::Tab);
    harness.run_steps(2);
    assert_ne!(harness.state(), "a", "the Tab indented");
}

#[test]
fn the_app_s_keys_come_back_by_name_over_the_editor_s_own() {
    let mut harness = one(".runs", CodeLanguage::Jq);
    harness.state_mut().keys = &["Alt-ArrowUp", "Mod-Shift-k", "Mod-Enter", "F5"];
    focus(&mut harness);
    harness.key_press_modifiers(Modifiers::ALT, Key::ArrowUp);
    harness.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::K);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::K);
    harness.key_press(Key::F5);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::Enter);
    harness.run_steps(2);
    assert_eq!(
        harness.state().pressed,
        ["Alt-ArrowUp", "Mod-Shift-k", "F5", "Mod-Enter"]
    );
    assert!(
        !harness.state().run,
        "a Mod-Enter the app names is the app's, not a run"
    );
    assert_eq!(harness.state().text, ".runs");
}

#[test]
fn jq_s_own_words_are_offered_unless_turned_off() {
    let mut harness = one("", CodeLanguage::Jq);
    focus(&mut harness);
    harness.get_by_label("Script").type_text("leng");
    harness.run_steps(3);
    assert!(harness.query_by_label("length").is_some(), "jq's built-in is offered");

    let mut harness = one("", CodeLanguage::Jq);
    harness.state_mut().language_words = false;
    harness.state_mut().words = vec![CodeCompletion {
        label: "lengthen".into(),
        ..Default::default()
    }];
    focus(&mut harness);
    harness.get_by_label("Script").type_text("leng");
    harness.run_steps(3);
    assert!(harness.query_by_label("lengthen").is_some(), "the app's word is");
    assert!(harness.query_by_label("length").is_none(), "jq's is not");
}

#[test]
fn a_yaml_1_1_document_is_checked_as_1_1_reads_it() {
    let mut harness = one("paused: yes\nretries: 010\n", CodeLanguage::Yaml);
    harness.state_mut().schema = Some(json!({
        "type": "object",
        "properties": {"paused": {"type": "boolean"}, "retries": {"type": "integer", "maximum": 9}}
    }));
    harness.run_steps(2);
    assert_eq!(
        harness.state().problems,
        ["Expected a boolean", "Must be at most 9"],
        "1.2 reads a string and ten"
    );
    harness.state_mut().yaml_version = YamlVersion::V1_1;
    harness.run_steps(2);
    assert!(harness.state().problems.is_empty(), "1.1 reads true and eight");
}

fn job_schema() -> Value {
    json!({"type": "object", "required": ["steps"], "properties": {"steps": {"type": "array"}}})
}

struct Named {
    text: String,
    asked: Vec<String>,
    problems: Vec<String>,
}

#[test]
fn the_schema_a_document_names_is_resolved_once_typing_pauses() {
    let mut harness = Harness::builder()
        .with_size([480.0, 200.0])
        .with_step_dt(1.0 / 60.0)
        .build_ui_state(
            |ui, named: &mut Named| {
                install(ui.ctx(), &Appearance::default());
                let asked = std::cell::RefCell::new(Vec::new());
                let shown = CodeEditor::new("named", &mut named.text)
                    .label("Job")
                    .language(CodeLanguage::Yaml)
                    .resolve_schema(|address| {
                        asked.borrow_mut().push(address.to_owned());
                        if address == "tidevann:job" {
                            SchemaLookup::Found(job_schema())
                        } else {
                            SchemaLookup::Unknown
                        }
                    })
                    .show(ui);
                named.asked.extend(asked.into_inner());
                named.problems = shown.problems.into_iter().map(|p| p.message).collect();
            },
            Named {
                text: "# yaml-language-server: $schema=tidevann:job\ncode: nightly-export\n".into(),
                asked: Vec::new(),
                problems: Vec::new(),
            },
        );
    harness.run_steps(3);
    assert_eq!(harness.state().asked, ["tidevann:job"], "at the start, once");
    assert_eq!(harness.state().problems, ["Missing the property steps"]);

    harness.state_mut().text = "# yaml-language-server: $schema=tidevann:jo\ncode: nightly-export\n".into();
    harness.run_steps(3);
    assert_eq!(
        harness.state().asked,
        ["tidevann:job"],
        "not while the address is typed"
    );
    assert_eq!(
        harness.state().problems,
        ["Missing the property steps"],
        "the last schema holds"
    );
    harness.run_steps(60);
    assert_eq!(
        harness.state().asked,
        ["tidevann:job", "tidevann:jo"],
        "once typing pauses"
    );
    assert!(
        harness.state().problems.is_empty(),
        "an address the app does not know checks nothing"
    );
}

struct Dialect {
    text: String,
    resolver: bool,
    problems: Vec<String>,
}

#[test]
fn a_schema_in_the_2020_12_dialect_is_checked_against_the_meta_schema_where_the_app_answers_none() {
    let mut harness = Harness::builder()
        .with_size([480.0, 200.0])
        .with_step_dt(1.0 / 60.0)
        .build_ui_state(
            |ui, dialect: &mut Dialect| {
                install(ui.ctx(), &Appearance::default());
                let mut editor = CodeEditor::new("dialect", &mut dialect.text)
                    .label("Schema")
                    .language(CodeLanguage::Yaml);
                if dialect.resolver {
                    editor = editor.resolve_schema(|_| SchemaLookup::Unknown);
                }
                dialect.problems = editor.show(ui).problems.into_iter().map(|p| p.message).collect();
            },
            Dialect {
                text: "$schema: https://json-schema.org/draft/2020-12/schema\ntype: object\nrequired: code\n".into(),
                resolver: false,
                problems: Vec::new(),
            },
        );
    harness.run_steps(3);
    assert_eq!(harness.state().problems.len(), 1, "{:?}", harness.state().problems);
    harness.state_mut().text =
        "$schema: https://json-schema.org/draft/2020-12/schema#\ntype: object\nrequired: [code]\n".into();
    harness.run_steps(60);
    assert!(harness.state().problems.is_empty(), "{:?}", harness.state().problems);

    harness.state_mut().resolver = true;
    harness.state_mut().text = "$schema: https://json-schema.org/draft/2020-12/schema\ntype: 3\n".into();
    harness.run_steps(60);
    assert_eq!(
        harness.state().problems.len(),
        1,
        "a resolver that knows none: {:?}",
        harness.state().problems
    );
}

struct Fetched {
    text: String,
    landed: bool,
    asked: usize,
    problems: Vec<String>,
}

#[test]
fn a_schema_still_downloading_is_asked_for_again_until_it_lands() {
    let mut harness = Harness::builder()
        .with_size([480.0, 200.0])
        .with_step_dt(1.0 / 60.0)
        .build_ui_state(
            |ui, fetched: &mut Fetched| {
                install(ui.ctx(), &Appearance::default());
                let asked = std::cell::Cell::new(0);
                let landed = fetched.landed;
                let shown = CodeEditor::new("fetched", &mut fetched.text)
                    .label("Job")
                    .language(CodeLanguage::Yaml)
                    .resolve_schema(|_| {
                        asked.set(asked.get() + 1);
                        if landed {
                            SchemaLookup::Found(job_schema())
                        } else {
                            SchemaLookup::Waiting
                        }
                    })
                    .show(ui);
                fetched.asked += asked.get();
                fetched.problems = shown.problems.into_iter().map(|p| p.message).collect();
            },
            Fetched {
                text: "# yaml-language-server: $schema=https://example.org/job.json\ncode: nightly-export\n".into(),
                landed: false,
                asked: 0,
                problems: Vec::new(),
            },
        );
    harness.run_steps(60);
    let asked = harness.state().asked;
    assert!(
        (2..=8).contains(&asked),
        "asked again a few times a second, not each frame: {asked}"
    );
    assert!(harness.state().problems.is_empty(), "nothing to check against yet");
    harness.state_mut().landed = true;
    harness.run_steps(30);
    assert_eq!(
        harness.state().problems,
        ["Missing the property steps"],
        "checked once it lands"
    );
    let settled = harness.state().asked;
    harness.run_steps(60);
    assert_eq!(harness.state().asked, settled, "and not asked again");
}

#[test]
fn tab_moves_on_from_a_line_as_from_a_field() {
    let mut harness = Harness::builder().with_size([480.0, 160.0]).build_ui_state(
        |ui, text: &mut String| {
            install(ui.ctx(), &Appearance::default());
            CodeEditor::new("query", text)
                .label("Query")
                .language(CodeLanguage::Jq)
                .variant(CodeVariant::Line)
                .show(ui);
            let _ = ui.button("Run");
        },
        ".runs".to_owned(),
    );
    harness.run_steps(2);
    harness.get_by_label("Query").click();
    harness.run_steps(2);
    harness.key_press(Key::Tab);
    harness.run_steps(2);
    assert_eq!(harness.state(), ".runs", "Tab writes nothing");
    use egui_kittest::kittest::NodeT;
    assert!(
        harness.get_by_label("Run").accesskit_node().is_focused(),
        "and moves on"
    );
}
