use eframe::egui::{Id, Sense, Stroke, Ui, UiBuilder, vec2};
use sokkel_egui::{
    Badge, BoardChecklist, BoardItemPanel, Button, ButtonSize, ButtonVariant, ChecklistStep, Chip, ChipTone,
    DescriptionList, DetailPane, DetailSection, DiffView, Icon, IconButton, MenuItem, Rail, RailEntry, RailGroup,
    RailMode, Shell, ShellPart, SidePanel, SoleTab, StatusLine, StatusTone, TextRole, Timeline, TimelineEvent, TopBar,
    panel_section, panel_section_last, tokens,
};

use super::{State, section};

/// Tidevann's places, grouped as its rail groups them.
fn places() -> Vec<RailGroup> {
    vec![
        RailGroup::new(None, [RailEntry::new("overview", "Overview", Icon::LayoutDashboard)]),
        RailGroup::new(
            Some("Operate"),
            [
                RailEntry::new("runs", "Runs", Icon::Play).count(12),
                RailEntry::new("schedules", "Schedules", Icon::CalendarClock),
            ],
        ),
        RailGroup::new(Some("Build"), [RailEntry::new("jobs", "Jobs", Icon::Box)]),
        RailGroup::new(Some("System"), [RailEntry::new("settings", "Settings", Icon::Settings)]),
    ]
}

/// One app frame at `size`: the rail, the top bar with the trail, a page of runs and the foot.
fn frame(state: &mut State, ui: &mut Ui, size: eframe::egui::Vec2, collapsed: bool) {
    frame_with(state, ui, size, collapsed, |shell| shell.collapsed(collapsed));
}

/// One app frame at `size`, the shell laid out as `shell` says: with a foot, the status line in it.
fn frame_with(
    state: &mut State,
    ui: &mut Ui,
    size: eframe::egui::Vec2,
    collapsed: bool,
    shell: impl FnOnce(Shell) -> Shell,
) {
    let t = tokens(ui.ctx());
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let groups = places();
    let place = groups
        .iter()
        .flat_map(|g| &g.entries)
        .find(|e| e.id == state.place)
        .map_or("Runs".to_owned(), |e| e.label.clone());
    shell(Shell::new().framed(true)).show(ui, rect, |part, ui| match part {
        ShellPart::Rail => {
            ui.add(Rail::new("Tidevann", &groups, &mut state.place).collapsed(collapsed));
        }
        ShellPart::RailFoot => {
            sokkel_egui::AccountMenu::new("ada")
                .place("tidevann.example.org")
                .show(ui);
        }
        ShellPart::Top => {
            TopBar::new(&["Tidevann", &place]).show(ui, |ui| {
                ui.add(Button::new("New").icon(Icon::Plus).size(ButtonSize::Sm));
                ui.add(
                    Button::new("Search")
                        .icon(Icon::Search)
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm),
                );
            });
        }
        ShellPart::Page => {
            let inset = t.density("page-inset-wide");
            ui.add_space(t.density("page-top"));
            ui.horizontal(|ui| {
                ui.add_space(inset);
                ui.vertical(|ui| {
                    ui.label(TextRole::PageTitle.rich(&t, &place).color(t.color("foreground")));
                    ui.add_space(12.0);
                    eframe::egui::Grid::new(("runs", collapsed, size.y as i32))
                        .num_columns(2)
                        .spacing(vec2(32.0, 12.0))
                        .show(ui, |ui| {
                            for (job, word, tone) in [
                                ("nightly-export", "succeeded", ChipTone::Good),
                                ("sync-inventory", "running", ChipTone::Info),
                                ("rebuild-index", "failed", ChipTone::Critical),
                                ("send-digest", "queued", ChipTone::Neutral),
                            ] {
                                ui.label(TextRole::Body.rich(&t, job).color(t.color("foreground")));
                                ui.add(Chip::new(word).tone(tone));
                                ui.end_row();
                            }
                        });
                });
            });
        }
        ShellPart::Foot => {
            ui.add(
                StatusLine::new("sync-inventory is running")
                    .tone(StatusTone::Live)
                    .live(true)
                    .fact("api, worker, scheduler")
                    .fact("v2.4.0"),
            );
        }
    });
}

