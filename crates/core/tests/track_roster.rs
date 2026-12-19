//! The track roster: its filter fields, the tracks under their affiliations' heads friend first,
//! each head with a dot and its count, the one selected said as selected, a press reporting its
//! track, the filters and the search keeping only theirs, the sort by when last heard, the arrows
//! moving past the heads and Enter picking, a pick from outside unfolding its group, a card's
//! affiliation menu, and the words.

use egui::Key;
use egui::accesskit::{Role, Toggled};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use sokkel_egui::{
    Filter, FilterOperator, FilterValue, TrackAffiliation, TrackKind, TrackRoster, TrackRosterItem, TrackRosterSort,
    TrackRosterState, TrackRosterWords, filter_rows, install, track_filter_fields,
};

const NOW: i64 = 1_795_185_000_000;

fn tracks() -> Vec<TrackRosterItem> {
    vec![
        TrackRosterItem::new("pilot-2", "Pilot 2", TrackKind::Vessel, TrackAffiliation::Friend).updated_at(NOW - 1_000),
        TrackRosterItem::new("survey-1", "Survey 1", TrackKind::Aircraft, TrackAffiliation::Friend)
            .states(["Simulated"])
            .updated_at(NOW - 3_000),
        TrackRosterItem::new("contact-14", "Contact 14", TrackKind::Vessel, TrackAffiliation::Hostile)
            .updated_at(NOW - 4_000),
        TrackRosterItem::new("contact-9", "Contact 9", TrackKind::Vessel, TrackAffiliation::Unknown)
            .updated_at(NOW - 540_000),
    ]
}

/// What the harness holds: the roster's state, the selection and what it reported.
struct Seen {
    state: TrackRosterState,
    selected: Option<String>,
    picked: Vec<String>,
    judged: Vec<(String, TrackAffiliation)>,
    menu: bool,
    words: TrackRosterWords,
}

fn seen(state: TrackRosterState, selected: Option<&str>) -> Seen {
    Seen {
        state,
        selected: selected.map(str::to_owned),
        picked: Vec::new(),
        judged: Vec::new(),
        menu: false,
        words: TrackRosterWords::default(),
    }
}

fn harness(seen: Seen) -> Harness<'static, Seen> {
    let tracks = tracks();
    let mut harness = Harness::builder().with_size([640.0, 900.0]).build_ui_state(
        move |ui, seen: &mut Seen| {
            install(ui.ctx(), &Default::default());
            let shown = TrackRoster::new("roster", &tracks, &mut seen.state)
                .selected(seen.selected.as_deref())
                .affiliation_menu(seen.menu)
                .now(NOW)
                .height(800.0)
                .words(seen.words.clone())
                .show(ui);
            if let Some(id) = shown.selected {
                seen.picked.push(id.clone());
                seen.selected = Some(id);
            }
            if let Some(change) = shown.affiliation {
                seen.judged.push(change);
            }
        },
        seen,
    );
    harness.run_steps(4);
    harness
}

/// The rows' names, top to bottom.
fn rows(harness: &Harness<'_, Seen>) -> Vec<String> {
    let mut rows: Vec<(f32, String)> = harness
        .query_all_by_role(Role::Article)
        .map(|node| (node.rect().top(), node.accesskit_node().label().unwrap_or_default()))
        .collect();
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    rows.into_iter().map(|(_, name)| name).collect()
}

#[test]
fn it_filters_on_the_affiliation_the_kinds_there_are_and_the_states() {
    let tracks = tracks();
    let fields = track_filter_fields(&tracks, &TrackRosterWords::default());
    let ids: Vec<&str> = fields.iter().map(|field| field.id.as_str()).collect();
    assert_eq!(ids, ["affiliation", "kind", "state"]);
    let kinds: Vec<&str> = fields[1].options.iter().map(|(value, _)| value.as_str()).collect();
    assert_eq!(kinds, ["vessel", "aircraft"]);
    assert_eq!(fields[0].options.len(), 5);
    assert!(fields[0].option_mark.is_some() && fields[1].option_mark.is_some());
    let hostile = Filter::new("affiliation", FilterOperator::OneOf, ["hostile"]);
    let kept: Vec<&str> = filter_rows(&tracks, &[hostile], &fields)
        .iter()
        .map(|track| track.id.as_str())
        .collect();
    assert_eq!(kept, ["contact-14"]);
    let simulated = Filter::new("state", FilterOperator::OneOf, ["Simulated"]);
    let kept: Vec<&str> = filter_rows(&tracks, &[simulated], &fields)
        .iter()
        .map(|track| track.id.as_str())
        .collect();
    assert_eq!(kept, ["survey-1"]);
    assert_eq!(
        (fields[2].value)(&tracks[1]),
        FilterValue::Set(vec!["Simulated".into()])
    );
    // no states, no field of them
    let plain: Vec<TrackRosterItem> = tracks.into_iter().filter(|track| track.states.is_empty()).collect();
    assert_eq!(track_filter_fields(&plain, &TrackRosterWords::default()).len(), 2);
}

