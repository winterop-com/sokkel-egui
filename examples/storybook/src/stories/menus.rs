use eframe::egui::Ui;
use sokkel_egui::{
    Button, ButtonVariant, CommandGroup, CommandPalette, DropdownMenu, Icon, MenuItem, PaletteFoot, PaletteSearch,
    PaletteTone, PaletteWords, SearchGroup, SearchResult, TextRole, tokens,
};

use super::{State, TIDEVANN_MARK, section};

pub fn dropdown(state: &mut State, ui: &mut Ui) {
    let t = tokens(ui.ctx());
    section(ui, "The account menu");
    let items = [
        MenuItem::Label("ada@example.org".into()),
        MenuItem::action("Profile").icon(Icon::User),
        MenuItem::action("Settings").icon(Icon::Settings).shortcut("⌘,"),
        MenuItem::action("Keyboard shortcuts")
            .icon(Icon::Keyboard)
            .shortcut("?"),
        MenuItem::Separator,
        MenuItem::action("Sign out").icon(Icon::LogOut).destructive(),
    ];
    let trigger = ui.add(
        Button::new("ada")
            .icon(Icon::CircleUser)
            .variant(ButtonVariant::Outline),
    );
    if let Some(index) = DropdownMenu::new(&items).default_open(true).show(&trigger)
        && let MenuItem::Action { label, .. } = &items[index]
    {
        state.last_command = label.clone();
    }
    ui.add_space(220.0);
    if !state.last_command.is_empty() {
        ui.label(
            TextRole::Help
                .rich(&t, format!("Pressed: {}", state.last_command))
                .color(t.color("muted-foreground")),
        );
    }
}

/// Submenus two levels deep with radio items inside them, open with the story, as the web's
/// `Submenus`: Move to holds the projects to choose from and an Archived submenu of its own.
pub fn dropdown_submenus(state: &mut State, ui: &mut Ui) {
    section(ui, "Submenus");
    let projects = ["larkspur", "harbor", "juniper"];
    let mut moved = vec![MenuItem::Label("Projects".into())];
    moved.extend(projects.iter().map(|project| {
        MenuItem::action(*project)
            .checked(state.last_command == *project || (state.last_command.is_empty() && *project == "larkspur"))
    }));
    moved.push(MenuItem::Separator);
    moved.push(
        MenuItem::submenu(
            "Archived",
            vec![MenuItem::action("lighthouse"), MenuItem::action("old-reports")],
        )
        .icon(Icon::Archive)
        .sub_width(176.0)
        .sub_default_open(true),
    );
    let items = [
        MenuItem::action("Rename").icon(Icon::Pencil),
        MenuItem::submenu("Move to", moved)
            .icon(Icon::FolderInput)
            .sub_width(192.0)
            .sub_default_open(true),
        MenuItem::submenu(
            "Labels",
            vec![
                MenuItem::action("exports").check(true),
                MenuItem::action("orders").check(false),
                MenuItem::action("nightly").check(false),
            ],
        )
        .icon(Icon::Tag)
        .sub_width(176.0),
        MenuItem::submenu("Share", vec![MenuItem::action("Copy link"), MenuItem::action("Email")])
            .icon(Icon::Share2)
            .sub_width(176.0),
        MenuItem::Separator,
        MenuItem::action("Delete").icon(Icon::Trash2).destructive(),
    ];
    let trigger = ui.add(
        Button::new("Actions")
            .variant(ButtonVariant::Outline)
            .size(sokkel_egui::ButtonSize::Sm),
    );
    // the pressed item by the menu's depth-first order
    let flat: Vec<&MenuItem> = flatten(&items);
    if let Some(index) = DropdownMenu::new(&items).width(208.0).default_open(true).show(&trigger)
        && let Some(MenuItem::Action { label, .. }) = flat.get(index)
    {
        state.last_command = label.clone();
    }
}

