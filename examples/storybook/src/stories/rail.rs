//! The rail as a list of an app's own things, after sokkel-ui's Patterns/Rail stories: titles as
//! written, folders that open, a menu on each entry, the place shown on its wash alone, and a chat
//! app's sidebar that puts the four together.

use eframe::egui::{self, Id, Sense, Ui, vec2};
use sokkel_egui::{
    Icon, MenuItem, PromptAnswer, PromptDialog, Rail, RailAction, RailActiveStyle, RailEntry, RailGroup, RailTitleStyle,
};

use super::{State, TIDEVANN_MARK, section};

fn held<T: Clone + Send + Sync + 'static>(ui: &Ui, key: &str, from: impl FnOnce() -> T) -> T {
    ui.data(|d| d.get_temp(Id::unique(("rail-story", key))))
        .unwrap_or_else(from)
}

fn hold<T: Clone + Send + Sync + 'static>(ui: &Ui, key: &str, value: T) {
    ui.data_mut(|d| d.insert_temp(Id::unique(("rail-story", key)), value));
}

/// The navigation the web's stories share: the workspace's places, its jobs and its settings.
fn navigation() -> Vec<RailGroup> {
    vec![
        RailGroup::new(
            None,
            [
                RailEntry::new("overview", "Overview", Icon::LayoutDashboard),
                RailEntry::new("runs", "Runs", Icon::Play).count(4),
                RailEntry::new("jobs", "Jobs", Icon::Workflow),
            ],
        ),
        RailGroup::new(
            Some("Workspace"),
            [
                RailEntry::new("servers", "Servers", Icon::Server),
                RailEntry::new("webhooks", "Webhooks", Icon::Webhook).unread(true),
                RailEntry::new("settings", "Settings", Icon::Settings),
            ],
        ),
    ]
}

/// The rail at its default width beside the next, as tall as `height`.
fn rail_box(ui: &mut Ui, height: f32, rail: impl FnOnce(&mut Ui)) {
    let (rect, _) = ui.allocate_exact_size(vec2(Rail::width(false), height), Sense::hover());
    ui.scope_builder(egui::UiBuilder::new().max_rect(rect), rail);
    ui.add_space(24.0);
}

/// Group titles as written, at the size of an entry's label (`titleStyle: 'sentence'`), beside the
/// default small upper-case titles; collapsed, each is the same rule.
pub fn sentence_titles(_: &mut State, ui: &mut Ui) {
    let caps = navigation();
    let sentence: Vec<RailGroup> = navigation()
        .into_iter()
        .map(|group| group.title_style(RailTitleStyle::Sentence))
        .collect();
    let mut place: String = held(ui, "sentence-place", || "runs".to_owned());
    section(ui, "Titles as written, the default caps, and collapsed");
    ui.horizontal_top(|ui| {
        rail_box(ui, 420.0, |ui| {
            ui.add(Rail::new("Tidevann", &sentence, &mut place).mark(TIDEVANN_MARK));
        });
        rail_box(ui, 420.0, |ui| {
            ui.add(Rail::new("Tidevann", &caps, &mut place).mark(TIDEVANN_MARK));
        });
        let (rect, _) = ui.allocate_exact_size(vec2(Rail::width(true), 420.0), Sense::hover());
        ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
            ui.add(
                Rail::new("Tidevann", &sentence, &mut place)
                    .mark(TIDEVANN_MARK)
                    .collapsed(true),
            );
        });
    });
    hold(ui, "sentence-place", place);
}