/// One side panel `width` wide and 200 tall, its tabs `tabs` with `icons`, the shown tab held in
/// memory under `id`.
fn side_panel(ui: &mut Ui, id: &str, width: f32, tabs: &[&str], icons: &[Icon]) {
    let t = tokens(ui.ctx());
    let key = Id::unique(("story-side-panel", id));
    let mut active = ui.data(|d| d.get_temp::<usize>(key)).unwrap_or(1);
    let (rect, _) = ui.allocate_exact_size(vec2(width, 200.0), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, t.color("sidebar"));
    ui.painter().rect_stroke(
        rect,
        0.0,
        Stroke::new(1.0, t.color("border-strong")),
        eframe::egui::StrokeKind::Inside,
    );
    let mut inner = ui.new_child(UiBuilder::new().max_rect(rect));
    inner.set_clip_rect(rect);
    SidePanel::new(id, tabs, &mut active)
        .icons(icons)
        .show(&mut inner, |tab, ui| {
            panel_section(ui, tabs[tab], |ui| {
                ui.label(
                    TextRole::Body
                        .rich(&t, "nightly-export ran at 02:00 UTC")
                        .color(t.color("foreground")),
                );
            });
        });
    ui.data_mut(|d| d.insert_temp(key, active));
}

pub fn side_panel_story(_: &mut State, ui: &mut Ui) {
    let tabs = ["Details", "Steps", "Log", "Outputs"];
    let icons = [Icon::Info, Icon::ListChecks, Icon::ScrollText, Icon::Package];
    section(ui, "Labels that fit");
    side_panel(ui, "wide", 352.0, &tabs, &icons);
    section(ui, "Too narrow: each tab its icon, its label in a tooltip");
    side_panel(ui, "icons", 220.0, &tabs, &icons);
    section(ui, "Too narrow without icons: the labels scroll");
    side_panel(ui, "scroll", 220.0, &tabs, &[]);
}

/// A panel's head with one tab, and its strip with the add, the more and each tab's close.
pub fn side_panel_heads(_: &mut State, ui: &mut Ui) {
    let t = tokens(ui.ctx());
    let framed = |ui: &mut Ui, width: f32, draw: &mut dyn FnMut(&mut Ui)| {
        let (rect, _) = ui.allocate_exact_size(vec2(width, 120.0), Sense::hover());
        ui.painter().rect_filled(rect, 0.0, t.color("sidebar"));
        ui.painter().rect_stroke(
            rect,
            0.0,
            Stroke::new(1.0, t.color("border-strong")),
            eframe::egui::StrokeKind::Inside,
        );
        let mut inner = ui.new_child(
            UiBuilder::new()
                .max_rect(rect)
                .layout(eframe::egui::Layout::top_down(eframe::egui::Align::Min)),
        );
        inner.set_clip_rect(rect);
        draw(&mut inner);
    };
    let body = |ui: &mut Ui| {
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            ui.add_space(14.0);
            ui.label(
                TextRole::Body
                    .rich(&t, "nightly-export ran at 02:00 UTC")
                    .color(t.color("foreground")),
            );
        });
    };
    section(ui, "One tab: its label as the panel's title, or a strip of one");
    ui.horizontal(|ui| {
        framed(ui, 320.0, &mut |ui| {
            let mut active = 0;
            SidePanel::new("story-sole-title", &["Details"], &mut active).show(ui, |_, ui| body(ui));
        });
        ui.add_space(16.0);
        framed(ui, 320.0, &mut |ui| {
            let mut active = 0;
            SidePanel::new("story-sole-tab", &["Details"], &mut active)
                .sole_tab(SoleTab::Tab)
                .show(ui, |_, ui| body(ui));
        });
    });
    section(ui, "The strip's add and more, each tab's close");
    let menu = [MenuItem::action("Pin the panel"), MenuItem::action("Close every tab")];
    framed(ui, 420.0, &mut |ui| {
        let mut active = 1;
        SidePanel::new("story-strip", &["Details", "Log", "Outputs"], &mut active)
            .add_button(true)
            .menu(&menu)
            .closable(true)
            .show(ui, |_, ui| body(ui));
    });
}