/// Every kind of row open at once, as the web's `Items`: a label, checks, a radio group, an inset
/// row and a disabled one with its key. The checks and radio rows leave the menu open.
pub fn dropdown_items(_state: &mut State, ui: &mut Ui) {
    section(ui, "Every kind of row");
    let held = eframe::egui::Id::unique("story-dropdown-items");
    // the two columns shown and the sort, held for the story
    let (mut duration, mut started_by, mut slowest): (bool, bool, bool) =
        ui.data(|d| d.get_temp(held)).unwrap_or((true, false, false));
    let items = [
        MenuItem::Label("Columns".into()),
        MenuItem::action("Duration").check(duration),
        MenuItem::action("Started by").check(started_by),
        MenuItem::Separator,
        MenuItem::Label("Sort".into()),
        MenuItem::action("Newest first").checked(!slowest),
        MenuItem::action("Slowest first").checked(slowest),
        MenuItem::Separator,
        MenuItem::action("Inset item").inset(true),
        MenuItem::action("Export as CSV").shortcut("E").disabled(true),
        MenuItem::action("Clear history").icon(Icon::Trash2).destructive(),
    ];
    let trigger = ui.add(Button::new("View").variant(ButtonVariant::Outline));
    match DropdownMenu::new(&items).width(224.0).default_open(true).show(&trigger) {
        Some(1) => duration = !duration,
        Some(2) => started_by = !started_by,
        Some(5) => slowest = false,
        Some(6) => slowest = true,
        _ => {}
    }
    ui.data_mut(|d| d.insert_temp(held, (duration, started_by, slowest)));
}

/// A view menu mixing plain rows, a label, checks and a radio group, as the web's `Checks`: the
/// checks stand in a gutter at the start, and every row's words start at one edge past it.
pub fn dropdown_checks(_state: &mut State, ui: &mut Ui) {
    section(ui, "Checks in a gutter");
    let held = eframe::egui::Id::unique("story-dropdown-checks");
    let (mut shown, mut oldest): ([bool; 3], bool) =
        ui.data(|d| d.get_temp(held)).unwrap_or(([true, true, false], false));
    let mut items = vec![MenuItem::Label("Columns".into())];
    for (column, on) in ["duration", "owner", "started"].iter().zip(shown) {
        items.push(MenuItem::action(*column).check(on));
    }
    items.extend([
        MenuItem::Separator,
        MenuItem::Label("Order".into()),
        MenuItem::action("Newest first").checked(!oldest),
        MenuItem::action("Oldest first").checked(oldest),
        MenuItem::Separator,
        MenuItem::action("Reset the view to the columns every listing starts with"),
    ]);
    let trigger = ui.add(
        Button::new("View")
            .variant(ButtonVariant::Outline)
            .size(sokkel_egui::ButtonSize::Sm),
    );
    match DropdownMenu::new(&items).default_open(true).show(&trigger) {
        Some(index @ 1..=3) => shown[index - 1] = !shown[index - 1],
        Some(6) => oldest = false,
        Some(7) => oldest = true,
        Some(9) => (shown, oldest) = ([true, true, false], false),
        _ => {}
    }
    ui.data_mut(|d| d.insert_temp(held, (shown, oldest)));
}

/// Labels and rows stepped in on their own in a menu with no check, as the web's `inset` on a
/// label and an item: their words line up with the icon rows' past the icons.
pub fn dropdown_inset(_state: &mut State, ui: &mut Ui) {
    section(ui, "Inset labels and rows");
    let items = [
        MenuItem::label("nightly-export").inset(true),
        MenuItem::action("Run now").icon(Icon::Play),
        MenuItem::action("Pause the schedule").icon(Icon::Pause),
        MenuItem::Separator,
        MenuItem::label("Share").inset(true),
        MenuItem::action("Copy the link").inset(true),
        MenuItem::action("Copy the job's id").inset(true),
    ];
    let trigger = ui.add(Button::new("Job").variant(ButtonVariant::Outline));
    DropdownMenu::new(&items).width(224.0).default_open(true).show(&trigger);
}

