//! The filter chip and the filter bar: their words looked up by id in the app's catalog, the
//! remove, the bar's name and the operator choice said, a number said in its unit, a search over
//! more than eight fields or values, Enter in a value's field closing the editor (and an empty one
//! taking its filter away), and the standalone chip's single choice headed by Any.

use egui::Key;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use sokkel_egui::{
    Catalog, Filter, FilterBar, FilterBarWords, FilterChip, FilterField, FilterOperator, FilterType, FilterValue,
    install, said_filter,
};

struct Bar {
    filters: Vec<Filter>,
    editing: Option<&'static str>,
    many: bool,
    catalog: Option<Catalog>,
}

fn fields(many: bool) -> Vec<FilterField<'static, ()>> {
    let none = |_: &()| FilterValue::None;
    let regions = [
        "Austria", "Bhutan", "Chile", "Fiji", "Ghana", "Kenya", "Laos", "Nepal", "Norway", "Peru",
    ];
    let mut fields = vec![
        FilterField::new("region", "Region", FilterType::Set, none).options(regions.map(|r| (r, r))),
        FilterField::new("run", "Run", FilterType::Text, none),
        FilterField::new("duration", "Duration", FilterType::Number, none).unit("s"),
    ];
    if many {
        for n in 0..7 {
            fields.push(FilterField::new(
                &format!("extra-{n}"),
                &format!("Extra {n}"),
                FilterType::Text,
                none,
            ));
        }
    }
    fields
}

fn bar(setup: Bar) -> Harness<'static, Bar> {
    let mut harness = Harness::builder().with_size([700.0, 600.0]).build_ui_state(
        |ui, bar: &mut Bar| {
            install(ui.ctx(), &Default::default());
            if let Some(catalog) = bar.catalog.take() {
                catalog.install(ui.ctx());
            }
            let fields = fields(bar.many);
            let mut shown = FilterBar::new("bar", &fields, &mut bar.filters);
            if let Some(field) = bar.editing {
                shown = shown.default_editing(field);
            }
            shown.show(ui);
        },
        setup,
    );
    harness.run_steps(3);
    harness
}

#[test]
fn its_words_come_from_the_catalog_and_the_remove_and_the_bar_are_named() {
    let harness = bar(Bar {
        filters: vec![Filter::new("region", FilterOperator::OneOf, ["Kenya"])],
        editing: None,
        many: false,
        catalog: Some(Catalog::new([
            ("filterBar.clear", "Fjern alle"),
            ("filterBar.remove", "Fjern {field}"),
        ])),
    });
    harness.get_by_label("Fjern alle");
    harness.get_by_label("Fjern Region");
    harness.get_by_label("Add filter");
    harness.get_by_label("Filters");
    harness.get_by_label("Region is Kenya");
}

#[test]
fn a_number_says_its_unit_and_a_range_says_it_once() {
    let fields = fields(false);
    let duration = &fields[2];
    let words = FilterBarWords::default();
    let least = Filter::new("duration", FilterOperator::AtLeast, ["1200"]);
    assert_eq!(
        said_filter(&least, duration, &words),
        ("at least".to_owned(), "1,200 s".to_owned())
    );
    let between = Filter::new("duration", FilterOperator::Between, ["60", "120"]);
    assert_eq!(
        said_filter(&between, duration, &words),
        (String::new(), "60 – 120 s".to_owned())
    );
}

#[test]
fn enter_in_a_value_closes_the_editor_and_an_empty_one_takes_its_filter_away() {
    let mut harness = bar(Bar {
        filters: vec![Filter::new("run", FilterOperator::Contains, Vec::<String>::new())],
        editing: Some("run"),
        many: false,
        catalog: None,
    });
    // the editor's Compare choice is named, and its value field took focus as it opened
    harness.get_by_label("Compare");
    harness.get_by_label("Value").type_text("8f3a");
    harness.run_steps(2);
    harness.key_press(Key::Enter);
    harness.run_steps(3);
    assert!(harness.query_by_label("Value").is_none(), "Enter closes the editor");
    assert_eq!(harness.state().filters[0].values, vec!["8f3a".to_owned()]);

    let mut harness = bar(Bar {
        filters: vec![Filter::new("run", FilterOperator::Contains, Vec::<String>::new())],
        editing: Some("run"),
        many: false,
        catalog: None,
    });
    harness.key_press(Key::Enter);
    harness.run_steps(3);
    assert!(
        harness.state().filters.is_empty(),
        "an editor closed empty takes its filter away"
    );
}

#[test]
fn a_set_past_eight_values_and_more_than_eight_fields_hold_a_search() {
    let mut harness = bar(Bar {
        filters: vec![Filter::new("region", FilterOperator::OneOf, ["Kenya"])],
        editing: Some("region"),
        many: false,
        catalog: None,
    });
    harness.event(egui::Event::Text("nor".into()));
    harness.run_steps(3);
    harness.get_by_label("Norway");
    assert!(harness.query_by_label("Chile").is_none());
    // Enter ticks the highlighted value
    harness.key_press(Key::Enter);
    harness.run_steps(2);
    assert_eq!(
        harness.state().filters[0].values,
        vec!["Kenya".to_owned(), "Norway".to_owned()]
    );
    harness.event(egui::Event::Text("zzz".into()));
    harness.run_steps(3);
    assert!(
        harness.query_by_label("Norway").is_none(),
        "nothing left: words.empty is said"
    );

    // three fields: a menu with no search
    let mut harness = bar(Bar {
        filters: Vec::new(),
        editing: None,
        many: false,
        catalog: None,
    });
    harness.get_by_label("Filter").click();
    harness.run_steps(3);
    assert!(harness.query_by_role(egui::accesskit::Role::TextInput).is_none());
    harness.get_by_label("Duration").click();
    harness.run_steps(3);
    assert_eq!(harness.state().filters[0].field, "duration");

    // ten fields: a search over them
    let mut harness = bar(Bar {
        filters: Vec::new(),
        editing: None,
        many: true,
        catalog: None,
    });
    harness.get_by_label("Filter").click();
    harness.run_steps(3);
    harness.event(egui::Event::Text("extra 4".into()));
    harness.run_steps(3);
    harness.get_by_label("Extra 4");
    assert!(harness.query_by_label("Region").is_none());
    assert!(harness.query_by_label("Extra 3").is_none());
}

#[test]
fn a_single_choice_is_headed_by_any_and_a_pick_closes_it() {
    let options: Vec<(String, String)> = [("failed", "Failed"), ("queued", "Queued")]
        .map(|(v, l)| (v.to_owned(), l.to_owned()))
        .to_vec();
    let mut harness = Harness::builder().with_size([400.0, 300.0]).build_ui_state(
        move |ui, chosen: &mut Vec<String>| {
            install(ui.ctx(), &Default::default());
            FilterChip::new("chip", "Status").options(&options, chosen).show(ui);
        },
        Vec::new(),
    );
    harness.run_steps(3);
    harness.get_by_label("Status").click();
    harness.run_steps(3);
    harness.get_by_label("Any");
    harness.get_by_label("Failed").click();
    harness.run_steps(3);
    assert_eq!(harness.state(), &vec!["failed".to_owned()]);
    assert!(harness.query_by_label("Any").is_none(), "a pick closes the menu");
    harness.get_by_label("Status Failed");
    harness.get_by_label("Clear Status").click();
    harness.run_steps(2);
    assert!(harness.state().is_empty());
}
