//! Every story in tidevann light, the foundations, the scene and the sections in tidevann dark, and the sample in
//! steel.

use egui_kittest::wgpu::{WgpuTestRenderer, create_render_state, default_wgpu_setup};
use egui_kittest::{Harness, SnapshotResults};
use sokkel_egui::{Appearance, Scheme};
use storybook::{Storybook, stories::STORIES};

/// A story's canvas alone, so a story added to the sidebar changes no other picture.
fn render(theme: &str, scheme: Scheme, path: &str) -> Harness<'static, Storybook> {
    render_with(theme, scheme, path, [1040.0, 900.0], |ui, book| book.show_story(ui))
}

fn render_with(
    theme: &str,
    scheme: Scheme,
    path: &str,
    size: [f32; 2],
    show: fn(&mut eframe::egui::Ui, &mut Storybook),
) -> Harness<'static, Storybook> {
    let appearance = Appearance {
        theme: theme.into(),
        scheme,
        ..Default::default()
    };
    let mut book = Storybook::with(appearance);
    assert!(book.select(path), "no story {path}");
    // the scene's pipelines on the harness's own GPU, as the app makes them on eframe's
    let render_state = create_render_state(default_wgpu_setup(), egui_wgpu::RendererOptions::PREDICTABLE);
    sokkel_egui_scene::install(&render_state);
    let mut harness = Harness::builder()
        .with_size(size)
        .renderer(WgpuTestRenderer::from_render_state(render_state))
        .build_ui_state(
            move |ui, book: &mut Storybook| {
                // the same pictures whatever the machine's reduced-motion setting
                sokkel_egui::set_system_reduced_motion(ui.ctx(), Some(false));
                show(ui, book)
            },
            book,
        );
    // the first frame installs the fonts and the theme, the next ones lay out with them
    harness.run_steps(3);
    harness
}

fn slug(path: &str) -> String {
    path.to_lowercase().replace(['/', ' '], "_")
}

/// `STORY=<part of a path>` draws only the stories whose path holds it, to record one story alone.
fn chosen(path: &str) -> bool {
    std::env::var("STORY").map_or(true, |only| path.contains(only.as_str()))
}

#[test]
fn every_story() {
    let mut results = SnapshotResults::new();
    let only = std::env::var("STORY").is_ok();
    for story in STORIES.iter().filter(|story| chosen(story.path)) {
        let mut harness = render("tidevann", Scheme::Light, story.path);
        results.add(harness.try_snapshot(slug(story.path)));
    }
    for story in STORIES.iter().filter(|story| {
        (story.path.starts_with("Foundations/")
            || story.path.starts_with("Patterns/Scene")
            || story.path.starts_with("Patterns/Sections/"))
            && chosen(story.path)
    }) {
        let mut harness = render("tidevann", Scheme::Dark, story.path);
        results.add(harness.try_snapshot(format!("{}_dark", slug(story.path))));
    }
    if only {
        return;
    }
    let mut harness = render("steel", Scheme::Light, "Themes/Sample");
    results.add(harness.try_snapshot("themes_sample_steel"));
    // the storybook's own frame once: its sidebar changes with every story added
    let mut harness = render_with(
        "tidevann",
        Scheme::Light,
        "Foundations/Colors",
        [1280.0, 900.0],
        |ui, book| book.show(ui),
    );
    results.add(harness.try_snapshot("storybook_frame"));
}

#[test]
fn every_theme_draws_every_color() {
    for theme in sokkel_egui::themes() {
        for scheme in [Scheme::Light, Scheme::Dark] {
            render(&theme.name, scheme, "Foundations/Colors");
        }
    }
}

/// The emoji picker's story scrolled into the smileys: their heading stays at the grid's top over
/// the cells scrolling under it.
#[test]
fn the_emoji_pickers_headings_stick() {
    if !chosen("Patterns/Emoji picker") {
        return;
    }
    use egui_kittest::kittest::Queryable;
    let mut harness = render("tidevann", Scheme::Light, "Patterns/Emoji picker");
    let over = harness
        .get_all_by_label("grinning face")
        .next()
        .expect("a grid")
        .rect()
        .center();
    harness.hover_at(over);
    harness.event(eframe::egui::Event::MouseWheel {
        unit: eframe::egui::MouseWheelUnit::Point,
        delta: eframe::egui::vec2(0.0, -400.0),
        phase: eframe::egui::TouchPhase::Move,
        source: eframe::egui::MouseWheelSource::Unknown,
        modifiers: eframe::egui::Modifiers::NONE,
    });
    harness.run();
    harness.snapshot("patterns_emoji_picker_scrolled");
}

/// The agenda's stories scrolled: Wednesday's head stays at the top over its events scrolling
/// under it, and further down the empty days say so under their heads.
#[test]
fn the_agendas_heads_stick() {
    use egui_kittest::kittest::Queryable;
    let mut results = SnapshotResults::new();
    for (path, delta) in [
        ("Patterns/Calendar/Agenda", 330.0),
        ("Patterns/Calendar/Agenda empty days", 900.0),
    ] {
        if !chosen(path) {
            continue;
        }
        for scheme in [Scheme::Light, Scheme::Dark] {
            let mut harness = render("tidevann", scheme, path);
            let over = harness.get_by_label("09:15 09:30 Standup").rect().center();
            harness.hover_at(over);
            harness.event(eframe::egui::Event::MouseWheel {
                unit: eframe::egui::MouseWheelUnit::Point,
                delta: eframe::egui::vec2(0.0, -delta),
                phase: eframe::egui::TouchPhase::Move,
                source: eframe::egui::MouseWheelSource::Unknown,
                modifiers: eframe::egui::Modifiers::NONE,
            });
            harness.run();
            let dark = if scheme == Scheme::Dark { "_dark" } else { "" };
            results.add(harness.try_snapshot(format!("{}_scrolled{dark}", slug(path))));
        }
    }
}