/// Projects as folders that open (`openIcon`): harbor holds the place shown and starts open, its
/// open folder in place of a chevron; juniper has a page of its own, so its folder is a button that
/// folds it beside the row that leads to the page; larkspur folds on a press anywhere on its row.
pub fn open_icons(_: &mut State, ui: &mut Ui) {
    let groups = vec![
        RailGroup::new(
            Some("Projects"),
            [
                RailEntry::new("harbor", "harbor", Icon::Folder)
                    .open_icon(Icon::FolderOpen)
                    .page(false)
                    .entries([
                        RailEntry::new("harbor/nightly-export", "nightly-export", Icon::Play),
                        RailEntry::new("harbor/sync-inventory", "sync-inventory", Icon::Play),
                    ]),
                RailEntry::new("juniper", "juniper", Icon::Folder)
                    .open_icon(Icon::FolderOpen)
                    .entries([
                        RailEntry::new("juniper/send-digest", "send-digest", Icon::Play),
                        RailEntry::new("juniper/import-orders", "import-orders", Icon::Play),
                    ]),
                RailEntry::new("larkspur", "larkspur", Icon::Folder)
                    .open_icon(Icon::FolderOpen)
                    .page(false)
                    .entries([RailEntry::new("larkspur/rebuild-index", "rebuild-index", Icon::Play)]),
            ],
        )
        .title_style(RailTitleStyle::Sentence),
    ];
    let mut place: String = held(ui, "open-place", || "harbor/sync-inventory".to_owned());
    section(
        ui,
        "Folders that open: harbor holding the place shown, juniper with a page of its own",
    );
    ui.horizontal_top(|ui| {
        rail_box(ui, 360.0, |ui| {
            ui.add(Rail::new("Tidevann", &groups, &mut place).mark(TIDEVANN_MARK));
        });
    });
    hold(ui, "open-place", place);
}

/// A place's menu: rename and delete, the app's own work.
fn place_menu(_: &RailEntry) -> Option<Vec<MenuItem>> {
    Some(vec![
        MenuItem::action("Rename").icon(Icon::PencilLine),
        MenuItem::Separator,
        MenuItem::action("Delete").icon(Icon::Trash2).destructive(),
    ])
}

/// A menu on each entry (`actions`): a more button at the row's end while the row is pointed at or
/// has keyboard focus, standing over its count, and the same menu on a right-click. Tab reaches the
/// button after its entry, and it is named for the entry ("Actions for Runs").
pub fn entry_menus(_: &mut State, ui: &mut Ui) {
    let groups = navigation();
    let mut place: String = held(ui, "menus-place", || "overview".to_owned());
    let mut chosen: Option<RailAction> = None;
    section(ui, "A menu on each entry, from its more button or a right-click");
    ui.horizontal_top(|ui| {
        rail_box(ui, 420.0, |ui| {
            ui.add(
                Rail::new("Tidevann", &groups, &mut place)
                    .mark(TIDEVANN_MARK)
                    .actions(&place_menu, &mut chosen),
            );
        });
    });
    hold(ui, "menus-place", place);
}

/// The place shown on its wash alone, without the bar at its start (`activeStyle="wash"`), its
/// corners rounded all round; beside it the default bar.
pub fn active_wash(_: &mut State, ui: &mut Ui) {
    let groups = navigation();
    let mut place: String = held(ui, "wash-place", || "runs".to_owned());
    section(ui, "The wash alone, and the default bar over the wash");
    ui.horizontal_top(|ui| {
        rail_box(ui, 420.0, |ui| {
            ui.add(
                Rail::new("Tidevann", &groups, &mut place)
                    .mark(TIDEVANN_MARK)
                    .active_style(RailActiveStyle::Wash),
            );
        });
        rail_box(ui, 420.0, |ui| {
            ui.add(Rail::new("Tidevann", &groups, &mut place).mark(TIDEVANN_MARK));
        });
    });
    hold(ui, "wash-place", place);
}

/// An editor's ribbon (`ribbon`): Home a place, then presses that switch the sidebar beside it,
/// Pages pressed. In the ribbon the press wears the place's wash (and, expanded, the bar) and Home,
/// the place shown, is not marked; without it Home wears the wash and Pages the accent on its icon
/// alone.
pub fn ribbon(_: &mut State, ui: &mut Ui) {
    let shown: String = held(ui, "ribbon-shown", || "pages".to_owned());
    let groups = vec![
        RailGroup::new(None, [RailEntry::new("home", "Home", Icon::House)]),
        RailGroup::new(
            None,
            [
                ("pages", "Pages", Icon::Files),
                ("search", "Search", Icon::Search),
                ("tags", "Tags", Icon::Tag),
            ]
            .map(|(id, label, icon)| RailEntry::new(id, label, icon).press(shown == id)),
        ),
    ];
    let mut place = "home".to_owned();
    let mut pressed: Option<String> = None;
    section(
        ui,
        "A ribbon strip, the same strip without ribbon, and an expanded ribbon",
    );
    ui.horizontal_top(|ui| {
        for (ribbon, strip) in [(true, true), (false, true), (true, false)] {
            let width = if strip { 57.0 } else { Rail::width(false) };
            let (rect, _) = ui.allocate_exact_size(vec2(width, 360.0), Sense::hover());
            ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
                ui.add(
                    Rail::new("Tidevann", &groups, &mut place)
                        .strip(strip)
                        .labels(false)
                        .mark(TIDEVANN_MARK)
                        .ribbon(ribbon)
                        .presses(&mut pressed),
                );
            });
            ui.add_space(48.0);
        }
    });
    // the pressed one folds its sidebar away, another shows its own
    if let Some(id) = pressed {
        hold(ui, "ribbon-shown", if id == shown { String::new() } else { id });
    }
}

