use eframe::egui::Ui;
use sokkel_egui::{
    Button, ButtonVariant, CommandGroup, CommandPalette, DropdownMenu, Icon, MenuItem, PaletteFoot, PaletteTone,
    TextRole, tokens,
};

use super::{State, section};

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

/// Tidevann's mark, as sokkel-ui's stories draw it (`fixtures/TidevannMark`).
const TIDEVANN_MARK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="64" height="64" fill="currentColor"><path d="M12 4c-1 1.8-3 3.5-3 5a3 3 0 0 0 6 0c0-1.5-2-3.2-3-5Z"/><path d="M5 13c2-2 4 2 7 0s5-2 7 0v1a7 7 0 0 1-14 0Z"/></svg>"#;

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