/// The wall's parts, the track cards, the repeat field, the series scope dialog, the agenda, the letters and the board checklist in tidevann dark too, with motion off: the live and critical dots held still
/// at their full color, as principle 21 draws a pulse where it cannot move.
#[test]
fn the_wall_parts_in_dark_held_still() {
    let mut results = SnapshotResults::new();
    for path in [
        "Patterns/Freshness",
        "Patterns/Alert ticker",
        "Patterns/Track card",
        "Patterns/Track card/Glyphs",
        "Patterns/Track card/Several",
        "Patterns/Track card/Change affiliation",
        "Patterns/Track roster",
        "Patterns/Track roster/Selected",
        "Patterns/Track roster/Filtered",
        "Patterns/Repeat field",
        "Patterns/Repeat field/Weekly",
        "Patterns/Repeat field/Until",
        "Patterns/Repeat field/Custom",
        "Patterns/Series scope dialog",
        "Patterns/Series scope dialog/Delete",
        "Patterns/Series scope dialog/Two scopes",
        "Patterns/Calendar/Day agenda",
        "Patterns/Calendar/Agenda",
        "Patterns/Calendar/Agenda empty days",
        "Patterns/Letter",
        "Patterns/Letter/Open",
        "Patterns/Letter/Thread",
        "Patterns/Board item panel/Checklist",
        "Patterns/Board item panel/Read only",
    ] {
        if !chosen(path) {
            continue;
        }
        let appearance = Appearance {
            theme: "tidevann".into(),
            scheme: Scheme::Dark,
            motion: sokkel_egui::Motion::Off,
            ..Default::default()
        };
        let mut book = Storybook::with(appearance);
        assert!(book.select(path), "no story {path}");
        let mut harness = Harness::builder()
            .with_size([1040.0, 900.0])
            .build_ui_state(|ui, book: &mut Storybook| book.show_story(ui), book);
        harness.run_steps(3);
        results.add(harness.try_snapshot(format!("{}_dark", slug(path))));
    }
}

/// The status wall (with fill and columns), the departure board, the task cards and the board item panel whole, taller than a story's canvas, in
/// tidevann light, and all with the service notice in dark, with motion off: the down tile's dot and glow held
/// still at their full color, as principle 21 draws a pulse where it cannot move.
#[test]
fn the_wall_and_the_notices_whole_in_light_and_dark() {
    let mut results = SnapshotResults::new();
    for path in [
        "Patterns/Status wall",
        "Patterns/Status wall/Fill and columns",
        "Patterns/Service notice",
        "Patterns/Departure board",
        "Patterns/Task card",
        "Patterns/Board item panel",
    ] {
        if !chosen(path) {
            continue;
        }
        for scheme in [Scheme::Light, Scheme::Dark] {
            // the notices fit the story's canvas, which every_story draws in light
            if scheme == Scheme::Light && path == "Patterns/Service notice" {
                continue;
            }
            let appearance = Appearance {
                theme: "tidevann".into(),
                scheme,
                motion: sokkel_egui::Motion::Off,
                ..Default::default()
            };
            let mut book = Storybook::with(appearance);
            assert!(book.select(path), "no story {path}");
            let mut harness = Harness::builder()
                .with_size([
                    1040.0,
                    match path {
                        "Patterns/Departure board" => 1380.0,
                        "Patterns/Task card" => 1260.0,
                        "Patterns/Board item panel" => 1000.0,
                        "Patterns/Status wall/Fill and columns" => 1900.0,
                        _ => 1320.0,
                    },
                ])
                .build_ui_state(|ui, book: &mut Storybook| book.show_story(ui), book);
            harness.run_steps(3);
            let name = if scheme == Scheme::Dark {
                format!("{}_whole_dark", slug(path))
            } else {
                format!("{}_whole", slug(path))
            };
            results.add(harness.try_snapshot(name));
        }
    }
}

/// The kiosk with the room scale on a screen 1920 by 1080: the whole window zoomed a quarter, as
/// the web's root type is 20 there. The story is chosen after the harness's first frames, which
/// send its window in unzoomed points as no backend does once zoomed.
#[test]
fn the_kiosk_scaled_to_a_room_1920_by_1080() {
    let path = "Patterns/Kiosk/Room";
    if !chosen(path) {
        return;
    }
    let mut harness = render_with(
        "tidevann",
        Scheme::Light,
        "Foundations/Colors",
        [1920.0, 1080.0],
        |ui, book| book.show_story(ui),
    );
    assert!(harness.state_mut().select(path), "no story {path}");
    harness.run_steps(4);
    assert_eq!(harness.ctx.zoom_factor(), 1.25);
    harness.snapshot("patterns_kiosk_room_1920");
}