/// One conversation in a sidebar of the app's own things.
#[derive(Clone, Debug)]
struct Talk {
    id: String,
    label: String,
    project: Option<String>,
    pinned: bool,
}

fn talks() -> Vec<Talk> {
    [
        ("export-failures", "Why nightly-export failed", None, true),
        ("release-steps", "Release steps for the worker", None, true),
        ("harbor-sync", "sync-inventory over the weekend", Some("harbor"), false),
        ("harbor-index", "rebuild-index timings", Some("harbor"), false),
        ("juniper-digest", "send-digest wording", Some("juniper"), false),
        (
            "larkspur-orders",
            "import-orders field mapping",
            Some("larkspur"),
            false,
        ),
        ("scheduler-drift", "Scheduler clock drift", None, false),
        ("api-limits", "Rate limits on the api", None, false),
        ("queued-runs", "Runs stuck in queued", None, false),
    ]
    .into_iter()
    .map(|(id, label, project, pinned)| Talk {
        id: id.into(),
        label: label.into(),
        project: project.map(Into::into),
        pinned,
    })
    .collect()
}

/// What the chat sidebar keeps: its conversations, its projects, the one shown, and the thing
/// being renamed (its entry's id and its label).
#[derive(Clone, Debug)]
struct Chats {
    talks: Vec<Talk>,
    projects: Vec<String>,
    shown: String,
    renaming: Option<(String, String)>,
}

impl Default for Chats {
    fn default() -> Self {
        Self {
            talks: talks(),
            projects: ["harbor", "juniper", "larkspur"].map(String::from).to_vec(),
            shown: "harbor-sync".into(),
            renaming: None,
        }
    }
}

const PROJECT: &str = "project:";

/// A conversation's menu: pin or unpin, rename, and delete.
fn talk_menu(pinned: bool) -> Vec<MenuItem> {
    vec![
        if pinned {
            MenuItem::action("Unpin").icon(Icon::PinOff)
        } else {
            MenuItem::action("Pin").icon(Icon::Pin)
        },
        MenuItem::action("Rename").icon(Icon::PencilLine),
        MenuItem::Separator,
        MenuItem::action("Delete").icon(Icon::Trash2).destructive(),
    ]
}

/// A project's menu: rename and delete, its conversations with it.
fn project_menu() -> Vec<MenuItem> {
    vec![
        MenuItem::action("Rename").icon(Icon::PencilLine),
        MenuItem::Separator,
        MenuItem::action("Delete").icon(Icon::Trash2).destructive(),
    ]
}

impl Chats {
    fn groups(&self) -> Vec<RailGroup> {
        let talk = |one: &Talk| RailEntry::text(one.id.clone(), one.label.clone());
        vec![
            RailGroup::new(
                None,
                [
                    RailEntry::new("new", "New conversation", Icon::SquarePen),
                    RailEntry::new("search", "Search", Icon::Search),
                    RailEntry::new("library", "Library", Icon::Library),
                ],
            ),
            RailGroup::new(Some("Pinned"), self.talks.iter().filter(|one| one.pinned).map(talk))
                .title_style(RailTitleStyle::Sentence),
            RailGroup::new(
                Some("Projects"),
                self.projects.iter().map(|project| {
                    RailEntry::new(format!("{PROJECT}{project}"), project.clone(), Icon::Folder)
                        .open_icon(Icon::FolderOpen)
                        .page(false)
                        .entries(
                            self.talks
                                .iter()
                                .filter(|one| one.project.as_ref() == Some(project) && !one.pinned)
                                .map(talk),
                        )
                }),
            )
            .title_style(RailTitleStyle::Sentence),
            RailGroup::new(
                Some("Recent"),
                self.talks
                    .iter()
                    .filter(|one| one.project.is_none() && !one.pinned)
                    .map(talk),
            )
            .title_style(RailTitleStyle::Sentence),
        ]
    }

