//! Every story, in the sidebar's order: a path whose last segment names the story, a line on what
//! it shows, and how to draw it.

use eframe::egui::{Stroke, Ui};

/// Tidevann's mark, as sokkel-ui's stories draw it (`fixtures/TidevannMark`).
pub(crate) const TIDEVANN_MARK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="64" height="64" fill="currentColor"><path d="M12 4c-1 1.8-3 3.5-3 5a3 3 0 0 0 6 0c0-1.5-2-3.2-3-5Z"/><path d="M5 13c2-2 4 2 7 0s5-2 7 0v1a7 7 0 0 1-14 0Z"/></svg>"#;
use sokkel_egui::{TextRole, tokens};

mod answers;
mod assets;
mod board;
mod call;
mod chart_axis_kinds;
mod chart_kinds;
mod charts;
mod chat;
mod codes;
mod dashboard_controls;
mod dates;
mod dhis2;
mod display;
mod fhir;
mod field_options;
mod files;
mod filters;
mod flow_kinds;
mod foundations;
mod frame;
mod icon_list;
mod inputs;
mod inspector;
mod listening;
mod map_tools;
mod maps;
mod media;
mod menus;
mod money;
mod overlays;
mod page;
mod parts;
mod players;
mod portraits;
mod presentation;
mod primitives;
mod radial_kinds;
mod rail;
mod reactions;
mod readings;
mod runner;
mod scene;
pub mod settings;
mod spec;
mod stacked_charts;
mod table;
mod themes;
mod time_series;
mod tracks;
mod trees;
mod video;
mod wall;
mod watching;
mod workspace;

pub struct Story {
    pub path: &'static str,
    pub doc: &'static str,
    pub show: fn(&mut State, &mut Ui),
}

/// What the stories' controls hold between frames.
pub struct State {
    pub job: String,
    pub schedule: String,
    pub empty: String,
    pub notify: bool,
    pub retry: bool,
    /// Whether the banner story's dismissable banners still show, wide and narrow.
    pub banners_shown: [bool; 2],
    pub paused: bool,
    pub icon_search: String,
    pub icon_size: f32,
    pub tab: usize,
    pub period: usize,
    /// The segmented options story's choices: sizes, icons, icon-only, hints, off and disabled.
    pub segments: [usize; 6],
    /// The one-time code field story's codes, as typed.
    pub one_time_codes: [String; 6],
    /// The repeated group story's steps, as typed.
    pub steps: Vec<String>,
    /// The tree select stories' choices: one place, and several.
    pub tree_place: Option<String>,
    pub tree_places: Vec<String>,
    /// The screen panel story's chosen run and whether its panel is open.
    pub screen_panel: (usize, bool),
    /// Which of the checked lines the markdown at a line is opened at.
    pub opened_line: usize,
    /// The thread story's letters that are open, by id.
    pub letters_open: Vec<&'static str>,
    /// The board item panel stories' checklist, ticked in place.
    pub checklist: Vec<sokkel_egui::ChecklistStep>,
    pub map: sokkel_egui_maps::MapView,
    pub map_tools: maps::MapTools,
    pub place: String,
    pub runs: sokkel_egui::TableState,
    pub jobs: sokkel_egui::TableState,
    pub dialog_open: bool,
    pub service: usize,
    pub settings_open: bool,
    pub settings_section: String,
    pub settings_appearance: sokkel_egui::Appearance,
    pub last_command: String,
    pub palette_open: bool,
    pub palette_query: String,
    pub palette_highlight: usize,
    /// Each palette story's query and highlight.
    pub palettes: std::collections::HashMap<&'static str, (String, usize)>,
    /// The refused story's refusal, once set: `Some(None)` once cleared.
    pub palette_refusal: Option<Option<String>>,
    pub choice: String,
    pub starts: Option<sokkel_egui::Moment>,
    pub region: String,
    pub update: String,
    pub tree_open: std::collections::HashSet<String>,
    pub tree_chosen: Option<String>,
    pub tree_query: String,
    pub arranged: Vec<sokkel_egui::DashboardLayoutItem>,
    pub arrange_edit: sokkel_egui::DashboardEdit,
    /// The refresh control story's interval, in seconds, and its pause.
    pub refresh_every: u32,
    pub refresh_paused: bool,
    pub cards: sokkel_egui::TableState,
    pub hovered: sokkel_egui::TableState,
    pub quick: sokkel_egui::TableState,
    pub palette: usize,
    /// The rows story's row the app holds open.
    pub row_open: bool,
    /// The variables bar story's project, job, live toggle, range, refresh and pause.
    pub bar_project: usize,
    pub bar_job: usize,
    pub bar_live: bool,
    pub bar_range: String,
    pub bar_refresh: u32,
    pub bar_paused: bool,
    pub chip_tags: Vec<String>,
    pub chip_filter: Option<String>,
    pub chip_on: Vec<String>,
    pub chip_channel: String,
    /// The rating story's choices: the export's, the sync's, the digest's and the index's.
    pub ratings: [u32; 4],
    /// The tags field story's tags: the labels, the people to notify, the projects and the steps.
    pub tags: [Vec<String>; 4],
    /// The color field story's colors: the label's, the accent, the zone's and the open one's.
    pub colors: [Option<String>; 4],
    /// The notification inbox story's notices.
    pub notices: Vec<sokkel_egui::Notice>,
    /// The tour story: whether the tour shows, and its step.
    pub tour: (bool, usize),
    /// The detection the overlay's story has selected.
    pub detection: Option<String>,
    /// The video follow story's players that still follow their walker.
    pub following: Vec<&'static str>,
    /// The camera the wall's story has taken large.
    pub camera: Option<String>,
    pub awake: bool,
    /// Where the detection timeline's player is, in seconds.
    pub timeline_time: f64,
    /// The sighting the gallery's story has picked.
    pub sighting: Option<String>,
    /// The zones the picture zones story edits, the one picked, and the kind being drawn.
    pub zones: Vec<sokkel_egui::PictureZone>,
    pub zone: Option<String>,
    pub zone_draw: Option<sokkel_egui::ZoneKind>,
    /// Where the camera control's camera stands, and what it was last told.
    pub camera_preset: String,
    pub camera_said: String,
    /// The emoji the picker's story picked last, with its name.
    pub emoji_picked: Option<String>,
    /// The reactions the bar's story has given, and what it gave last.
    pub reactions_given: Vec<String>,
    pub reaction_said: String,
    /// The map tools' stories' maps and rulers.
    pub tool_maps: map_tools::Maps,
    /// The swatch picker story's choices: skies, shading, the three sizes and the disabled one.
    pub swatches: [Option<String>; 6],
    /// Each call bar story's call, as its bar has left it.
    pub calls: std::collections::HashMap<&'static str, call::CallState>,
    /// The pane tabs' and the dock layout's stories: their tabs, their layouts, the hierarchy.
    pub workspace: workspace::Workspace,
    /// The asset grid and scene hierarchy stories' assets, choices and trees.
    pub assets: assets::AssetStories,
    /// The tree stories' lazy levels, search, vault and scoped places.
    pub trees: trees::TreeStories,
    /// The inspector's parts' stories: their numbers, vectors, colors and the console's log.
    pub inspector: inspector::InspectorStory,
    pub money: money::MoneyStory,
    /// The scene stories' objects, selections and events.
    pub scene: scene::SceneStories,
    /// The date, time and period stories' days, times and periods.
    pub dates: dates::DatesStory,
}

impl Default for State {
    fn default() -> Self {
        Self {
            job: "nightly-export".into(),
            schedule: "every day at 25:00".into(),
            empty: String::new(),
            notify: true,
            retry: false,
            banners_shown: [true; 2],
            paused: false,
            icon_search: String::new(),
            icon_size: 20.0,
            tab: 0,
            period: 1,
            segments: [1, 0, 2, 0, 0, 1],
            one_time_codes: codes::one_time_codes(),
            steps: answers::steps(),
            tree_place: Some("harbor/north/dock-2".into()),
            tree_places: vec![
                "harbor/north/dock-1".into(),
                "harbor/north/dock-3".into(),
                "juniper/yard".into(),
            ],
            screen_panel: (1, true),
            opened_line: 1,
            letters_open: vec!["second"],
            checklist: frame::checklist_steps(),
            map: sokkel_egui_maps::MapView::new(60.4, 11.5, 5.0),
            map_tools: Default::default(),
            place: "runs".into(),
            runs: sokkel_egui::TableState::sorted(5, false),
            jobs: sokkel_egui::TableState::default(),
            dialog_open: true,
            service: 1,
            settings_open: true,
            settings_section: "appearance".into(),
            settings_appearance: sokkel_egui::Appearance {
                scheme: sokkel_egui::Scheme::Light,
                ..Default::default()
            },
            last_command: String::new(),
            palette_open: true,
            palette_query: "run".into(),
            palette_highlight: 0,
            palettes: Default::default(),
            palette_refusal: None,
            choice: "some".into(),
            starts: Some(sokkel_egui::Moment::new(
                sokkel_egui::Day::parse("2026-11-17").expect("a day"),
                2,
                0,
            )),
            region: "Europe".into(),
            update: "We are looking into it.".into(),
            tree_open: ["harbor".to_owned(), "harbor/nightly-export".to_owned()]
                .into_iter()
                .collect(),
            tree_chosen: Some("harbor/nightly-export/orders.csv".into()),
            tree_query: String::new(),
            arranged: parts::arranged_default(),
            arrange_edit: sokkel_egui::DashboardEdit::default(),
            refresh_every: 300,
            refresh_paused: false,
            cards: {
                let mut cards = sokkel_egui::TableState::sorted(0, true);
                cards.grid = true;
                cards.selected.insert(1);
                cards
            },
            hovered: sokkel_egui::TableState::default(),
            quick: sokkel_egui::TableState::default(),
            palette: 1,
            row_open: false,
            bar_project: 2,
            bar_job: 0,
            bar_live: true,
            bar_range: "24h".into(),
            bar_refresh: 30,
            bar_paused: true,
            chip_tags: ["nightly", "harbor", "export", "critical-path"]
                .map(String::from)
                .to_vec(),
            chip_filter: Some("harbor".into()),
            chip_on: ["harbor", "larkspur"].map(String::from).to_vec(),
            chip_channel: "nightly".into(),
            ratings: [3, 4, 2, 7],
            notices: parts::story_notices(),
            tour: (true, 1),
            detection: Some("p-23".into()),
            following: vec!["following", "lost"],
            camera: Some("harbor-gate".into()),
            awake: false,
            timeline_time: 4.0,
            sighting: Some("p-23@4".into()),
            zones: video::street_zones(),
            zone: Some("quay".into()),
            zone_draw: None,
            camera_preset: "gate".into(),
            camera_said: "Standing".into(),
            emoji_picked: None,
            reactions_given: vec!["\u{2764}\u{FE0F}".into(), "\u{1F389}".into()],
            reaction_said: "Nothing given yet".into(),
            tool_maps: map_tools::Maps::default(),
            swatches: [
                Some("dusk".into()),
                Some("lit".into()),
                Some("night".into()),
                Some("night".into()),
                Some("night".into()),
                Some("clear".into()),
            ],
            calls: std::collections::HashMap::new(),
            workspace: Default::default(),
            assets: Default::default(),
            trees: Default::default(),
            inspector: inspector::InspectorStory::default(),
            money: money::MoneyStory::default(),
            scene: Default::default(),
            dates: Default::default(),
            colors: [
                Some(sokkel_egui::from_hsv(sokkel_egui::Hsv {
                    h: 212.0,
                    s: 0.7,
                    v: 0.85,
                })),
                None,
                Some(sokkel_egui::from_hsv(sokkel_egui::Hsv {
                    h: 4.0,
                    s: 0.7,
                    v: 0.85,
                })),
                Some(sokkel_egui::from_hsv(sokkel_egui::Hsv {
                    h: 140.0,
                    s: 0.7,
                    v: 0.85,
                })),
            ],
            tags: [
                vec!["harbor".into(), "nightly".into()],
                Vec::new(),
                vec!["harbor".into(), "juniper".into(), "larkspur".into()],
                vec!["fetch".into(), "transform".into(), "validate".into()],
            ],
        }
    }
}