/// The pending track's card under the keyboard: Tab rings it with the focus outline, the next Tab
/// reaches its affiliation chip and ArrowDown opens the menu of the five, each with its dot; in
/// tidevann light and dark.
#[test]
fn the_track_cards_focus_and_its_affiliation_menu() {
    let path = "Patterns/Track card/Change affiliation";
    if !chosen(path) {
        return;
    }
    let mut results = SnapshotResults::new();
    for (scheme, suffix) in [(Scheme::Light, ""), (Scheme::Dark, "_dark")] {
        let mut harness = render("tidevann", scheme, path);
        harness.key_press(eframe::egui::Key::Tab);
        harness.run_steps(2);
        results.add(harness.try_snapshot(format!("{}_focus{suffix}", slug(path))));
        harness.key_press(eframe::egui::Key::Tab);
        harness.run_steps(1);
        harness.key_press(eframe::egui::Key::ArrowDown);
        harness.run_steps(3);
        results.add(harness.try_snapshot(format!("{}_menu{suffix}", slug(path))));
    }
}

/// The track roster's bar opened: the filter on the kind with each kind's glyph before its name,
/// then the affiliation's with each one's dot; and the sort menu with the columns only it reads;
/// in tidevann light and dark.
#[test]
fn the_track_rosters_filters_and_sort_menu() {
    let path = "Patterns/Track roster";
    if !chosen(path) {
        return;
    }
    use egui_kittest::kittest::Queryable;
    let mut results = SnapshotResults::new();
    for (scheme, suffix) in [(Scheme::Light, ""), (Scheme::Dark, "_dark")] {
        let mut harness = render("tidevann", scheme, path);
        harness.get_by_label("Filter").click();
        harness.run_steps(2);
        harness.get_by_label("Kind").click();
        harness.run_steps(3);
        results.add(harness.try_snapshot(format!("{}_kind_filter{suffix}", slug(path))));
        harness.key_press(eframe::egui::Key::Escape);
        harness.run_steps(2);
        harness.get_by_label("Name").click();
        harness.run_steps(3);
        results.add(harness.try_snapshot(format!("{}_sort{suffix}", slug(path))));
    }
}

/// The playback timeline in tidevann dark, and under the keyboard in light and dark: Tab reaches
/// the playhead and rings it with the focus outline, Shift with ArrowLeft moves it back a tick.
#[test]
fn the_playback_timeline_in_dark_and_under_the_keyboard() {
    use egui_kittest::kittest::{NodeT, Queryable};
    let mut results = SnapshotResults::new();
    for path in [
        "Patterns/Playback timeline",
        "Patterns/Playback timeline/Playing back",
        "Patterns/Playback timeline/Days",
    ] {
        if !chosen(path) {
            continue;
        }
        let mut harness = render("tidevann", Scheme::Dark, path);
        results.add(harness.try_snapshot(format!("{}_dark", slug(path))));
    }
    let path = "Patterns/Playback timeline/Playing back";
    if !chosen(path) {
        return;
    }
    for (scheme, suffix) in [(Scheme::Light, ""), (Scheme::Dark, "_dark")] {
        let mut harness = render("tidevann", scheme, path);
        for _ in 0..8 {
            harness.key_press(eframe::egui::Key::Tab);
            harness.run_steps(1);
            if harness.get_by_label("Harbor watch").accesskit_node().is_focused() {
                break;
            }
        }
        harness.key_press_modifiers(eframe::egui::Modifiers::SHIFT, eframe::egui::Key::ArrowLeft);
        harness.run_steps(3);
        results.add(harness.try_snapshot(format!("{}_keys{suffix}", slug(path))));
    }
}

/// The map's follow banner, go-to field, note, area and layer toggles in tidevann dark too.
#[test]
fn the_map_follow_and_go_to_in_dark() {
    let mut results = SnapshotResults::new();
    for path in [
        "Maps/Tracks/Follow",
        "Maps/Tracks/Go to",
        "Maps/Controls/Note",
        "Maps/Controls/Area",
        "Maps/Controls/Layer toggles",
    ] {
        if !chosen(path) {
            continue;
        }
        let mut harness = render("tidevann", Scheme::Dark, path);
        results.add(harness.try_snapshot(format!("{}_dark", slug(path))));
    }
}

/// The coverage and link layers in tidevann dark too, with motion off: the radar's beam held three
/// tenths of the way round, the links' light where it stands 1.2 seconds in.
#[test]
fn the_coverage_and_link_layers_in_dark_held_still() {
    let mut results = SnapshotResults::new();
    for path in [
        "Maps/Tracks/Coverage",
        "Maps/Tracks/Range rings",
        "Maps/Tracks/Links",
        "Maps/Effects/Radar sweep",
        "Maps/Effects/Flowing links",
    ] {
        if !chosen(path) {
            continue;
        }
        let appearance = Appearance {
            theme: "tidevann".into(),
            scheme: Scheme::Dark,
            motion: sokkel_egui::Motion::Off,
            ..Default::default()
        };
        let mut book = Storybook::with(appearance);
        assert!(book.select(path), "no story {path}");
        let mut harness = Harness::builder()
            .with_size([1040.0, 900.0])
            .build_ui_state(|ui, book: &mut Storybook| book.show_story(ui), book);
        harness.run_steps(3);
        results.add(harness.try_snapshot(format!("{}_dark", slug(path))));
    }
}