/// A panel an app sets beside its page: at the page's start with `side` left, its edge and resize
/// edge at its end; at the end held still with `resizable` off; and one held between 240 and 320.
pub fn side_panel_placed(_: &mut State, ui: &mut Ui) {
    use sokkel_egui::SidePanelSide;
    let t = tokens(ui.ctx());
    let page = |ui: &mut Ui, draw: &mut dyn FnMut(&mut Ui)| {
        let (rect, _) = ui.allocate_exact_size(vec2(720.0, 180.0), Sense::hover());
        ui.painter().rect_filled(rect, 0.0, t.color("background"));
        ui.painter().rect_stroke(
            rect,
            0.0,
            Stroke::new(1.0, t.color("border-strong")),
            eframe::egui::StrokeKind::Inside,
        );
        let mut inner = ui.new_child(
            UiBuilder::new()
                .max_rect(rect.shrink(1.0))
                .layout(eframe::egui::Layout::top_down(eframe::egui::Align::Min)),
        );
        inner.set_clip_rect(rect.shrink(1.0));
        draw(&mut inner);
    };
    let body = |ui: &mut Ui| {
        panel_section_last(ui, "Schedule", |ui| {
            ui.label(
                TextRole::Body
                    .rich(&t, "nightly-export runs at 02:00 UTC")
                    .color(t.color("foreground")),
            );
        });
    };
    section(
        ui,
        "Left: the edge and the resize edge at its end, 8 kept at the head's end",
    );
    page(ui, &mut |ui| {
        let mut active = 0;
        SidePanel::new("story-placed-left", &["Jobs", "Schedules"], &mut active)
            .side(SidePanelSide::Left)
            .show(ui, |_, ui| body(ui));
    });
    section(ui, "Right and held still: the edge, no resize edge");
    page(ui, &mut |ui| {
        let mut active = 0;
        SidePanel::new("story-placed-fixed", &["Details"], &mut active)
            .side(SidePanelSide::Right)
            .resizable(false)
            .default_size(300.0)
            .show(ui, |_, ui| body(ui));
    });
    section(ui, "Held between 240 and 320, the app keeping its width");
    page(ui, &mut |ui| {
        let key = Id::unique("story-placed-size");
        let mut size: f32 = ui.data(|d| d.get_temp(key)).unwrap_or(260.0);
        let mut active = 0;
        SidePanel::new("story-placed-held", &["Details", "Log"], &mut active)
            .side(SidePanelSide::Right)
            .min_size(240.0)
            .max_size(320.0)
            .size(&mut size)
            .show(ui, |_, ui| body(ui));
        ui.data_mut(|d| d.insert_temp(key, size));
    });
}

/// The shortcuts dialog over the page: the keys bound with a label grouped, a sequence's two
/// presses with "then" between, the shell's own `?`, then the keys the app answers itself.
pub fn shell_shortcuts(_: &mut State, ui: &mut Ui) {
    use sokkel_egui::{KeyBinding, Shortcut, ShortcutGroup, ShortcutsDialog};
    section(ui, "Opened on ?: every key with a label, grouped");
    let bindings = [
        KeyBinding::new("go-runs", "g")
            .then("r")
            .label("Go to runs")
            .group("Navigation"),
        KeyBinding::new("go-jobs", "g")
            .then("j")
            .label("Go to jobs")
            .group("Navigation"),
        KeyBinding::new("search", "/").label("Search runs"),
        KeyBinding::new("new-run", "n").label("Start a run"),
        KeyBinding::new("shortcuts", "?").label("Show the keyboard shortcuts"),
    ];
    let groups = [ShortcutGroup::new(
        "Runs",
        [
            Shortcut::new("next", "Next run", &["J"]),
            Shortcut::new("previous", "Previous run", &["K"]),
            Shortcut::new("rerun", "Run again", &["Shift", "R"]),
        ],
    )];
    let mut open = true;
    ShortcutsDialog::new(&mut open)
        .bindings(&bindings)
        .groups(&groups)
        .show(ui.ctx());
}