/// A menu's entries in its depth-first order, a submenu's row before its items.
fn flatten(items: &[MenuItem]) -> Vec<&MenuItem> {
    let mut out = Vec::new();
    for item in items {
        out.push(item);
        if let MenuItem::Submenu { items, .. } = item {
            out.extend(flatten(items));
        }
    }
    out
}

/// Tidevann's commands, as its palette groups them.
pub fn commands() -> Vec<CommandGroup> {
    vec![
        CommandGroup::new(
            "Go to",
            [
                MenuItem::action("Overview").icon(Icon::LayoutDashboard),
                MenuItem::action("Runs").icon(Icon::Play).shortcut("G R"),
                MenuItem::action("Schedules").icon(Icon::CalendarClock),
                MenuItem::action("Jobs").icon(Icon::Box).shortcut("G J"),
            ],
        ),
        CommandGroup::new(
            "Runs",
            [
                MenuItem::action("Run nightly-export now").icon(Icon::Play),
                MenuItem::action("Pause every schedule").icon(Icon::Pause),
                MenuItem::action("Cancel queued runs").icon(Icon::CircleX).destructive(),
            ],
        ),
    ]
}

pub fn palette(state: &mut State, ui: &mut Ui) {
    let t = tokens(ui.ctx());
    section(ui, "Mod K opens it over the page");
    if ui
        .add(Button::new("Search").icon(Icon::Search).variant(ButtonVariant::Outline))
        .clicked()
    {
        state.palette_open = true;
    }
    if !state.last_command.is_empty() {
        ui.label(
            TextRole::Help
                .rich(&t, format!("Ran: {}", state.last_command))
                .color(t.color("muted-foreground")),
        );
    }
    if state.palette_open {
        let groups = commands();
        let outcome = CommandPalette::new(
            "story-palette",
            &groups,
            &mut state.palette_query,
            &mut state.palette_highlight,
        )
        .show(ui.ctx());
        if let Some((g, i)) = outcome.run
            && let MenuItem::Action { label, .. } = &groups[g].items[i]
        {
            state.last_command = label.clone();
        }
        if outcome.close {
            state.palette_open = false;
        }
    }
}

/// A palette of its own over the story, kept open, its query and highlight kept per story.
fn palette_of(state: &mut State, ui: &mut Ui, id: &'static str, groups: &[CommandGroup]) {
    let (query, highlight) = state.palettes.entry(id).or_default();
    let outcome = CommandPalette::new(id, groups, query, highlight).show(ui.ctx());
    if let Some((g, i)) = outcome.run
        && let MenuItem::Action { label, .. } = &groups[g].items[i]
    {
        state.last_command = label.clone();
    }
}