/// The track and zone layers in tidevann dark too, with motion off: the selected track's halo at
/// its smallest, no pulse.
#[test]
fn the_track_and_zone_layers_in_dark_held_still() {
    let mut results = SnapshotResults::new();
    for path in [
        "Maps/Tracks/Tracks",
        "Maps/Tracks/Trails",
        "Maps/Tracks/Selected",
        "Maps/Tracks/Dense",
        "Maps/Tracks/Zones",
        "Maps/Effects/Glowing zones",
    ] {
        if !chosen(path) {
            continue;
        }
        let appearance = Appearance {
            theme: "tidevann".into(),
            scheme: Scheme::Dark,
            motion: sokkel_egui::Motion::Off,
            ..Default::default()
        };
        let mut book = Storybook::with(appearance);
        assert!(book.select(path), "no story {path}");
        let mut harness = Harness::builder()
            .with_size([1040.0, 900.0])
            .build_ui_state(|ui, book: &mut Storybook| book.show_story(ui), book);
        harness.run_steps(3);
        results.add(harness.try_snapshot(format!("{}_dark", slug(path))));
    }
}

/// The filter chip's and the filter bar's stories in tidevann dark, and under the keyboard in
/// light and dark: Tab rings the first chip's face, a second Tab its remove button inside the chip.
#[test]
fn the_filter_chips_and_bar_in_dark_and_under_the_keyboard() {
    let mut results = SnapshotResults::new();
    for story in STORIES
        .iter()
        .filter(|story| story.path.starts_with("Patterns/Filter ") && chosen(story.path))
    {
        let mut harness = render("tidevann", Scheme::Dark, story.path);
        results.add(harness.try_snapshot(format!("{}_dark", slug(story.path))));
    }
    let path = "Patterns/Filter bar/Set";
    if !chosen(path) {
        return;
    }
    for (scheme, suffix) in [(Scheme::Light, ""), (Scheme::Dark, "_dark")] {
        let mut harness = render("tidevann", scheme, path);
        harness.key_press(eframe::egui::Key::Tab);
        harness.run_steps(2);
        results.add(harness.try_snapshot(format!("{}_focus{suffix}", slug(path))));
        harness.key_press(eframe::egui::Key::Tab);
        harness.run_steps(2);
        results.add(harness.try_snapshot(format!("{}_remove_focus{suffix}", slug(path))));
    }
}

/// The filter chip's focus paints: Tab rings an unset chip and a set one outside their edge, the
/// pointer over the focused face washes it (`focus+hover`), ArrowDown opens its menu with the ring
/// kept (`focus+open`), and a second Tab rings the remove button inside itself.
#[test]
fn the_filter_chips_focus_paints() {
    use egui_kittest::kittest::Queryable;
    let mut results = SnapshotResults::new();
    let unset = "Patterns/Filter chip";
    if chosen(unset) {
        let mut harness = render("tidevann", Scheme::Light, unset);
        harness.key_press(eframe::egui::Key::Tab);
        harness.run_steps(2);
        results.add(harness.try_snapshot(format!("{}_focus", slug(unset))));
    }
    let path = "Patterns/Filter chip/Set";
    if !chosen(path) {
        return;
    }
    for (scheme, suffix) in [(Scheme::Light, ""), (Scheme::Dark, "_dark")] {
        let mut harness = render("tidevann", scheme, path);
        harness.key_press(eframe::egui::Key::Tab);
        harness.run_steps(2);
        results.add(harness.try_snapshot(format!("{}_focus{suffix}", slug(path))));
        harness.get_by_label("Status Failed").hover();
        harness.run_steps(2);
        results.add(harness.try_snapshot(format!("{}_focus_hover{suffix}", slug(path))));
        harness.key_press(eframe::egui::Key::ArrowDown);
        harness.run_steps(2);
        results.add(harness.try_snapshot(format!("{}_focus_open{suffix}", slug(path))));
        let mut harness = render("tidevann", scheme, path);
        harness.key_press(eframe::egui::Key::Tab);
        harness.key_press(eframe::egui::Key::Tab);
        harness.run_steps(2);
        results.add(harness.try_snapshot(format!("{}_remove_focus{suffix}", slug(path))));
    }
}

/// The inspector's rows on a phone, 390 wide: a small row's name a finger tall by its control's
/// first line, and the vector's axes wrapped behind tags 28 wide.
#[test]
fn the_inspector_rows_on_a_phone() {
    let mut results = SnapshotResults::new();
    for path in ["Primitives/Inputs/Property row", "Primitives/Inputs/Vector field"] {
        if !chosen(path) {
            continue;
        }
        let mut harness = render_with("tidevann", Scheme::Light, path, [390.0, 1100.0], |ui, book| {
            book.show_story(ui)
        });
        harness.run_steps(3);
        results.add(harness.try_snapshot(format!("{}_phone", slug(path))));
    }
}