pub fn status_line_story(_: &mut State, ui: &mut Ui) {
    let line = |ui: &mut Ui, width: f32| {
        let (rect, _) = ui.allocate_exact_size(vec2(width, 28.0), Sense::hover());
        let mut inner = ui.new_child(UiBuilder::new().max_rect(rect));
        inner.add(
            StatusLine::new("sync-inventory is running")
                .tone(StatusTone::Live)
                .fact("api, worker, scheduler")
                .item("next", "send-digest at 09:15 UTC")
                .item_code("version", "v2.4.0-rc.3+build.20261122"),
        );
    };
    section(ui, "Room for every fact");
    line(ui, 960.0);
    section(
        ui,
        "Narrow: a fact with no room left drops out of sight whole, from the end",
    );
    line(ui, 560.0);
    section(ui, "Too narrow for one: the first fact alone, its value cut short");
    line(ui, 140.0);
}

/// The server among the facts: up and being asked, a dot alone; not answering, or in a state of the
/// app's own, its words after the name in the state's ink.
pub fn status_line_server(_: &mut State, ui: &mut Ui) {
    use sokkel_egui::{ServerOwnState, ServerState, StatusServer};
    let states = [ServerOwnState {
        name: "degraded",
        words: "Slow to answer",
        color: "warning",
    }];
    let line = |ui: &mut Ui, width: f32, server: StatusServer| {
        let (rect, _) = ui.allocate_exact_size(vec2(width, 28.0), Sense::hover());
        let mut inner = ui.new_child(UiBuilder::new().max_rect(rect));
        inner.add(StatusLine::new("All changes saved").item("going", 2).server(server));
    };
    section(ui, "Connected: the dot alone");
    line(ui, 720.0, StatusServer::new("Tidevann records", ServerState::Up));
    section(ui, "Being asked: the dot pulses");
    line(ui, 720.0, StatusServer::new("Tidevann records", ServerState::Checking));
    section(ui, "Not answering: its words after the name");
    line(ui, 720.0, StatusServer::new("Tidevann records", ServerState::Down));
    section(ui, "A state of the app's own, the name as code");
    line(
        ui,
        720.0,
        StatusServer::new("tidevann-api", ServerState::Own("degraded"))
            .states(&states)
            .code(true),
    );
    section(ui, "Alone and too wide: the name cut short, the dot and the words kept");
    let (rect, _) = ui.allocate_exact_size(vec2(260.0, 28.0), Sense::hover());
    let mut inner = ui.new_child(UiBuilder::new().max_rect(rect));
    inner.add(
        StatusLine::new("All changes saved").server(StatusServer::new("Tidevann records, harbor", ServerState::Down)),
    );
}

pub fn shell(state: &mut State, ui: &mut Ui) {
    let width = ui.available_width();
    section(ui, "Open");
    frame(state, ui, vec2(width, 440.0), false);
    section(ui, "The rail collapsed");
    frame(state, ui, vec2(width, 360.0), true);
}

/// A frame whose app gives no foot: no strip and no foot row, the account at the rail's own foot
/// and the page to the frame's bottom edge; then the rail narrowed by the shell's rail mode.
pub fn shell_no_foot(state: &mut State, ui: &mut Ui) {
    let width = ui.available_width();
    section(ui, "No foot");
    frame_with(state, ui, vec2(width, 320.0), false, |shell| shell.foot(false));
    section(ui, "No foot, the rail narrowed by its mode");
    frame_with(state, ui, vec2(width, 260.0), false, |shell| {
        shell.foot(false).rail_mode(RailMode::Collapsed)
    });
}

/// The rail hidden by the shell's rail mode: out of the frame at every width, the top bar's menu
/// button at its start opening it as the drawer.
pub fn shell_rail_hidden(state: &mut State, ui: &mut Ui) {
    let width = ui.available_width();
    section(ui, "The rail hidden behind the menu button");
    frame_with(state, ui, vec2(width, 360.0), false, |shell| {
        shell.rail_mode(RailMode::Hidden)
    });
}