    fn menu(&self, entry: &RailEntry) -> Option<Vec<MenuItem>> {
        if entry.id.starts_with(PROJECT) {
            return Some(project_menu());
        }
        let one = self.talks.iter().find(|one| one.id == entry.id)?;
        Some(talk_menu(one.pinned))
    }

    /// Does what the chosen item says: the menu's items are numbered as [`Chats::menu`] gives them.
    fn act(&mut self, chosen: &RailAction, label: &str) {
        if let Some(project) = chosen.entry.strip_prefix(PROJECT) {
            match chosen.item {
                0 => self.renaming = Some((chosen.entry.clone(), label.to_owned())),
                2 => {
                    self.projects.retain(|one| one != project);
                    self.talks.retain(|one| one.project.as_deref() != Some(project));
                }
                _ => {}
            }
            return;
        }
        match chosen.item {
            0 => {
                if let Some(one) = self.talks.iter_mut().find(|one| one.id == chosen.entry) {
                    one.pinned = !one.pinned;
                }
            }
            1 => self.renaming = Some((chosen.entry.clone(), label.to_owned())),
            3 => self.talks.retain(|one| one.id != chosen.entry),
            _ => {}
        }
    }

    fn rename(&mut self, label: String) {
        let Some((id, _)) = self.renaming.take() else {
            return;
        };
        if let Some(before) = id.strip_prefix(PROJECT) {
            for one in &mut self.talks {
                if one.project.as_deref() == Some(before) {
                    one.project = Some(label.clone());
                }
            }
            if let Some(project) = self.projects.iter_mut().find(|one| *one == before) {
                *project = label;
            }
        } else if let Some(one) = self.talks.iter_mut().find(|one| one.id == id) {
            one.label = label;
        }
    }
}

/// A chat app's sidebar as the rail: a few places at the top, then the app's own things under
/// sentence-case titles, pinned conversations, projects as folders that open with their
/// conversations under them, and the recent ones. The conversation shown wears the wash alone, with
/// no bar, and each conversation and project has a menu from its more button or a right-click: pin,
/// rename and delete, each doing what it says.
pub fn chat_sidebar(_: &mut State, ui: &mut Ui) {
    let mut chats: Chats = held(ui, "chats", Chats::default);
    let groups = chats.groups();
    let mut chosen: Option<RailAction> = None;
    let menu = |entry: &RailEntry| chats.menu(entry);
    // as tall as the whole list, which the rail does not scroll
    let (rect, _) = ui.allocate_exact_size(vec2(Rail::width(false), 752.0), Sense::hover());
    let mut shown = chats.shown.clone();
    ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
        ui.add(
            Rail::new("Tidevann", &groups, &mut shown)
                .mark(TIDEVANN_MARK)
                .active_style(RailActiveStyle::Wash)
                .actions(&menu, &mut chosen),
        );
    });
    chats.shown = shown;
    if let Some(chosen) = chosen {
        let label = groups
            .iter()
            .flat_map(|group| &group.entries)
            .flat_map(|entry| std::iter::once(entry).chain(&entry.entries))
            .find(|entry| entry.id == chosen.entry)
            .map(|entry| entry.label.clone())
            .unwrap_or_default();
        chats.act(&chosen, &label);
    }
    if let Some((_, label)) = chats.renaming.clone() {
        match PromptDialog::new("rail-story-rename", "Rename", "Name")
            .default_value(label)
            .show(ui.ctx())
        {
            Some(PromptAnswer::Submit(label)) => chats.rename(label),
            Some(_) => chats.renaming = None,
            None => {}
        }
    }
    hold(ui, "chats", chats);
}