pub const STORIES: &[Story] = &[
    Story {
        path: "Foundations/Colors",
        doc: "Every color token of the theme and scheme in the toolbar, as sRGB, grouped by what it paints.",
        show: foundations::colors,
    },
    Story {
        path: "Foundations/Typography",
        doc: "The text roles: a component sets its text by role, never by a size and a weight of its own.",
        show: foundations::typography,
    },
    Story {
        path: "Foundations/Corners",
        doc: "Every corner derives from one radius: controls round by the control radius, surfaces by the surface radius.",
        show: foundations::corners,
    },
    Story {
        path: "Foundations/Density",
        doc: "The layout lengths each density level sets; the toolbar's density picks the one the stories wear.",
        show: foundations::density,
    },
    Story {
        path: "Foundations/Text size",
        doc: "Each text role's size over its line height at each text size; the default answers from the md width up, and a phone keeps large, the theme's own sizes.",
        show: foundations::text_size,
    },
    Story {
        path: "Foundations/Icons",
        doc: "The one icon set: Lucide. These are the icons sokkel-ui's packages import; press one to copy its name.",
        show: foundations::icons,
    },
    Story {
        path: "Foundations/Code colors",
        doc: "The code-* tokens a code block and the editor color their text with.",
        show: foundations::code_colors,
    },
    Story {
        path: "Themes/All themes",
        doc: "Every theme side by side, each tile drawn in its own theme as a scope, in both schemes.",
        show: themes::all_themes,
    },
    Story {
        path: "Themes/Sample",
        doc: "A small page of jobs in the theme and scheme in the toolbar.",
        show: themes::sample,
    },
    Story {
        path: "Primitives/Actions/Button",
        doc: "The variants, the sizes, and the busy and disabled states, with the reason a disabled button gives on hover.",
        show: primitives::button,
    },
    Story {
        path: "Primitives/Actions/Button link",
        doc: "A button with an href: a link drawn as the button at its variant and size. A press or Enter opens it here, a middle click or the command key in a new tab, Space does not follow it, and a screen reader names a link; with a reason or busy it is the shut button.",
        show: primitives::button_link,
    },
    Story {
        path: "Primitives/Actions/Icon button",
        doc: "A button that is an icon alone, its label what a screen reader hears and the pointer is told.",
        show: parts::icon_button,
    },
    Story {
        path: "Primitives/Actions/Star button",
        doc: "A favorite toggle on the icon button: an outlined star that fills in the accent once starred, its label saying what a press does. Off and starred at each size, quiet as a row's action and outlined beside a header's buttons.",
        show: media::star_button,
    },
    Story {
        path: "Primitives/Display/Alert",
        doc: "A message that stays on the page, plain or destructive, with an icon beside its title and description.",
        show: display::alert,
    },
    Story {
        path: "Primitives/Display/Badge",
        doc: "A short value as a chip: each variant, an icon before or after the words, the six kind colors, and drawn as a link.",
        show: display::badge,
    },
    Story {
        path: "Primitives/Display/Card",
        doc: "A surface for one subject: titled with a description, with its title in a head bar and a footer strip, or small.",
        show: display::card,
    },
    Story {
        path: "Primitives/Display/Separator",
        doc: "A 1px rule in the border color, across or down.",
        show: display::separator,
    },
    Story {
        path: "Primitives/Display/Skeleton",
        doc: "Placeholders in the muted ground, pulsing while their content loads.",
        show: display::skeleton,
    },
    Story {
        path: "Primitives/Inputs/Checkbox",
        doc: "A 16px box with its label beside it: checked, not, partly chosen, disabled, and as a field (the whole row its label, as CheckboxField).",
        show: inputs::checkbox,
    },
    Story {
        path: "Primitives/Inputs/Checkbox field",
        doc: "CheckboxField's options: a line under the label, the critical tone for an acknowledgement, a box shut with its reason in a tooltip and still a Tab stop, disabled; dots in kind colors with the label quiet while unticked, a done step quiet and struck through, each list 2 apart under its title; and bare boxes taking a press 12 past them across and 8 down and up.",
        show: inputs::checkbox_field,
    },
    Story {
        path: "Primitives/Inputs/Choice list",
        doc: "One answer out of a few, each a row with a radio and a line under it.",
        show: parts::choice_list,
    },
    Story {
        path: "Primitives/Inputs/Date and time field",
        doc: "A date and a time typed as one, or picked on a calendar beside the day's times; a moment before the earliest said under it.",
        show: parts::date_time_field,
    },
    Story {
        path: "Primitives/Inputs/Field",
        doc: "A labeled text field with help under it, and the same field holding an error.",
        show: primitives::field,
    },
    Story {
        path: "Primitives/Inputs/Field issues",
        doc: "Fields holding issues in their tones, the worst edging the control and marked at the field's end, its list opened from the mark: a warning on a yes or no, an error and a warning on a text, a warning on a number.",
        show: primitives::field_issues,
    },
    Story {
        path: "Primitives/Inputs/Text area",
        doc: "A field of several lines, growing with its text.",
        show: parts::text_area,
    },
    Story {
        path: "Primitives/Inputs/Input",
        doc: "A one-line text input: plain, with a placeholder, invalid, and disabled.",
        show: inputs::input,
    },
    Story {
        path: "Primitives/Inputs/Select",
        doc: "One choice from a list in a popup under a trigger that looks like an input; the second opens with the story.",
        show: overlays::select,
    },
    Story {
        path: "Primitives/Inputs/Select swatches",
        doc: "A select whose options each show a palette's colors as a row of dots before the name.",
        show: overlays::select_swatches,
    },
    Story {
        path: "Primitives/Inputs/Switch",
        doc: "On, off and disabled, each beside the words it switches; and as SwitchField, a form's row with the switch at its right edge, a help mark that says what it does, and shut; a note after the label, a reason under it in place of the help mark, and a long label breaking within its room, the note and the help mark wrapping under it.",
        show: primitives::switch,
    },
    Story {
        path: "Primitives/Overlays/Dialog",
        doc: "A dialog over the page, open with the story: its title, a description, a field and a switch, and its actions in the footer band.",
        show: overlays::dialog,
    },
    Story {
        path: "Primitives/Overlays/Dialog/Parts",
        doc: "A dialog with every part: the close in its corner, a header bar under the title that does not scroll, a note at the footer's start and the form's issue count beside the verbs.",
        show: overlays::dialog_parts,
    },
    Story {
        path: "Primitives/Overlays/Dialog/Busy",
        doc: "A busy confirm: it spins saying what it does, and the dialog holds, Cancel shut, until the wait runs out; then Cancel says Stop waiting and Escape lets it go.",
        show: overlays::dialog_busy,
    },
    Story {
        path: "Primitives/Overlays/Dialog/Nested",
        doc: "A question asked over a dialog: the dialog under it wears the nested shade.",
        show: overlays::dialog_nested,
    },
    Story {
        path: "Primitives/Overlays/Dialog/Verbs",
        doc: "More verbs than one row holds: Cancel, Back, two more ways to finish and the confirm, a line each sharing the box's width, the confirm's line on top.",
        show: overlays::dialog_verbs,
    },
    Story {
        path: "Primitives/Overlays/Tooltip",
        doc: "A short line on the foreground ground, above its part after the pointer rests or while the part has focus; near the edge it shifts along its side, or goes under where there is no room above.",
        show: overlays::tooltips,
    },
    Story {
        path: "Primitives/Overlays/Tooltip/Sides",
        doc: "Tooltips on each side of their buttons: above (the default) centered, at the start and at the end, below, to the left and to the right, and one with the key that does the same.",
        show: overlays::tooltip_sides,
    },
    Story {
        path: "Primitives/Overlays/Tooltip/Group",
        doc: "Three steps whose tooltips share one delay: the first waits its 500 ms under the pointer, and a neighbor reached soon after shows at once. Escape hides the one shown.",
        show: overlays::tooltip_group_story,
    },
    Story {
        path: "Primitives/Overlays/Toast",
        doc: "Short notes at the window's corner: the newest in front, two peeking above it; pointed at, they stand apart and stop counting down. Notify adds one that goes after five seconds; each rises in, sinks out, and is swiped away down or right.",
        show: overlays::toasts,
    },
    Story {
        path: "Primitives/Overlays/Toast/Stacked",
        doc: "Three toasts stacked, each mark in its type's ink: a paused schedule, a slow service, and an import still running; a failed import waits its turn behind them. F6 brings the focus to the newest, Tab goes through them and their buttons, Escape closes the one with the focus.",
        show: overlays::toasts_stacked,
    },
    Story {
        path: "Primitives/Menus/Dropdown menu",
        doc: "A menu under its trigger, open with the story: the account menu, with a label, icons, shortcuts, a separator and a destructive action.",
        show: menus::dropdown,
    },
    Story {
        path: "Primitives/Menus/Dropdown menu/Submenus",
        doc: "Submenus open two levels deep, open with the story: Move to holds the projects as radio items and an Archived submenu of its own; a submenu opens beside its row when pointed at.",
        show: menus::dropdown_submenus,
    },
    Story {
        path: "Primitives/Menus/Dropdown menu/Items",
        doc: "Every kind of row open at once: a label, checks, a radio group, an inset row, a disabled one with its key, and a destructive one. A check turns over and a radio row is chosen with the menu staying open; the rows' words start past the checks' gutter.",
        show: menus::dropdown_items,
    },
    Story {
        path: "Primitives/Menus/Dropdown menu/Checks",
        doc: "A view menu mixing a label, checks, a radio group and a plain row: the checks stand in a gutter at the start, and every row's words start at one edge past it.",
        show: menus::dropdown_checks,
    },
    Story {
        path: "Primitives/Menus/Dropdown menu/Inset",
        doc: "A job's menu with no checks: its labels and its plain rows stepped in 28 on their own, their words level with the icon rows' past the icons.",
        show: menus::dropdown_inset,
    },
    Story {
        path: "Primitives/Navigation/Tabs",
        doc: "A tab list on a muted track with the chosen tab raised, or with a line under it.",
        show: inputs::tabs,
    },
    Story {
        path: "Patterns/Calendar",
        doc: "A week of jobs' runs, the days side by side and the hours running down; runs at the same time split their day, a skipped one is faded, the time now a line across today.",
        show: parts::week_grid,
    },
    Story {
        path: "Patterns/Calendar/Day agenda",
        doc: "A day's events as a list, as a phone shows a day: all day first, then each with its times, its calendar's color, its title and its detail, the line at now between the past and the rest.",
        show: parts::day_agenda,
    },
    Story {
        path: "Patterns/Calendar/Agenda",
        doc: "Two weeks from November 2 as one list: each day with something on it under its own head, which stays at the top while its events scroll under it, Today and Tomorrow said beside their dates.",
        show: parts::agenda_days,
    },
    Story {
        path: "Patterns/Calendar/Agenda empty days",
        doc: "The same two weeks with the empty days listed too, each saying so.",
        show: parts::agenda_empty_days,
    },
    Story {
        path: "Patterns/Pane tabs",
        doc: "A pane's own tab strip: the tabs in small capitals, the shown one over a line in the primary ink, then the pane's add and more buttons at its end. The arrows, Home and End move between the tabs and Enter or Space shows one.",
        show: workspace::tabs,
    },
    Story {
        path: "Patterns/Pane tabs/Add and close",
        doc: "+ adds a closable Scene tab and shows it; its close button, a middle click, Delete or Backspace closes it.",
        show: workspace::add_and_close,
    },
    Story {
        path: "Patterns/Pane tabs/Sizes",
        doc: "The three sizes, xs, sm and md (the default), each a pane over its content.",
        show: workspace::sizes,
    },
    Story {
        path: "Patterns/Pane tabs/Counts",
        doc: "The tabs of a pane of findings: a count after a label in figures, and a disabled tab whose hint says why.",
        show: workspace::counts,
    },
    Story {
        path: "Patterns/Pane tabs/Bottom pane",
        doc: "A bottom pane: the menu and the tooltips open upward, and the end holds the pane's own control, Open run, after the more button.",
        show: workspace::bottom,
    },
    Story {
        path: "Patterns/Pane tabs/Icons",
        doc: "A narrow pane whose labels do not fit: every tab has an icon, so each stands as it, its label in its tooltip.",
        show: workspace::icons,
    },
    Story {
        path: "Patterns/Pane tabs/Actions",
        doc: "A tab's own actions at the strip's end while it is shown, before the add and more buttons: Hierarchy's Collapse all folds every branch.",
        show: workspace::actions,
    },
    Story {
        path: "Patterns/Dock layout",
        doc: "Panes on three sides around the documents, docked by egui_dock: drag a tab onto another pane or a folded strip, drag a pane's edge to resize it (a double click puts it back), double-click a tab to maximize its pane and Escape to restore it. Space or Enter on the shown tab picks it up, the arrows carry it and Space or Enter lets it go. The pane menu folds, maximizes, moves and closes; the add button brings a closed panel back.",
        show: workspace::dock_panes,
    },
    Story {
        path: "Patterns/Dock layout/Folded",
        doc: "The left and the bottom pane folded to strips of their panels' icons; a press on one opens the pane at it.",
        show: workspace::dock_folded,
    },
    Story {
        path: "Patterns/Dock layout/Maximized",
        doc: "The bottom pane maximized, given the whole workspace; Escape or the restore button gives the room back.",
        show: workspace::dock_maximized,
    },
    Story {
        path: "Patterns/Dock layout/Closed",
        doc: "Scene and Console closed, the right and the bottom pane empty: the add button on the left brings them back.",
        show: workspace::dock_closed,
    },
    Story {
        path: "Patterns/Dock layout/Full width bottom",
        doc: "The bottom pane across the whole workspace, under the side panes too, as a video editor's timeline.",
        show: workspace::dock_full_width,
    },
    Story {
        path: "Patterns/Dock layout/Full width bottom folded",
        doc: "A full-width bottom pane with the left pane folded: the strip stands beside the documents, over the bottom pane.",
        show: workspace::dock_full_width_folded,
    },
    Story {
        path: "Patterns/Dock layout/Actions",
        doc: "Panels with buttons of their own in their pane's header while they are shown, before the pane's add, more and fold buttons: Console clears its lines, Hierarchy folds every branch.",
        show: workspace::dock_actions,
    },
    Story {
        path: "Patterns/Dock layout/Narrow pane",
        doc: "The left pane 160 wide: its titles do not fit beside its buttons, so its tabs stand as their icons, each title in a tooltip and as the tab's name.",
        show: workspace::dock_narrow,
    },
    Story {
        path: "Patterns/Dock layout/Remembered",
        doc: "The dock holds its layout itself, remembered under the name scene-editor in the storybook's storage, so a change outlasts a restart.",
        show: workspace::dock_remembered,
    },
    Story {
        path: "Patterns/Scene/Scene canvas",
        doc: "The harbor of the Tidevann examples in a 3D viewport drawn on wgpu, nothing selected: a click picks an object, a drag turns the camera, a right drag pans and the wheel zooms.",
        show: scene::harbor_canvas,
    },
    Story {
        path: "Patterns/Scene/Scene canvas/Empty",
        doc: "No objects: the ground grid with the X axis and the Z axis drawn on it, in the theme's colors.",
        show: scene::empty,
    },
    Story {
        path: "Patterns/Scene/Scene canvas/No grid",
        doc: "The harbor with the ground grid and its axes turned off.",
        show: scene::no_grid,
    },
    Story {
        path: "Patterns/Scene/Scene canvas/Shapes",
        doc: "Every kind of shape, left to right: box, sphere, cylinder, cone, a plane lying flat, a torus, a mesh the app gives as triangles (a pyramid) and a group of shapes.",
        show: scene::shapes_canvas,
    },
    Story {
        path: "Patterns/Scene/Scene canvas/Selected",
        doc: "The lighthouse selected, in its box and wearing the move handles; Q, W, E and R switch the tool.",
        show: scene::selected,
    },
    Story {
        path: "Patterns/Scene/Scene canvas/Top view",
        doc: "Looking down from above with the trawler selected and the rotate tool picked, the axis gizmo in the corner.",
        show: scene::top_view,
    },
    Story {
        path: "Patterns/Scene/Scene canvas/Snapping",
        doc: "Snapping on, with steps of a whole unit for move and 45 degrees for rotate: drag the buoy's handles.",
        show: scene::snapping,
    },
    Story {
        path: "Patterns/Scene/Scene canvas/Playing",
        doc: "The lighthouse's beam turned on every frame while playing; it starts paused, so the story renders the same, and Play runs it.",
        show: scene::playing,
    },
    Story {
        path: "Patterns/Scene/Scene canvas/Viewport",
        doc: "The harbor in an editor's viewport with the tool bar, the axis gizmo and a view bar (space, snap, frame) over it, and beside it the events the canvas sends the app: drag a handle to see a change on every frame and one commit at the end.",
        show: scene::viewport,
    },
    Story {
        path: "Patterns/Scene/Axis gizmo",
        doc: "In perspective, X, Y and Z toward the viewer and their far ends faint; press an end to look down it.",
        show: scene::gizmo,
    },
    Story {
        path: "Patterns/Scene/Axis gizmo/Views",
        doc: "Looking down from above, front and back, and from the right: the view's name stands under each.",
        show: scene::gizmo_views,
    },
    Story {
        path: "Patterns/Scene/Axis gizmo/Turned",
        doc: "Turned by an orientation, a camera's turn as a quaternion: a quarter turn about Y, and a tilt down.",
        show: scene::gizmo_turned,
    },
    Story {
        path: "Patterns/Scene/Axis gizmo/Small",
        doc: "The small size, with the view's name hidden.",
        show: scene::gizmo_small,
    },
    Story {
        path: "Patterns/Scene/Transform tools",
        doc: "All five tools down a column, move picked; each names itself and its key in a tooltip.",
        show: scene::tools,
    },
    Story {
        path: "Patterns/Scene/Transform tools/Fewer",
        doc: "Fewer tools across a row: move, rotate and scale, with rotate picked.",
        show: scene::tools_fewer,
    },
    Story {
        path: "Patterns/Scene/Transform tools/Sizes",
        doc: "The two sizes side by side, sm (a viewport bar's) and md, for the tools and the space switch.",
        show: scene::tools_sizes,
    },
    Story {
        path: "Patterns/Scene/Transform tools/Space",
        doc: "The space switch in world and in local, which a press flips.",
        show: scene::space,
    },
    Story {
        path: "Patterns/Scene/Viewport overlay",
        doc: "Every placement in one box: the four corners and the middle of each edge, each naming itself.",
        show: scene::placements,
    },
    Story {
        path: "Patterns/Scene/Viewport overlay/Bars",
        doc: "Pieces as floating bars: a toolbar down the left edge with a label, and one turned down across the bottom edge.",
        show: scene::bars,
    },
    Story {
        path: "Patterns/Repeat field",
        doc: "An event that does not repeat: the choice alone, its ready rules named from Thursday, December 3.",
        show: parts::repeat_never,
    },
    Story {
        path: "Patterns/Repeat field/Weekly",
        doc: "Every week on Thursday, with no end: how it ends beside nothing, and the rule said in a line under it.",
        show: parts::repeat_weekly,
    },
    Story {
        path: "Patterns/Repeat field/Until",
        doc: "Every month on the 3rd, until a last day: the date field beside how it ends.",
        show: parts::repeat_until,
    },
    Story {
        path: "Patterns/Repeat field/Custom",
        doc: "A custom rule: every two weeks on Monday and Thursday, ten times. The weekdays are toggled, and the period and how many of it are chosen beside each other.",
        show: parts::repeat_custom,
    },
    Story {
        path: "Patterns/Series scope dialog",
        doc: "Planning moved to another time: this event is chosen, Save makes the change.",
        show: parts::series_change,
    },
    Story {
        path: "Patterns/Series scope dialog/Delete",
        doc: "Planning deleted: the same question, its verb Delete in the critical tone.",
        show: parts::series_delete,
    },
    Story {
        path: "Patterns/Series scope dialog/Two scopes",
        doc: "Two scopes only, for an app that cannot split a series: this event or all of them.",
        show: parts::series_two_scopes,
    },
    Story {
        path: "Patterns/Chip",
        doc: "Every tone, the chart palette's hues and the kind colors, the code face and icons, a long value cut short, and the control size.",
        show: primitives::chip,
    },
    Story {
        path: "Patterns/Chip actions",
        doc: "Chips a press acts on: buttons with remove buttons, links, toggles on and off in every tone and hue, and a menu's trigger with its menu open.",
        show: primitives::chip_actions,
    },
    Story {
        path: "Patterns/Chip bar",
        doc: "A row of chips with one chosen, scrolling sideways where it runs out of room.",
        show: parts::chip_bar,
    },
    Story {
        path: "Patterns/Command palette",
        doc: "The palette over the page, open with the story and narrowed by \"run\": the arrows move the highlight, Enter runs it.",
        show: menus::palette,
    },
    Story {
        path: "Patterns/Command palette/Two lines",
        doc: "Records as two-line rows: albums with a drawn cover, people with their picture, round, and a job with its icon on a tile.",
        show: menus::palette_two_lines,
    },
    Story {
        path: "Patterns/Command palette/Search results",
        doc: "A pasted run id no command holds: the app's own search finds the run, listed under the commands as a search lists it, each result's picture or icon on its tile and its quiet fact at the end.",
        show: menus::palette_search_results,
    },
    Story {
        path: "Patterns/Command palette/See all",
        doc: "The app's search with a full results page: the list ends in a row that goes there with what was typed, standing at the list's foot.",
        show: menus::palette_see_all,
    },
    Story {
        path: "Patterns/Command palette/Search failed",
        doc: "The search for juniper failed: the palette says so in the server's words over a Retry row that Enter takes, never that no command matches, and no result is listed.",
        show: menus::palette_search_failed,
    },
    Story {
        path: "Patterns/Command palette/Summaries",
        doc: "A summary at each row's end in the code face: how long a job last ran, how many jobs a project holds; one saying something is missing in the critical ink.",
        show: menus::palette_summaries,
    },
    Story {
        path: "Patterns/Command palette/Chooser",
        doc: "The palette as a chooser of runs: second lines and a hint in status inks, and a run that cannot be chosen saying why.",
        show: menus::palette_chooser,
    },
    Story {
        path: "Patterns/Command palette/Verbs and kinds",
        doc: "Rows that do and are different things: a verb per group, a kind per row, and the foot with the app's mark, the active row's verb beside Enter and the keys that open it.",
        show: menus::palette_verbs_and_kinds,
    },
    Story {
        path: "Patterns/Command palette/Wide chooser",
        doc: "A wider palette as a chooser: a line over the search saying what is chosen, rows whose words wrap whole, and jobs named by their codes.",
        show: menus::palette_wide_chooser,
    },
    Story {
        path: "Patterns/Command palette/Refused",
        doc: "A command the app refused: the palette stays open and says why under its rows until the query changes.",
        show: menus::palette_refused,
    },
    Story {
        path: "Patterns/Activity list",
        doc: "What happened, newest first: the unread on a wash with a dot, a way to act on one, the day's heading over its items.",
        show: parts::activity_list,
    },
    Story {
        path: "Patterns/Bar list",
        doc: "Labeled bars of shares, the chosen one in the primary color, each value as a percent and the counts behind it.",
        show: parts::bar_list,
    },
    Story {
        path: "Patterns/Board",
        doc: "A board's cards from the barest to the fullest: a title alone; a code, labels and a comment count; one overdue with its checklist and menu; one due today; one finished, whose date is never overdue; and the chosen one, edged and ringed in primary.",
        show: board::board_cards,
    },
    Story {
        path: "Patterns/Board/Columns",
        doc: "Three columns: Backlog empty, its words in a dashed box; Ready; and In progress past its limit of two, its count a warning. A card drags by the pointer or from the keyboard by its grip (Space or Enter picks it up, the arrows carry it between cards and columns, Space or Enter lets it go, Escape puts it back); a column drags by its head or by its grip. Add item stands under each column's cards.",
        show: board::board_columns,
    },
    Story {
        path: "Patterns/Board/Lanes",
        doc: "A board in lanes, one per project: the columns' heads in a row over them, staying in view as the board scrolls down; each lane's head with its fold button, its title and its count, then a cell per column; larkspur folded.",
        show: board::board_lanes,
    },
    Story {
        path: "Patterns/Board/Locked and chosen",
        doc: "Done locked, so no card leaves or lands in it and its cards draw no grip; a card locked in place in In progress; and the chosen card, its item open, edged and ringed in primary.",
        show: board::board_locked,
    },
    Story {
        path: "Patterns/Board item panel",
        doc: "HRB-142 in full: the head with its column and labels, the description, fields, checklist and activity; each box ticks its step.",
        show: frame::board_item_panel_story,
    },
    Story {
        path: "Patterns/Board item panel/Checklist",
        doc: "The checklist alone: two of four steps done, the bar half full; each box ticks its step.",
        show: frame::board_checklist_story,
    },
    Story {
        path: "Patterns/Board item panel/Read only",
        doc: "A checklist no one can tick: the steps at the disabled opacity, out of the keyboard's reach.",
        show: frame::board_checklist_read_only_story,
    },
    Story {
        path: "Patterns/Banner",
        doc: "Banners across the top of a page in each tone: a server that does not answer, with Retry and a dismiss, a read-only upgrade, a new version to reload, and all jobs running.",
        show: parts::banner,
    },
    Story {
        path: "Patterns/Banner/Narrow",
        doc: "The same banners 320 wide, as on a phone: the words wrap rather than being cut, and the actions and the dismiss move under them, at the end; the new version with the app's own icon.",
        show: parts::banner_narrow,
    },
    Story {
        path: "Patterns/Problem",
        doc: "A failure said for a person, the raw message folded away under the technical details, its machine words on code chips; an api that did not answer with Try now, and a warning with a way forward.",
        show: parts::problem,
    },
    Story {
        path: "Patterns/Description list",
        doc: "Facts as terms and values: side by side in two columns with a missing value and a wide fact, in a line, numeric values with their figures at one width, terms as wide as the longest, small, and stacked with values changed in place.",
        show: parts::description_list,
    },
    Story {
        path: "Patterns/Phone number",
        doc: "A phone number as a value: written as given in tabular figures after a phone glyph, and a link that calls it (its tel: address, separators taken out), named Call and the number; one drawn plain, and numbers as a description list's facts.",
        show: codes::phone_number,
    },
    Story {
        path: "Patterns/Code readout",
        doc: "A short code to read out or type by hand: large in the code face, spaced and in groups, its label over it with a button that copies it, a note under it; at the hero size on a tile, expired beside a fresh one, and long codes wrapping by group.",
        show: codes::code_readout,
    },
    Story {
        path: "Patterns/Countdown",
        doc: "The time left before a deadline: a bar that empties from start to end and the time as a clock writes it, critical in its last ten seconds and quiet once the time is up; and a small ring before the time. Each held still at a moment.",
        show: codes::countdown,
    },
    Story {
        path: "Patterns/Alert ticker",
        doc: "The latest alerts in one strip, one at a time: a dot in the alert's tone (breathing for a critical one, hollow for a quiet one), its words cut with an ellipsis, when it happened and its place at the end. Running, it moves on every five seconds, the next sliding in, and holds under the pointer; as buttons, the one shown is pressed; with no alerts it says so.",
        show: wall::alert_ticker,
    },
    Story {
        path: "Patterns/Freshness",
        doc: "How fresh a reading is against a fixed now: Live and breathing just in, seconds ago, quieter and hollow once stale, in the warning tone once lost, hours and days, and no data; the time of the reading in its tooltip. Then the thresholds an app sets for a slower feed.",
        show: wall::freshness,
    },
    Story {
        path: "Patterns/Status wall",
        doc: "A wall of data sources for a screen across a room: each tile its kind and name, its status as a word with a dot, its latency, a line of detail, its freshness and its latency over time along the foot. Up in good, degraded in warning, down in critical and pulsing, unknown with no color, a dashed edge and a hollow dot. Tiles that are buttons ring the one picked; tiles that are links take the wall's widest size.",
        show: wall::status_wall,
    },
    Story {
        path: "Patterns/Status wall/Fill and columns",
        doc: "A few tiles in a wide room keep the empty places at the row's end, or with fill share the row; columns sets at most so many tiles to a row, each at least its share of it; detail_lines lets a detail take more lines before it is cut.",
        show: wall::status_wall_fill,
    },
    Story {
        path: "Patterns/Kiosk",
        doc: "The frame of a wall for a screen across a room, with nobody at a keyboard: no rail and no top bar, only a head with the mark, the title and a large clock over a stage that takes all the room left.",
        show: wall::kiosk_frame,
    },
    Story {
        path: "Patterns/Kiosk/Wall",
        doc: "A whole wall: quiet actions before the clock, counters under the head as many to a row as fit, the stage with the sources' status wall beside it scrolling by itself, and the alert ticker along the bottom.",
        show: wall::kiosk_whole,
    },
    Story {
        path: "Patterns/Kiosk/Narrow",
        doc: "The same wall in a phone's room: padding and gaps of 12, the clock smaller, the counters two to a row, the sources under the stage, and the frame scrolling down, never sideways.",
        show: wall::kiosk_narrow,
    },
    Story {
        path: "Patterns/Kiosk/Room",
        doc: "The frame with the room scale: on a screen 1920 by 1080 or larger everything grows with it, a quarter more at 1920 by 1080 and two and a half times at 3840 by 2160; a smaller window keeps the page's own size.",
        show: wall::kiosk_scaled,
    },
    Story {
        path: "Patterns/Service notice",
        doc: "A notice of trouble on a line, as a traffic page lists them: folded, its kind's mark, the stretch and its times; unfolded, what happens, the lines and the stations it may touch and the links out, each saying it opens another site. Then one of each kind: an incident with no end yet, work under way and planned work.",
        show: wall::service_notice,
    },
    Story {
        path: "Patterns/Departure board",
        doc: "A station's departures as its board shows them: the time, the line, where it goes, how it runs, the track and where it calls, under a head with the clock. A cancelled, late, replaced or moved departure is said in the warning color with its mark, and what it means takes the place of its stops. Narrow, each row's stops or note go under where it goes; empty, the board says so; large, for a wall.",
        show: wall::departure_board,
    },
    Story {
        path: "Patterns/Departure board/Tones and fit",
        doc: "Departures with a tone of their own: a warning one in warning-ink with its mark even on time, a critical one in critical-ink with its mark pulsing, each with its own word. Then a board fitted to its height on a wall: only the rows that fit, and how many more.",
        show: wall::departure_board_tones,
    },
    Story {
        path: "Patterns/Task card",
        doc: "One task on a board: what it is and its id, its state as a chip in its tone, how long it has run at the head's end, a line from who does it to what it is done to with their track glyphs, its facts and a row of actions. Cancel asks first, in a dialog whose Cancel says Keep. Then every state, and the task chosen.",
        show: wall::task_card,
    },
    Story {
        path: "Patterns/Track card",
        doc: "One tracked thing, densely: its glyph in its affiliation's color turned to its heading, its name and id, its freshness at the head's end, and under them its affiliation as a chip with a dot in its color, the states it is in as chips and a quiet line of its speed and heading. Then the card chosen, edged and ringed in primary, and cards unframed as a list's rows.",
        show: wall::track_card_story,
    },
    Story {
        path: "Patterns/Track card/Glyphs",
        doc: "What a track is, as the map draws it: its kind's shape (a hull, an arrowhead, a box with a point, a ring round a dot for a sensor, a body between two panels for a satellite, a triangle for anything else) filled in its affiliation's color and turned to its heading. Every kind in every affiliation, the three sizes, a glyph turned through a circle, and glyphs in the ink around them.",
        show: wall::track_glyphs,
    },
    Story {
        path: "Patterns/Track card/Several",
        doc: "Cards of a few tracks in two columns: a sensor led by its picture, a ferry gone quiet (stale), a contact lost for minutes, and a simulated aircraft.",
        show: wall::track_cards_several,
    },
    Story {
        path: "Patterns/Track card/Change affiliation",
        doc: "A pending track whose affiliation chip is a menu of the five affiliations, each with its dot: choosing one judges it, and the glyph and chip follow. The whole card is one control: Tab reaches it, then the chip, and pressing it picks it.",
        show: wall::track_card_judge,
    },
    Story {
        path: "Patterns/Track roster",
        doc: "The harbor watch's tracks as one list: unframed track cards under their affiliations' heads, friend first, each head a dot in its color, its name and its count, a press folding its group. The bar holds a search over the names and ids (reached by /), the count and a sort menu (Name, Affiliation, Kind, Last heard), and under them filters on the affiliation, the kind and the states. A press picks a track; each card's affiliation is a menu of the five.",
        show: wall::track_roster_list,
    },
    Story {
        path: "Patterns/Track roster/Selected",
        doc: "A contact picked, as a press on the map picks it: its row drawn as the table's chosen row.",
        show: wall::track_roster_selected,
    },
    Story {
        path: "Patterns/Track roster/Filtered",
        doc: "Filtered to the hostile and unknown tracks, the count saying how many are shown.",
        show: wall::track_roster_filtered,
    },
    Story {
        path: "Patterns/Filter chip",
        doc: "Chips not yet set: each offers its facet with a chevron on the field's ground, and opens the facet's values: one to pick, headed by Any, or several to tick.",
        show: filters::chip_unset,
    },
    Story {
        path: "Patterns/Filter chip/Set",
        doc: "Chips set to one value, to two, and to more than two, which says the first and how many more, on the accent's wash with a remove button; and one with an icon before its facet.",
        show: filters::chip_set,
    },
    Story {
        path: "Patterns/Filter chip/Open",
        doc: "A single choice open: Any unsets the filter, and picking a state closes the menu.",
        show: filters::chip_open,
    },
    Story {
        path: "Patterns/Filter chip/Several",
        doc: "Several choices open: each person is ticked or unticked, and the menu stays open.",
        show: filters::chip_several,
    },
    Story {
        path: "Patterns/Filter chip/Search",
        doc: "A long list of values: past eight the menu holds a search over them, and the ticked ones lead it as it opens.",
        show: filters::chip_search,
    },
    Story {
        path: "Patterns/Filter bar",
        doc: "Nothing set: the bar is the one button that adds a filter, Filter in the quiet ink.",
        show: filters::bar_empty,
    },
    Story {
        path: "Patterns/Filter bar/Set",
        doc: "A filter of each kind set, each chip saying its field, how it compares and its value, with plus and Clear all after them.",
        show: filters::bar_set,
    },
    Story {
        path: "Patterns/Filter bar/Fields",
        doc: "The menu of fields open; choosing one adds its filter and opens its editor. Past eight fields it holds a search.",
        show: filters::bar_fields,
    },
    Story {
        path: "Patterns/Filter bar/Editing",
        doc: "A set's editor: any of or none of, over its values to tick.",
        show: filters::bar_editing,
    },
    Story {
        path: "Patterns/Filter bar/Range",
        doc: "A date range's editor: between, after or before, with the two days of the range.",
        show: filters::bar_range,
    },
    Story {
        path: "Patterns/Filter bar/Bound",
        doc: "A number's editor: at least, at most or between, its field saying the unit; Enter closes it.",
        show: filters::bar_bound,
    },
    Story {
        path: "Patterns/Filter bar/Long list",
        doc: "A set too long to scan, its values narrowed by the search over them, the ticked ones leading.",
        show: filters::bar_long_list,
    },
    Story {
        path: "Patterns/Playback timeline",
        doc: "Live: the playhead at the live edge over six hours of the harbor watch's activity; drag back, step, or press the axis to look back. With the playhead focused, the arrows move a minute (with Shift a tick), Page Up and Page Down ten, Home to the start and End back to live.",
        show: wall::playback_live,
    },
    Story {
        path: "Patterns/Playback timeline/Playing back",
        doc: "Played back to two hours ago: the time it shows in the readout, the activity before it in the primary color, Live to return.",
        show: wall::playback_back,
    },
    Story {
        path: "Patterns/Playback timeline/Days",
        doc: "Two days with no activity strip: the ticks name the day at midnight and the hours between.",
        show: wall::playback_days,
    },
    Story {
        path: "Patterns/Detail pane",
        doc: "One thing's detail in a side panel's tab: titled sections of a sentence, the facts and whatever else the thing shows, then its verbs. Each section's terms share one column, as wide as its longest term or as set; a rule under every section but the last.",
        show: frame::detail_pane_story,
    },
    Story {
        path: "Patterns/Download button",
        doc: "A button that downloads something for keeping: idle, n of m or a share with a cancel and a pause, paused, and kept; a kept copy removed in two presses, a failed try's reason on hover, and the icon alone when compact.",
        show: media::download_button,
    },
    Story {
        path: "Patterns/Data table",
        doc: "The one table: forty runs sorted by rows, with check boxes and the selection bar; a list; and an empty table. Press a head to sort, drag its edge to resize, press a row to open it.",
        show: table::data_table,
    },
    Story {
        path: "Patterns/Data table runs",
        doc: "Cells written in runs of their own inks and faces: a formula with its joining word faint, and a rule with its operator in the code face.",
        show: table::data_table_runs,
    },
    Story {
        path: "Patterns/Data table cards",
        doc: "The rows as cards in a grid, each at least 240 wide: the bar's toggle between the table and the grid, the sort as a menu, a row's actions at its card's corner, and a chosen card ringed with every card's selection box at its other corner while any row is chosen; then a table whose row actions show only on the row pointed at.",
        show: table::data_table_cards,
    },
    Story {
        path: "Patterns/Data table row actions",
        doc: "A row's own actions shown on every row: Retry as a small ghost button with its label, Cancel as an icon, shut and faded once the run has ended, its reason in its tooltip; the rest behind the menu. Stacked, the same actions stand on each card's title line before its menu.",
        show: table::data_table_row_actions,
    },
    Story {
        path: "Patterns/Data table tree",
        doc: "Rows with children: runs under their jobs under their projects, each level indented 20 with the chevron that opens it, harbor open; a branch's box takes every row under it and is mixed while some are chosen. The arrows move along the rows and Home, End, PageUp and PageDown reach along them; Right opens a branch, Left closes it or moves to its parent. Then each person's tokens, loaded as their row first opens, the control a spinner while they come and named for its person (Show the tokens of ada); a load that failed says so under its branch with Try again.",
        show: table::data_table_tree,
    },
    Story {
        path: "Patterns/Data table tree stacked",
        doc: "A tree stacked as cards, as a listed list and as a compact list: each row's control after its indent, 20 a level; listed, every line starts where its title does; sync-inventory's runs refused, said under it with Try again in the two lists (the web's cards leave the line out); run_4119 chosen, its box ticked before its title, its card ringed in the chosen paint and its listed rows on the chosen ground.",
        show: table::data_table_tree_stacked,
    },
    Story {
        path: "Patterns/Data table stacked card",
        doc: "Jobs stacked as labeled cards and as a compact list: each led by its project over its code, a lead taller than the title's line that stands at its own height, the job the title on the line's middle, its state and its rows at the line's end before the menu, and on a card each line's value 12 after the column of names.",
        show: table::data_table_stacked_card,
    },
    Story {
        path: "Patterns/Data table stacked free title",
        doc: "Exports stacked as labeled cards and as a compact list, each title free (StackTitle::Free): a name wraps over as many lines as it takes with its code under it, never cut, and the card grows with it; a cover the app draws (a Cell::Slot lead) stands at its own height before it; the state and the menu stand at the top of the title's line.",
        show: table::data_table_stacked_free_title,
    },
    Story {
        path: "Patterns/Data table loading and failed",
        doc: "The table's own loading and failed looks: placeholder rows under the heads while the first rows come, the bar keeping its search and counting nothing; three after the last row while more come; and a failed read in place of the rows, headed by what the server answered, its diagnostic and problem under it, Try again showing the placeholder rows while it reads.",
        show: table::data_table_loading,
    },
    Story {
        path: "Patterns/Item card",
        doc: "The card for one thing: a picture over its words, an icon before its title, a title cut short; a code, a status that wraps, three lines of description and facts in columns; a chosen card with its menu; and a card whose code is its title.",
        show: table::item_card,
    },
    Story {
        path: "Patterns/Files",
        doc: "A file's contents drawn for its kind: a CSV as a table of its first rows, text and code as their lines numbered under the name, and a kind with no preview saying so.",
        show: parts::files,
    },
    Story {
        path: "Patterns/Form bar",
        doc: "A form's actions at its end, a note at its start.",
        show: parts::form_bar_story,
    },
    Story {
        path: "Patterns/Save bar",
        doc: "The bar at a page's foot while edits are unsaved: how many, Discard and Save; then the same while the save is on its way.",
        show: parts::save_bar,
    },
    Story {
        path: "Patterns/App bar",
        doc: "The frame's top bar alone, for a screen without the shell: the mark, the trail and the actions.",
        show: parts::app_bar,
    },
    Story {
        path: "Patterns/Settings dialog",
        doc: "The settings every app has, as one dialog over the page, open with the story: its sections, the appearance rows every app shares, and the footer that resets a section and closes.",
        show: settings::settings_dialog,
    },
    Story {
        path: "Patterns/Settings dialog/Search",
        doc: "The settings open on a search: the column keeps the sections with a match, the pane the matching rows of the one shown, under its lead and over its foot.",
        show: settings::settings_search,
    },
    Story {
        path: "Patterns/Side panel",
        doc: "The panel at the page's end: its tabs in the head, 48 clear for the shell's toggle. When the labels do not fit and every tab has an icon, each tab stands as its icon; without icons the labels scroll.",
        show: frame::side_panel_story,
    },
    Story {
        path: "Patterns/Side panel/Heads",
        doc: "A panel with one tab, headed by its label as the panel's title or by a strip of one; and a strip with the add and more buttons at its end and a close on each tab.",
        show: frame::side_panel_heads,
    },
    Story {
        path: "Patterns/Side panel/Left",
        doc: "A panel an app sets beside its page with side: left at the page's start, its edge and resize edge at its end; right and held still with resizable off; and a width the app holds between min_size and max_size.",
        show: frame::side_panel_placed,
    },
    Story {
        path: "Patterns/Status line",
        doc: "The foot strip: a note at the start and facts at the end in at most 70 percent of the line, each fact whole; one with no room left drops out of sight whole, from the end, and a fact alone in a strip too narrow for it has its value cut short.",
        show: frame::status_line_story,
    },
    Story {
        path: "Patterns/Status line/Server",
        doc: "The server the app talks to as one fact at the end: a dot in its state's color, pulsing while the app asks, and its name; while it is neither well nor being asked, the state's words after the name in its ink, the server menu's words and colors.",
        show: frame::status_line_server,
    },
    Story {
        path: "Patterns/Shell",
        doc: "The frame every app has: the rail of its places, the top bar with the trail, the page, and the status line across the bottom. Press a place to go there.",
        show: frame::shell,
    },
    Story {
        path: "Patterns/Shell/No foot",
        doc: "A frame whose app reports no live state gives no foot: there is no strip and no foot row, the account stands at the rail's own foot and the page reaches the bottom edge. Then the rail narrowed to its icons by the shell's rail mode, its mark widening it.",
        show: frame::shell_no_foot,
    },
    Story {
        path: "Patterns/Shell/Rail hidden",
        doc: "The rail hidden by the shell's rail mode, for a work page with panes of its own: out of the frame at every width, the menu button at the top bar's start opening it as the drawer.",
        show: frame::shell_rail_hidden,
    },
    Story {
        path: "Patterns/Shell/Stated trail",
        doc: "A page in the shell states its trail for the top bar, which draws the places above the page, each a link and a chevron after the last; a bar's own trail ending at the place above.",
        show: frame::shell_stated_trail,
    },
    Story {
        path: "Patterns/Shell/Keyboard shortcuts",
        doc: "The shell's shortcuts dialog, opened on ?: every key bound with a label, grouped, a sequence's two presses with then between, then the keys the app answers itself.",
        show: frame::shell_shortcuts,
    },
    Story {
        path: "Patterns/Shell/Screen panel",
        doc: "A screen hands the shell its side panel: the chosen run's details as the right column (a sheet below 1024), the screen holding whether it is open, so choosing a row opens it on that run; the toggle in the window's corner is named for the run.",
        show: frame::shell_screen_panel,
    },
    Story {
        path: "Patterns/Rail drops",
        doc: "A rail whose places take drops: drag a song's row onto a playlist, the row ringed while the song is over it, and the drop said once let go.",
        show: media::rail_drops,
    },
    Story {
        path: "Patterns/Log view",
        doc: "A service's log on the terminal ground: lines numbered, time, level and source in columns, levels inked, the fields after the text; following, it keeps the newest line in view.",
        show: parts::log_view,
    },
    Story {
        path: "Patterns/Log view console",
        doc: "A log as a console, after sokkel-ui's LogView bar: Clear, Collapse folding repeats into one line with a count, a filter that hides the lines that miss it, and a toggle for each level with its count; and a log whose levels and filter leave no line, which says so.",
        show: inspector::log_console,
    },
    Story {
        path: "Patterns/Log view marked",
        doc: "A log searched without filter: every line stays, the query's matches marked on the terminal's accent, in any case, an error line's too.",
        show: parts::log_view_marked,
    },
    Story {
        path: "Patterns/Component section",
        doc: "One component of what an inspector shows, after sokkel-ui's ComponentSection: folded, open and turned off by its box, each with its icon and its more menu.",
        show: inspector::component_section,
    },
    Story {
        path: "Patterns/Component section/In an inspector",
        doc: "A lighthouse's inspector built from component sections of property rows: its transform as vectors, a beam light turned on and off from outside with a scrubbed range and an editable intensity, the foghorn's audio source, and the sky folded.",
        show: inspector::component_inspector,
    },
    Story {
        path: "Patterns/Reference field",
        doc: "A field that points at one asset of a scene, after sokkel-ui's ReferenceField: its icon and name, a button that clears it and a pick button that opens a search list of the kinds it takes; one pointing at nothing, a texture chosen, a clip in an extra small row, and one turned off.",
        show: inspector::reference_field,
    },
    Story {
        path: "Patterns/Reference field/Search",
        doc: "A reference field whose list comes from a search the app answers, after sokkel-ui's ReferenceField with loadOptions: the story answers each query from the harbor's assets, narrowed to prefabs.",
        show: inspector::reference_field_search,
    },
    Story {
        path: "Patterns/Reference field/From an asset grid",
        doc: "Assets dragged from a grid onto reference fields, after sokkel-ui's story of the same name: drag gulls onto the clip or Skiff onto the target; each field takes only its own kind, its edge dashed and saying what dropping sets while one is over it.",
        show: inspector::reference_field_from_assets,
    },
    Story {
        path: "Patterns/Schema form/Widgets",
        doc: "The built-in widgets a schema picks, after sokkel-ui's SchemaForm Widgets story: a list of three numbers a vector, a color with x-alpha a color field with its alpha, a bounded number with x-widget slider an editable slider, and x-widget reference a reference field narrowed to x-accept.",
        show: inspector::schema_form_widgets,
    },
    Story {
        path: "Patterns/Schema form/Widgets inline",
        doc: "The beam light's widgets as an inspector's rows: the slider editable beside its value, the range scrubbed by its label.",
        show: inspector::schema_form_widgets_inline,
    },
    Story {
        path: "Patterns/Schema form/Inline",
        doc: "A schema form as an inspector's rows, after sokkel-ui's SchemaForm with layout inline: a label beside each small control, each nested object a component section, a list of three numbers a vector, a color string a color field, a boolean a bare switch and an x-widget reference a reference field.",
        show: inspector::schema_form_inline,
    },
    Story {
        path: "Patterns/Schema form/Unchecked",
        doc: "A pattern the checker cannot read leaves the value unchecked: the banner over the fields says the form cannot be sent, the pattern and why as its detail, and the form is blocked.",
        show: inspector::schema_form_unchecked,
    },
    Story {
        path: "Patterns/Markdown",
        doc: "A note written in markdown at a message's scale: a heading, paragraphs with bold, italic and code, and both kinds of list.",
        show: parts::markdown,
    },
    Story {
        path: "Patterns/Markdown link labels",
        doc: "Links between notes by a note's path, each shown by the words links.label gives, the note's title: with a heading the title and the heading; a link with words of its own keeps them; a note with no title keeps its path; an embed drawn as its framed link shows the title too. Under it the same text without labels.",
        show: parts::markdown_link_labels,
    },
    Story {
        path: "Patterns/Markdown mentions",
        doc: "Mentions drawn as chips in the primary wash, one of the reader in the warning wash; each opens the person. An @ that names no one, and one in code, stay text.",
        show: parts::markdown_mentions,
    },
    Story {
        path: "Patterns/Markdown footnotes and images",
        doc: "Footnote references as raised numbers in the order they are first referred to, side by side with a gap, their notes in a numbered list at the end, each with its link back; a reference to a note no one wrote stays as written. An image at its own size, at most the view's width; with images off, its alt text and address.",
        show: parts::markdown_footnotes,
    },
    Story {
        path: "Patterns/Markdown at a line",
        doc: "A long page opened at a line of its source, as a check naming `notes/runbook.md:17` opens it: the block written there is scrolled into view, marked for a moment and given the focus.",
        show: parts::markdown_at_line,
    },
    Story {
        path: "Patterns/Markdown streaming and parts",
        doc: "The app's own parts drawn where the text marks them, one on its own line and one in a sentence drawn under it; a streaming answer with its caret after the last words.",
        show: parts::markdown_streaming,
    },
    Story {
        path: "Patterns/Markdown raw HTML",
        doc: "Raw HTML shown as typed, and with allowHtml read and sanitized: the marks markdown has drawn as its own, a script dropped, other elements their words.",
        show: parts::markdown_html,
    },
    Story {
        path: "Patterns/Markdown allowed HTML",
        doc: "Allowed HTML drawn in markdown's own looks: mark highlighted, br a line break, blockquote a quote, input checkboxes a task's boxes, table a table, pre a code block; an element markdown has no look for is its words, a block element's a block of its own.",
        show: parts::markdown_html_blocks,
    },
    Story {
        path: "Patterns/Docs/Untrusted text",
        doc: "Text held to the app's rules: images as text, only listed schemes live, headings moved down, code on a wash.",
        show: parts::markdown_untrusted,
    },
    Story {
        path: "Patterns/Docs/From a tree",
        doc: "A note drawn from its tree, as a server reads it once: a callout, a link between notes, a tag, a highlight and words that stay words.",
        show: parts::markdown_tree,
    },
    Story {
        path: "Patterns/Windowed pane",
        doc: "A pane whose content opens near full screen in a window, a reference beside it there; the pane keeps its own copy.",
        show: parts::windowed_pane,
    },
    Story {
        path: "Patterns/Inline code",
        doc: "A one-line value in the code face on a faint wash, in each tone, bare, small, and cut short where it runs past its room.",
        show: parts::inline_code,
    },
    Story {
        path: "Patterns/Page header",
        doc: "A page's head: its title with a count or a code, a description, and the page's actions at the end of the row.",
        show: page::page_header,
    },
    Story {
        path: "Patterns/Page header/Trail",
        doc: "A page's head with the places above it small over the title, a back button, an aside and a lead; a code standing as the title; a long title kept to one line.",
        show: page::page_header_trail,
    },
    Story {
        path: "Patterns/Page header/Items",
        doc: "A page's head whose items fold, from the last, into More as the header narrows, the primary filled with its related ways, a lead before them; below 512 they wrap under the title.",
        show: page::page_header_items,
    },
    Story {
        path: "Patterns/Page header editable",
        doc: "A page's head whose title and description are edited where they stand, the count beside the title.",
        show: page::page_header_editable,
    },
    Story {
        path: "Patterns/Page state",
        doc: "What a page shows in place of its content: loading, a refused read with its problems (a part's heading), no answer, a part refused, and empty.",
        show: page::page_state,
    },
    Story {
        path: "Patterns/Page state/Narrow",
        doc: "A refused read 360 wide: a long problem wraps under its own words, its disc hanging in the list's start.",
        show: page::page_state_narrow,
    },
    Story {
        path: "Patterns/Section",
        doc: "A titled part of a page with its meta, description and actions, and people on its lines.",
        show: parts::sections,
    },
    Story {
        path: "Patterns/Sections/Critical",
        doc: "A failed run, as sokkel-ui's story of the same path: the critical box says what went wrong, a rule across its top and a warning mark before its title, with Retry; under it the run on the graph's dot grid.",
        show: parts::sections_critical,
    },
    Story {
        path: "Patterns/Section/Tones",
        doc: "A section marked critical (its mark and its rule) and one whose body is a graph's dot grid, boxed and flat.",
        show: parts::section_tones,
    },
    Story {
        path: "Patterns/Section/Narrow",
        doc: "A section's head where the room is short: the meta drops under the title, and the actions go under it, from the end.",
        show: parts::section_narrow,
    },
    Story {
        path: "Patterns/Section/Fill",
        doc: "A section that takes the height it is given, its body scrolling inside the box.",
        show: parts::section_fill,
    },
    Story {
        path: "Patterns/Segmented",
        doc: "One choice among a few options, all in view, in each of its four looks.",
        show: inputs::segmented,
    },
    Story {
        path: "Patterns/Segmented options",
        doc: "Segmented's sizes, sm and md (a grid two wide on a phone), options with icons, icon-only options as wide as their icon, a hint on an option that is not off, an off option with its reason, and the whole control disabled.",
        show: inputs::segmented_options,
    },
    Story {
        path: "Patterns/Split pane",
        doc: "Two panes side by side, the rule between them dragged to share the room.",
        show: parts::split_pane,
    },
    Story {
        path: "Patterns/Stat",
        doc: "Key figures in a row, each a stat ruled from the next; plain stats (the first large) with a dot, a unit, a change and a trend; and tiles, one emphasized, two of them controls.",
        show: parts::stats,
    },
    Story {
        path: "Patterns/Stat/Direction",
        doc: "A change's arrow: up for a rise, down for a change written with a minus or the minus sign a locale writes, across for a change the app says is flat, and down where the app says so and the written change does not.",
        show: parts::stat_direction,
    },
    Story {
        path: "Patterns/Tag chips",
        doc: "Tags in the code face, wrapping where they run out of room.",
        show: parts::tag_chips,
    },
    Story {
        path: "Patterns/Timeline",
        doc: "Events one under another, newest first: dots in their states' colors, or icons.",
        show: parts::timeline,
    },
    Story {
        path: "Patterns/Sub nav",
        doc: "The column beside a page: its title as a group label and an action at its end over the projects' tree. Its edge drags it between 192 and 400, steps it 16 with the arrows, Home and End to the ends, Enter or a double press back to 240; a drag well past the narrowest fades it and a release folds it, as does ArrowLeft at the narrowest, and the folded edge opens it again.",
        show: dashboard_controls::sub_nav,
    },
    Story {
        path: "Patterns/Sub nav/Search",
        doc: "A column with a search at its top in place of a title, an action beside it, named for a screen reader by its label and drawn at every width.",
        show: dashboard_controls::sub_nav_search,
    },
    Story {
        path: "Patterns/Tree",
        doc: "Folders that open and shut, one file chosen; a search keeps the rows that match and the folders above them.",
        show: parts::tree,
    },
    Story {
        path: "Patterns/Tree/Hierarchy",
        doc: "A scene's hierarchy choosing as an editor does: a press chooses a row alone, Cmd (Ctrl) adds one, Shift the run; a double-click or F2 renames a row in place, refusing a name already in the scene, and each row's hide and lock toggles show on hover and stay while set. Beside it, the same choice with checkboxes.",
        show: assets::hierarchy,
    },
    Story {
        path: "Patterns/Tree/Lazy",
        doc: "A hierarchy too large to hand over at once: each level loads the first time it is opened, a loading row under it meanwhile; a refused level offers to try again and an empty one says so. Beside them, a search over every place answers with each match and its trail.",
        show: trees::lazy,
    },
    Story {
        path: "Patterns/Tree/File tree",
        doc: "A vault's folders and notes: a press on a folder opens it, each row has a menu from its button or a right-click, and a note moves into another folder by a drag or with Alt (Option) and the arrows, the move said to a screen reader.",
        show: trees::files,
    },
    Story {
        path: "Patterns/Tree/Long labels",
        doc: "Sheets whose names run past the row: cut at their end, or before their tail so the sheets stay told apart; a cut label gives its whole name on hover.",
        show: trees::long_labels,
    },
    Story {
        path: "Patterns/Tree/Scoped",
        doc: "The places a form may be filled in for: those outside its assignment are shut, quiet with the reason at their end and never chosen, though their branches still open.",
        show: trees::scoped,
    },
    Story {
        path: "Patterns/Asset grid",
        doc: "A project's assets as tiles: pictures where they have one, kind icons where not. A press chooses a tile alone, Cmd (Ctrl) adds one, Shift the run.",
        show: assets::grid,
    },
    Story {
        path: "Patterns/Asset grid/Tile",
        doc: "AssetTile alone, as the grid draws each asset: its kind's icon on a wash where it has no picture, its picture where it has one, and chosen.",
        show: assets::tile,
    },
    Story {
        path: "Patterns/Asset grid/List",
        doc: "The assets as a table's list, each with its picture 16 across or its kind's icon, and its kind; the switch goes back to tiles.",
        show: assets::list,
    },
    Story {
        path: "Patterns/Asset grid/Project",
        doc: "A project browser: the folders in a tree beside the assets. The bar holds kind filters as icons, a tile size and the view switch; a double-click or Enter opens an asset, and a tile drags out as an asset.",
        show: assets::project,
    },
    Story {
        path: "Patterns/Uptime bar",
        doc: "A service's last ninety days as a bar a day, the day pointed at said under it.",
        show: parts::uptime_bar,
    },
    Story {
        path: "Charts/Line",
        doc: "Lines over days, one per series with a legend; and a line with a wash under it and a shaded band.",
        show: charts::line,
    },
    Story {
        path: "Charts/Bars",
        doc: "Bars over jobs, the series side by side or stacked. Hover a category for its values.",
        show: charts::bars,
    },
    Story {
        path: "Charts/Sparkline",
        doc: "A small line with no axis, in a stat card or beside a row.",
        show: charts::sparkline,
    },
    Story {
        path: "Charts/Time range picker",
        doc: "The range a dashboard covers, held to the days a server keeps: none before Oct 1 or after today and at most 14 days, the longest span said beside the heading. The presets reaching further are turned off, faded and taking no press, the default ones named by the words.",
        show: dashboard_controls::time_range_limits,
    },
    Story {
        path: "Charts/Time range picker/Times",
        doc: "A custom span that starts and ends at a time of day, on the 12-hour clock: the trigger writes both ends with their times, and two time fields under the calendar hold them.",
        show: dashboard_controls::time_range_times,
    },
    Story {
        path: "Charts/Arranged dashboard",
        doc: "A dashboard the reader arranges: Edit puts a grip, a size menu and remove in each panel's head and the widgets over the grid; a panel dragged by its grip lands where the line shows, a widget dragged or pressed adds a panel. Cancel throws the edits away, Done keeps them.",
        show: parts::arranged,
    },
    Story {
        path: "Charts/Dashboard panels",
        doc: "The figures a dashboard reads at a glance: stat tiles inked by their thresholds with their trend behind, a gauge on an arc with its thresholds as a band, and bars lying down by job.",
        show: parts::dashboard_panels,
    },
    Story {
        path: "Charts/Bar gauge",
        doc: "Readings as bars against one scale, a row each: gradient bars fading in from the track and basic flat ones in the colors their thresholds give them, a missing reading's dash over an empty track with a long name cut short and figures its format writes, and the frame's subtitle, Info, stale mark, failed read with Retry and empty body. Each track is a meter named by its reading.",
        show: readings::bar_gauge,
    },
    Story {
        path: "Charts/Gauge panel",
        doc: "One reading on a dial, drawn as the chart's gauge kind: the arc on the grid's track in its threshold's color with the thresholds as a band outside it, one band in the dial's color without them, a label under the figure, a figure its format writes, the dash for no reading, and the frame's Info, stale mark and failed read. Laid as gauges, they stand two to a row under 672.",
        show: readings::gauge_panel,
    },
    Story {
        path: "Charts/Heatmap panel",
        doc: "Runs by hour and weekday, drawn as the chart's heatmap kind: Monday at the bottom or at the top, one token's ramp or three stepped, every sixth or fourth hour labeled, two figures for one pair summed with its scale left out and figures its format writes, the rows as a table in the chart's place, a failed read and an empty panel. Hover a cell for its edge and its figure.",
        show: readings::heatmap_panel,
    },
    Story {
        path: "Charts/Refresh control",
        doc: "Refreshing a dashboard: when it last did, refresh now, a pause while an interval is set, and the interval's menu; paused with the play button and the interval muted, and refreshing with its arrow turning.",
        show: readings::refresh_control,
    },
    Story {
        path: "Charts/Dashboard panels/Change",
        doc: "A stat panel's change beside its title while both fit whole, with what it is against; in a narrow tile under the title, what it is against cut short. Its arrow by the sign, or as the app says: across for a flat change.",
        show: parts::stat_panel_change,
    },
    Story {
        path: "Charts/Dashboard panels/Targets and links",
        doc: "Stat tiles toward a target, each meter under its value and the trend behind a quarter of the tile, one filled by its band; a tile that is one link, one that is one button with a menu of its own, and long titles on two lines, the rest cut short and said whole on hover.",
        show: parts::stat_panel_targets,
    },
    Story {
        path: "Charts/Dashboard panels/Lone points",
        doc: "A figure with none before or after it is a dot, as the line has nothing to join it to: a series with one month of figures, and one whose gaps leave months alone beside a whole line.",
        show: parts::lone_points,
    },
    Story {
        path: "Charts/Dashboard panels/States",
        doc: "Each way a panel stands apart from its data: a stat tile kept but stale, one whose read failed with Retry, a panel with no data for its range, one that failed with the raw message folded away and Retry, one kept but stale with since when in its head, and two still reading, dimmed under a sliding bar once the read has taken 300 ms.",
        show: parts::panel_states,
    },
    Story {
        path: "Charts/Time series",
        doc: "A time series panel's threshold scale drawn as dashed lines with their figures at their ends, a target with its label, steps held flat until the next reading on a fixed scale from 0 to 16, and one still reading, dimmed under a sliding bar. Each legend entry hides its series when pressed and emphasizes it while the pointer is over it.",
        show: time_series::time_series,
    },
    Story {
        path: "Charts/Time series frame",
        doc: "A time series panel's frame: a headline figure after the title, a stale mark with since when, a failed read with its technical details and Retry in the chart's place, the data view showing each series' figure at each time in the chart's place with Chart in the head to bring it back, and a legend as a table of each series' figures, each name a button that hides its series when pressed and emphasizes it while the pointer is over it.",
        show: time_series::time_series_frame,
    },
    Story {
        path: "Charts/Threshold legend",
        doc: "The key to a threshold scale, the same scale that inks a stat tile or draws a time series' threshold lines: as a list of swatches with each band's name and the range it covers, and as one bar with the values under the joins, each with a hatched swatch for no data.",
        show: time_series::threshold_legend,
    },
    Story {
        path: "Charts/Dashboard",
        doc: "Panels in a dashboard's grid: a time series of latency beside a panel holding an uptime bar.",
        show: parts::dashboard,
    },
    Story {
        path: "Charts/Dashboard/Figure",
        doc: "Panels with a headline figure in the head: the value, its unit, the change with its arrow inked by whether it is good, and what it is against, beside the title on one line, or under it where the two do not fit.",
        show: parts::dashboard_figure,
    },
    Story {
        path: "Charts/Dashboard/Rows",
        doc: "Rows grouping a dashboard's panels under a heading: one open, one collapsed saying how many panels it holds, one with an action at its head's end and its grid not dense, one the app holds closed. A press on a row's head, or Enter or Space on it, opens or collapses it; in a narrow column the title is cut short before the rule gives way.",
        show: parts::dashboard_rows,
    },
    Story {
        path: "Charts/Dashboard/Variables bar",
        doc: "The bar across a dashboard's top: two dropdown variables and a toggle as labeled chips, the range and the refresh at the end of its line; in a narrow column the chips wrap and the end takes a line of its own, still at its end.",
        show: parts::variables_bar,
    },
    Story {
        path: "Charts/Bars from rows",
        doc: "Bars drawn from rows and a spec: runs by job split by state and stacked, an average lying down, projects side by side in a set order, and states as shares of 100% in colors of their own.",
        show: chart_kinds::bars,
    },
    Story {
        path: "Charts/Lines and areas from rows",
        doc: "Lines and areas drawn from rows: an average per project, a sum filled under its line, states stacked as areas, and rows counted where no y is given.",
        show: chart_kinds::lines,
    },
    Story {
        path: "Charts/Pie and donut",
        doc: "Each category's share of the whole: a pie in a palette of three, and a ring with its total in the middle. Hover a slice for its figure and share.",
        show: chart_kinds::slices,
    },
    Story {
        path: "Charts/Heatmap",
        doc: "A cell per job and weekday shaded by its runs, its scale beside it; and a scale stepped through three tokens.",
        show: chart_kinds::heatmap,
    },
    Story {
        path: "Charts/Scatter",
        doc: "A point per run, rows moved against duration: fitted to the points, then by project and sized by retries; and a panel filtered to nothing.",
        show: chart_kinds::scatter,
    },
    Story {
        path: "Charts/Statuses, steps and marks",
        doc: "Run states each in its status color, and an app's own states in its kind colors; a threshold scale's steps after the first dashed across with their figures, a release marked down, and a target the value axis reaches.",
        show: chart_kinds::statuses_and_lines,
    },
    Story {
        path: "Charts/Legend",
        doc: "The legend beside each chart is made of buttons: a press, Enter or Space hides or shows a series, struck through and hollow while hidden, and hover or focus emphasizes it, the others blurred. A series, a slice or a scatter's group.",
        show: chart_kinds::legend,
    },
    Story {
        path: "Charts/Linked",
        doc: "Panels stacked on one shared axis of days, one per field: runs as bars, the slowest run as an area twice as tall, and failures hanging from their top. Moving over one points at the same day in all of them; a drag across them, a pinch or Ctrl and the wheel zoom them together, as does the slider under the last, which opens on the last three weeks.",
        show: stacked_charts::linked,
    },
    Story {
        path: "Charts/Candlestick",
        doc: "A candle per day of the queue's depth read every six hours: its body from where the day opened to where it closed, its wick from its low to its high, rises in the good tone and falls in the critical one, a moving average over five days, and a panel of the runs it took in, each in its candle's tone. It opens on the last seventy percent, with a slider under it. Then as bars, a tick left at the open and right at the close.",
        show: stacked_charts::candlestick,
    },
    Story {
        path: "Charts/Histogram",
        doc: "How long runs take, cut into bins on round edges: one series, projects laid over each other see-through, stacked in 25 s bins, and as shares of each bin. Hover a bin for its counts.",
        show: chart_axis_kinds::histogram,
    },
    Story {
        path: "Charts/Box plot",
        doc: "Each job's spread of durations: the quartiles' box, the median across it, whiskers to the furthest values within one and a half box heights and the outliers beyond; lying down by project in a color of its own. Hover a box for its figures.",
        show: chart_axis_kinds::boxplot,
    },
    Story {
        path: "Charts/Waterfall",
        doc: "A running total: each day's change rising or falling from where the one before ended, joined by a dotted line, then the total; rises, falls and the total in colors of their own.",
        show: chart_axis_kinds::waterfall,
    },
    Story {
        path: "Charts/Funnel",
        doc: "Runs through the pipeline, each stage as wide as its figure, with its share of the first written on it; the last stage in a color of its own.",
        show: chart_axis_kinds::funnel,
    },
    Story {
        path: "Charts/Bullet",
        doc: "Each job's success rate as a narrow bar across the bands it falls in, its target a tick: lying down in shades of the muted ink, and standing up with bands in tones.",
        show: chart_axis_kinds::bullet,
    },
    Story {
        path: "Charts/Step",
        doc: "Workers per pool, held flat until the hour they change, then a step; stacked with the area fading under the steps.",
        show: chart_axis_kinds::step,
    },
    Story {
        path: "Charts/Range",
        doc: "A band from the 10th to the 90th percentile of each day's durations with the median through it; two jobs smooth, a band each. Hover a day for the middle and its range.",
        show: chart_axis_kinds::range,
    },
    Story {
        path: "Charts/Fan",
        doc: "A forecast of runs a day: the history as a solid line, the median bridged from it through nested bands deepening inward, and the truth as dots; one named band with the median on its own.",
        show: chart_axis_kinds::fan,
    },
    Story {
        path: "Charts/Stream",
        doc: "Each project's time spent a band flowing through the fortnight, stacked about a middle line, placed by their dates; the jobs' average durations along the days. Hover a band to bring it forward.",
        show: chart_axis_kinds::stream,
    },
    Story {
        path: "Charts/Dual",
        doc: "Runs a day in bars on the left and the share that failed in a line on the right, the right axis' ticks lined up with the left's; the axes named, the right one fixed to 0 to 10%, with a dashed goal.",
        show: chart_axis_kinds::dual,
    },
    Story {
        path: "Charts/Radar",
        doc: "A spoke per category and a polygon per series: runs by job for each project, and harbor against a dashed target on five round rings with the other projects hidden. Hover a polygon for its figures.",
        show: radial_kinds::radar,
    },
    Story {
        path: "Charts/Rose",
        doc: "A wedge per category round a circle, as long as its figure: runs by weekday as one series with the weekend in a color of its own, and stacked outward by state. Hover a wedge for its figures.",
        show: radial_kinds::rose,
    },
    Story {
        path: "Charts/Gauge",
        doc: "One figure on a dial, colored by the step it reaches: a success rate as an arc, a ring, a half circle and bands from 80, the longest run on a needle over round figures, and a small figure with no label.",
        show: radial_kinds::gauge,
    },
    Story {
        path: "Charts/Rings",
        doc: "A ring per figure from the outermost in, each filling toward its share of the scale: each project's success rate from 80, and one ring alone with its figure at the chart's figure size.",
        show: radial_kinds::rings,
    },
    Story {
        path: "Charts/Nested rows",
        doc: "The rows grouped field by field: runs by project and job as a treemap, by project, job and state as a sunburst with failures in their own color, runs counted by who started them, and a treemap with one project hidden. Press a slice of the sunburst to open it as the middle, the middle to go back.",
        show: flow_kinds::nested,
    },
    Story {
        path: "Charts/Sankey",
        doc: "The rows flowing from stage to stage: runs from project to job to state, weighed by runs and colored by state at the end; and runs counted from who started them to their project. Hover a node or a band for its figure.",
        show: flow_kinds::flows,
    },
    Story {
        path: "Charts/Calendar",
        doc: "Each day shaded by its figure: November as a wall calendar, Monday first with each day's date; and three months of autumn with the weeks running across, each month named and edged.",
        show: flow_kinds::calendar,
    },
    Story {
        path: "Charts/Parallel",
        doc: "An upright axis per field and a line per row through its values: runs, duration and rows moved; and runs, job, duration and state by project, the labels on axes of their own, curved between them.",
        show: flow_kinds::parallel,
    },
    Story {
        path: "Maps/Map",
        doc: "A map with sites and routes in the chart colors. Drag to pan, scroll to zoom; with no tiles (in tests) it draws a graticule.",
        show: maps::map,
    },
    Story {
        path: "Maps/Tracks/Tracks",
        doc: "Tidevann's harbor watch: each track a symbol for its kind turned to its heading, in its affiliation's color over a soft glow, its label beside it where it is clear; the hostile contact pulses.",
        show: tracks::tracks,
    },
    Story {
        path: "Maps/Tracks/Trails",
        doc: "Each track's trail behind it, fading from nothing at its oldest end to its color, and the line on to where the track is drawn.",
        show: tracks::trails,
    },
    Story {
        path: "Maps/Tracks/Selected",
        doc: "One contact picked: ringed and filled in the selection color inside a halo that breathes, its label marked, its card beside it. Press another track to pick it.",
        show: tracks::selected,
    },
    Story {
        path: "Maps/Tracks/Dense",
        doc: "240 tracks on a busy day gathered into counted clusters, ringed in the hostile color where one holds a hostile track; press a cluster to zoom to where it falls apart.",
        show: tracks::dense,
    },
    Story {
        path: "Maps/Tracks/Zones",
        doc: "The areas the watch keeps, each in its tone: a wash, diagonal lines or nothing inside a solid or dashed edge, its label at its middle; the closed area picked, under the tracks.",
        show: tracks::zoned,
    },
    Story {
        path: "Maps/Tracks/Coverage",
        doc: "What sensors cover, under the tracks: each radar's cone a wedge from where it stands, turned to its bearing and opened to its width, fading out with distance to its range inside a faint edge. It answers no pointer.",
        show: maps::coverage,
    },
    Story {
        path: "Maps/Tracks/Range rings",
        doc: "Dashed circles at given distances round harbor, each written with its distance where the label bearing meets it.",
        show: maps::range_rings,
    },
    Story {
        path: "Maps/Tracks/Links",
        doc: "Lines between two positions in their tones over a casing: the radars along the great circle, each track to its objective straight and dashed, every one with its distance and bearing midway. The link under the pointer thickens; a press selects one, drawn in the selection color.",
        show: maps::links,
    },
    Story {
        path: "Maps/Effects/Glowing zones",
        doc: "Watched areas on a coast, each with a soft glow in its tone just outside its edge.",
        show: tracks::glowing_zones,
    },
    Story {
        path: "Maps/Effects/Radar sweep",
        doc: "A radar's beam turning round each cone once every four seconds, a bright edge with a glow fading behind it; a sector's beam crosses it from one side to the other. It holds still where motion is reduced.",
        show: maps::radar_sweep,
    },
    Story {
        path: "Maps/Effects/Flowing links",
        doc: "Two hundred links from home, each lifted into an arc, light running along each from its start to its end: more, faster and brighter the busier the link. It holds still where motion is reduced.",
        show: maps::flowing_links,
    },
    Story {
        path: "Maps/Choropleth",
        doc: "The regions shaded by their figure on a sequential scale, two with no figure hatched; the legend with its breaks, captions and no-data swatch, and the chosen region's card.",
        show: chart_kinds::choropleth,
    },
    Story {
        path: "Maps/Tracks/Follow",
        doc: "The map kept on a patrol as it moves, a step every two seconds: each step eased to, and a banner in its corner says what is followed, with a button that lets it go; dragging the map lets it go too. A narrow map's banner in the bottom right, its name cut short.",
        show: maps::follow,
    },
    Story {
        path: "Maps/Tracks/Go to",
        doc: "A field over the map that flies to a position written as latitude, longitude on Enter: empty, holding what is no position (marked and said under it), and in the bottom left holding a position.",
        show: maps::go_to,
    },
    Story {
        path: "Maps/Tracks/Ruler",
        doc: "From harbor to a contact: the ruler on, measuring between the two along the great circle, its chip over the line's middle saying the distance and the bearing from harbor. A press sets a new first point, the line follows the pointer to the next press, and Escape clears it. The pointer's position and a scale bar in the bottom left.",
        show: map_tools::ruler,
    },
    Story {
        path: "Maps/Tracks/Tools",
        doc: "The map's tools together: the ruler's button and the compass under the map's own buttons (the map draws north up, so the needle stays up), and the pointer's position in degrees, minutes and seconds with a scale bar in nautical miles.",
        show: map_tools::tools,
    },
    Story {
        path: "Maps/Controls/Note",
        doc: "A note in the map's top left saying what a press does, then which site is chosen once one is; on a narrow map a longer note wraps in the bottom right.",
        show: map_tools::note,
    },
    Story {
        path: "Maps/Controls/Area",
        doc: "A box drawn over harbor with its handles: a corner moves its two edges (past the opposite corner the box turns over), the middle moves it whole, by pointer or by the arrow keys on a focused handle, and Delete clears it. The area button among the map's controls draws a new one by a drag, or Enter in the middle of the view; the sites inside are drawn larger and counted in a note.",
        show: map_tools::area,
    },
    Story {
        path: "Maps/Controls/Circle area",
        doc: "The same with a circle round harbor, its center moving it and the handle on its edge, due east, setting its radius.",
        show: map_tools::circle_area,
    },
    Story {
        path: "Maps/Controls/Place search",
        doc: "A place search over the map beside the go-to field: what is typed goes to the story's own geocoder, the places it names are listed under the field, and choosing one flies there, framing the district or going to a site; a note in the bottom left says what was chosen.",
        show: map_tools::place_search,
    },
    Story {
        path: "Maps/Controls/Layer toggles",
        doc: "Two layers each shown or hidden by a button among the map's controls, pressed while the layer is shown: the sites shown, the patrol's route hidden. The layer's name is the button's tooltip.",
        show: map_tools::layer_toggles,
    },
    Story {
        path: "Maps/Basemap gallery",
        doc: "Every basemap as a preview tile with its name, three to a row, the one drawn ringed: a swatch picker, so the arrow keys move between them and choose.",
        show: map_tools::basemap_gallery,
    },
    Story {
        path: "Media/Track list",
        doc: "Songs or episodes: the number or a cover, the title over a second line, a quiet album column, the length in the code face, and the row's own actions. The current row marked, a speaker while it plays; a head over each disc of a set.",
        show: players::track_list,
    },
    Story {
        path: "Media/Reorderable track list",
        doc: "A playlist the listener orders: a row's grip drags it, the rest moving aside to show where it lands, and Escape puts it back; with the grip focused the arrows move it a place.",
        show: players::reorderable_track_list,
    },
    Story {
        path: "Media/Draggable track list",
        doc: "An album whose rows drag as a whole onto a target elsewhere, the title on a small card following the pointer; a press still plays the row.",
        show: players::draggable_track_list,
    },
    Story {
        path: "Media/Audio bar",
        doc: "The player along the foot of a screen as one line: what plays at the left, the transport over the position in the middle, the speed, the volume and the app's own controls at the right; a station, a book with skip buttons, and the two rows a narrow bar folds into.",
        show: players::audio_bar,
    },
    Story {
        path: "Media/Audio bar layouts",
        doc: "The bar dragged taller, in each of its layouts: rows, panel and stage, the waveform as the scrubber and the visualizer rising faintly behind the words.",
        show: players::audio_bar_layouts,
    },
    Story {
        path: "Media/Fullscreen player",
        doc: "The player's fullscreen view, a dark room in every theme: what plays at full size with a star, the lyrics shown in the visualizer's place from the corner's button, the waveform and the transport.",
        show: players::fullscreen_player,
    },
    Story {
        path: "Media/Lyrics",
        doc: "Timed lyrics follow the position, the line sung inked in the middle and the rest faint; a press on a line seeks there. Untimed lyrics read as a page, verse by verse.",
        show: players::lyrics,
    },
    Story {
        path: "Media/Chapter list",
        doc: "The chapters of a book or an episode: each start under its title in the code face, the length at the end, the chapter playing marked with the time left in it or a line along its foot; a press seeks to a chapter.",
        show: listening::chapter_list,
    },
    Story {
        path: "Media/Transcript",
        doc: "An episode's words as they are said, beside its chapters over the player: the line said inked and kept in the middle, the speaker written where the voice changes, each line under its time; a press on a line, a chapter or the bar seeks them all. The bar steps through chapters.",
        show: listening::transcript,
    },
    Story {
        path: "Media/Chapter timeline",
        doc: "A book in one file on the player: measured whole, the scrubber spans the book; on the chapter's timeline it spans the chapter playing, its times the chapter's own, and a seek comes back in the book's seconds.",
        show: listening::chapter_timeline,
    },
    Story {
        path: "Media/Sleep timer",
        doc: "A moon at the player's end that sets when playback stops: off, after minutes with the time left counting beside it, or at the end of the chapter or the episode.",
        show: listening::sleep_timer,
    },
    Story {
        path: "Media/Speak button",
        doc: "A button that reads a text aloud with audio the app fetches on the first press: waiting, loading, playing and failed, as an icon and with its words.",
        show: listening::speak_button,
    },
    Story {
        path: "Media/Queue",
        doc: "What plays next, in the order it plays: dragged into another order or taken out, and shuffle and repeat in the bar rearranging it with the song playing kept.",
        show: players::queue,
    },
    Story {
        path: "Media/Sound visualizer",
        doc: "A picture of what is playing, from levels the app hands it each frame: a spectrum, centered bars, an area and a wave; along a ramp of tokens, mirrored or colored by level; a ring with a cover in its middle, at rest, and faint behind a title.",
        show: media::sound_visualizer,
    },
    Story {
        path: "Media/Video player",
        doc: "A video's player: the picture the app paints at sixteen by nine on the terminal ground, a cue of the captions over it, and the controls along its foot: the position, the title, back, play and forward, the volume, the captions, the speed, the quality, picture in picture and full screen.",
        show: watching::video_player,
    },
    Story {
        path: "Media/Live video",
        doc: "A live feed in the player, such as a camera's: no length to seek along, so the controls say Live beside its name in the position's place and leave out the skips, play and the speed; once it runs they stay up, and a press on its picture does not pause it.",
        show: watching::live_video,
    },
    Story {
        path: "Media/Up next",
        doc: "What plays next, over the dimmed picture as a video ends: its artwork, its title and channel, the countdown to playing it by itself, Play now and Cancel.",
        show: watching::up_next,
    },
    Story {
        path: "Media/Video stats",
        doc: "How a video is playing, over its picture: the size, the bitrate, the link, the buffer and the frames dropped, the app's own facts after them, and its verdict in the title's place.",
        show: watching::video_stats,
    },
    Story {
        path: "Media/Channel row",
        doc: "The channel under a video: its picture and name over how many follow it, Follow turning to Following, and like, dislike, Share, Save, Download and More at the line's end, folding into More as the room runs out; large, it heads the channel's page.",
        show: watching::channel_row,
    },
    Story {
        path: "Media/Watch layout",
        doc: "A watch page: the player, what is under it, and what plays next beside both; in theater the player spans both columns and what plays next starts under it.",
        show: watching::watch_layout,
    },
    Story {
        path: "Presentation/Slide layouts/Title",
        doc: "A title slide on its stage: the kicker in the accent, the largest headline a slide draws, and a muted subtitle, set from the start edge and centered down the slide. The stage is dark in either scheme and the slide is laid out at 1024 by 576 and scaled to fit.",
        show: presentation::title,
    },
    Story {
        path: "Presentation/Slide layouts/Steps",
        doc: "Numbered steps at the second of four: the first taken on a raised tile, the second current with its tile in the accent, the rest dimmed.",
        show: presentation::steps,
    },
    Story {
        path: "Presentation/Slide layouts/Steps hidden",
        doc: "The steps still to come hidden in their places, so the list never moves as it fills.",
        show: presentation::steps_hidden,
    },
    Story {
        path: "Presentation/Slide layouts/Many steps",
        doc: "Six steps, drawn a size down so they fit, the fifth current.",
        show: presentation::many_steps,
    },
    Story {
        path: "Presentation/Slide layouts/Statement",
        doc: "One statement in the middle of the stage, as large as a headline.",
        show: presentation::statement,
    },
    Story {
        path: "Presentation/Slide layouts/Figure",
        doc: "A big number in the accent, the statement under it saying what it counts, and a muted detail.",
        show: presentation::figure,
    },
    Story {
        path: "Presentation/Slide layouts/Comparison",
        doc: "Before and after at the second of two steps: the after panel in, edged and labeled in the accent, the arrow between them.",
        show: presentation::comparison,
    },
    Story {
        path: "Presentation/Slide layouts/Comparison before",
        doc: "The same comparison at its first step: the before panel alone, the after panel keeping its place.",
        show: presentation::comparison_before,
    },
    Story {
        path: "Presentation/Slide layouts/Quote",
        doc: "A quotation: the mark in the accent, the words large, who said it under them, the name strong and the role muted.",
        show: presentation::quote,
    },
    Story {
        path: "Presentation/Slide layouts/Picture",
        doc: "A picture the app loaded as a texture, covering the stage, with a lower third naming it at its lower start corner.",
        show: presentation::picture,
    },
    Story {
        path: "Presentation/Slide layouts/Free",
        doc: "A free slide holding a chart from the charts add-on, which fills the room under the headline.",
        show: presentation::free,
    },
    Story {
        path: "Presentation/Deck/Default",
        doc: "The talk at its title slide, driven live: the controls under the stage, the progress line along its foot. With the focus the arrows, Space, Page Up and Page Down, Home and End move it, P switches to the presenter's view and F asks for full screen.",
        show: presentation::deck,
    },
    Story {
        path: "Presentation/Deck/Steps",
        doc: "The four steps revealed one by one: at the third, the steps taken on raised tiles, the current one's in the accent, the last dimmed.",
        show: presentation::deck_steps,
    },
    Story {
        path: "Presentation/Deck/Chapters",
        doc: "A chapter badge over every slide saying where the talk stands, given as an index and a count.",
        show: presentation::deck_chapters,
    },
    Story {
        path: "Presentation/Deck/Presenter",
        doc: "The presenter's view: the slide, the next stop, the speaker's notes and the time the talk has run from the app's clock.",
        show: presentation::deck_presenter,
    },
    Story {
        path: "Presentation/Deck/Presenter window",
        doc: "The presenter's view in a native window of its own beside the app's (Deck::presenter_window), the deck here showing the slide alone; both are the same deck, its keys working in either window, and closing the window goes back to the audience view. Where egui opens no second window (the web, this picture), the presenter's view shows in the deck.",
        show: presentation::deck_presenter_window,
    },
    Story {
        path: "Presentation/Deck/Explainer",
        doc: "The same slides as an explainer at 0:29 of the narration: the slide and step from the cue in force, the caption at the stage's foot in the viewer's caption settings, and the chapter badge following the same position.",
        show: presentation::deck_explainer,
    },
    Story {
        path: "Presentation/Deck/Lower third",
        doc: "At 0:39, the picture with its lower third, kept above the caption's two lines as over a video.",
        show: presentation::deck_lower_third,
    },
    Story {
        path: "Presentation/Deck/Narrated",
        doc: "The explainer with its narration's player under the stage: the app plays the sound, the player keeps its clock and the slides follow it; play, the scrubber, K and the deck's keys move it.",
        show: presentation::deck_narrated,
    },
    Story {
        path: "Presentation/Deck/Filled",
        doc: "A deck filling the height it is given, the stage fitted to the room the controls leave, its slide centered on the dark ground.",
        show: presentation::deck_filled,
    },
    Story {
        path: "Presentation/Lower third/Default",
        doc: "A title over a picture: the accent's bar down the start edge, the kicker in capitals in the accent and the headline under it, on the dark ground at 80%; and kept above two lines of captions the player holds at its foot.",
        show: presentation::lower_third,
    },
    Story {
        path: "Presentation/Lower third/Tones",
        doc: "Each tone: the theme's accent, then plain, worrying and bad news, the bar and the kicker in its ink.",
        show: presentation::lower_third_tones,
    },
    Story {
        path: "Presentation/Lower third/Sizes",
        doc: "The three sizes on a picture 400 wide, and the small and large on one 560 wide: each steps up the type scale as the picture grows.",
        show: presentation::lower_third_sizes,
    },
    Story {
        path: "Presentation/Chapter badge/Default",
        doc: "Where a long picture stands among its chapters, at its upper end corner: 3 / 10, the chapter's title in capitals in the accent and a segment for each chapter; and given as an index and a count in the warning tone beside a lower third.",
        show: presentation::chapter_badge,
    },
    Story {
        path: "Presentation/Chapter badge/Sizes",
        doc: "The three sizes on a picture 400 wide and the large on one 560 wide; and thirty chapters, the segments shortening to fit.",
        show: presentation::chapter_badge_sizes,
    },
    Story {
        path: "Dhis2/Expression editor",
        doc: "DHIS2's expression languages in the code editor: an indicator's numerator with a finding underlined and listed on the field's issue mark, and a program rule's condition with its program functions and variables.",
        show: dhis2::expression_editor,
    },
    Story {
        path: "Fhir/FHIRPath and CQL",
        doc: "The health-data standards' languages in the code editor: a FHIRPath expression over the whole server with its bound names and a date, and a CQL library in a pane with its declarations, a retrieve and a block comment.",
        show: fhir::languages,
    },
    Story {
        path: "Patterns/Diff view",
        doc: "Two versions of a text as one list of lines, after sokkel-ui's DiffView: a library's earlier version against the editor with the far unchanged lines folded and the counts at its top end, the same with a title and every line, and two texts the same.",
        show: fhir::diff_view,
    },
    Story {
        path: "Patterns/Rail nested places",
        doc: "A rail place holding places of its own, as a workbench's resource types under Resources: open under its chevron while one of them is shown, each with its count, the parent set apart; collapsed, the parent marked and its entries in a flyout beside it.",
        show: fhir::rail_nested,
    },
    Story {
        path: "Patterns/Show more",
        doc: "A block of text held to a few lines, with Show more under it once it runs past them: a description under a video in a well, with its facts over it.",
        show: watching::show_more,
    },
    Story {
        path: "Patterns/Comment thread",
        doc: "The comments under a video: the composer, then each comment with its author, time and words, pinned or by the creator, like, dislike, react and Reply, its reactions, its menu, and its replies folded behind a count.",
        show: watching::comment_thread,
    },
    Story {
        path: "Patterns/Rail collapsed",
        doc: "A rail collapsed to its icons, as a video's page asks: each count a round badge at its icon's corner, an unread dot where there is something new, a channel's color as a dot in its icon's place; beside it the same rail open.",
        show: watching::rail_collapsed,
    },
    Story {
        path: "Patterns/Rail strip",
        doc: "The rail as a strip: each place a tile over its short label, what waits at a tile's corner, the foot's account and button at the bottom; beside it More's places in a flyout.",
        show: watching::rail_strip,
    },
    Story {
        path: "Patterns/Rail strip/Without labels",
        doc: "A strip without labels at the collapsed rail's size, each place an icon named in a tooltip, the account's compact face in its foot; beside it a labeled strip's larger face, and More's flyout open.",
        show: watching::rail_strip_bare,
    },
    Story {
        path: "Patterns/Rail/Sentence titles",
        doc: "Group titles as written, at the size of an entry's label, for a rail of the app's own things; beside it the default small upper-case titles, and the rail collapsed, each title the same rule.",
        show: rail::sentence_titles,
    },
    Story {
        path: "Patterns/Rail/Open icons",
        doc: "Projects as folders that open: harbor holds the place shown and starts open, its open folder in place of a chevron; juniper has a page of its own, so its folder is the button that folds it; larkspur folds on a press anywhere on its row.",
        show: rail::open_icons,
    },
    Story {
        path: "Patterns/Rail/Entry menus",
        doc: "A menu on each entry: a more button at the row's end while the row is pointed at or has the focus, standing over its count, and the same menu on a right-click. Tab reaches the button after its entry, named for it.",
        show: rail::entry_menus,
    },
    Story {
        path: "Patterns/Rail/Active wash",
        doc: "The place shown on its wash alone, without the bar at its start, its corners rounded all round; beside it the default bar over the wash.",
        show: rail::active_wash,
    },
    Story {
        path: "Patterns/Rail/Ribbon",
        doc: "An editor's ribbon: presses that switch a sidebar beside the strip, Home a place among them. The pressed one wears the place's wash and Home, the place shown, is not marked; beside it the same strip without ribbon, Home on its wash and the press's accent on its icon alone, and an expanded ribbon, the press on the wash and the bar.",
        show: rail::ribbon,
    },
    Story {
        path: "Patterns/Rail/Chat sidebar",
        doc: "A chat app's sidebar: places, then pinned, projects as folders and recent conversations, the one shown on its wash, each with its menu.",
        show: rail::chat_sidebar,
    },
    Story {
        path: "Primitives/Chat/Bubble",
        doc: "A message's words in a bubble, after sokkel-ui's Bubble: the person's question at the row's end on the secondary ground with its reactions and the add button under it, then the default and muted grounds.",
        show: chat::bubble,
    },
    Story {
        path: "Patterns/Usage line",
        doc: "What an answer cost and how fast it came, in one quiet line under it: the tokens in and out, the time to the first token, the rate and how long it took, the figures in the text's ink and their units muted; still coming, and stopped at its limit.",
        show: chat::usage_line,
    },
    Story {
        path: "Patterns/Assistant reply",
        doc: "The assistant's side of a turn in a card: the model's mark and name, the answer in markdown with its code colored, its usage line, and the foot with the versions, Copy, Try again and the feedback; streaming with nothing written yet, and failed.",
        show: chat::assistant_reply,
    },
    Story {
        path: "Patterns/Answer column",
        doc: "One model's answer beside the others' in a comparison: the model over its rounding and size, the state as a chip, Copy, Stop, Run again and Remove, the thinking folded behind a line counting its words, the answer, and the usage line at its foot.",
        show: chat::answer_column,
    },
    Story {
        path: "Patterns/Composer",
        doc: "Where a message to an assistant is written, after sokkel-design's composer: inline as a pill with a model's select, opened into the box by a long question while an answer streams (Stop in Send's place), stacked with files waiting to go, and shut.",
        show: chat::composer,
    },
    Story {
        path: "Patterns/Composer/Files",
        doc: "The files waiting to go, drawn by their kind: a picture as a square of it, a video as a square of its first frame that plays it in a dialog, a recording with its player line; uploading, the picture under its ring and the file with its share done, each with Cancel upload at its corner.",
        show: chat::composer_files,
    },
    Story {
        path: "Patterns/Composer/Dictation",
        doc: "The app's dictation: the microphone before Send; listening, the strip in the tools' place (the pulsing mark, the words heard cut at their start or the voice's level, and the time) with Cancel dictation in attach's place and the secondary check that finishes; and transcribing.",
        show: chat::composer_dictation,
    },
    Story {
        path: "Patterns/Composer/Dictation failed",
        doc: "The app's dictation failed: stacked, the reason on a line of its own over the row, Escape clearing it; inline, the failure opening the pill into the box.",
        show: chat::composer_dictation_failed,
    },
    Story {
        path: "Patterns/Composer/Mentions",
        doc: "People suggested at the caret as an @ is typed: 256 wide over the caret's line, each with their initials, name, detail and @handle, the chosen one on accent; then the app's search not answered yet, under the caret where the window has no room above.",
        show: chat::composer_mentions,
    },
    Story {
        path: "Patterns/Message composer",
        doc: "Where a message to people is written, after sokkel-design's message-composer: the format bar over a draft with Write and Preview at its end, the same composer empty with the bar hidden, and narrow, its groups behind More formatting.",
        show: chat::message_composer,
    },
    Story {
        path: "Patterns/Message composer/Thread reply",
        doc: "A thread reply that also goes to its channel, more actions after the mention and the times Send can wait for; and people suggested at the caret as an @ is typed.",
        show: chat::message_composer_reply,
    },
    Story {
        path: "Patterns/Letter",
        doc: "A letter folded: the sender, the time and its first words on one line; a press opens it.",
        show: parts::letter_folded,
    },
    Story {
        path: "Patterns/Letter/Open",
        doc: "A letter open: the address beside the name, the recipients under it, the body under the head.",
        show: parts::letter_open,
    },
    Story {
        path: "Patterns/Letter/Thread",
        doc: "A thread of three: the first two fold and unfold from their heads, held by the thread, and the latest stays open with a head that is no button.",
        show: parts::letter_thread,
    },
    Story {
        path: "Patterns/Line badge",
        doc: "A transit line's code in its color: every line in its hue and one in the foreground, lines in their own colors, and the three sizes.",
        show: display::line_badge,
    },
    Story {
        path: "Patterns/Line items",
        doc: "Lines of money with their total, after sokkel-ui's LineItems: each sum at the right in tabular figures, a credit in the good ink with the minus sign, a rule before the total in the strong weight, a note under it; and on primary, its lines and total in the ink of what holds them.",
        show: money::line_items,
    },
    Story {
        path: "Patterns/Money",
        doc: "A sum of money given in minor units, after sokkel-ui's Money: written in the locale with its currency's decimals and mark, a negative one with the minus sign, in tabular figures; a former sum struck through before it.",
        show: money::money,
    },
    Story {
        path: "Patterns/Conversation history",
        doc: "The conversations beside a chat, newest first under Pinned, Today and Earlier, each with its time (the hour today, the day this year, the date before), the current one marked; each row's menu pins, renames in place and deletes.",
        show: chat::conversation_history,
    },
    Story {
        path: "Patterns/Chat",
        doc: "A conversation with a model beside the conversations: the header, the question and its reactions, the reply with its code and usage, and the inline composer at the foot, the messages scrolled to their end.",
        show: chat::chat,
    },
    Story {
        path: "Primitives/Display/Progress",
        doc: "How far something has come, after sokkel-ui's Progress: its label and its share on one line over the track, quiet for a line of facts, small in a table's cell, never 0% once begun nor 100% before the end.",
        show: runner::progress,
    },
    Story {
        path: "Patterns/Data/Progress cell",
        doc: "How far a thing with counted steps has come, small enough for a table's cell: partial in primary or good, done in good, nothing done with its count faint, failed in critical, quiet rows faded; a runs table sorted by the share done, every bar in line at the widest count's room.",
        show: readings::progress_cell,
    },
    Story {
        path: "Primitives/Display/Meter",
        doc: "How much of something there is on a known scale, after sokkel-ui's Meter: a bar with no bounds, the worker's disk good, in the warning tone and critical against bounds of 70 and 90, a battery whose full end is the good one, and the api's quota in a card, counted in requests.",
        show: display::meter,
    },
    Story {
        path: "Primitives/Inputs/Rating",
        doc: "A rating in stars, after sokkel-ui's Rating: a choice at both sizes, one turned off and one of ten stars, pressed or moved with the arrows, and ratings shown, averages filled to their fraction.",
        show: inputs::rating,
    },
    Story {
        path: "Primitives/Inputs/Tags field",
        doc: "Several short values typed into one field, each a chip, after sokkel-ui's TagsField: tags with suggestions, an empty one that lowers its names, one that takes three at most, and one turned off.",
        show: inputs::tags_field,
    },
    Story {
        path: "Primitives/Inputs/Color field",
        doc: "A color typed or picked, after sokkel-ui's ColorField: kept as #rrggbb, with a value, an empty optional one and a required one, and one with its picker of saturation and brightness, hue and swatches open.",
        show: inputs::color_field,
    },
    Story {
        path: "Primitives/Inputs/Color field alpha",
        doc: "A color with its alpha, after sokkel-ui's ColorField alpha: the hex with the alpha percent beside it, the swatch over a checkerboard, a small one, an empty one, and the picker with its alpha strip.",
        show: inspector::color_field_alpha,
    },
    Story {
        path: "Primitives/Inputs/Property row",
        doc: "An inspector's rows, after sokkel-ui's PropertyGroup and PropertyRow: names in one column, controls lined up after them, a press on a name focusing its control; numbers scrubbed by a drag on the row's label, its underline dotted; extra small rows in a wider label column; and a switch, a number and a vector in one group. Below md a small row's name stands a finger tall, a one-line control centered on it and a taller one with the name by its first line.",
        show: inspector::property_row,
    },
    Story {
        path: "Primitives/Inputs/Vector field",
        doc: "Two, three or four numbers in one row, after sokkel-ui's VectorField: each axis behind a tag in its axis color that scrubs it, at each size, one turned off, and a light's position, rotation and scale in property rows. Below md the axes wrap, three one under another and four two by two, behind tags 28 wide.",
        show: inspector::vector_field,
    },
    Story {
        path: "Primitives/Inputs/Number field sizes",
        doc: "A number field at each size, after sokkel-ui's NumberField size, with its stepper; one whose label scrubs it; a prefix before the number; and a number past its bound, whose issue offers to put the bound in.",
        show: inspector::number_field_sizes,
    },
    Story {
        path: "Primitives/Inputs/Number field own issue",
        doc: "A bare number field in a property row, after sokkel-ui's NumberField onIssueChange: a throw past its bound, or text that is not a number, is told to the app at once, and the app says it in its own words under the row and gives them back to edge the input.",
        show: inspector::number_field_own_issue,
    },
    Story {
        path: "Primitives/Inputs/Date field",
        doc: "A day typed with a calendar beside it: a day, an empty optional one with its format as the placeholder and a clear button once it holds text, a required one, one read only with no buttons, one shut with its reason, and one disabled.",
        show: dates::date_field,
    },
    Story {
        path: "Primitives/Inputs/Date field formats",
        doc: "The same day written in three formats, each reading what it writes and a pasted ISO day; and an instant read as the day it falls on in a zone.",
        show: dates::date_field_formats,
    },
    Story {
        path: "Primitives/Inputs/Date field bounds",
        doc: "A day before the first allowed, said at once with the issue mark, its popover open on the action that puts the bound in; and one within the bounds.",
        show: dates::date_field_bounds,
    },
    Story {
        path: "Primitives/Inputs/Date field open",
        doc: "The calendar open under the frame on the chosen day, today marked, the days past the bounds shut and the months past them not offered.",
        show: dates::date_field_open,
    },
    Story {
        path: "Primitives/Inputs/Time field",
        doc: "A time of day typed with a list beside it: on the 24-hour clock, empty and optional, on the 12-hour clock, with seconds, and naming its zone after the input.",
        show: dates::time_field,
    },
    Story {
        path: "Primitives/Inputs/Time field bounds",
        doc: "A time after the latest allowed, said as a line under the frame with its action; one within the bounds; one shut with its reason and one disabled.",
        show: dates::time_field_bounds,
    },
    Story {
        path: "Primitives/Inputs/Time field open",
        doc: "The list of times every 15 minutes between the bounds, lined up with the frame's start and scrolled to the chosen time on secondary.",
        show: dates::time_field_open,
    },
    Story {
        path: "Patterns/Period picker",
        doc: "A period picker for each type of period, each on its newest: days, ISO weeks, months, two months, quarters, half years and years, each with its id in the code face.",
        show: dates::period_picker,
    },
    Story {
        path: "Patterns/Period picker typed",
        doc: "Other period: an id older than the list holds on the typed input in the code face; an id of another type refused by the issue mark at the input's end, its edge critical; and the picker disabled.",
        show: dates::period_picker_typed,
    },
    Story {
        path: "Primitives/Inputs/One-time code field",
        doc: "A short code typed into its places, one character each from one input: digits only by default, a paste taken whole; in groups with a dash between, refused with the error under the places or behind the issue mark, letters and digits, and shut with a reason.",
        show: codes::one_time_code_field,
    },
    Story {
        path: "Primitives/Inputs/Swatch picker",
        doc: "One of a few pictures to choose: a scene's sky, dusk chosen, ringed in the primary color; drawn pictures in the theme's inks; and shut, dimmed. The arrow keys move between the tiles and choose, as in any radio group, and Tab enters at the chosen one.",
        show: inputs::swatch_picker,
    },
    Story {
        path: "Primitives/Inputs/Swatch picker sizes",
        doc: "The three sizes, small, medium and large: each tile at least 64, 88 and 128 wide, as many to a row as fit, sharing the row's rest.",
        show: inputs::swatch_picker_sizes,
    },
    Story {
        path: "Primitives/Inputs/Money field",
        doc: "A sum of money typed in and held in minor units of its currency, after sokkel-ui's MoneyField: written in the locale with the currency's decimals and its symbol or code where the locale puts it. A sum finer than one minor unit, and a sum outside the bounds, are said with the issue mark.",
        show: money::money_field,
    },
    Story {
        path: "Primitives/Inputs/Money field locales",
        doc: "The same sum in money fields of three locales and by its code, after sokkel-ui's MoneyField Locales story: the mark and the decimal mark move with the locale, and the yen has no decimals.",
        show: money::money_field_locales,
    },
    Story {
        path: "Primitives/Inputs/Money choice field",
        doc: "A sum chosen from a few or typed, after sokkel-ui's MoneyChoiceField: the sums offered as one segmented choice and Other, which opens a money field under them with the focus in it. The value is in minor units either way.",
        show: money::money_choice_field,
    },
    Story {
        path: "Primitives/Inputs/Slider field editable",
        doc: "A slider whose value can be typed, after sokkel-ui's SliderField editable, stacked and inline; inline, the slider fills its row.",
        show: inspector::slider_field_editable,
    },
    Story {
        path: "Patterns/Notification inbox",
        doc: "What the app has told the viewer, behind a bell that counts the unread, after sokkel-ui's NotificationInbox: open, the unread on a wash with a dot and each notice's tone at its start, a notice pressed read and Mark all as read; and an empty inbox, which says so.",
        show: parts::notification_inbox,
    },
    Story {
        path: "Patterns/Tour",
        doc: "A guided tour of a page, after sokkel-ui's Tour: one step at a time, each a card beside the part of the page it is about, that part cut out of the dimmed page and outlined; a step with no target stands in the middle, and Skip tour, Escape and Done end it.",
        show: page::tour,
    },
    Story {
        path: "Patterns/Answers/Computed",
        doc: "A value the form works out from its other answers, after sokkel-ui's ComputedField: worked out beside the label, the value read only on the muted ground (in figures that line up with numeric), and why under it with the formula in the code face; one waiting on the answers it reads.",
        show: answers::computed,
    },
    Story {
        path: "Patterns/Repeated group/Steps",
        doc: "A group of fields asked again for each step of a run, after sokkel-ui's RepeatedGroup: the title with the required word and the issue mark, Add (gone at five), each row with Move up, Move down (shut at the ends, saying why) and Remove, and a grip before each box that drags the row; and a read-only group with its error.",
        show: answers::repeated_steps,
    },
    Story {
        path: "Patterns/Tree/Tree select, open",
        doc: "One place chosen from a tree, after sokkel-ui's TreeSelect: the trigger names the dock with its path, and the popover opens with the search, the Clear row of an optional question and the tree unfolded at the chosen one; the sites outside the form's assignment shut with the reason.",
        show: trees::tree_select_open,
    },
    Story {
        path: "Patterns/Tree/Tree select, several",
        doc: "Several places chosen from a tree, after sokkel-ui's TreeSelect with multiple: the trigger lists them with their count at its end, and the popover stays open with checkboxes, a dash on each branch holding choices, and the search bar's Clear.",
        show: trees::tree_select_several,
    },
    Story {
        path: "Patterns/Emoji picker",
        doc: "The full list of emoji to pick one from, after sokkel-ui's EmojiPicker: a search over names and keywords, the grid grouped by kind with Recent first under headings that stay at the grid's top as it scrolls, the next pushing the last up, and a tab per group along the foot. egui shapes no emoji sequences, so it offers no skin tones or country flags.",
        show: reactions::emoji_picker,
    },
    Story {
        path: "Patterns/Emoji picker popover",
        doc: "The emoji picker in a popover opened from a toolbar's button, after sokkel-ui's EmojiPickerPopover: on the popup's look, beside its trigger on the side asked for (turned over where there is no room) and kept 8 from the window's edges; a pick goes to the app and closes it, Escape clears the search and then closes it with the focus back on the trigger, and a press outside closes it.",
        show: reactions::emoji_picker_popover,
    },
    Story {
        path: "Patterns/Reaction bar",
        doc: "The short list of reactions, after sokkel-ui's ReactionBar: round buttons with the emoji large, those given drawn pressed, and a more button at the end that opens the full emoji picker, its choice going the same way; small and unframed in a toolbar.",
        show: reactions::reaction_bar,
    },
    Story {
        path: "Patterns/Call bar",
        doc: "The controls of a call, after sokkel-ui's CallBar: every control at rest, a press on any of them changing the call said under the bar.",
        show: call::bar_plain,
    },
    Story {
        path: "Patterns/Call bar/Muted and off",
        doc: "The microphone muted and the camera turned off, drawn in the critical tone; the screen shared and a hand raised, drawn pressed.",
        show: call::bar_off,
    },
    Story {
        path: "Patterns/Call bar/Device menu",
        doc: "The microphone's chevron pressed: its microphones and speakers, the ones in use checked.",
        show: call::bar_devices,
    },
    Story {
        path: "Patterns/Call bar/Reactions",
        doc: "The reactions toggle pressed: the reaction bar opens in the bar's own surface, above its controls, and a reaction given is said under it.",
        show: call::bar_reactions,
    },
    Story {
        path: "Patterns/Call bar/More menu",
        doc: "More pressed: the app's own rows, captions and the grid, each checked while on.",
        show: call::bar_more,
    },
    Story {
        path: "Patterns/Call bar/Narrow",
        doc: "The bar in rooms under 576 and under 416: share and raise hand move into more, then the device lists follow as submenus and Leave keeps its icon alone.",
        show: call::bar_narrow,
    },
    Story {
        path: "Patterns/Call bar/Docked",
        doc: "Docked across the foot of the call's picture rather than floating over it.",
        show: call::bar_docked,
    },
    Story {
        path: "Patterns/Call bar/Over a call",
        doc: "The bar over a call's picture: the tiles follow the microphone, the camera, a raised hand, captions and the reactions given; Mod+D and Mod+E mute and turn the camera off.",
        show: call::bar_over_a_call,
    },
    Story {
        path: "Patterns/Call stage",
        doc: "A call's picture, after sokkel-ui's CallStage: two on a call, their tiles on the call's dark ground in either scheme.",
        show: call::stage_two,
    },
    Story {
        path: "Patterns/Call stage/With bar",
        doc: "Four on a call with the call bar floating over the stage's foot, room kept under the last row so the bar covers no name.",
        show: call::stage_with_bar,
    },
    Story {
        path: "Patterns/Call stage/Filled",
        doc: "A stage filling its room, square, ten people in four columns scrolling under the bar, captions drawn over the tiles; Tab reaches the stage and the keys scroll it.",
        show: call::stage_filled,
    },
    Story {
        path: "Patterns/Call tile",
        doc: "One person on a call, after sokkel-ui's CallTile: their picture centered and sized to the tile, their name at its foot on a dark chip.",
        show: call::picture,
    },
    Story {
        path: "Patterns/Call tile/Muted and hand raised",
        doc: "A muted microphone and a raised hand, marked before the name; a person with no picture wears their initials.",
        show: call::marks,
    },
    Story {
        path: "Patterns/Call tile/Colors",
        doc: "Each person's tile on a ground of their own color, the one their initials wear, so a tile reads as theirs at a glance.",
        show: call::colors,
    },
    Story {
        path: "Patterns/Call tile/Speaking",
        doc: "A ring inside the edge of the tile of the person speaking, over their video too.",
        show: call::speaking,
    },
    Story {
        path: "Patterns/Call tile/Sizes",
        doc: "The picture follows the tile: small tiles keep it at 64, a large one grows it toward 160.",
        show: call::sizes,
    },
    Story {
        path: "Patterns/Call tile/Video",
        doc: "Video fills the tile in place of the picture, the name still at its foot.",
        show: call::video,
    },
    Story {
        path: "Patterns/Detection overlay",
        doc: "What a finder sees in a video, drawn over the picture, after sokkel-ui's DetectionOverlay: each detection's box at the moment shown, with what it is and how sure the finder was, in its affiliation's track color; as a box, its corners or a dot; a selected one heavier on a wash with the rest stepped back, each trailing its path, and a press picking another.",
        show: video::detection_overlay,
    },
    Story {
        path: "Patterns/Video follow",
        doc: "Keeps a video's view on one detection, after sokkel-ui's VideoFollow: the player comes in on the part of the picture around it and moves with it, and a banner in its corner says what is followed, or that the finder has lost it, the view held where it was last seen, with a button that lets it go.",
        show: video::video_follow,
    },
    Story {
        path: "Patterns/Camera wall",
        doc: "Cameras side by side, as a watch room shows them, after sokkel-ui's CameraWall: each feed in a tile of the video's shape with its name, its state, how many things the finder sees in it and a critical ring on one that calls for a look; the focused camera first and two tiles across, so one feed is watched closely with the rest in view.",
        show: video::camera_wall,
    },
    Story {
        path: "Patterns/Camera wall health",
        doc: "Each camera's health as chips at its tile's foot: its battery, its signal, how far its picture stands behind live, or when it last saw motion. The yard camera is asleep, resting its battery: its last picture is shown under a button that wakes it, and pressed it connects.",
        show: video::camera_wall_health,
    },
    Story {
        path: "Patterns/Detection timeline",
        doc: "Where things were seen over a video, after sokkel-ui's DetectionTimeline: the spans that call for a look on a lane of their own, a lane per kind of thing, a playhead at the moment shown and the time along the foot; presses seek the player.",
        show: video::detection_timeline,
    },
    Story {
        path: "Patterns/Detection gallery",
        doc: "Each time something was seen, after sokkel-ui's DetectionGallery: a tile cropped from its frame around what was found, with how sure the finder was, what it is, where and when; an alert ringed in critical, and a press that picks a sighting.",
        show: video::detection_gallery,
    },
    Story {
        path: "Patterns/Picture zones",
        doc: "The parts of a camera's picture a finder watches, after sokkel-ui's PictureZones: regions as tinted shapes and tripwires as lines, each in its tone with its name, which a viewer picks, reshapes by their corners, or draws anew point by point.",
        show: video::picture_zones,
    },
    Story {
        path: "Patterns/Camera control",
        doc: "The controls of a camera that turns and zooms, after sokkel-ui's CameraControl: a pad of eight directions held while pressed around home, a zoom in and out, and the places the camera keeps; the pad takes the arrow keys while it has the focus.",
        show: video::camera_control,
    },
    Story {
        path: "Patterns/Check list",
        doc: "A health report, after sokkel-ui's CheckList: each check's verdict as a dot, what it found and a hint when it needs attention; a check with checks under it wears the worst and starts open when it is not ok.",
        show: runner::check_list,
    },
    Story {
        path: "Patterns/Stat state",
        doc: "A stat tile whose value is a state's chip, as the runner's State tile beside its numbers.",
        show: runner::stat_chip,
    },
    Story {
        path: "Primitives/Inputs/Select quiet",
        doc: "The small select, the body's words in a control-sm trigger, and the quiet one, a ghost trigger in the action's words, as a composer's model.",
        show: runner::select_quiet,
    },
    Story {
        path: "Primitives/Inputs/Select groups",
        doc: "A select's options in groups, each named over its first, and listed as a name in the code face with a muted detail, as the models' select by format.",
        show: runner::select_groups,
    },
    Story {
        path: "Patterns/Data table cells",
        doc: "A table's quiet badge in the code face and a cell the app draws itself (a pull's button), as the models' library and discover tables have them.",
        show: runner::table_cells,
    },
    Story {
        path: "Charts/Treemap",
        doc: "Rows sized by a figure in nested rectangles, by source, then format, then model, squarified, after the web's treemap.",
        show: runner::treemap,
    },
    Story {
        path: "Patterns/API link",
        doc: "The request behind a screen: the methods in their inks, the path as a link with a copy that takes the whole address, the whole chip opening the address, and a long path cut to its room.",
        show: spec::api_link,
    },
    Story {
        path: "Patterns/Unfoldable",
        doc: "Headings that open what is under them: shut with a summary, open, a long summary wrapping, facts at the row's end, held open while forced, and a static row lined up with the rest, all against the column's edge.",
        show: spec::unfoldable,
    },
    Story {
        path: "Patterns/Issue count",
        doc: "A form's issues beside its verb: errors, warnings, both behind a rule, counts with nothing to open as a status, and a list open above the face, each issue naming its field.",
        show: spec::issue_count,
    },
    Story {
        path: "Patterns/Server menu",
        doc: "The server an app talks to: up, down and checking, a state of the app's own, a quiet face well and wrong, a face that opens the app's own pane, and the menu open on degraded with the checks behind it.",
        show: spec::server_menu,
    },
    Story {
        path: "Patterns/Sortable grid",
        doc: "Cards the reader puts in order, as many across as fit: each card the grip, or moved by a grip of its own. A dragged card's cell stays at 40 percent where it lands, a copy following the pointer; the arrows move a focused card.",
        show: spec::sortable_grid,
    },
    Story {
        path: "Patterns/Data table editing",
        doc: "An editable table's active cell in each cellFocus: a line along its foot (the default), a ring inside its edge, the cell washed with a quiet ring, and a quiet foot line with its row washed; the counts edit as numbers.",
        show: spec::table_editing,
    },
    Story {
        path: "Patterns/Data table bands",
        doc: "Counts entered by row and column, as a tally is: columns under band heads with a rule where each band starts and ends, rows in groups whose heads sum each count column, the counts edited in place as numbers.",
        show: spec::table_bands,
    },
    Story {
        path: "Patterns/Data table entry grid",
        doc: "The entry grid is the table with editing: a list grouped with each group's sums in its head, the counts under band heads, each count edited in place and kept on its own (the arrows move the active cell; Enter, F2 or a character opens it; Tab saves and moves on; Escape drops). Below its stackBelow each row stacks into a field per count, named by its band and its own name.",
        show: spec::table_entry_grid,
    },
    Story {
        path: "Primitives/Inputs/Text field options",
        doc: "The options every field takes, on the text field: the required word and a description, a setting's key as the hint with the fallback under the help, a warning with its detail and action behind the mark held open, and an error and a warning said under the control.",
        show: field_options::text_field,
    },
    Story {
        path: "Primitives/Inputs/Text field notes",
        doc: "The note beside the label after the hint: words in the help's type, a badge, and a link to the docs.",
        show: field_options::text_field_notes,
    },
    Story {
        path: "Primitives/Inputs/Text field states",
        doc: "A text field busy with its spinner, read only, disabled, and shut with a reason; and a text area held between two and four lines, scrolling past them.",
        show: field_options::text_field_states,
    },
    Story {
        path: "Primitives/Inputs/Secret field options",
        doc: "A secret field with a description, the required word and a warning edging its frame; refused, said under it; set two days before the moment given; and shut with a reason.",
        show: field_options::secret_field,
    },
    Story {
        path: "Primitives/Inputs/Select options",
        doc: "A select as wide as its widest label with icons before the labels; details at the rows' ends, the chosen one's in the trigger, and an option that cannot be chosen; and invalid, read only, disabled and shut.",
        show: field_options::select,
    },
    Story {
        path: "Primitives/Inputs/Select groups and details",
        doc: "A select's list open under its trigger, as a list opened by no pointer stands: in groups with a rule between, each option's detail under its label, the chosen row highlighted.",
        show: field_options::select_groups,
    },
    Story {
        path: "Primitives/Inputs/Yes or no and number shut",
        doc: "A yes or no field disabled, and one shut with a reason; a number field shut with a reason, and one past its bound said under it with the bound's action.",
        show: field_options::yes_no_and_number,
    },
    Story {
        path: "Primitives/Inputs/Secret field",
        doc: "A field for a secret: not set, masked as it is typed with Show; set, sealed with when it was set and Replace; open for a new secret with Cancel; refused; and read only.",
        show: spec::secret_field,
    },
    Story {
        path: "Patterns/Prompt dialog",
        doc: "A dialog that asks for one value: a new project's name, refused by the app's check as it is typed, after taking the value failed and said why in the status slot, the value kept.",
        show: spec::prompt_dialog,
    },
    Story {
        path: "Patterns/Prompt dialog secret",
        doc: "A prompt for a secret, masked with its reveal: empty, so Submit is shut and says why.",
        show: spec::prompt_secret,
    },
    Story {
        path: "Primitives/Inputs/File field",
        doc: "A field that takes files, after sokkel-ui's FileField: the dashed zone with what it takes and its limits and Choose at its end (the app opens the system's dialog), files dropped on the window checked against the limits, a refused one said under it with why, and the file taken as a card.",
        show: files::file_field,
    },
    Story {
        path: "Primitives/Display/Attachment list",
        doc: "Files as cards in a row that wraps, after sokkel-ui's AttachmentList: each with its icon on a muted square, its name over its size, and a remove button where the list lets one go; small and against the end as a message holds them.",
        show: files::attachment_list,
    },
];

/// A titled block of a story, ruled off from the one before it.
pub fn section(ui: &mut Ui, title: &str) {
    let t = tokens(ui.ctx());
    ui.add_space(8.0);
    ui.label(TextRole::SectionTitle.rich(&t, title).color(t.color("foreground")));
    let rect = ui.available_rect_before_wrap();
    ui.painter()
        .hline(rect.x_range(), rect.top() + 4.0, Stroke::new(1.0, t.color("border")));
    ui.add_space(14.0);
}
