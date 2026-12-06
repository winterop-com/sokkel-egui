//! The track glyph: its square at each size, named as an image by its affiliation and kind or by
//! the words given, decoration without a label, and the words.

use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use sokkel_egui::{TrackAffiliation, TrackGlyph, TrackGlyphSize, TrackKind, TrackNameWords, install};

fn harness(glyphs: Vec<TrackGlyph>) -> Harness<'static> {
    let mut harness = Harness::builder().with_size([320.0, 120.0]).build_ui(move |ui| {
        install(ui.ctx(), &Default::default());
        ui.horizontal(|ui| {
            for glyph in &glyphs {
                ui.add(glyph.clone());
            }
        });
    });
    harness.run_steps(3);
    harness
}

#[test]
fn each_size_is_its_square() {
    let harness = harness(vec![
        TrackGlyph::new(TrackKind::Vessel)
            .size(TrackGlyphSize::Sm)
            .label("small"),
        TrackGlyph::new(TrackKind::Vessel).label("medium"),
        TrackGlyph::new(TrackKind::Vessel)
            .size(TrackGlyphSize::Lg)
            .label("large"),
    ]);
    for (label, side) in [("small", 14.0), ("medium", 16.0), ("large", 20.0)] {
        let rect = harness.get_by_role_and_label(Role::Image, label).rect();
        assert!((rect.width() - side).abs() < 0.5, "{label} is {side} wide");
        assert!((rect.height() - side).abs() < 0.5, "{label} is {side} tall");
    }
}

#[test]
fn named_it_says_its_affiliation_and_kind() {
    let harness = harness(vec![
        TrackGlyph::new(TrackKind::Vessel)
            .affiliation(TrackAffiliation::Hostile)
            .heading(110.0)
            .named(),
        TrackGlyph::new(TrackKind::Satellite).named(),
        TrackGlyph::new(TrackKind::Aircraft)
            .affiliation(TrackAffiliation::Friend)
            .label("Survey 1"),
    ]);
    assert!(harness.query_by_role_and_label(Role::Image, "Hostile vessel").is_some());
    assert!(harness.query_by_role_and_label(Role::Image, "Satellite").is_some());
    assert!(harness.query_by_role_and_label(Role::Image, "Survey 1").is_some());
}

#[test]
fn without_a_label_it_is_decoration() {
    let harness = harness(vec![
        TrackGlyph::new(TrackKind::Sensor).affiliation(TrackAffiliation::Friend),
        TrackGlyph::new(TrackKind::Other).label(""),
    ]);
    assert!(harness.query_all_by_role(Role::Image).next().is_none());
}

#[test]
fn the_words_are_the_apps_to_give() {
    let norsk = TrackNameWords {
        hostile: "Fiendtlig".into(),
        vessel: "Fartøy".into(),
        ..Default::default()
    };
    let harness = harness(vec![
        TrackGlyph::new(TrackKind::Vessel)
            .affiliation(TrackAffiliation::Hostile)
            .words(norsk)
            .named(),
    ]);
    assert!(
        harness
            .query_by_role_and_label(Role::Image, "Fiendtlig fartøy")
            .is_some()
    );
    let words = TrackNameWords::default();
    assert_eq!(
        TrackAffiliation::ALL.map(|a| words.affiliation(a).to_owned()),
        ["Friend", "Hostile", "Neutral", "Unknown", "Pending"]
    );
    assert_eq!(
        TrackKind::ALL.map(|k| words.kind(k).to_owned()),
        ["Vessel", "Aircraft", "Vehicle", "Sensor", "Satellite", "Other"]
    );
}