/// A shell whose page states its trail for the top bar: the bar draws the places above the page,
/// each a link, a chevron after the last, and the page's header draws none.
pub fn shell_stated_trail(state: &mut State, ui: &mut Ui) {
    use sokkel_egui::{Crumb, Page, PageHeader};
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(width, 300.0), Sense::hover());
    let groups = places();
    Shell::new().framed(true).show(ui, rect, |part, ui| match part {
        ShellPart::Rail => {
            ui.add(Rail::new("Tidevann", &groups, &mut state.place));
        }
        ShellPart::Top => {
            TopBar::new(&["Tidevann"]).in_shell(true).show(ui, |ui| {
                ui.add(Button::new("New").icon(Icon::Plus).size(ButtonSize::Sm));
            });
        }
        ShellPart::Page => {
            Page::show(ui, |ui| {
                PageHeader::new("nightly-export")
                    .code("job_7f3a91")
                    .trail([Crumb::new("Tidevann").link(true), Crumb::new("Jobs").link(true)])
                    .in_shell(true)
                    .show(ui, |ui| {
                        ui.add(Button::new("Run now").icon(Icon::Play).size(ButtonSize::Sm));
                    });
            });
        }
        _ => {}
    });
    section(ui, "The bar's own trail ending at the place above");
    let (rect, _) = ui.allocate_exact_size(vec2(width, t_top(ui)), Sense::hover());
    let mut bar = ui.new_child(UiBuilder::new().max_rect(rect));
    TopBar::new(&["Tidevann", "Jobs", "nightly-export"])
        .linked(true)
        .ancestor(true)
        .show(&mut bar, |_| {});
}

/// The runs screen handing the shell its side panel: the chosen run's details as the shell's
/// right column, the screen holding whether it is open, so choosing a row opens it on that run and
/// the toggle in the window's corner, named for the run, closes it.
pub fn shell_screen_panel(state: &mut State, ui: &mut Ui) {
    use sokkel_egui::{ListRow, ListRows, Page, PageHeader, ShellPanel, ShellPanelWords};
    const RUNS: [(&str, &str, &str); 4] = [
        ("run_4821", "nightly-export", "succeeded"),
        ("run_4820", "sync-inventory", "failed"),
        ("run_4819", "nightly-export", "succeeded"),
        ("run_4818", "sync-inventory", "succeeded"),
    ];
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(width, 420.0), Sense::hover());
    let groups = places();
    let (chosen, open) = &mut state.screen_panel;
    Shell::new().framed(true).show(ui, rect, |part, ui| match part {
        ShellPart::Rail => {
            ui.add(Rail::new("Tidevann", &groups, &mut state.place));
        }
        ShellPart::Top => {
            TopBar::new(&["Tidevann", "Runs"]).show(ui, |_| {});
        }
        ShellPart::Page => {
            Page::show(ui, |ui| {
                PageHeader::new("Runs")
                    .description("Every run of every job in harbor, newest first.")
                    .show(ui, |_| {});
                let rows = RUNS
                    .iter()
                    .enumerate()
                    .map(|(at, (id, job, run_state))| {
                        ListRow::new(*job)
                            .detail(format!("{id} \u{b7} {run_state}"))
                            .pressable(true)
                            .current(*open && at == *chosen)
                    })
                    .collect();
                if let Some(at) = ListRows::new(rows).show(ui) {
                    *chosen = at;
                    *open = true;
                }
            });
            let (id, job, run_state) = RUNS[*chosen];
            let _ = ShellPanel::new("story-runs-panel")
                .open(open)
                .words(ShellPanelWords {
                    show: "Show the run".into(),
                    hide: "Hide the run".into(),
                })
                .show(ui, |ui| {
                    let tabs = [id];
                    let mut active = 0;
                    SidePanel::new("story-runs-panel-tabs", &tabs, &mut active).show(ui, |_, ui| {
                        panel_section(ui, job, |ui| {
                            DescriptionList::new()
                                .item("State", |ui| {
                                    let tone = if run_state == "failed" {
                                        ChipTone::Critical
                                    } else {
                                        ChipTone::Good
                                    };
                                    ui.add(Chip::new(run_state).tone(tone));
                                })
                                .text("Project", "harbor")
                                .text("Started by", "scheduler")
                                .show(ui);
                        });
                    });
                });
        }
        _ => {}
    });
}