/// A drawn cover, painted into a palette row's tile.
fn cover(seed: &'static str) -> impl Fn(&eframe::egui::Painter, eframe::egui::Rect) + Send + Sync + 'static {
    move |painter, rect| sokkel_egui_media::Artwork::new(seed).paint(painter, rect)
}

/// Records as two-line rows: albums with a drawn cover, people with their picture, round, and a
/// job with its icon on a tile, as the web's `Two lines`.
pub fn palette_two_lines(state: &mut State, ui: &mut Ui) {
    let albums = [
        ("Coastal Country", "Open Water · 2024", 6),
        ("Coastal Sound", "Meridian · 2005", 14),
        ("Morning Coast", "Breakwater · 2024", 15),
        ("Evening Ferries", "The Keepers · 1997", 14),
    ];
    let groups = vec![
        CommandGroup::new(
            "Albums",
            albums.map(|(title, detail, tracks)| {
                MenuItem::action(title)
                    .detail(detail)
                    .hint(format!("{tracks} tracks"))
                    .artwork(cover(title))
            }),
        ),
        CommandGroup::new(
            "People",
            [
                ("ada", "Owner of nightly-export and import-orders"),
                ("grace", "Owner of rebuild-index"),
                ("linus", "Owner of sync-inventory"),
            ]
            .map(|(name, detail)| MenuItem::action(name).detail(detail).artwork(cover(name)).round(true)),
        ),
        CommandGroup::new(
            "Jobs",
            [MenuItem::action("nightly-export")
                .detail("harbor · every night at 02:00 UTC")
                .icon(Icon::Workflow)],
        ),
    ];
    palette_of(state, ui, "story-palette-two-lines", &groups);
}

/// A pasted run id no command holds: the app's search finds the run, listed under the commands as a
/// search lists it, as the web's `Search results`.
/// Tidevann's own search as the palette stories ask it: runs by their id, title or place, and jobs.
fn tidevann_search(query: &str) -> Vec<SearchGroup> {
    {
        let runs = [
            ("01a1a5b9", "nightly-export #482", "harbor · failed 02:00", "4m 12s"),
            ("01a1a5c6", "sync-inventory #1290", "juniper · succeeded 01:30", "38s"),
        ];
        let jobs = [("nightly-export", "harbor · every night at 02:00 UTC")];
        let words = query.to_lowercase();
        let found = |text: &str| words.split_whitespace().all(|word| text.to_lowercase().contains(word));
        let mut groups = Vec::new();
        let run_results: Vec<SearchResult> = runs
            .iter()
            .filter(|(id, title, detail, _)| found(&format!("{id} {title} {detail}")))
            .map(|(id, title, detail, meta)| SearchResult {
                id: (*id).into(),
                title: (*title).into(),
                detail: Some(format!("{detail} · {id}")),
                meta: Some((*meta).into()),
                icon: Some(Icon::ScrollText),
                ..Default::default()
            })
            .collect();
        if !run_results.is_empty() {
            groups.push(SearchGroup {
                kind: "runs".into(),
                title: "Runs".into(),
                results: run_results,
                total: None,
            });
        }
        let job_results: Vec<SearchResult> = jobs
            .iter()
            .filter(|(title, detail)| found(&format!("{title} {detail}")))
            .map(|(title, detail)| SearchResult {
                id: (*title).into(),
                title: (*title).into(),
                detail: Some((*detail).into()),
                artwork: Some(sokkel_egui::RowArtwork(std::sync::Arc::new(cover(title)))),
                ..Default::default()
            })
            .collect();
        if !job_results.is_empty() {
            groups.push(SearchGroup {
                kind: "jobs".into(),
                title: "Jobs".into(),
                results: job_results,
                total: None,
            });
        }
        groups
    }
}

pub fn palette_search_results(state: &mut State, ui: &mut Ui) {
    let search = tidevann_search;
    let groups = commands();
    let (query, highlight) = state
        .palettes
        .entry("story-palette-search")
        .or_insert_with(|| ("01a1a5b9".into(), 0));
    let outcome = CommandPalette::new("story-palette-search", &groups, query, highlight)
        .filter(sokkel_egui::PaletteFilter::Terms)
        .foot(PaletteFoot::new().mark(TIDEVANN_MARK).name("Tidevann"))
        .search(PaletteSearch::new(&search).min_query(2))
        .show(ui.ctx());
    if let Some((_, id)) = outcome.opened {
        state.last_command = id;
    }
}

/// The app's search with a full results page, as the web's `SeeAll`: the list ends in a row that
/// goes there with what was typed.
pub fn palette_see_all(state: &mut State, ui: &mut Ui) {
    let search = tidevann_search;
    let groups = commands();
    let (query, highlight) = state
        .palettes
        .entry("story-palette-see-all")
        .or_insert_with(|| ("nightly".into(), 0));
    let outcome = CommandPalette::new("story-palette-see-all", &groups, query, highlight)
        .filter(sokkel_egui::PaletteFilter::Terms)
        .search(PaletteSearch::new(&search).see_all(true))
        .show(ui.ctx());
    if let Some(query) = outcome.see_all {
        state.last_command = format!("see all {query}");
    }
}

/// The search for juniper failed, as the web's `SearchFailed`: the palette says so in the server's
/// words over a Retry row, never that no command matches, and no result is listed.
pub fn palette_search_failed(state: &mut State, ui: &mut Ui) {
    let search = tidevann_search;
    let groups = commands();
    let reason = "The search for \u{201c}juniper\u{201d} did not answer.";
    let (query, highlight) = state
        .palettes
        .entry("story-palette-search-failed")
        .or_insert_with(|| ("juniper".into(), 0));
    let outcome = CommandPalette::new("story-palette-search-failed", &groups, query, highlight)
        .filter(sokkel_egui::PaletteFilter::Terms)
        .words(PaletteWords {
            failed: reason.into(),
            ..Default::default()
        })
        .search(PaletteSearch::new(&search).failed(Some(reason)))
        .show(ui.ctx());
    if outcome.retry {
        state.last_command = "retry".into();
    }
}

/// A summary at each row's end: how long a job last ran and when, how many jobs a project holds,
/// quiet and in the code face; one saying something is missing in the critical ink, as the web's
/// `Summaries`.
pub fn palette_summaries(state: &mut State, ui: &mut Ui) {
    let job = |name: &str, meta: &str| MenuItem::action(name).mono(true).icon(Icon::Workflow).meta(meta);
    let groups = vec![
        CommandGroup::new(
            "Jobs",
            [
                job("nightly-export", "4m 12s · 02:00"),
                job("sync-inventory", "38s · 01:30"),
                job("rebuild-index", "12m 05s · 03:15"),
                job("send-digest", "not run yet"),
                job("import-orders", "no upload step").meta_tone(PaletteTone::Critical),
            ],
        ),
        CommandGroup::new(
            "Projects",
            [
                MenuItem::action("harbor")
                    .hint("exports and imports")
                    .icon(Icon::FolderGit2)
                    .meta("12 jobs"),
                MenuItem::action("juniper").icon(Icon::FolderGit2).meta("4 jobs"),
                MenuItem::action("larkspur")
                    .icon(Icon::FolderGit2)
                    .meta("7 jobs")
                    .shortcut("G L"),
            ],
        ),
    ];
    palette_of(state, ui, "story-palette-summaries", &groups);
}

/// The palette as a chooser of its own, picking a run to compare: a second line in a status ink,
/// and a one-line row's hint in one too, as the web's `Chooser`.
pub fn palette_chooser(state: &mut State, ui: &mut Ui) {
    let groups = vec![
        CommandGroup::new(
            "Runs of nightly-export",
            [
                MenuItem::action("Run 4812")
                    .detail("Failed at upload: connection reset")
                    .tone(PaletteTone::Critical)
                    .code("ada")
                    .icon(Icon::Workflow),
                MenuItem::action("Run 4811")
                    .detail("running")
                    .tone(PaletteTone::Info)
                    .code("scheduler")
                    .icon(Icon::Workflow),
                MenuItem::action("Run 4810")
                    .detail("succeeded")
                    .tone(PaletteTone::Good)
                    .code("scheduler")
                    .icon(Icon::Workflow),
                MenuItem::action("Run 4790")
                    .hint("73 rows rejected")
                    .tone(PaletteTone::Warning)
                    .icon(Icon::Workflow),
                MenuItem::action("Run 4788")
                    .icon(Icon::Workflow)
                    .disabled_because("Still running"),
            ],
        )
        .verb("Compare"),
    ];
    palette_of(state, ui, "story-palette-chooser", &groups);
}

/// Rows that do different things and are different things: a verb per group, a kind per row, and
/// the foot saying the active row's verb beside Enter, as the web's `Verbs and kinds`.
pub fn palette_verbs_and_kinds(state: &mut State, ui: &mut Ui) {
    let groups = vec![
        CommandGroup::new(
            "Actions",
            [
                MenuItem::action("Rerun nightly-export").icon(Icon::RotateCcw),
                MenuItem::action("Cancel import-orders").icon(Icon::CircleStop),
            ],
        )
        .verb("Run"),
        CommandGroup::new(
            "Recent",
            [
                MenuItem::action("Runs").icon(Icon::Play).kind("Page"),
                MenuItem::action("nightly-export")
                    .icon(Icon::Workflow)
                    .hint("failed 02:00")
                    .kind("Job"),
                MenuItem::action("sync-inventory")
                    .icon(Icon::ScrollText)
                    .code("01a1a5c6")
                    .kind("Run"),
                MenuItem::action("harbor").icon(Icon::FolderGit2).kind("Project"),
            ],
        ),
        CommandGroup::new(
            "Pages",
            [
                MenuItem::action("Jobs")
                    .icon(Icon::ListChecks)
                    .kind("Page")
                    .shortcut("G J"),
                MenuItem::action("People").icon(Icon::Users).kind("Page"),
            ],
        )
        .kind("Page"),
        CommandGroup::new(
            "Projects",
            [
                MenuItem::action("juniper").icon(Icon::FolderGit2),
                MenuItem::action("larkspur").icon(Icon::FolderGit2),
            ],
        )
        .verb("Switch"),
    ];
    let (query, highlight) = state.palettes.entry("story-palette-verbs").or_default();
    CommandPalette::new("story-palette-verbs", &groups, query, highlight)
        .foot(PaletteFoot::new().mark(TIDEVANN_MARK).name("Tidevann").keys("⌘K"))
        .show(ui.ctx());
}

/// A wider palette as a chooser: a line over the search saying what is chosen, rows whose words
/// wrap whole, and jobs named by their codes, as the web's `Wide chooser`.
pub fn palette_wide_chooser(state: &mut State, ui: &mut Ui) {
    let groups = vec![
        CommandGroup::new(
            "Start from",
            [
                MenuItem::action("A schedule")
                    .hint("Runs the job at set times, such as every night at 02:00 in the worker")
                    .code("cron")
                    .icon(Icon::CalendarClock),
                MenuItem::action("A call from another service")
                    .hint("Runs when the api is called at its own address on example.org")
                    .code("webhook")
                    .icon(Icon::Workflow),
            ],
        )
        .verb("Start"),
        CommandGroup::new(
            "Copy a job",
            [
                MenuItem::action("nightly-export")
                    .mono(true)
                    .hint("harbor")
                    .icon(Icon::Workflow),
                MenuItem::action("import-orders")
                    .mono(true)
                    .hint("larkspur")
                    .icon(Icon::Workflow),
            ],
        )
        .verb("Copy"),
    ];
    let (query, highlight) = state.palettes.entry("story-palette-wide").or_default();
    CommandPalette::new("story-palette-wide", &groups, query, highlight)
        .width(512.0)
        .description("Choose how the new job starts.")
        .wrap(true)
        .show(ui.ctx());
}

/// A command the app refused: the palette stays open and says why under its rows, until the
/// query changes or another command is chosen, as the web's `Refused` once Rerun was refused.
pub fn palette_refused(state: &mut State, ui: &mut Ui) {
    let groups = vec![CommandGroup::new(
        "Run 4812",
        [
            MenuItem::action("Rerun nightly-export").icon(Icon::RotateCcw),
            MenuItem::action("Cancel the run").icon(Icon::CircleStop),
            MenuItem::action("Show the log").icon(Icon::ScrollText).shortcut("L"),
        ],
    )];
    let refusal = state
        .palette_refusal
        .get_or_insert_with(|| Some("Only an owner of harbor can rerun nightly-export; ask ada.".into()));
    let (query, highlight) = state.palettes.entry("story-palette-refused").or_default();
    CommandPalette::new("story-palette-refused", &groups, query, highlight)
        .refusal(refusal)
        .show(ui.ctx());
}
