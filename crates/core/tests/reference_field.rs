//! A reference field taking a thing dropped on it, by the pointer and from the keyboard, and its
//! list searched word by word or by the app's own search, as sokkel-ui's `ReferenceField` does.

use egui::accesskit::Role;
use egui::{Key, Rect};
use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{
    AssetItem, DragData, FieldSize, FileKind, Reference, ReferenceField, ReferenceSearch, asset_drag_data,
    carry_pick_up, carry_steer, filter_references, install, reference_of,
};

fn assets() -> Vec<Reference> {
    [
        ("foghorn", "foghorn", "audio"),
        ("gulls", "gulls", "audio"),
        ("beam", "beam.lua", "script"),
        ("skiff", "Skiff", "prefab"),
        ("trawler", "Trawler", "prefab"),
        ("buoy-bob", "buoy bob.lua", "script"),
    ]
    .into_iter()
    .map(|(id, label, kind)| Reference::new(id, label).kind(kind))
    .collect()
}

struct Page {
    clip: Option<Reference>,
    options: Vec<Reference>,
    carrying: Option<DragData>,
    carry: Option<DragData>,
    search: Option<ReferenceSearch>,
    field: Rect,
    changed: bool,
}

fn harness(search: bool) -> Harness<'static, Page> {
    let page = Page {
        clip: Some(assets()[0].clone()),
        options: assets(),
        carrying: None,
        carry: None,
        search: search.then(ReferenceSearch::default),
        field: Rect::NOTHING,
        changed: false,
    };
    let mut harness = Harness::builder().with_size([480.0, 360.0]).build_ui_state(
        |ui, page: &mut Page| {
            install(ui.ctx(), &sokkel_egui::Appearance::default());
            if let Some(data) = page.carrying.take() {
                egui::DragAndDrop::set_payload(ui.ctx(), data);
            }
            if let Some(data) = page.carry.take() {
                carry_pick_up(ui.ctx(), egui::Id::unique("grip"), data);
            }
            // the source's grip steers what it carries, as an asset grid's does
            let _ = carry_steer(ui, egui::Id::unique("grip"));
            let audio = ["audio".to_owned()];
            ui.set_max_width(320.0);
            let mut field = ReferenceField::new("clip", "Clip", &mut page.clip, &page.options)
                .accept(&audio)
                .size(FieldSize::Sm);
            if let Some(search) = page.search.as_mut() {
                field = field.search(search);
            }
            let response = field.show(ui);
            page.field = response.rect;
            page.changed |= response.changed();
        },
        page,
    );
    harness.run_steps(2);
    harness
}

fn tile(id: &str, name: &str, kind: FileKind) -> DragData {
    asset_drag_data(&AssetItem::new(id, name, kind))
}

#[test]
fn a_drag_carries_its_reference_as_the_web_reads_it() {
    let gulls = reference_of(&tile("gulls", "gulls", FileKind::Audio)).unwrap();
    assert_eq!((gulls.id.as_str(), gulls.label.as_str()), ("gulls", "gulls"));
    // an asset's own kind, not the drag's
    assert_eq!(gulls.kind.as_deref(), Some("audio"));
    let plain = DragData {
        kind: "media".into(),
        label: "Rain".into(),
        value: "rain".into(),
        ..DragData::default()
    };
    assert_eq!(reference_of(&plain).unwrap().kind.as_deref(), Some("media"));
    assert!(
        reference_of(&DragData::default()).is_none(),
        "a drag with no id carries none"
    );
}

#[test]
fn the_list_holds_every_word_typed() {
    let options = assets();
    let labels = |query: &str| -> Vec<String> {
        filter_references(&options, query)
            .into_iter()
            .map(|one| one.label.clone())
            .collect()
    };
    assert_eq!(labels("  ").len(), options.len());
    assert_eq!(labels("BOB lua"), ["buoy bob.lua"]);
    assert_eq!(labels("lua buoy"), ["buoy bob.lua"]);
    assert!(labels("bob wav").is_empty());
}

#[test]
fn a_tile_of_its_kind_dropped_on_it_sets_it() {
    let mut harness = harness(false);
    let at = harness.state().field.center();
    // while it is over, the field says what dropping sets
    harness.state_mut().carrying = Some(tile("gulls", "gulls", FileKind::Audio));
    harness.hover_at(at);
    harness.run_steps(1);
    harness.get_by_label("Clip: Drop to set gulls");
    harness.snapshot("reference_field_drop_over");
    harness.drop_at(at);
    harness.run_steps(2);
    assert_eq!(harness.state().clip.as_ref().map(|r| r.id.as_str()), Some("gulls"));
    assert!(harness.state().changed);
    // a prefab is not a clip: it is not taken
    harness.state_mut().carrying = Some(tile("skiff", "Skiff", FileKind::Prefab));
    harness.hover_at(at);
    harness.run_steps(1);
    assert!(harness.query_by_label("Clip: Drop to set Skiff").is_none());
    harness.drop_at(at);
    harness.run_steps(2);
    assert_eq!(harness.state().clip.as_ref().map(|r| r.id.as_str()), Some("gulls"));
}

#[test]
fn a_tile_carried_from_the_keyboard_lands_on_it() {
    let mut harness = harness(false);
    harness.state_mut().carry = Some(tile("gulls", "gulls", FileKind::Audio));
    harness.run_steps(2);
    // the field is the one target, so the carried tile is over it
    harness.get_by_label("Clip: Drop to set gulls");
    harness.key_press(Key::Enter);
    harness.run_steps(2);
    assert_eq!(harness.state().clip.as_ref().map(|r| r.id.as_str()), Some("gulls"));
    assert!(harness.state().changed);
}

#[test]
fn the_apps_search_answers_the_list() {
    let mut harness = harness(true);
    harness.get_by_label("Pick").click();
    harness.run_steps(2);
    // asked once, for the empty query, as the list opens; it waits until answered
    let asked = harness.state_mut().search.as_mut().unwrap().question();
    assert_eq!(asked.as_deref(), Some(""));
    assert!(
        harness.state_mut().search.as_mut().unwrap().question().is_none(),
        "asked once"
    );
    harness.run_steps(1);
    harness.get_by_label("Searching");
    let answer = assets();
    harness.state_mut().search.as_mut().unwrap().found("", answer);
    harness.run_steps(2);
    // narrowed to the kinds it takes
    harness.get_by_role_and_label(Role::ListBoxOption, "gulls");
    assert!(harness.query_by_role_and_label(Role::ListBoxOption, "Skiff").is_none());
    // a failed search offers to try again, which asks again
    harness.get_by_label("Search").type_text("gu");
    harness.run_steps(2);
    let asked = harness.state_mut().search.as_mut().unwrap().question();
    assert_eq!(asked.as_deref(), Some("gu"));
    harness.state_mut().search.as_mut().unwrap().failed("gu");
    harness.run_steps(2);
    harness.get_by_label("The search did not answer.");
    harness.get_by_label("Try again").click();
    harness.run_steps(2);
    assert_eq!(
        harness.state_mut().search.as_mut().unwrap().question().as_deref(),
        Some("gu")
    );
}