fn t_top(ui: &Ui) -> f32 {
    tokens(ui.ctx()).length("spacing-shell-top")
}

/// A side panel `width` by `height` on the sidebar's ground, its one tab `tab` holding `pane`.
fn detail_panel(ui: &mut Ui, id: &str, width: f32, height: f32, tab: &str, pane: impl FnOnce(&mut Ui)) {
    let t = tokens(ui.ctx());
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, t.color("sidebar"));
    ui.painter().rect_stroke(
        rect,
        0.0,
        Stroke::new(1.0, t.color("border-strong")),
        eframe::egui::StrokeKind::Inside,
    );
    let mut inner = ui.new_child(UiBuilder::new().max_rect(rect));
    inner.set_clip_rect(rect);
    let tabs = [tab];
    let mut active = 0;
    let mut pane = Some(pane);
    SidePanel::new(("story-detail-pane", id), &tabs, &mut active).show(&mut inner, |_, ui| {
        if let Some(pane) = pane.take() {
            pane(ui);
        }
    });
}

/// A run's facts, as the web's `Facts` and `Sections` stories give them.
fn run_facts<'a>() -> DescriptionList<'a> {
    DescriptionList::new()
        .code("Job", "nightly-export")
        .item("State", |ui| {
            ui.add(Chip::new("failed").tone(ChipTone::Critical));
        })
        .text("Started by", "scheduler")
        .text("Started", "Today, 02:00")
}

/// The run's steps, as the web's `Sections` story lists them.
fn run_steps(t: &sokkel_egui::Tokens) -> Vec<TimelineEvent> {
    let step = |title: &str, at: &str, detail: Option<&str>, status: &str| TimelineEvent {
        title: title.into(),
        at: at.into(),
        detail: detail.map(Into::into),
        tone: Some(t.color(&format!("status-{status}"))),
        ..Default::default()
    };
    vec![
        step("fetch", "02:00:05", None, "succeeded"),
        step("transform", "02:00:06", None, "succeeded"),
        step("validate", "02:00:08", Some("37 rows rejected"), "failed"),
        step("upload", "", Some("skipped"), "skipped"),
    ]
}

pub fn detail_pane_story(_: &mut State, ui: &mut Ui) {
    let t = tokens(ui.ctx());
    // three columns 16 apart in the canvas's width
    let width = ((ui.available_width() - 32.0) / 3.0).floor();
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 16.0;
        ui.vertical(|ui| {
            ui.set_width(width);
            section(ui, "Facts");
            detail_panel(ui, "facts", width, 236.0, "Details", |ui| {
                DetailPane::new()
                    .section(DetailSection::new("run", "Run").facts(run_facts().numeric("Duration", "8s")))
                    .show(ui);
            });
            section(ui, "Section actions, a set term column");
            detail_panel(ui, "actions", width, 288.0, "Details", |ui| {
                DetailPane::new()
                    .term_width(64.0)
                    .section(
                        DetailSection::new("schedule", "Schedule")
                            .actions(|ui| {
                                ui.add(IconButton::new(Icon::Pencil, "Edit the schedule").xs());
                            })
                            .facts(
                                DescriptionList::new()
                                    .code("Cron", "0 2 * * *")
                                    .text("Zone", "UTC")
                                    .maybe("Next", None::<String>),
                            ),
                    )
                    .section(
                        DetailSection::new("owner", "Owner")
                            .facts(DescriptionList::new().text("Person", "ada").text("Project", "harbor")),
                    )
                    .show(ui);
            });
        });
        ui.vertical(|ui| {
            ui.set_width(width);
            section(ui, "Sections, then the verbs");
            detail_panel(ui, "sections", width, 520.0, "Details", |ui| {
                let steps = run_steps(&t);
                DetailPane::new()
                    .section(DetailSection::new("run", "Run").facts(run_facts()))
                    .section(DetailSection::new("steps", "Steps").content(move |ui| {
                        Timeline::new(steps).show(ui);
                    }))
                    .actions(|ui| {
                        ui.add(Button::new("Run again").size(ButtonSize::Sm));
                        ui.add(
                            Button::new("Edit the job")
                                .icon(Icon::Pencil)
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm),
                        );
                    })
                    .show(ui);
            });
        });
        ui.vertical(|ui| {
            ui.set_width(width);
            section(ui, "A sentence over the facts");
            detail_panel(ui, "summary", width, 440.0, "Event", |ui| {
                DetailPane::new()
                    .section(
                        DetailSection::new("event", "Event")
                            .summary("grace changed the schedule of nightly-export")
                            .facts(
                                DescriptionList::new()
                                    .code("Action", "job.update")
                                    .code("Object", "nightly-export")
                                    .text("When", "Today, 09:12 UTC")
                                    .code("From", "192.0.2.14"),
                            ),
                    )
                    .section(DetailSection::new("change", "Change").content(|ui| {
                        DiffView::new(
                            "story-detail-diff",
                            "schedule: \"0 2 * * *\"\n",
                            "schedule: \"0 3 * * *\"\n",
                        )
                        .title("nightly-export")
                        .small(true)
                        .show(ui);
                    }))
                    .show(ui);
            });
        });
    });
}