/// A number past its bound: kept, said in the issue mark, whose popover offers to put the bound
/// in; and the bound put in by it.
#[test]
fn the_number_fields_bound_put_in_by_its_issue() {
    use egui_kittest::kittest::Queryable;
    let path = "Primitives/Inputs/Number field sizes";
    if !chosen(path) {
        return;
    }
    let mut results = SnapshotResults::new();
    let mut harness = render("tidevann", Scheme::Light, path);
    let input = || eframe::egui::accesskit::Role::TextInput;
    harness.get_by_role_and_label(input(), "Beam reach").click();
    harness.run_steps(2);
    harness.key_press_modifiers(eframe::egui::Modifiers::COMMAND, eframe::egui::Key::A);
    harness.get_by_role_and_label(input(), "Beam reach").type_text("640");
    harness.run_steps(2);
    harness.key_press(eframe::egui::Key::Tab);
    harness.run_steps(2);
    harness.get_by_label("Error: Enter 500 or less").click();
    harness.run_steps(3);
    results.add(harness.try_snapshot(format!("{}_past_its_bound", slug(path))));
    harness.get_by_label("Use 500").click();
    harness.run_steps(3);
    results.add(harness.try_snapshot(format!("{}_bound_put_in", slug(path))));
}

/// A bare number field past its bound tells the app, which says it in its own words under the row
/// and edges the input with them.
#[test]
fn the_number_field_tells_the_app_its_issue() {
    use egui_kittest::kittest::Queryable;
    let path = "Primitives/Inputs/Number field own issue";
    if !chosen(path) {
        return;
    }
    let mut results = SnapshotResults::new();
    let mut harness = render("tidevann", Scheme::Light, path);
    let input = || eframe::egui::accesskit::Role::TextInput;
    harness.get_by_role_and_label(input(), "Throw").click();
    harness.run_steps(2);
    harness.key_press_modifiers(eframe::egui::Modifiers::COMMAND, eframe::egui::Key::A);
    harness.get_by_role_and_label(input(), "Throw").type_text("640");
    harness.run_steps(2);
    harness.key_press(eframe::egui::Key::Tab);
    harness.run_steps(3);
    harness.get_by_label("The beam throws 500 m at most; a longer throw needs a second light.");
    results.add(harness.try_snapshot(format!("{}_past_its_bound", slug(path))));
}

/// A dock's tab carried from the keyboard: picked up with Space, the empty panes' drop edges
/// standing and the insert line at its own place; then carried onto the right pane's edge, which
/// takes hover with a ring.
#[test]
fn the_dock_carries_a_tab_from_the_keyboard() {
    let path = "Patterns/Dock layout/Closed";
    if !chosen(path) {
        return;
    }
    use egui_kittest::kittest::Queryable;
    let mut results = SnapshotResults::new();
    let mut harness = render("tidevann", Scheme::Light, path);
    harness.get_by_label("Tweaks").focus();
    harness.run_steps(2);
    harness.key_press(eframe::egui::Key::Space);
    harness.run_steps(2);
    harness.key_press(eframe::egui::Key::Space);
    harness.run_steps(3);
    results.add(harness.try_snapshot(format!("{}_carried", slug(path))));
    for _ in 0..3 {
        harness.key_press(eframe::egui::Key::ArrowRight);
        harness.run_steps(2);
    }
    results.add(harness.try_snapshot(format!("{}_over_an_edge", slug(path))));
}

/// A dock's tab dragged by the pointer: over the documents nothing lights, as they are no place a
/// tab lands, and over another tab the insert line stands at its start.
#[test]
fn the_dock_shows_where_a_dragged_tab_lands() {
    let path = "Patterns/Dock layout";
    if !chosen(path) {
        return;
    }
    use egui_kittest::kittest::Queryable;
    let mut results = SnapshotResults::new();
    let mut harness = render("tidevann", Scheme::Light, path);
    let from = harness.get_by_label("Console").rect().center();
    let documents = eframe::egui::pos2(520.0, 240.0);
    let tab = harness.get_by_label("Tweaks").rect().center();
    harness.drag_at(from);
    harness.run_steps(1);
    for step in 1..=12 {
        harness.hover_at(from + (documents - from) * (step as f32 / 12.0));
        harness.run_steps(1);
    }
    results.add(harness.try_snapshot(format!("{}_over_the_documents", slug(path))));
    for step in 1..=12 {
        harness.hover_at(documents + (tab - documents) * (step as f32 / 12.0));
        harness.run_steps(1);
    }
    results.add(harness.try_snapshot(format!("{}_over_a_tab", slug(path))));
    harness.drop_at(tab);
    harness.run_steps(3);
}

/// Segmented on a phone: each option a finger tall, md a grid two wide with an odd last option
/// across both, and an icon-only option a finger wide.
#[test]
fn segmented_on_a_phone() {
    let mut results = SnapshotResults::new();
    for path in ["Patterns/Segmented", "Patterns/Segmented options"] {
        if !chosen(path) {
            continue;
        }
        let mut harness = render_with("tidevann", Scheme::Light, path, [390.0, 1300.0], |ui, book| {
            book.show_story(ui)
        });
        results.add(harness.try_snapshot(format!("{}_phone", slug(path))));
    }
}

