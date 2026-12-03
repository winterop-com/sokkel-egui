use eframe::egui::Ui;
use sokkel_egui::{
    Button, ButtonVariant, CommandGroup, CommandPalette, DropdownMenu, Icon, MenuItem, PaletteTone, TextRole, tokens,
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