#[test]
fn the_tracks_stand_under_their_affiliations_friend_first_sorted_by_name() {
    let harness = harness(seen(TrackRosterState::default(), None));
    assert_eq!(rows(&harness), ["Pilot 2", "Survey 1", "Contact 14", "Contact 9"]);
    let heads: Vec<String> = harness
        .get_all_by_role(Role::Button)
        .filter_map(|node| node.accesskit_node().label())
        .filter(|label| label.starts_with("Hide group"))
        .collect();
    assert_eq!(
        heads,
        ["Hide group: Friend", "Hide group: Hostile", "Hide group: Unknown"]
    );
    // the bar: the search, the count and the sort naming the name
    harness.get_by_role_and_label(Role::TextInput, "Search");
    harness.get_by_label("4 rows");
    harness.get_by_role_and_label(Role::Button, "Name");
    // no column heads, and no Columns menu: the hidden columns are only the sort's
    assert!(harness.query_by_label("Columns").is_none());
}

#[test]
fn the_track_selected_is_said_as_selected() {
    let harness = harness(seen(TrackRosterState::default(), Some("contact-14")));
    let row = harness.get_by_role_and_label(Role::Button, "Contact 14");
    assert_eq!(row.accesskit_node().toggled(), Some(Toggled::True));
    let other = harness.get_by_role_and_label(Role::Button, "Pilot 2");
    assert_eq!(other.accesskit_node().toggled(), Some(Toggled::False));
}

#[test]
fn a_press_reports_its_track() {
    let mut harness = harness(seen(TrackRosterState::default(), None));
    harness.get_by_role_and_label(Role::Button, "Survey 1").click();
    harness.run_steps(2);
    assert_eq!(harness.state().picked, ["survey-1"]);
    assert_eq!(
        harness
            .get_by_role_and_label(Role::Button, "Survey 1")
            .accesskit_node()
            .toggled(),
        Some(Toggled::True)
    );
}

#[test]
fn the_filters_and_the_search_keep_only_theirs() {
    let state = TrackRosterState::default().filtered([Filter::new(
        "affiliation",
        FilterOperator::OneOf,
        ["unknown", "hostile"],
    )]);
    let harness = harness(seen(state, None));
    assert_eq!(rows(&harness), ["Contact 14", "Contact 9"]);
    harness.get_by_label("2 rows");

    // the count is the filtered tracks', before the search, as the web's
    let mut state = TrackRosterState::default().filtered([Filter::new(
        "affiliation",
        FilterOperator::OneOf,
        ["unknown", "hostile"],
    )]);
    state.search = "9".into();
    let harness = self::harness(seen(state, None));
    assert_eq!(rows(&harness), ["Contact 9"]);
    harness.get_by_label("2 rows");

    let mut state = TrackRosterState::default();
    state.search = "CONTACT 9".into();
    let harness = self::harness(seen(state, None));
    assert_eq!(rows(&harness), ["Contact 9"]);

    // the search reads the id too
    let mut state = TrackRosterState::default();
    state.search = "survey-".into();
    let harness = self::harness(seen(state, None));
    assert_eq!(rows(&harness), ["Survey 1"]);

    let mut state = TrackRosterState::default();
    state.search = "nothing here".into();
    let harness = self::harness(seen(state, None));
    assert!(rows(&harness).is_empty());
    harness.get_by_label("No tracks.");
}