/// The checklist of HRB-142, as the web's stories give it.
pub fn checklist_steps() -> Vec<ChecklistStep> {
    vec![
        ChecklistStep::new("Reproduce with the November 1 feed", true),
        ChecklistStep::new("Guard transform against an empty feed", true),
        ChecklistStep::new("Add a validate rule for zero rows", false),
        ChecklistStep::new("Run nightly-export by hand", false),
    ]
}

/// The step ticked or unticked written back into the story's checklist.
fn keep(state: &mut State, change: Option<sokkel_egui::ChecklistChange>) {
    if let Some(change) = change
        && let Some(step) = state.checklist.get_mut(change.index)
    {
        step.done = change.done;
    }
}

pub fn board_item_panel_story(state: &mut State, ui: &mut Ui) {
    let t = tokens(ui.ctx());
    let steps = state.checklist.clone();
    let mut change = None;
    detail_panel(ui, "board-item", 384.0, 800.0, "Item", |ui| {
        let event = |title: &str, at: &str, tone: Option<&str>| TimelineEvent {
            title: title.into(),
            at: at.into(),
            tone: tone.map(|status| t.color(&format!("status-{status}"))),
            ..Default::default()
        };
        change = BoardItemPanel::new("nightly-export fails when the orders feed is empty")
            .code("HRB-142")
            .state("In progress", Some(Icon::CircleDot))
            .labels(|ui| {
                ui.add(Badge::new("bug").kind("pink"));
                ui.add(Badge::new("export").kind("teal"));
            })
            .description("With no orders in a day's feed, transform divides by zero and the run fails at validate.")
            .fields(
                DescriptionList::new()
                    .code("Project", "harbor")
                    .text("Assignee", "ada")
                    .text("Reporter", "margaret")
                    .text("Created", "October 28"),
            )
            .checklist(steps)
            .on_checklist_change(true)
            .activity([
                event("margaret opened it", "Oct 28", None),
                event("grace assigned it to ada", "Oct 30", None),
                event("nightly-export failed at validate", "04:00", Some("failed")),
            ])
            .show(ui)
            .checklist_change;
    });
    keep(state, change);
}

pub fn board_checklist_story(state: &mut State, ui: &mut Ui) {
    let steps = state.checklist.clone();
    let mut change = None;
    detail_panel(ui, "board-checklist", 320.0, 240.0, "Checklist", |ui| {
        change = BoardChecklist::new(steps).on_step_change(true).show(ui);
    });
    keep(state, change);
}

pub fn board_checklist_read_only_story(_: &mut State, ui: &mut Ui) {
    detail_panel(ui, "board-checklist-read-only", 320.0, 240.0, "Checklist", |ui| {
        BoardChecklist::new(checklist_steps()).show(ui);
    });
}