/// A banner, a problem and a failed read are said as alerts, a warning and loading politely; the
/// banner's dismiss takes it away, and a part's failed read is headed at its level.
#[test]
fn feedback_is_announced() {
    use eframe::egui::accesskit::{Live, Role};
    use egui_kittest::kittest::{NodeT, Queryable};
    let path = "Patterns/Banner";
    if !chosen(path) {
        return;
    }
    let mut harness = render("tidevann", Scheme::Light, path);
    let alert = harness.get_by_role_and_label(Role::Alert, "No answer from https://api.example.org.");
    assert_eq!(alert.accesskit_node().live(), Live::Assertive);
    let status = harness.get_by_role_and_label(
        Role::Status,
        "This instance is read-only while it is being upgraded to 1.5.0.",
    );
    assert_eq!(status.accesskit_node().live(), Live::Polite);
    harness.get_by_label("Dismiss").click();
    harness.run_steps(3);
    assert!(
        harness
            .query_by_label("No answer from https://api.example.org.")
            .is_none()
    );

    let harness = render("tidevann", Scheme::Light, "Patterns/Problem");
    harness.get_by_role_and_label(
        Role::Alert,
        "37 rows have an amount that is not a number The first is row 112, where amount is n/a. Amounts are written like 12.50.",
    );
    harness.get_by_role_and_label(
        Role::Status,
        "12 rows had no currency They were read as EUR. Set currency on the source to stop guessing.",
    );

    let harness = render("tidevann", Scheme::Light, "Patterns/Page state");
    harness.get_by_role_and_label(Role::Status, "Loading");
    // a label's words are its value, a heading's too
    let heading = harness
        .query_all_by_role(Role::Heading)
        .find(|n| n.accesskit_node().value().as_deref() == Some("The server refused this read"))
        .expect("the refused read's heading");
    assert_eq!(heading.accesskit_node().level(), Some(2));
    harness.get_by_role_and_label(
        Role::Status,
        "Part of this page could not be read. The run history is hidden from your role.",
    );
}

/// F6 brings the focus to the newest toast and opens the stack into a column; Tab goes on to its
/// close, Escape closes the toast with the focus and hands it to the next; the region is named.
#[test]
fn toasts_by_keyboard() {
    use eframe::egui::Key;
    use eframe::egui::accesskit::Role;
    use egui_kittest::kittest::{NodeT, Queryable};
    let path = "Primitives/Overlays/Toast/Stacked";
    if !chosen(path) {
        return;
    }
    let mut results = SnapshotResults::new();
    let mut harness = render("tidevann", Scheme::Light, path);
    harness.get_by_role_and_label(Role::Region, "Notifications");
    harness.key_press(Key::F6);
    harness.run_steps(40);
    let newest = harness.get_by_role_and_label(Role::Dialog, "Running import-orders");
    assert!(newest.accesskit_node().is_focused());
    results.add(harness.try_snapshot(format!("{}_f6", slug(path))));
    harness.key_press(Key::Escape);
    harness.run_steps(40);
    assert!(harness.query_by_label("Running import-orders").is_none());
    let next = harness.get_by_role_and_label(Role::Dialog, "Service slow");
    assert!(next.accesskit_node().is_focused());
    // the failed import came forward, said at once; with the focus in the toasts it is not said
    // again through the hidden alert
    harness.get_by_role_and_label(Role::AlertDialog, "import-orders failed");
    assert_eq!(harness.query_all_by_role(Role::Alert).count(), 0);
}

/// Tooltips in a group: the first waits its delay, the next shows at once; Escape hides it.
#[test]
fn tooltips_share_a_delay() {
    use eframe::egui::Key;
    use egui_kittest::kittest::{NodeT, Queryable};
    let path = "Primitives/Overlays/Tooltip/Group";
    if !chosen(path) {
        return;
    }
    let mut harness = render("tidevann", Scheme::Light, path);
    let shown = |harness: &Harness<'static, Storybook>, words: &str| {
        harness
            .query_all_by_role(eframe::egui::accesskit::Role::Label)
            .any(|n| n.accesskit_node().value().as_deref() == Some(words))
    };
    harness.get_by_label("Fetch").hover();
    harness.run_steps(2);
    assert!(!shown(&harness, "Read the orders from larkspur"));
    harness.run_steps(40);
    assert!(shown(&harness, "Read the orders from larkspur"));
    harness.get_by_label("Validate").hover();
    harness.run_steps(2);
    assert!(shown(&harness, "Check every row against the rules"));
    harness.key_press(Key::Escape);
    harness.run_steps(2);
    assert!(!shown(&harness, "Check every row against the rules"));
}

/// The place search with the places it found listed under its field, the first highlighted, in
/// tidevann light and dark.
#[test]
fn the_place_search_lists_the_places_found() {
    use egui_kittest::kittest::Queryable;
    let path = "Maps/Controls/Place search";
    if !chosen(path) {
        return;
    }
    let mut results = SnapshotResults::new();
    for (scheme, suffix) in [(Scheme::Light, ""), (Scheme::Dark, "_dark")] {
        let mut harness = render("tidevann", scheme, path);
        harness.get_by_label("Search places").click();
        harness.run();
        harness.get_by_label("Search places").type_text("site");
        harness.run_steps(4);
        results.add(harness.try_snapshot(format!("{}_listed{suffix}", slug(path))));
    }
}