#[test]
fn last_heard_sorts_the_freshest_first_in_each_group() {
    let state = TrackRosterState::sorted(TrackRosterSort::Updated, true);
    assert_eq!(state.sort(), Some((TrackRosterSort::Updated, true)));
    let harness = harness(seen(state, None));
    assert_eq!(rows(&harness), ["Pilot 2", "Survey 1", "Contact 14", "Contact 9"]);
    harness.get_by_role_and_label(Role::Button, "Last heard");

    let mut state = TrackRosterState::default();
    state.set_sort(Some((TrackRosterSort::Name, false)));
    let harness = self::harness(seen(state, None));
    assert_eq!(rows(&harness), ["Survey 1", "Pilot 2", "Contact 14", "Contact 9"]);
}

#[test]
fn the_arrows_move_past_the_heads_and_enter_picks() {
    let mut state = TrackRosterState::default();
    state.fold(TrackAffiliation::Hostile, true);
    let mut harness = harness(seen(state, None));
    assert_eq!(rows(&harness), ["Pilot 2", "Survey 1", "Contact 9"]);
    harness.get_by_role_and_label(Role::Button, "Survey 1").click();
    harness.run_steps(2);
    assert_eq!(harness.state().picked, ["survey-1"]);
    // down past the unknown's head and the folded hostile group, onto Contact 9
    harness.key_press(Key::ArrowDown);
    harness.run_steps(2);
    harness.key_press(Key::Enter);
    harness.run_steps(2);
    assert_eq!(harness.state().picked, ["survey-1", "contact-9"]);
    harness.key_press(Key::ArrowUp);
    harness.run_steps(2);
    harness.key_press(Key::ArrowUp);
    harness.run_steps(2);
    harness.key_press(Key::Enter);
    harness.run_steps(2);
    assert_eq!(harness.state().picked, ["survey-1", "contact-9", "pilot-2"]);
}

#[test]
fn a_pick_from_outside_unfolds_its_group() {
    let mut state = TrackRosterState::default();
    state.fold(TrackAffiliation::Hostile, true);
    let mut harness = harness(seen(state, None));
    assert!(harness.state().state.folded(TrackAffiliation::Hostile));
    assert!(!rows(&harness).contains(&"Contact 14".to_owned()));
    harness.state_mut().selected = Some("contact-14".into());
    harness.run_steps(3);
    assert!(!harness.state().state.folded(TrackAffiliation::Hostile));
    assert!(rows(&harness).contains(&"Contact 14".to_owned()));
    // the pick was the app's, not the roster's: nothing reported back
    assert!(harness.state().picked.is_empty());
}

#[test]
fn a_cards_affiliation_menu_reports_its_track() {
    let mut start = seen(TrackRosterState::default(), None);
    start.menu = true;
    let mut harness = harness(start);
    harness.get_by_label("Affiliation: Unknown. Change").click();
    harness.run_steps(3);
    harness.get_by_label("Hostile").click();
    harness.run_steps(3);
    assert_eq!(
        harness.state().judged,
        [("contact-9".to_owned(), TrackAffiliation::Hostile)]
    );
}

#[test]
fn its_words_are_its_own() {
    let mut start = seen(TrackRosterState::default(), None);
    start.words = TrackRosterWords {
        search: "Find".into(),
        name: "Called".into(),
        empty: "Nothing tracked.".into(),
        ..TrackRosterWords::default()
    };
    start.words.card.names.friend = "Own".into();
    let harness = harness(start);
    harness.get_by_role_and_label(Role::TextInput, "Find");
    harness.get_by_role_and_label(Role::Button, "Called");
    harness.get_by_label("Hide group: Own");
}

#[test]
fn a_row_reached_by_the_keyboard_takes_the_arrows_and_the_focus_follows() {
    let mut harness = harness(seen(TrackRosterState::default(), None));
    harness.get_by_role_and_label(Role::Button, "Pilot 2").focus();
    harness.run_steps(2);
    harness.key_press(Key::ArrowDown);
    harness.run_steps(3);
    assert!(harness.get_by_role_and_label(Role::Button, "Survey 1").is_focused());
    harness.key_press(Key::ArrowDown);
    harness.run_steps(3);
    assert!(harness.get_by_role_and_label(Role::Button, "Contact 14").is_focused());
    harness.key_press(Key::Enter);
    harness.run_steps(2);
    assert_eq!(harness.state().picked.last().map(String::as_str), Some("contact-14"));
}