/// The chat sidebar in the dark, and its menus doing what they say: a conversation pinned from its
/// more button moves under Pinned, one renamed through the prompt takes its new name, and a
/// project's right-click menu deletes it with its conversations.
#[test]
fn the_chat_sidebars_menus_do_what_they_say() {
    const PATH: &str = "Patterns/Rail/Chat sidebar";
    if !chosen(PATH) {
        return;
    }
    use eframe::egui::accesskit::Role;
    use egui_kittest::kittest::{NodeT, Queryable};
    let mut results = SnapshotResults::new();
    let mut harness = render("tidevann", Scheme::Dark, PATH);
    results.add(harness.try_snapshot("patterns_rail_chat_sidebar_dark"));
    let mut harness = render("tidevann", Scheme::Light, PATH);
    // the pointer over a recent conversation shows its more button; its menu pins it
    let over = harness
        .get_by_role_and_label(Role::Button, "Scheduler clock drift")
        .rect()
        .center();
    harness.hover_at(over);
    harness.run_steps(2);
    harness.get_by_label("Actions for Scheduler clock drift").click();
    harness.run_steps(3);
    results.add(harness.try_snapshot("patterns_rail_chat_sidebar_menu"));
    harness.get_by_label("Pin").click();
    harness.run_steps(3);
    let at = |harness: &Harness<'static, Storybook>, label: &str| {
        harness.get_by_role_and_label(Role::Button, label).rect().center().y
    };
    let moved = at(&harness, "Scheduler clock drift");
    assert!(
        at(&harness, "Release steps for the worker") < moved && moved < at(&harness, "harbor"),
        "pinned, it stands last under Pinned, before the projects"
    );
    // renamed through the prompt
    harness
        .get_by_role_and_label(Role::Button, "Rate limits on the api")
        .click_secondary();
    harness.run_steps(3);
    harness.get_by_label("Rename").click();
    harness.run_steps(3);
    let field = harness.get_by_role_and_label(Role::TextInput, "Name");
    field.focus();
    harness.key_press_modifiers(eframe::egui::Modifiers::COMMAND, eframe::egui::Key::A);
    harness
        .get_by_role_and_label(Role::TextInput, "Name")
        .type_text("Limits on the api");
    harness.run_steps(2);
    harness.key_press(eframe::egui::Key::Enter);
    harness.run_steps(3);
    assert!(harness.query_by_label("Rate limits on the api").is_none());
    assert!(
        harness
            .query_by_role_and_label(Role::Button, "Limits on the api")
            .is_some()
    );
    // a project deleted from its right-click menu, its conversations with it
    harness
        .get_by_role_and_label(Role::Button, "larkspur")
        .click_secondary();
    harness.run_steps(3);
    harness.get_by_label("Delete").click();
    harness.run_steps(3);
    assert!(harness.query_by_role_and_label(Role::Button, "larkspur").is_none());
    assert!(
        harness
            .get_by_role_and_label(Role::Button, "harbor")
            .accesskit_node()
            .data()
            .is_expanded()
            == Some(true)
    );
}

/// The presenter's own window, opened as eframe opens a second native window: this test stands in
/// for eframe, running the window's pass with its own input and drawing it on the harness's GPU.
/// The deck in the app shows the slide alone while the window shows the presenter's view; a key in
/// the window moves the deck in both, F there asks that window (not the app) for full screen, and
/// closing the window goes back to the audience's view, the window then left undrawn.
#[test]
fn the_presenter_window_opens_beside_the_deck() {
    use eframe::egui::{
        Event, Key, Modifiers, RawInput, Rect, ViewportCommand, ViewportEvent, ViewportIdMap, ViewportInfo, vec2,
    };
    use egui_kittest::TestRenderer;
    use std::cell::RefCell;
    use std::rc::Rc;

    let path = "Presentation/Deck/Presenter window";
    if !chosen(path) {
        return;
    }
    let size = vec2(1120.0, 720.0);
    let mut results = SnapshotResults::new();
    for scheme in [Scheme::Light, Scheme::Dark] {
        let appearance = Appearance {
            theme: "tidevann".into(),
            scheme,
            ..Default::default()
        };
        let mut book = Storybook::with(appearance);
        assert!(book.select(path));
        let render_state = create_render_state(default_wgpu_setup(), egui_wgpu::RendererOptions::PREDICTABLE);
        sokkel_egui_scene::install(&render_state);
        // the window draws on the harness's renderer, so it has the fonts the app's frames sent it
        let renderer = RefCell::new(WgpuTestRenderer::from_render_state(render_state.clone()));
        let mut harness = Harness::builder()
            .with_size(size)
            .renderer(WgpuTestRenderer::from_render_state(render_state))
            .build_ui_state(|ui, book: &mut Storybook| book.show_story(ui), book);
        harness.ctx.set_embed_viewports(false);
        // what the window is given on its next pass, and what it drew and asked for
        let events: Rc<RefCell<(Vec<Event>, bool)>> = Rc::default();
        let drawn = Rc::new(RefCell::new((0usize, None, None)));
        {
            let events = events.clone();
            let drawn = drawn.clone();
            eframe::egui::Context::set_immediate_viewport_renderer(move |ctx, mut viewport| {
                let (given, close) = std::mem::take(&mut *events.borrow_mut());
                let mut info = ViewportInfo {
                    parent: Some(viewport.ids.parent),
                    title: viewport.builder.title.clone(),
                    fullscreen: Some(false),
                    focused: Some(true),
                    ..Default::default()
                };
                if close {
                    info.events.push(ViewportEvent::Close);
                }
                let mut viewports = ViewportIdMap::default();
                viewports.insert(viewport.ids.this, info);
                let input = RawInput {
                    viewport_id: viewport.ids.this,
                    viewports,
                    screen_rect: Some(Rect::from_min_size(Default::default(), size)),
                    events: given,
                    focused: true,
                    ..Default::default()
                };
                let mut output = ctx.run_ui(input, |ui| (viewport.viewport_ui_cb)(ui));
                let mut renderer = renderer.borrow_mut();
                renderer.handle_delta(&mut output.textures_delta);
                let image = renderer.render(ctx, &output).expect("the window drawn");
                let mut drawn = drawn.borrow_mut();
                drawn.0 += 1;
                drawn.1 = Some(image);
                drawn.2 = viewport.builder.title.clone();
            });
        }
        harness.run_steps(3);
        let dark = if scheme == Scheme::Dark { "_dark" } else { "" };
        let slug = slug(path);
        assert!(drawn.borrow().0 > 0, "the presenter's window was not opened");
        assert_eq!(drawn.borrow().2.as_deref(), Some("Presenter view"));
        results.add(harness.try_snapshot(format!("{slug}_audience{dark}")));
        if let Some(image) = drawn.borrow().1.as_ref() {
            results.add(egui_kittest::try_image_snapshot(image, format!("{slug}_window{dark}")));
        }
        if scheme == Scheme::Dark {
            continue;
        }
        // a key in the window moves the deck: the next slide's title in both windows
        let key = |key: Key| Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        events.borrow_mut().0.push(key(Key::ArrowRight));
        harness.run_steps(2);
        use egui_kittest::kittest::Queryable;
        assert!(
            harness.query_all_by_label_contains("Step 2 of 2").next().is_some(),
            "a key in the presenter's window moved the deck"
        );
        // F there asks for that window's full screen, not the app's: the command is the window's,
        // handed to the app's frame as eframe takes it
        events.borrow_mut().0.push(key(Key::F));
        harness.step();
        let window_full = harness.output().viewport_output.iter().any(|(id, out)| {
            *id != eframe::egui::ViewportId::ROOT
                && out
                    .commands
                    .iter()
                    .any(|command| matches!(command, ViewportCommand::Fullscreen(true)))
        });
        assert!(window_full, "F in the presenter's window put it in full screen");
        harness.run_steps(1);
        // closing the window goes back to the audience's view, and the window is not drawn again
        events.borrow_mut().1 = true;
        harness.run_steps(2);
        let before = drawn.borrow().0;
        harness.run_steps(2);
        assert_eq!(
            drawn.borrow().0,
            before,
            "the presenter's window stayed open after it was closed"
        );
        assert!(harness.query_by_label("Presenter view").is_some());
    }
    // the renderer is the thread's: leave none for the next test on it
    eframe::egui::Context::set_immediate_viewport_renderer(|_, _| {});
}

/// The text field's stories in tidevann dark, as sokkel-ui's Storybook draws them beside light:
/// the field, its issues, the text area, and the text field's options, notes and states.
#[test]
fn the_text_fields_in_dark() {
    let mut results = SnapshotResults::new();
    for path in [
        "Primitives/Inputs/Field",
        "Primitives/Inputs/Field issues",
        "Primitives/Inputs/Text area",
        "Primitives/Inputs/Text field options",
        "Primitives/Inputs/Text field notes",
        "Primitives/Inputs/Text field states",
    ]
    .into_iter()
    .filter(|path| chosen(path))
    {
        let mut harness = render("tidevann", Scheme::Dark, path);
        results.add(harness.try_snapshot(format!("{}_dark", slug(path))));
    }
}

/// The arranged dashboard with a panel picked up from the keyboard and aimed a place on: its place
/// faded and the landing line where it would go.
#[test]
fn an_arranged_panel_carried_by_the_keys() {
    let path = "Charts/Arranged dashboard";
    if !chosen(path) {
        return;
    }
    use egui_kittest::kittest::Queryable;
    let mut harness = render("tidevann", Scheme::Light, path);
    harness.get_by_label("Move Runs today").focus();
    harness.run_steps(2);
    harness.key_press(eframe::egui::Key::Enter);
    harness.run_steps(2);
    harness.key_press(eframe::egui::Key::ArrowRight);
    harness.run_steps(3);
    harness.snapshot("charts_arranged_dashboard_carried");
}

/// The sub nav's edge focused, its line drawn; then a drag well past the narrowest, the column
/// faded and about to fold; then folded, its closed edge focused.
#[test]
fn the_sub_navs_edge_and_fold() {
    let path = "Patterns/Sub nav";
    if !chosen(path) {
        return;
    }
    use egui_kittest::kittest::Queryable;
    let mut results = SnapshotResults::new();
    let mut harness = render("tidevann", Scheme::Light, path);
    let edge = harness.get_by_label("Resize the column").rect().center();
    harness.get_by_label("Resize the column").focus();
    harness.run_steps(3);
    results.add(harness.try_snapshot("patterns_sub_nav_edge"));
    harness.drag_at(edge);
    harness.run_steps(2);
    harness.hover_at(eframe::egui::pos2(edge.x - 180.0, edge.y));
    harness.run_steps(3);
    results.add(harness.try_snapshot("patterns_sub_nav_folding"));
    harness.drop_at(eframe::egui::pos2(edge.x - 180.0, edge.y));
    harness.run_steps(3);
    harness.get_by_label("Show the column").focus();
    harness.run_steps(12);
    results.add(harness.try_snapshot("patterns_sub_nav_folded"));
}
