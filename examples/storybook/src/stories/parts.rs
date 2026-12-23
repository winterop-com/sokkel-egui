//! The parts the status example brought into the library: each in its story, with Tidevann's data.

use eframe::egui::{self, Ui, vec2};
use sokkel_egui::{
    ActivityItem, ActivityList, ActivityTone, Agenda, AppBar, Banner, BannerTone, BarList, BarListItem, Button,
    ButtonSize, ButtonVariant, CalendarEvent, ChangeDirection, Chip, ChipBar, ChipTone, Choice, ChoiceList,
    DashboardArrange, DashboardEditActions, DashboardGrid, DashboardLayoutItem, DashboardPanel, DashboardRow,
    DashboardWidget, DateTimeField, Day, DayAgenda, DescriptionList, EmptyDays, FileKind, FilePreview, Gap, Icon,
    IconButton, KpiRow, Letter, LetterSender, LogLevel, LogLine, LogView, Markdown, Moment, PanelFigure, PanelSpan,
    PersonRow, Problem, ProblemTone, RepeatField, RepeatFrequency, RepeatRule, SearchField, Section, SeriesAction,
    SeriesScope, SeriesScopeAnswer, SeriesScopeDialog, SplitPane, Stack, Stat, StatPanel, Switch, TagChips, TextField,
    TextRole, Threshold, TimeRangePicker, Timeline, TimelineEvent, Tree, TreeNode, UptimeBar, UptimeDay, Variable,
    VariablesBar, WeekGrid, form_bar, tokens,
};
use sokkel_egui_charts::{BarPanel, GaugePanel, Series, TimeSeriesPanel};

use super::portraits::picture_of;
use super::{State, TIDEVANN_MARK, section};

/// The day the stories are set on, so they draw the same every time.
fn today() -> Day {
    Day::parse("2026-11-16").expect("a day")
}

pub fn icon_button(_: &mut State, ui: &mut Ui) {
    section(ui, "Beside a title");
    ui.horizontal(|ui| {
        let t = tokens(ui.ctx());
        ui.label(TextRole::Head.rich(&t, "nightly-export").color(t.color("foreground")));
        ui.add(IconButton::new(Icon::Pencil, "Rename nightly-export"));
        ui.add(IconButton::new(Icon::Copy, "Copy its id"));
        ui.add(IconButton::new(Icon::Trash2, "Delete nightly-export"));
    });
}

pub fn choice_list(state: &mut State, ui: &mut Ui) {
    ui.set_max_width(448.0);
    section(ui, "With a line under a choice");
    let choices = [
        Choice {
            value: "all",
            label: "Every service",
            description: None,
        },
        Choice {
            value: "some",
            label: "Some services",
            description: Some("Only the ones ticked below."),
        },
        Choice {
            value: "none",
            label: "No email",
            description: Some("The status page alone."),
        },
    ];
    ChoiceList::new("Hear about", &choices).show(ui, &mut state.choice);
}

pub fn date_time_field(state: &mut State, ui: &mut Ui) {
    ui.set_max_width(448.0);
    section(ui, "A window's start");
    DateTimeField::new("story-starts", "Starts", &mut state.starts, today())
        .min(sokkel_egui::Moment::new(today(), 9, 0))
        .show(ui);
    section(ui, "Before the earliest");
    let mut early = Some(sokkel_egui::Moment::new(today(), 8, 0));
    DateTimeField::new("story-early", "Starts", &mut early, today())
        .min(sokkel_egui::Moment::new(today(), 9, 0))
        .show(ui);
}

/// Ninety days of api, two of them with incidents.
fn days() -> Vec<UptimeDay> {
    (0..90)
        .map(|i| {
            let mut day = UptimeDay::new(today().plus(i - 89), Some(1.0));
            match i {
                41 => {
                    day.uptime = Some(0.9921);
                    day.status = Some("critical");
                    day.note = Some("Elevated error rates on the api".into());
                }
                86 => {
                    day.uptime = Some(0.9984);
                    day.status = Some("warning");
                    day.note = Some("Slow exports from storage".into());
                }
                12 => day.uptime = None,
                _ => {}
            }
            day
        })
        .collect()
}

pub fn uptime_bar(_: &mut State, ui: &mut Ui) {
    ui.set_max_width(560.0);
    section(ui, "The last ninety days");
    UptimeBar::new("story-uptime", &days()).show(ui);
}

pub fn chip_bar(state: &mut State, ui: &mut Ui) {
    section(ui, "Regions");
    let chips = [
        ("All", "All"),
        ("Europe", "Europe"),
        ("North America", "North America"),
        ("South America", "South America"),
        ("Africa", "Africa"),
        ("Asia", "Asia"),
        ("Oceania", "Oceania"),
    ];
    ChipBar::new("story-regions", &chips).show(ui, &mut state.region);
}

pub fn split_pane(_: &mut State, ui: &mut Ui) {
    section(ui, "Two panes, the rule dragged");
    let t = tokens(ui.ctx());
    let room = ui.available_rect_before_wrap();
    let height = 320.0_f32.min(room.height());
    ui.allocate_ui(vec2(room.width(), height), |ui| {
        ui.set_min_size(vec2(room.width(), height));
        SplitPane::new("story-split").default_share(0.6).show(
            ui,
            |ui| {
                ui.add_space(12.0);
                ui.label(
                    TextRole::Body
                        .rich(&t, "The sites on a map")
                        .color(t.color("muted-foreground")),
                );
            },
            |ui| {
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.add_space(12.0);
                    ui.label(
                        TextRole::Body
                            .rich(&t, "The sites in a table")
                            .color(t.color("muted-foreground")),
                    );
                });
            },
        );
    });
}

pub fn tag_chips(_: &mut State, ui: &mut Ui) {
    section(ui, "What an incident touches");
    let tags: Vec<String> = ["storage", "worker", "Frankfurt"]
        .into_iter()
        .map(String::from)
        .collect();
    ui.add(TagChips::new(&tags));
}

pub fn app_bar(_: &mut State, ui: &mut Ui) {
    section(ui, "A screen of its own");
    let trail = ["Tidevann status"];
    AppBar::new(&trail).mark(TIDEVANN_MARK).show(ui, |ui| {
        ui.add(IconButton::new(Icon::LayoutDashboard, "Open the board"));
        ui.add(
            Button::new("Subscribe")
                .icon(Icon::BellRing)
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Sm),
        );
    });
}

pub fn form_bar_story(_: &mut State, ui: &mut Ui) {
    ui.set_max_width(560.0);
    section(ui, "At a form's end");
    form_bar(ui, Some("No more than one email an update."), |ui| {
        ui.add(Button::new("Subscribe"));
    });
}

pub fn save_bar(_: &mut State, ui: &mut Ui) {
    section(ui, "Three edits unsaved");
    sokkel_egui::SaveBar::new(3).show(ui);
    ui.add_space(24.0);
    section(ui, "While the save is on its way");
    sokkel_egui::SaveBar::new(1).busy(true).show(ui);
}

pub fn banner(state: &mut State, ui: &mut Ui) {
    banners(state, ui, 0, None);
}

pub fn banner_narrow(state: &mut State, ui: &mut Ui) {
    ui.allocate_ui(vec2(320.0, 0.0), |ui| banners(state, ui, 1, Some(Icon::Rocket)));
}

/// The web story's banners stacked with no gap: the critical one dismissed into `shown[at]`, the
/// info one with `icon` in place of its mark.
fn banners(state: &mut State, ui: &mut Ui, at: usize, icon: Option<Icon>) {
    ui.spacing_mut().item_spacing.y = 0.0;
    let retry = |ui: &mut Ui| {
        ui.add(
            Button::new("Retry")
                .size(ButtonSize::Sm)
                .variant(ButtonVariant::Outline),
        );
    };
    if state.banners_shown[at] {
        Banner::new(BannerTone::Critical, "No answer from https://api.example.org.")
            .id_salt(("critical", at))
            .open(&mut state.banners_shown[at])
            .show_with(ui, retry);
    }
    Banner::new(
        BannerTone::Warning,
        "This instance is read-only while it is being upgraded to 1.5.0.",
    )
    .show(ui);
    let mut info = Banner::new(BannerTone::Info, "A newer version of the app is ready.").id_salt(("info", at));
    if let Some(icon) = icon {
        info = info.icon(icon);
    }
    info.show_with(ui, |ui| {
        ui.add(
            Button::new("Reload")
                .size(ButtonSize::Sm)
                .variant(ButtonVariant::Outline),
        );
    });
    Banner::new(BannerTone::Good, "All 18 jobs ran in the last hour.").show(ui);
}

pub fn problem(_: &mut State, ui: &mut Ui) {
    ui.set_max_width(896.0);
    ui.spacing_mut().item_spacing.y = 24.0;
    Problem::new("amount", "37 rows have an amount that is not a number")
        .detail("The first is row 112, where `amount` is `n/a`. Amounts are written like `12.50`.")
        .technical("at $.amount: 'n/a' does not match '^[0-9]+[.][0-9]{2}$'")
        .show(ui);
    Problem::new("api", "The api did not answer")
        .detail("No answer from `https://api.example.org` within 30 seconds. The job tries again in 5 minutes.")
        .technical("ConnectTimeout: timed out after 30000 ms\n  at fetch (worker/http.ts:88)")
        .show_with(
            ui,
            Some(&mut |ui: &mut Ui| {
                ui.add(
                    Button::new("Try now")
                        .size(ButtonSize::Sm)
                        .variant(ButtonVariant::Outline),
                );
            }),
        );
    Problem::new("currency", "12 rows had no currency")
        .tone(ProblemTone::Warning)
        .detail("They were read as `EUR`. Set `currency` on the source to stop guessing.")
        .show(ui);
}

pub fn timeline(_: &mut State, ui: &mut Ui) {
    ui.set_max_width(640.0);
    let t = tokens(ui.ctx());
    section(ui, "An incident's updates");
    Timeline::new([
        TimelineEvent {
            title: "Exports are back to their usual speed. We are watching nightly-export finish.".into(),
            at: "9 minutes ago".into(),
            detail: Some("grace · Monitoring".into()),
            tone: Some(t.color("info")),
            ..Default::default()
        },
        TimelineEvent {
            title: "A full disk in Frankfurt slows writes to storage. We are moving exports to Oslo.".into(),
            at: "31 minutes ago".into(),
            detail: Some("grace · Identified".into()),
            tone: Some(t.color("warning")),
            ..Default::default()
        },
        TimelineEvent {
            title: "nightly-export is writing to storage at a third of its usual speed.".into(),
            at: "48 minutes ago".into(),
            detail: Some("grace · Investigating".into()),
            tone: Some(t.color("critical")),
            ..Default::default()
        },
    ])
    .show(ui);
    section(ui, "With icons");
    Timeline::new([
        TimelineEvent {
            icon: Some(Icon::PhoneCall),
            title: "linus to grace".into(),
            at: "2 days ago".into(),
            detail: Some("INC-41 is in monitoring; nightly-export should finish by morning.".into()),
            ..Default::default()
        },
        TimelineEvent {
            icon: Some(Icon::PhoneCall),
            title: "ada to linus".into(),
            at: "last week".into(),
            ..Default::default()
        },
    ])
    .show(ui);
}

pub fn description_list(state: &mut State, ui: &mut Ui) {
    ui.allocate_ui(vec2(720.0, 0.0), |ui| {
        section(ui, "Side by side, two columns, a missing value and a wide fact");
        DescriptionList::new()
            .columns(2)
            .code("Job", "import-orders")
            .text("State", "failed")
            .text("Started by", "schedule, every hour")
            .numeric("Started", "2026-11-04 14:02")
            .numeric("Duration", "4.2s")
            .text("Retried from", "")
            .code("Run", "run_01JCF8Q2T7W4M3")
            .wide()
            .show(ui);
        section(ui, "In a line");
        DescriptionList::new()
            .layout(sokkel_egui::DescriptionLayout::Row)
            .code("Job", "nightly-export")
            .text("State", "succeeded")
            .numeric("Duration", "12.8s")
            .text("Started by", "grace")
            .text("Project", "harbor")
            .show(ui);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 32.0;
            // counts and times in a column, their figures lined up
            ui.allocate_ui(vec2(344.0, 0.0), |ui| {
                ui.vertical(|ui| {
                    section(ui, "Numeric, figures at one width");
                    DescriptionList::new()
                        .numeric("Runs", "1,111")
                        .numeric("Succeeded", "1,088")
                        .numeric("Failed", "23")
                        .numeric("Took", "4:18.09")
                        .numeric("Waited", "0:07.11")
                        .show(ui);
                });
            });
        });
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 32.0;
            ui.allocate_ui(vec2(344.0, 0.0), |ui| {
                ui.vertical(|ui| {
                    section(ui, "Terms as wide as the longest");
                    DescriptionList::new()
                        .term_width_auto()
                        .code("Job", "send-digest")
                        .text("Every", "day at 07:00")
                        .text("Skip when the last run failed", "on")
                        .text("Owner", "margaret")
                        .show(ui);
                });
            });
            ui.allocate_ui(vec2(344.0, 0.0), |ui| {
                ui.vertical(|ui| {
                    section(ui, "Small, a long term wrapping");
                    DescriptionList::new()
                        .small(true)
                        .code("Service", "scheduler")
                        .text("Skip when the last run failed", "on")
                        .text("Note", "Rebuilt after the schema for orders gained the site field.")
                        .show(ui);
                });
            });
        });
    });
    ui.set_max_width(384.0);
    section(ui, "Stacked, values changed in place");
    let tags: Vec<String> = ["storage", "worker", "Frankfurt"]
        .into_iter()
        .map(String::from)
        .collect();
    let shown = &mut state.notify;
    DescriptionList::new()
        .stacked()
        .item("Touches", |ui| {
            ui.add(TagChips::new(&tags));
        })
        .text("Opened", "Mon, Nov 16, 08:12")
        .text("Resolved", "Not yet")
        .item("On the status page", |ui| {
            ui.add(Switch::new(shown, "On the status page"));
        })
        .show(ui);
}

pub fn sections(_: &mut State, ui: &mut Ui) {
    ui.set_max_width(640.0);
    section(ui, "With a meta, a description and actions");
    Section::new("Slow exports from storage")
        .description("Affects storage, worker, Frankfurt")
        .actions(|ui| {
            ui.add(Chip::new("monitoring").tone(ChipTone::Info));
        })
        .show(ui, |ui| {
            let t = tokens(ui.ctx());
            ui.label(
                TextRole::Body
                    .rich(&t, "The section's body.")
                    .color(t.color("foreground")),
            );
        });
    section(ui, "People");
    Section::new("Now").meta("on call").flush(true).show(ui, |ui| {
        PersonRow::new("grace").detail("since Monday, 09:00").show(ui, |ui| {
            ui.add(Chip::new("on call").tone(ChipTone::Good));
        });
        PersonRow::new("linus").detail("escalation").show(ui, |_| {});
    });
}

/// A failed run, as sokkel-ui's Patterns/Sections/Critical at its 912 wide box: the critical box
/// says what went wrong, its rule across the top and its mark before the title, with Retry; under
/// it the run on the graph's dot grid, flush.
pub fn sections_critical(_: &mut State, ui: &mut Ui) {
    // the web's box at 960 less its padded frame, its stack 16 apart
    let room = egui::Rect::from_min_size(ui.cursor().min, vec2(912.0, ui.available_height()));
    ui.scope_builder(egui::UiBuilder::new().max_rect(room), |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        sections_critical_stack(ui);
    });
}

fn sections_critical_stack(ui: &mut Ui) {
    use sokkel_egui::SectionTone;
    use sokkel_egui_graph::{GraphFrame, GraphWords, RunGraph, RunStep};
    Section::new("Run 01a1a5c2 failed")
        .meta("0.3s")
        .tone(SectionTone::Critical)
        .actions(|ui| {
            ui.add(
                Button::new("Retry")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm),
            );
        })
        .show(ui, |ui| {
            DescriptionList::new()
                .code("Step", "validate")
                .text("Reason", "37 of 2,184 rows refused: the field sku is empty")
                .text("Started by", "grace")
                .code("Skipped", "upload, notify")
                .show(ui);
        });
    ui.add_space(16.0);
    let steps = [
        RunStep::new("fetch", "succeeded")
            .name("Fetch orders")
            .kind("http")
            .duration_ms(Some(1840.0)),
        RunStep::new("transform", "succeeded")
            .name("Join and reshape")
            .kind("sql")
            .needs(["fetch"])
            .duration_ms(Some(19_250.0)),
        RunStep::new("validate", "failed")
            .kind("schema")
            .needs(["transform"])
            .duration_ms(Some(310.0)),
        RunStep::new("upload", "skipped")
            .name("Upload to storage")
            .kind("s3")
            .needs(["validate"]),
        RunStep::new("notify", "skipped").kind("webhook").needs(["upload"]),
    ];
    Section::new("Run")
        .meta("5 steps")
        .tone(SectionTone::Graph)
        .flush(true)
        .show(ui, |ui| {
            RunGraph::new("story-sections-run", &steps)
                .frame(GraphFrame::Fitted)
                .selected(Some("validate"))
                .words(GraphWords {
                    label: "Run 01a1a5c2".into(),
                    ..Default::default()
                })
                .show(ui);
        });
}

fn section_body(ui: &mut Ui, words: &str) {
    let t = tokens(ui.ctx());
    ui.label(TextRole::Body.rich(&t, words).color(t.color("foreground")));
}

pub fn section_tones(_: &mut State, ui: &mut Ui) {
    use sokkel_egui::SectionTone;
    ui.set_max_width(640.0);
    section(ui, "Critical, boxed and flat");
    Section::new("Failed runs")
        .meta("3 today")
        .tone(SectionTone::Critical)
        .actions(|ui| {
            ui.add(
                Button::new("Retry all")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm),
            );
        })
        .show(ui, |ui| {
            section_body(ui, "sync-inventory failed at 02:14, 03:14 and 04:14.")
        });
    ui.add_space(16.0);
    Section::new("Failed runs")
        .flat(true)
        .tone(SectionTone::Critical)
        .show(ui, |ui| {
            section_body(ui, "sync-inventory failed at 02:14, 03:14 and 04:14.")
        });
    section(ui, "Graph, boxed and flat");
    Section::new("Pipeline").tone(SectionTone::Graph).show(ui, |ui| {
        ui.add_space(64.0);
        section_body(ui, "fetch, transform, validate, upload, notify");
        ui.add_space(64.0);
    });
    ui.add_space(16.0);
    Section::new("Pipeline")
        .flat(true)
        .tone(SectionTone::Graph)
        .show(ui, |ui| {
            ui.add_space(48.0);
            ui.add_space(48.0);
        });
}

pub fn section_narrow(_: &mut State, ui: &mut Ui) {
    for width in [480.0, 300.0] {
        section(ui, &format!("{width} wide"));
        ui.allocate_ui(vec2(width, 0.0), |ui| {
            Section::new("nightly-export")
                .meta("last ran 02:00")
                .actions(|ui| {
                    ui.add(Button::new("Run now").size(ButtonSize::Sm));
                    ui.add(Button::new("Edit").variant(ButtonVariant::Outline).size(ButtonSize::Sm));
                    ui.add(
                        Button::new("Pause")
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm),
                    );
                })
                .show(ui, |ui| section_body(ui, "Exports the day's runs to harbor."));
            ui.add_space(16.0);
            Section::new("Owners")
                .description("Who is told when it fails.")
                .actions(|ui| {
                    ui.add(
                        Button::new("Add owner")
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm),
                    );
                })
                .show(ui, |ui| section_body(ui, "ada, grace"));
        });
    }
}

pub fn section_fill(_: &mut State, ui: &mut Ui) {
    ui.allocate_ui(vec2(480.0, 240.0), |ui| {
        Section::new("Runs").meta("24 today").fill(true).show(ui, |ui| {
            for hour in 0..24 {
                section_body(ui, &format!("nightly-export ran at {hour:02}:00 and succeeded."));
            }
        });
    });
}

pub fn stats(_: &mut State, ui: &mut Ui) {
    section(ui, "Key figures in a row");
    KpiRow::new([
        Stat::new("Services operational", "8 of 8"),
        Stat::new("Open incidents", 1).note("INC-41"),
        Stat::new("Uptime, 90 days", "99.91%"),
        Stat::new("Requests", "7,245").unit("/s").note("api p95 180 ms"),
    ])
    .show(ui);
    let t = tokens(ui.ctx());
    section(ui, "Plain");
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 40.0;
        ui.add(
            Stat::new("Runs today", "1,284")
                .large(true)
                .change("+12%", Some(true))
                .note("vs last week"),
        );
        ui.add(
            Stat::new("Failed", 3)
                .dot(t.color("status-failed"))
                .change("+2", Some(false)),
        );
        ui.add(Stat::new("p95", 180).unit("ms").change("-0.4s", None));
        ui.add(Stat::new("Queue", 42).trend([30.0, 34.0, 33.0, 38.0, 41.0, 40.0, 42.0], t.color("primary")));
    });
    section(ui, "Tiles");
    sokkel_egui::Columns::new(3)
        .min(160.0)
        .gap(12.0)
        .show(ui, 6, |ui, index, width| {
            let tile = match index {
                0 => Stat::new("Succeeded", "1,281")
                    .dot(t.color("status-succeeded"))
                    .change("+12%", Some(true)),
                1 => Stat::new("Failed", 3)
                    .dot(t.color("status-failed"))
                    .emphasis(true)
                    .change("+2", Some(false))
                    .note("rebuild-index at validate")
                    .selectable(true),
                2 => Stat::new("Waiting", 12)
                    .dot(t.color("status-waiting"))
                    .note("in the harbor queue"),
                3 => Stat::new("Duration", "4.2").unit("min").change("-0.4s", None),
                4 => Stat::new("Rows", "48,210").trend([30.0, 34.0, 33.0, 38.0, 41.0, 40.0, 42.0], t.color("good")),
                _ => Stat::new("Exports", 96)
                    .href("https://tidevann.example/runs")
                    .note("Opens the list"),
            };
            tile.tile(ui, width);
        });
}

/// A change's arrow: up for a rise, down for a leading minus (`-` or the minus sign a locale
/// writes), across for a change the app says is flat, and as the app says where the written change
/// does not.
pub fn stat_direction(_: &mut State, ui: &mut Ui) {
    section(ui, "By the sign: up, down for -, down for the minus sign \u{2212}");
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 40.0;
        ui.add(Stat::new("Runs today", "1,284").change("+12%", Some(true)));
        ui.add(Stat::new("p95", 180).unit("ms").change("-0.4s", Some(true)));
        ui.add(Stat::new("Exports", 96).change("\u{2212}3", None));
    });
    section(ui, "As the app says: flat across, down where the sign does not say");
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 40.0;
        ui.add(
            Stat::new("Failed", 3)
                .change("0%", None)
                .direction(ChangeDirection::Flat),
        );
        ui.add(
            Stat::new("Queue", 42)
                .change("(3)", Some(true))
                .direction(ChangeDirection::Down),
        );
    });
    section(ui, "Tiles");
    sokkel_egui::Columns::new(3)
        .min(160.0)
        .gap(12.0)
        .show(ui, 3, |ui, index, width| {
            let tile = match index {
                0 => Stat::new("Succeeded", "1,281").change("+12%", Some(true)),
                1 => Stat::new("Duration", "4.2")
                    .unit("min")
                    .change("\u{2212}0.4", Some(true)),
                _ => Stat::new("Waiting", 12)
                    .change("0", None)
                    .direction(ChangeDirection::Flat),
            };
            tile.tile(ui, width);
        });
}

/// Stat tiles toward a target, the trend a quarter of the tile; tiles that are one link or one
/// button with a menu of their own; and a long title on two lines, cut short with its whole text on
/// hover.
pub fn stat_panel_targets(_: &mut State, ui: &mut Ui) {
    const SUCCESS: [Threshold; 3] = [
        Threshold::base("critical"),
        Threshold::from(97.0, "warning"),
        Threshold::from(98.5, "good"),
    ];
    const COVERAGE: [Threshold; 3] = [
        Threshold::base("critical"),
        Threshold::from(60.0, "warning"),
        Threshold::from(80.0, "good"),
    ];
    const FAILED_IS_BAD: [Threshold; 2] = [Threshold::base("good"), Threshold::from(1.0, "critical")];
    let rate = [98.1, 98.4, 97.9, 98.6, 98.8, 98.2, 98.7];
    let runs = [23900.0, 24400.0, 24100.0, 24800.0, 25300.0, 24900.0, 25600.0];
    section(ui, "Toward a target, the trend behind it a quarter of the tile");
    DashboardGrid::new("story-stat-targets").show(ui, |grid| {
        grid.cell(PanelSpan::Quarter, move |ui| {
            StatPanel::new("Success rate", Some(98.7))
                .unit("%")
                .decimals(1)
                .thresholds(&SUCCESS)
                .sparkline(&rate)
                .delta("+0.2%")
                .good(Some(true))
                .target(99.0, Some((95.0, 100.0)))
                .show(ui);
        });
        grid.cell(PanelSpan::Quarter, move |ui| {
            StatPanel::new("Runs", Some(25600.0))
                .color("chart-2")
                .sparkline(&runs)
                .delta("+3%")
                .good(Some(true))
                .target(26000.0, None)
                .show(ui);
        });
        grid.cell(PanelSpan::Quarter, |ui| {
            StatPanel::new("Jobs covered", Some(72.0))
                .unit("%")
                .thresholds(&COVERAGE)
                .color_mode(sokkel_egui::StatColorMode::Background)
                .target(80.0, Some((0.0, 100.0)))
                .note("18 of 25 jobs")
                .show(ui);
        });
        grid.cell(PanelSpan::Quarter, |ui| {
            StatPanel::new("Failed now", Some(2.0))
                .thresholds(&FAILED_IS_BAD)
                .color_mode(sokkel_egui::StatColorMode::Background)
                .show(ui);
        });
    });
    section(
        ui,
        "One link or one button, a menu of its own, a long title on two lines",
    );
    let items = [
        sokkel_egui::MenuItem::action("View runs"),
        sokkel_egui::MenuItem::action("Inspect"),
    ];
    DashboardGrid::new("story-stat-links").show(ui, |grid| {
        grid.cell(PanelSpan::Sixth, |ui| {
            StatPanel::new("Failed now", Some(2.0))
                .thresholds(&FAILED_IS_BAD)
                .color_mode(sokkel_egui::StatColorMode::Background)
                .href("#failed-runs")
                .show(ui);
        });
        grid.cell(PanelSpan::Sixth, |ui| {
            let (mut selected, mut chosen) = (false, None);
            StatPanel::new("Runs today", Some(3526.0))
                .selected(&mut selected)
                .menu(&items, &mut chosen)
                .info("Runs started since midnight.")
                .show(ui);
        });
        grid.cell(PanelSpan::Sixth, |ui| {
            StatPanel::new(
                "Rows imported by sync-inventory into harbor's warehouse",
                Some(182400.0),
            )
            .delta("+9%")
            .compared("vs yesterday")
            .good(Some(true))
            .show(ui);
        });
        grid.cell(PanelSpan::Sixth, |ui| {
            StatPanel::new("Rows imported by import-orders since the last full export", Some(96.0)).show(ui);
        });
    });
}

/// A stat panel's change: beside the title while both fit whole, with what it is against; under
/// the title in a narrow tile; flat across, and down for the minus sign.
pub fn stat_panel_change(_: &mut State, ui: &mut Ui) {
    let runs = [38.0, 41.0, 44.0, 40.0, 46.0, 49.0, 45.0, 51.0, 48.0, 53.0, 55.0, 52.0];
    section(
        ui,
        "The change and what it is against beside the title, where both fit whole",
    );
    DashboardGrid::new("story-stat-change-wide").show(ui, |grid| {
        grid.cell(PanelSpan::Third, move |ui| {
            StatPanel::new("Runs", Some(3526.0))
                .color("chart-1")
                .sparkline(&runs)
                .delta("+4%")
                .compared("vs yesterday")
                .good(Some(true))
                .show(ui);
        });
        grid.cell(PanelSpan::Third, |ui| {
            StatPanel::new("Failed runs", Some(12.0))
                .delta("\u{2212}3")
                .compared("vs yesterday")
                .good(Some(true))
                .show(ui);
        });
        grid.cell(PanelSpan::Third, |ui| {
            StatPanel::new("Queue depth", Some(42.0))
                .delta("0")
                .direction(ChangeDirection::Flat)
                .compared("vs an hour ago")
                .show(ui);
        });
    });
    section(
        ui,
        "In a narrow tile the change drops under the title, what it is against cut short",
    );
    DashboardGrid::new("story-stat-change-narrow").show(ui, |grid| {
        grid.cell(PanelSpan::Sixth, move |ui| {
            StatPanel::new("Runs since midnight", Some(3526.0))
                .color("chart-1")
                .sparkline(&runs)
                .delta("+4%")
                .compared("vs yesterday at this time")
                .good(Some(true))
                .show(ui);
        });
        grid.cell(PanelSpan::Sixth, |ui| {
            StatPanel::new("api latency p95", Some(271.0))
                .unit("ms")
                .delta("+80%")
                .compared("vs last week")
                .good(Some(false))
                .info("The slowest twentieth of api requests.")
                .show(ui);
        });
        grid.cell(PanelSpan::Sixth, |ui| {
            StatPanel::new("Exports", Some(96.0))
                .delta("(3)")
                .direction(ChangeDirection::Down)
                .show(ui);
        });
    });
}

/// Each way a panel stands apart from its data, after the web's panel states story: a stat tile
/// kept but stale, one whose read failed with Retry, an empty panel, a failed one with the raw
/// message folded away, a stale one marked in its head, and two still reading.
pub fn panel_states(_: &mut State, ui: &mut Ui) {
    let jobs = |ui: &mut Ui| {
        let bar = |label: &str, value: f64| BarListItem {
            label: label.into(),
            value,
            ..Default::default()
        };
        let items = [
            bar("nightly-export", 0.52),
            bar("sync-inventory", 0.47),
            bar("rebuild-index", 0.44),
        ];
        BarList::new(&items).show(ui);
    };
    DashboardGrid::new("story-panel-states").show(ui, |grid| {
        grid.cell(PanelSpan::Sixth, |ui| {
            StatPanel::new("Runs today", Some(248.0))
                .stale_since("Updated 12 min ago")
                .show(ui);
        });
        grid.cell(PanelSpan::Sixth, |ui| {
            let mut retry = false;
            StatPanel::new("Failed now", None)
                .failed(true)
                .retry(&mut retry)
                .show(ui);
        });
        grid.cell(PanelSpan::Third, |ui| {
            DashboardPanel::new("Queue")
                .subtitle("last hour")
                .empty(true)
                .show(ui, |_| {});
        });
        grid.cell(PanelSpan::Third, |ui| {
            let mut retry = false;
            DashboardPanel::new("Workers")
                .subtitle("now")
                .error("The workers could not be read.")
                .technical("GET https://api.example.org/v1/workers: 503 Service Unavailable")
                .retry(&mut retry)
                .show(ui, |_| {});
        });
        grid.cell(PanelSpan::Half, move |ui| {
            DashboardPanel::new("Busiest jobs")
                .subtitle("October")
                .stale_since("Updated 2 h ago")
                .show(ui, jobs);
        });
        grid.cell(PanelSpan::Third, move |ui| {
            DashboardPanel::new("Slowest jobs")
                .subtitle("October")
                .loading(true)
                .show(ui, jobs);
        });
        grid.cell(PanelSpan::Sixth, |ui| {
            StatPanel::new("Running now", Some(3.0)).loading(true).show(ui);
        });
    });
}

/// Panels with a headline figure in the head: beside the title where the two fit one line, under it
/// where they do not.
pub fn dashboard_figure(_: &mut State, ui: &mut Ui) {
    let jobs = |ui: &mut Ui| {
        let bar = |label: &str, value: f64| BarListItem {
            label: label.into(),
            value,
            ..Default::default()
        };
        let items = [
            bar("nightly-export", 0.52),
            bar("sync-inventory", 0.47),
            bar("rebuild-index", 0.44),
        ];
        BarList::new(&items).show(ui);
    };
    section(ui, "Beside the title, on one line");
    DashboardGrid::new("story-dashboard-figure").show(ui, |grid| {
        grid.cell(PanelSpan::Half, move |ui| {
            DashboardPanel::new("Runs")
                .subtitle("today")
                .figure(
                    PanelFigure::new("81")
                        .unit("runs")
                        .change("+40%", Some(true))
                        .compared("vs. yesterday at this time"),
                )
                .show(ui, jobs);
        });
        grid.cell(PanelSpan::Half, move |ui| {
            DashboardPanel::new("Failures")
                .figure(PanelFigure::new("3").change("\u{2212}2", Some(true)))
                .show(ui, jobs);
        });
    });
    section(ui, "Under the title where the two do not fit one line; flat across");
    DashboardGrid::new("story-dashboard-figure-narrow").show(ui, |grid| {
        grid.cell(PanelSpan::Third, move |ui| {
            DashboardPanel::new("Runs by job")
                .subtitle("since midnight")
                .figure(
                    PanelFigure::new("143")
                        .unit("runs")
                        .change("+12%", Some(true))
                        .compared("vs. yesterday at this time"),
                )
                .show(ui, jobs);
        });
        grid.cell(PanelSpan::Third, move |ui| {
            DashboardPanel::new("Queue")
                .figure(
                    PanelFigure::new("42")
                        .change("0", None)
                        .direction(ChangeDirection::Flat)
                        .compared("vs. an hour ago"),
                )
                .show(ui, jobs);
        });
        grid.cell(PanelSpan::Third, move |ui| {
            DashboardPanel::new("Rows written")
                .figure(PanelFigure::new("48,210").change("+9%", Some(false)))
                .show(ui, jobs);
        });
    });
}

/// Sixty readings, two seconds apart, of a calm service.
fn readings() -> (Vec<String>, Vec<f64>, Vec<f64>) {
    let x = (0..60)
        .map(|i| {
            let s = 8 * 3600 + 58 * 60 + 8 + i * 2;
            format!("{:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
        })
        .collect();
    let p95 = (0..60).map(|i| 176.0 + 8.0 * ((i as f64) * 0.4).sin()).collect();
    let p50 = (0..60).map(|i| 74.0 + 3.0 * ((i as f64) * 0.3).cos()).collect();
    (x, p95, p50)
}

pub fn dashboard(_: &mut State, ui: &mut Ui) {
    section(ui, "Panels in a grid");
    let (x, p95, p50) = readings();
    let days = days();
    DashboardGrid::new("story-dashboard").show(ui, |grid| {
        let x2 = x.clone();
        grid.cell(PanelSpan::Half, move |ui| {
            TimeSeriesPanel::new("Latency", x2)
                .subtitle("live, in milliseconds")
                .series(Series::new("p95", p95))
                .series(Series::new("p50", p50))
                .unit("ms")
                .label_every(15)
                .show(ui);
        });
        grid.cell(PanelSpan::Half, move |ui| {
            DashboardPanel::new("Uptime")
                .subtitle("99.92% over 90 days")
                .footer("Press a day to see what happened on it.")
                .show(ui, |ui| {
                    Stack::new(Gap::Lg).show(ui, |ui| {
                        UptimeBar::new("story-dashboard-uptime", &days).show(ui);
                    });
                });
        });
    });
}

/// A figure with none before or after it, which a line has nothing to join to: a series with one
/// month of figures, and one whose gaps leave months alone beside a whole line.
pub fn lone_points(_: &mut State, ui: &mut Ui) {
    section(ui, "Lone points");
    let months = || ["Jul", "Aug", "Sep", "Oct", "Nov", "Dec"].map(str::to_owned).to_vec();
    DashboardGrid::new("story-lone-points").show(ui, |grid| {
        grid.cell(PanelSpan::Half, move |ui| {
            TimeSeriesPanel::new("Runs, first month", months())
                .subtitle("per month")
                .series(Series::gappy(
                    "nightly-export",
                    [None, None, None, None, Some(42.0), None],
                ))
                .show(ui);
        });
        grid.cell(PanelSpan::Half, move |ui| {
            TimeSeriesPanel::new("Runs with gaps", months())
                .subtitle("per month")
                .series(Series::gappy(
                    "sync-inventory",
                    [Some(31.0), Some(34.0), None, Some(28.0), None, Some(36.0)],
                ))
                .series(Series::new("send-digest", [12.0, 14.0, 13.0, 17.0, 16.0, 18.0]))
                .show(ui);
        });
    });
}

pub fn text_area(state: &mut State, ui: &mut Ui) {
    ui.set_max_width(448.0);
    section(ui, "Several lines");
    ui.add(
        TextField::new("First update", &mut state.update)
            .placeholder("What you know now, and what happens next.")
            .multiline(true),
    );
}

/// A week of Tidevann's runs: two overlapping on Monday night, one skipped on Thursday.
pub fn week_grid(_: &mut State, ui: &mut Ui) {
    let days: Vec<Day> = (0..7).map(|d| today().plus(d)).collect();
    let run = |id: &str, title: &str, day: i32, from: (u32, u32), to: (u32, u32), color: &'static str| CalendarEvent {
        id: id.into(),
        title: title.into(),
        start: Moment::new(today().plus(day), from.0, from.1),
        end: Moment::new(today().plus(day), to.0, to.1),
        all_day: false,
        color,
        detail: None,
        muted: false,
    };
    let mut events = vec![
        run("export-mon", "nightly-export", 0, (2, 0), (2, 45), "blue"),
        run("index-mon", "rebuild-index", 0, (2, 30), (4, 0), "violet"),
        run("sync-tue", "sync-inventory", 1, (6, 30), (6, 50), "green"),
        run("digest-wed", "send-digest", 2, (7, 0), (7, 15), "pink"),
        run("orders-wed", "import-orders", 2, (8, 0), (9, 30), "teal"),
        run("index-thu", "rebuild-index", 3, (3, 0), (4, 30), "violet"),
        run("export-fri", "nightly-export", 4, (2, 0), (2, 45), "blue"),
    ];
    events[5].muted = true;
    events[4].detail = Some("juniper".into());
    ui.allocate_ui(vec2(ui.available_width(), 560.0), |ui| {
        WeekGrid::new("story-week", &days, &events)
            .now(Moment::new(today().plus(2), 5, 0))
            .scroll_to_hour(1)
            .show(ui);
    });
}

/// Tidevann's harbor and juniper buckets as a tree.
fn bucket_nodes() -> Vec<TreeNode> {
    let file = |path: &str, name: &str, size: &str| {
        TreeNode::new(format!("{path}/{name}"), name)
            .icon(FileKind::of_name(name).icon())
            .meta(size)
    };
    let folder = |id: &str, name: &str, children: Vec<TreeNode>| {
        TreeNode::new(id, name)
            .icon(Icon::Folder)
            .open_icon(Icon::FolderOpen)
            .meta(children.len().to_string())
            .children(children)
    };
    vec![
        folder(
            "harbor",
            "harbor-exports",
            vec![
                folder(
                    "harbor/nightly-export",
                    "nightly-export",
                    vec![
                        file("harbor/nightly-export", "orders.csv", "532 B"),
                        file("harbor/nightly-export", "summary.json", "180 B"),
                        file("harbor/nightly-export", "run.log", "413 B"),
                    ],
                ),
                file("harbor", "README.md", "131 B"),
            ],
        ),
        folder(
            "juniper",
            "juniper-inventory",
            vec![
                file("juniper", "stock.csv", "1.1 KB"),
                file("juniper", "warehouses.json", "128 B"),
            ],
        ),
    ]
}

pub fn tree(state: &mut State, ui: &mut Ui) {
    ui.set_max_width(360.0);
    let nodes = bucket_nodes();
    section(ui, "Open");
    Tree::new("story-tree", &nodes, &mut state.tree_chosen, &mut state.tree_open).show(ui);
    section(ui, "Searched");
    let mut open = std::collections::HashSet::new();
    let mut chosen = None;
    SearchField::new("story-tree-search", &mut state.tree_query)
        .placeholder("Search")
        .show(ui);
    let query = if state.tree_query.is_empty() {
        "csv"
    } else {
        state.tree_query.as_str()
    };
    Tree::new("story-tree-searched", &nodes, &mut chosen, &mut open)
        .query(query)
        .show(ui);
}

pub fn files(_: &mut State, ui: &mut Ui) {
    ui.set_max_width(640.0);
    section(ui, "A table");
    FilePreview::new("story-csv", "stock.csv", FileKind::Table)
        .text("sku,warehouse,on_hand\nsku-01000,oslo-1,212\nsku-01037,porto-2,48\nsku-01074,kobe-1,305\n")
        .show(ui);
    section(ui, "Code");
    FilePreview::new("story-code", "schedule.toml", FileKind::Code)
        .text("[rebuild-index]\ndays = [\"mon\", \"thu\"]\nat = \"03:00\"\nminutes = 90\n")
        .show(ui);
    section(ui, "No preview");
    FilePreview::new("story-archive", "index.tar.gz", FileKind::Archive).show(ui);
}

/// The arranged dashboard as it comes.
pub fn arranged_default() -> Vec<DashboardLayoutItem> {
    vec![
        DashboardLayoutItem::new("latency", PanelSpan::Half),
        DashboardLayoutItem::new("uptime", PanelSpan::Half),
        DashboardLayoutItem::new("runs", PanelSpan::Third),
        DashboardLayoutItem::new("failed", PanelSpan::Third),
        DashboardLayoutItem::new("queued", PanelSpan::Third),
    ]
}

fn arranged_label(item: &DashboardLayoutItem) -> String {
    match item.id.split('-').next().unwrap_or_default() {
        "latency" => "Latency",
        "uptime" => "Uptime",
        "runs" => "Runs today",
        "failed" => "Failed",
        "queued" => "Queued",
        _ => "Note",
    }
    .into()
}

pub fn arranged(state: &mut State, ui: &mut Ui) {
    // the story opens in edit mode, so its picture shows the tools
    if !state.arrange_edit.editing() {
        let kept = state.arranged.clone();
        state.arrange_edit.edit(&kept);
    }
    let default = arranged_default();
    let row = vec2(ui.available_width(), 32.0);
    ui.allocate_ui_with_layout(row, egui::Layout::right_to_left(egui::Align::Center), |ui| {
        DashboardEditActions::new(&mut state.arrange_edit, &mut state.arranged)
            .default_layout(&default)
            .show(ui);
    });
    ui.add_space(12.0);
    let palette = [
        DashboardWidget::new("note", "Note").icon(Icon::StickyNote),
        DashboardWidget::new("runs", "Runs today").icon(Icon::Activity),
    ];
    let editing = state.arrange_edit.editing();
    let layout = state.arrange_edit.layout(&mut state.arranged);
    let (x, p95, p50) = readings();
    let days = days();
    let label = arranged_label;
    let shown = DashboardArrange::new("story-arranged", layout, &label)
        .arranging(editing)
        .palette(&palette)
        .show(ui, |ui, item| match item.id.split('-').next().unwrap_or_default() {
            "latency" => TimeSeriesPanel::new("Latency", x.clone())
                .subtitle("in milliseconds")
                .series(Series::new("p95", p95.clone()))
                .series(Series::new("p50", p50.clone()))
                .unit("ms")
                .label_every(15)
                .show(ui),
            "uptime" => {
                DashboardPanel::new("Uptime")
                    .subtitle("99.92% over 90 days")
                    .show(ui, |ui| {
                        UptimeBar::new(("story-arranged-uptime", &item.id), &days).show(ui);
                    });
            }
            _ => {
                let figure = match item.id.split('-').next().unwrap_or_default() {
                    "runs" => "148",
                    "failed" => "3",
                    "queued" => "12",
                    _ => "Rerun nightly-export once the api is back.",
                };
                DashboardPanel::new(arranged_label(item)).show(ui, |ui| {
                    let t = tokens(ui.ctx());
                    ui.label(TextRole::Statistic.rich(&t, figure).color(t.color("foreground")));
                });
            }
        });
    if let Some((widget, index)) = shown.added {
        let layout = state.arrange_edit.layout(&mut state.arranged);
        let id = format!("{widget}-{}", layout.len());
        let span = palette
            .iter()
            .find(|w| w.id == widget)
            .map_or(PanelSpan::Third, |w| w.span);
        layout.insert(index.min(layout.len()), DashboardLayoutItem::new(id, span));
    }
}

pub fn dashboard_panels(_: &mut State, ui: &mut Ui) {
    const LATENCY: [Threshold; 3] = [
        Threshold::base("good"),
        Threshold::from(200.0, "warning"),
        Threshold::from(300.0, "critical"),
    ];
    const CPU: [Threshold; 3] = [
        Threshold::base("good"),
        Threshold::from(70.0, "warning"),
        Threshold::from(85.0, "critical"),
    ];
    let runs = [38.0, 41.0, 44.0, 40.0, 46.0, 49.0, 45.0, 51.0, 48.0, 53.0, 55.0, 52.0];
    let latency = [
        150.0, 162.0, 171.0, 190.0, 214.0, 236.0, 228.0, 241.0, 256.0, 249.0, 262.0, 271.0,
    ];
    DashboardGrid::new("story-dashboard-panels").show(ui, |grid| {
        grid.cell(PanelSpan::Sixth, move |ui| {
            StatPanel::new("Runs", Some(55.0))
                .unit("/min")
                .color("chart-1")
                .sparkline(&runs)
                .delta("+12%")
                .good(Some(true))
                .show(ui);
        });
        grid.cell(PanelSpan::Sixth, move |ui| {
            StatPanel::new("api latency p95", Some(271.0))
                .unit("ms")
                .thresholds(&LATENCY)
                .sparkline(&latency)
                .delta("+80%")
                .good(Some(false))
                .show(ui);
        });
        grid.cell(PanelSpan::Sixth, |ui| {
            StatPanel::new("Queue depth", None).show(ui);
        });
        grid.gauge(PanelSpan::Sixth, |ui| {
            GaugePanel::new("Worker CPU", Some(74.0))
                .unit("%")
                .thresholds(&CPU)
                .show(ui);
        });
        grid.cell(PanelSpan::Third, |ui| {
            BarPanel::new(
                "Runs by job",
                [
                    "nightly-export",
                    "sync-inventory",
                    "rebuild-index",
                    "send-digest",
                    "import-orders",
                ],
            )
            .subtitle("since midnight")
            .series(Series::new("Runs", [52.0, 47.0, 44.0, 49.0, 48.0]))
            .horizontal(true)
            .show(ui);
        });
    });
}

pub fn activity_list(_: &mut State, ui: &mut Ui) {
    ui.set_max_width(448.0);
    let item = |id: &str, text: &str, when: &str, group: &str, icon, tone, unread, action: Option<&str>| ActivityItem {
        id: id.into(),
        text: text.into(),
        when: when.into(),
        group: Some(group.into()),
        icon: Some(icon),
        tone,
        unread,
        action: action.map(Into::into),
    };
    let items = [
        item(
            "a",
            "nightly-export failed at upload in harbor",
            "4 min ago",
            "Today",
            Icon::CircleX,
            ActivityTone::Critical,
            true,
            Some("Open"),
        ),
        item(
            "b",
            "grace deployed worker 2.14.0",
            "10 min ago",
            "Today",
            Icon::Rocket,
            ActivityTone::Info,
            true,
            None,
        ),
        item(
            "c",
            "sync-inventory succeeded in juniper",
            "1 h ago",
            "Today",
            Icon::CircleCheck,
            ActivityTone::Good,
            false,
            None,
        ),
        item(
            "d",
            "Oslo is slow",
            "18 h ago",
            "Yesterday",
            Icon::TriangleAlert,
            ActivityTone::Warning,
            false,
            None,
        ),
    ];
    egui::Frame::new()
        .fill(tokens(ui.ctx()).color("card"))
        .stroke(egui::Stroke::new(1.0, tokens(ui.ctx()).color("border")))
        .corner_radius(tokens(ui.ctx()).radius("surface"))
        .show(ui, |ui| {
            ActivityList::new(&items).show(ui);
        });
}

pub fn bar_list(_: &mut State, ui: &mut Ui) {
    ui.set_max_width(448.0);
    let items = [
        BarListItem {
            label: "harbor".into(),
            value: 0.41,
            chosen: true,
            note: Some("98 runs".into()),
        },
        BarListItem {
            label: "juniper".into(),
            value: 0.34,
            chosen: false,
            note: Some("82 runs".into()),
        },
        BarListItem {
            label: "larkspur".into(),
            value: 0.25,
            chosen: false,
            note: Some("60 runs".into()),
        },
    ];
    BarList::new(&items).show(ui);
}

pub fn log_view_marked(_: &mut State, ui: &mut Ui) {
    let line = |at: &str, level, text: &str| LogLine {
        at: Some(at.into()),
        level: Some(level),
        source: Some("harbor".into()),
        text: text.into(),
        fields: Vec::new(),
    };
    let lines = [
        line("09:00:01", LogLevel::Info, "nightly-export started"),
        line("09:00:03", LogLevel::Warning, "Upload slow, retrying the upload"),
        line("09:00:04", LogLevel::Info, "sync-inventory wrote 1,204 rows"),
        line(
            "09:00:08",
            LogLevel::Error,
            "nightly-export failed at upload: connection reset",
        ),
        line("09:00:10", LogLevel::Info, "rebuild-index queued"),
    ];
    ui.set_max_width(720.0);
    section(ui, "Searched for upload, every line kept");
    let mut query = "upload".to_owned();
    LogView::new("story-log-marked", &lines)
        .query(&mut query)
        .fit(true)
        .show(ui);
}

pub fn log_view(_: &mut State, ui: &mut Ui) {
    let line = |at: &str, level, text: &str, project: &str, ms: &str| LogLine {
        at: Some(at.into()),
        level: Some(level),
        source: Some("worker".into()),
        text: text.into(),
        fields: vec![("project".into(), project.into()), ("ms".into(), ms.into())],
    };
    let lines = [
        line("09:00:01", LogLevel::Info, "picked up run", "harbor", "12"),
        line("09:00:02", LogLevel::Debug, "heartbeat", "harbor", "4"),
        line("09:00:04", LogLevel::Info, "step finished", "juniper", "88"),
        line(
            "09:00:05",
            LogLevel::Warning,
            "slow transform for sync-inventory, 6s",
            "juniper",
            "142",
        ),
        line("09:00:07", LogLevel::Info, "wrote 1,204 rows", "larkspur", "61"),
        line(
            "09:00:08",
            LogLevel::Error,
            "nightly-export failed at upload: connection reset",
            "harbor",
            "177",
        ),
        line("09:00:10", LogLevel::Info, "uploaded the archive", "harbor", "35"),
    ];
    LogView::new("story-log", &lines).height(200.0).show(ui);
}

pub fn markdown(_: &mut State, ui: &mut Ui) {
    ui.set_max_width(448.0);
    Markdown::new(
        "### Hand-over

The person on call keeps an eye on **Recent failures** and hands over at *09:00*, after `nightly-export` is done.

1. Read the log of the worker
2. Retry what failed overnight
3. Write down what is left here

- Press **Edit** to move widgets
- Drag a widget in from the palette",
    )
    .show(ui);
}

/// `[[links]]` by a note's path, each shown by the note's title (`links.label`): with a heading,
/// the title and the heading; a link with words of its own keeps them; a note with no title keeps
/// its path; and an embed with no text drawn as its framed link shows the title too.
pub fn markdown_link_labels(_: &mut State, ui: &mut Ui) {
    ui.set_max_width(448.0);
    let titles = |target: &str| match target {
        "runbooks/nightly-export" => Some("Nightly export runbook"),
        "runbooks/sync-inventory" => Some("Sync inventory runbook"),
        _ => None,
    };
    let exists = |target: &str| target.starts_with("runbooks/") || target == "notes/hand-over";
    let label = |target: &str, heading: Option<&str>| {
        titles(target).map(|title| match heading {
            Some(heading) => format!("{title} \u{203a} {heading}"),
            None => title.to_owned(),
        })
    };
    section(
        ui,
        "Each link by the note's title, one with words of its own, one with no title",
    );
    Markdown::new(
        "Read [[runbooks/nightly-export]] first, then [[runbooks/sync-inventory#Retries]]. \
[[runbooks/nightly-export|The export's steps]] keeps its words, and [[notes/hand-over]] has no title.

![[runbooks/sync-inventory]]",
    )
    .links(&exists)
    .link_label(&label)
    .show(ui);
    section(ui, "The same text without labels");
    Markdown::new(
        "Read [[runbooks/nightly-export]] first, then [[runbooks/sync-inventory#Retries]]. \
[[runbooks/nightly-export|The export's steps]] keeps its words, and [[notes/hand-over]] has no title.

![[runbooks/sync-inventory]]",
    )
    .links(&exists)
    .show(ui);
}

/// The runbook a check names lines of.
const RUNBOOK: &str = "# Nightly runbook

What the person on call does when a nightly job fails, from the first page to the hand-over.

## Before you start

Open the runs list and filter it to the last night. Each failed run names its step and the line of
its log where it stopped.

- Check that the scheduler is up
- Check that the worker has room on its disk
- Read the newest note in this runbook

## nightly-export

The export writes every project's records to the archive at 02:00. A failure at fetch is almost
always the api being restarted: wait five minutes and retry.

A failure at upload means the archive refused the file. Look for a size limit in the log first.

```sh
tidevann runs retry nightly-export --from upload
```

## sync-inventory

The sync reads the inventory of harbor, juniper and larkspur in turn. One project failing leaves
the others synced; retry only the one that failed.

> [!WARNING]
> Never retry the sync while rebuild-index runs: both lock the same tables.

## Hand-over

Write what is left in the hand-over note, with the run ids, before 09:00.
";

/// The lines a check names in the runbook.
const CHECKED: [usize; 3] = [9, 17, 30];

pub fn markdown_at_line(state: &mut State, ui: &mut Ui) {
    let labels: Vec<String> = CHECKED.iter().map(|line| format!("Line {line}")).collect();
    let options: Vec<&str> = labels.iter().map(String::as_str).collect();
    ui.add(sokkel_egui::Segmented::new(&mut state.opened_line, options));
    ui.add_space(12.0);
    egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
        Markdown::new(RUNBOOK)
            .scale(sokkel_egui::MarkdownScale::Document)
            .measure(true)
            .line(Some(CHECKED[state.opened_line.min(CHECKED.len() - 1)]))
            .show(ui);
    });
}

pub fn markdown_mentions(_: &mut State, ui: &mut Ui) {
    use sokkel_egui::mentions::MentionPerson;
    let people = [
        MentionPerson::new("ada", "Ada Berg"),
        MentionPerson::new("grace", "Grace Holm"),
        MentionPerson::new("linus", "Linus Dahl"),
        MentionPerson::new("margaret", "Margaret Lund"),
    ];
    ui.set_max_width(448.0);
    for text in [
        "@ada is `12,50` a decimal comma? @linus switched the feed on Monday, so @grace can leave the scheduler alone.",
        "Right. Mail @harbor-team or write `@margaret` in the config, and ask @nobody.",
    ] {
        Markdown::new(text)
            .mentions(&people, Some("ada"))
            .mention_opens(true)
            .show(ui);
        ui.add_space(12.0);
    }
}

/// The runs of a week by state, as bars: a picture for a note to show.
const RUNS_BY_STATE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 240 96" width="240" height="96"><rect width="240" height="96" rx="6" fill="#eef2f6"/><g fill="#3b82c4"><rect x="20" y="22" width="28" height="58"/><rect x="68" y="40" width="28" height="40"/><rect x="116" y="30" width="28" height="50"/><rect x="164" y="56" width="28" height="24"/></g><rect x="212" y="70" width="12" height="10" fill="#d0443f"/></svg>"##;

pub fn markdown_footnotes(_: &mut State, ui: &mut Ui) {
    ui.ctx().include_bytes(
        "bytes://runs-by-state.svg",
        eframe::egui::load::Bytes::Static(RUNS_BY_STATE.as_bytes()),
    );
    let text = "nightly-export retries a failed step twice[^retries] before it gives up, and send-digest waits for it[^digest][^hours].\n\n![Runs of the week by state](bytes://runs-by-state.svg)\n\nA reference to a note no one wrote stays as written: [^missing].\n\n[^retries]: Set in the job's `retry` block; harbor's jobs keep the default.\n[^digest]: Until 06:00, then it mails what it has.\n[^hours]: In the workspace's time zone.";
    ui.set_max_width(448.0);
    section(ui, "Footnotes and an image");
    Markdown::new(text).show(ui);
    ui.add_space(12.0);
    section(ui, "Images off: the alt text and address, nothing fetched");
    Markdown::new("![Runs of the week by state](https://example.org/runs.svg)")
        .images(false)
        .show(ui);
}

/// A reply written by someone else, held to the app's rules.
const UNTRUSTED: &str = "# Retry notes

Run `tidevann runs retry` after [the fix](https://example.org/docs/runs), not [a script](javascript:alert(1)) or [a mail](mailto:ops@example.org).

![Runs of the week by state](bytes://runs-by-state.svg)

## What failed

The `upload` step, twice.";

pub fn markdown_untrusted(_: &mut State, ui: &mut Ui) {
    use sokkel_egui::MarkdownInlineCode;
    ui.ctx().include_bytes(
        "bytes://runs-by-state.svg",
        eframe::egui::load::Bytes::Static(RUNS_BY_STATE.as_bytes()),
    );
    ui.set_max_width(448.0);
    section(ui, "As written");
    Markdown::new(UNTRUSTED).show(ui);
    ui.add_space(16.0);
    section(ui, "Images off, only https live, headings two down, code on a wash");
    Markdown::new(UNTRUSTED)
        .images(false)
        .link_schemes(&["https"])
        .heading_offset(2)
        .inline_code(MarkdownInlineCode::Wash)
        .show(ui);
}

/// A note as a server reads it into its tree, for the view to draw with nothing read again.
fn hand_over_tree() -> serde_json::Value {
    serde_json::json!({"type": "root", "children": [
        {"type": "heading", "depth": 3, "children": [{"type": "text", "value": "Hand-over"}]},
        {"type": "paragraph", "children": [
            {"type": "text", "value": "The person on call keeps an eye on "},
            {"type": "strong", "children": [{"type": "text", "value": "Recent failures"}]},
            {"type": "text", "value": " and hands over at "},
            {"type": "emphasis", "children": [{"type": "text", "value": "09:00"}]},
            {"type": "text", "value": ", after "},
            {"type": "inlineCode", "value": "nightly-export"},
            {"type": "text", "value": " is done. A * and a # stay words."}
        ]},
        {"type": "callout", "kind": "warning", "marker": "warning", "children": [
            {"type": "calloutTitle", "children": [{"type": "text", "value": "Before a rerun"}]},
            {"type": "paragraph", "children": [
                {"type": "text", "value": "Read "},
                {"type": "wikiLink", "target": "Retry a run", "heading": "Steps", "children": [{"type": "text", "value": "Retry a run \u{203a} Steps"}]},
                {"type": "text", "value": " first. "},
                {"type": "tag", "tag": "on-call"}
            ]}
        ]},
        {"type": "list", "ordered": true, "start": 1, "children": [
            {"type": "listItem", "checked": null, "children": [{"type": "paragraph", "children": [{"type": "text", "value": "Read the log of the worker"}]}]},
            {"type": "listItem", "checked": null, "children": [{"type": "paragraph", "children": [{"type": "highlight", "children": [{"type": "text", "value": "Retry what failed overnight"}]}]}]}
        ]}
    ]})
}

pub fn markdown_tree(_: &mut State, ui: &mut Ui) {
    ui.set_max_width(448.0);
    let tree = hand_over_tree();
    let exists = |_: &str| true;
    Markdown::new("").tree(&tree).links(&exists).tags(true).show(ui);
}

pub fn markdown_streaming(_: &mut State, ui: &mut Ui) {
    let runs = |ui: &mut Ui| {
        Banner::new(BannerTone::Info, "nightly-export: 3 runs, 1 failed").show(ui);
    };
    let state = |ui: &mut Ui| {
        Banner::new(BannerTone::Critical, "Failed at upload, twice.").show(ui);
    };
    let parts: [(&str, sokkel_egui::MarkdownPart<'_>); 2] = [("runs", &runs), ("state", &state)];
    ui.set_max_width(448.0);
    section(ui, "A part on its own line, and one in a sentence");
    Markdown::new("The last night's runs:\n\n<!-- part:runs -->\n\nThe export is <!-- part:state --> again.")
        .parts(&parts)
        .show(ui);
    ui.add_space(16.0);
    section(ui, "Streaming, with the caret after the last words");
    Markdown::new(
        "Retry nightly-export from its failed step, then\n\n- read the log\n- write down what is left in the",
    )
    .streaming(true)
    .caret(true)
    .show(ui);
}

/// A reply holding raw HTML.
const RAW_HTML: &str = "Press <kbd>Ctrl</kbd> and <b>Retry</b>, then see <a href=\"https://example.org/runs\">the runs</a>.<script>alert(1)</script>

<div align=\"center\">
Kept in a <span>block</span>
</div>";

pub fn markdown_html(_: &mut State, ui: &mut Ui) {
    ui.set_max_width(448.0);
    section(ui, "As typed");
    Markdown::new(RAW_HTML).show(ui);
    ui.add_space(16.0);
    section(ui, "Allowed and sanitized");
    Markdown::new(RAW_HTML).allow_html(true).show(ui);
}

/// A run's notes written in HTML, as a reply that allows it may hold them.
const HTML_BLOCKS: &str = "<p>The <mark>nightly-export</mark> run failed twice.<br>Its retry is queued.</p><p>Ada wrote:</p>
<blockquote>Hold <b>sync-inventory</b> until the export is back.</blockquote>
<ul><li><input type=\"checkbox\" checked disabled> Export paused</li><li><input type=\"checkbox\" disabled> Retry checked</li></ul>
<table><tr><th>Job</th><th align=\"right\">Took</th></tr><tr><td>nightly-export</td><td align=\"right\">4 m 12 s</td></tr><tr><td>sync-inventory</td><td align=\"right\">38 s</td></tr></table>
<pre lang=\"bash\"><code>retry nightly-export --from 02:00
echo &quot;done&quot;</code></pre>
<details open><summary>Words with no look of their own</summary>Exit code <sup>2</sup>, <ins>kept</ins> as words.</details>";

pub fn markdown_html_blocks(_: &mut State, ui: &mut Ui) {
    ui.set_max_width(448.0);
    Markdown::new(HTML_BLOCKS).allow_html(true).show(ui);
}

pub fn inline_code(_: &mut State, ui: &mut Ui) {
    use sokkel_egui::{InlineCode, InlineCodeTone};
    section(ui, "Tones");
    ui.horizontal(|ui| {
        ui.add(InlineCode::new("run_toowb0pi"));
        ui.add(InlineCode::new("null").tone(InlineCodeTone::Muted));
        ui.add(InlineCode::new("exit 1").tone(InlineCodeTone::Critical));
        ui.add(InlineCode::new("retrying").tone(InlineCodeTone::Warning));
        ui.add(InlineCode::new("queued").tone(InlineCodeTone::Info));
        ui.add(InlineCode::new("exit 0").tone(InlineCodeTone::Good));
    });
    section(ui, "Bare and small");
    ui.horizontal(|ui| {
        ui.add(InlineCode::new("duration_ms").bare(true));
        ui.add(InlineCode::new("api.example.org").role(sokkel_egui::TextRole::Help));
    });
    section(ui, "Cut short");
    ui.allocate_ui(vec2(160.0, 24.0), |ui| {
        ui.add(InlineCode::new(
            "https://storage.example.org/juniper/import-orders/run_toowb0pi.csv",
        ));
    });
}

pub fn windowed_pane(_: &mut State, ui: &mut Ui) {
    use sokkel_egui::{WindowedPane, WindowedPaneWhere, WindowedPaneWords, windowed_pane_button};
    let held = ui.scope_id().with("story-windowed-open");
    let mut open = ui.data(|d| d.get_temp::<bool>(held)).unwrap_or(true);
    let words = WindowedPaneWords::default();
    ui.set_max_width(480.0);
    let mut expand = false;
    WindowedPane::new("story-windowed", "nightly-export.yaml")
        .keep_pane(true)
        .aside(|ui| {
            ui.label("The step kinds and what each takes.");
        })
        .show(ui, &mut open, |ui, place| {
            ui.horizontal(|ui| {
                ui.label(if place == WindowedPaneWhere::Pane {
                    "In the pane"
                } else {
                    "In the window"
                });
                if place == WindowedPaneWhere::Pane {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        expand = windowed_pane_button(ui, &words);
                    });
                }
            });
            ui.label("name: nightly-export");
            ui.label("schedule: every night at 02:00");
        });
    if expand {
        open = true;
    }
    ui.data_mut(|d| d.insert_temp(held, open));
}

/// The notices the inbox story starts with, newest first.
pub fn story_notices() -> Vec<sokkel_egui::Notice> {
    use sokkel_egui::{Notice, NoticeTone};
    vec![
        Notice::new("n-1", "nightly-export failed", "4 min ago")
            .body("The upload step timed out after 3 tries.")
            .tone(NoticeTone::Critical)
            .unread(true),
        Notice::new("n-2", "grace mentioned you", "18 min ago")
            .body("In harbor: \"can you look at the sync before 10?\"")
            .unread(true),
        Notice::new("n-3", "sync-inventory completed with errors", "1 h ago")
            .body("12 rows were skipped in validate.")
            .tone(NoticeTone::Warning)
            .unread(true),
        Notice::new("n-4", "rebuild-index succeeded", "Yesterday at 23:10").tone(NoticeTone::Good),
        Notice::new("n-5", "linus added you to larkspur", "Monday"),
    ]
}

pub fn notification_inbox(state: &mut State, ui: &mut Ui) {
    // an empty inbox at the start, the full one at the end, each open under its bell
    ui.horizontal(|ui| {
        ui.add_space(320.0);
        sokkel_egui::NotificationInbox::new("story-inbox-empty", &[])
            .default_open(true)
            .show(ui);
        ui.with_layout(eframe::egui::Layout::right_to_left(eframe::egui::Align::Min), |ui| {
            let shown = sokkel_egui::NotificationInbox::new("story-inbox", &state.notices)
                .openable(true)
                .mark_all_read(true)
                .default_open(true)
                .show(ui);
            for notice in &mut state.notices {
                if shown.mark_all_read || shown.opened.as_deref() == Some(notice.id.as_str()) {
                    notice.unread = false;
                }
            }
        });
    });
    ui.add_space(560.0);
}

/// A repeat field holding its rule between frames, 448 wide (the web's `max-w-md`): the event's
/// first start on Thursday, December 3, 2026, today the 1st.
fn repeat_field(ui: &mut Ui, key: &str, start: Option<RepeatRule>) {
    let id = egui::Id::unique(("repeat-story", key));
    let mut rule: Option<RepeatRule> = ui.data(|d| d.get_temp(id)).unwrap_or(start);
    let first = Day::parse("2026-12-03").expect("a day");
    ui.allocate_ui(vec2(448.0, 0.0), |ui| {
        ui.set_width(448.0);
        RepeatField::new(("repeat", key), &mut rule, first)
            .today(Day::parse("2026-12-01").expect("a day"))
            .show(ui);
    });
    ui.data_mut(|d| d.insert_temp(id, rule));
}

pub fn repeat_never(_: &mut State, ui: &mut Ui) {
    repeat_field(ui, "never", None);
}

pub fn repeat_weekly(_: &mut State, ui: &mut Ui) {
    repeat_field(ui, "weekly", Some(RepeatRule::new(RepeatFrequency::Weekly)));
}

pub fn repeat_until(_: &mut State, ui: &mut Ui) {
    let until = Day::parse("2027-06-30").expect("a day");
    repeat_field(
        ui,
        "until",
        Some(RepeatRule::new(RepeatFrequency::Monthly).until(until)),
    );
}

pub fn repeat_custom(_: &mut State, ui: &mut Ui) {
    let rule = RepeatRule::new(RepeatFrequency::Weekly)
        .interval(2)
        .weekdays([1, 4])
        .count(10);
    repeat_field(ui, "custom", Some(rule));
}

/// The series scope question about Planning, open with the story; its answer said on the button
/// that asks again, as sokkel-ui's story says it.
fn series_scope(ui: &mut Ui, key: &str, action: SeriesAction, scopes: &[SeriesScope]) {
    let id = egui::Id::unique(("series-story", key));
    let (mut open, mut chosen): (bool, Option<SeriesScope>) = ui.data(|d| d.get_temp(id)).unwrap_or((true, None));
    let words = match chosen {
        Some(scope) => format!("Chose {}", scope.key()),
        None => "Ask again".to_owned(),
    };
    if ui.add(Button::new(words).variant(ButtonVariant::Outline)).clicked() {
        open = true;
    }
    if open {
        let answer = SeriesScopeDialog::new(("series", key), action, "Planning")
            .scopes(scopes.iter().copied())
            .show(ui.ctx());
        match answer {
            Some(SeriesScopeAnswer::Select(scope)) => {
                chosen = Some(scope);
                open = false;
            }
            Some(SeriesScopeAnswer::Cancel) => open = false,
            None => {}
        }
    }
    ui.data_mut(|d| d.insert_temp(id, (open, chosen)));
}

pub fn series_change(_: &mut State, ui: &mut Ui) {
    series_scope(ui, "change", SeriesAction::Change, &SeriesScope::ALL);
}

pub fn series_delete(_: &mut State, ui: &mut Ui) {
    series_scope(ui, "delete", SeriesAction::Delete, &SeriesScope::ALL);
}

pub fn series_two_scopes(_: &mut State, ui: &mut Ui) {
    series_scope(ui, "two", SeriesAction::Change, &[SeriesScope::This, SeriesScope::All]);
}

/// The day the calendar's stories are set on, Thursday, November 5, 2026, and its time, 09:30.
fn calendar_now() -> Moment {
    Moment::new(Day::parse("2026-11-05").expect("a day"), 9, 30)
}

/// Tidevann's November as sokkel-ui's calendar stories have it: someone on call, a change freeze
/// and a day away all day, the runs, the meetings and the deploys between.
fn calendar_events() -> Vec<CalendarEvent> {
    let on = |date: u32| Day::from_ymd(2026, 11, date);
    let event = |id: &str, title: &str, start: Moment, end: Moment, color: &'static str| CalendarEvent {
        id: id.into(),
        title: title.into(),
        start,
        end,
        all_day: false,
        color,
        detail: None,
        muted: false,
    };
    let at = |date: u32, hour: u32, minute: u32| Moment::new(on(date), hour, minute);
    let all_day = |id: &str, title: &str, from: u32, to: u32, color: &'static str| CalendarEvent {
        all_day: true,
        ..event(id, title, at(from, 0, 0), at(to, 0, 0), color)
    };
    let with = |event: CalendarEvent, detail: &str| CalendarEvent {
        detail: Some(detail.into()),
        ..event
    };
    vec![
        all_day("oncall", "On call: linus", 2, 4, "pink"),
        all_day("freeze", "harbor change freeze", 5, 5, "violet"),
        with(
            event("planning", "Planning", at(2, 10, 0), at(2, 11, 0), "green"),
            "Room Fjord",
        ),
        event("export-3", "nightly-export", at(3, 8, 0), at(3, 8, 20), "blue"),
        event("standup", "Standup", at(5, 9, 15), at(5, 9, 30), "green"),
        with(
            event("review", "Board review", at(5, 13, 0), at(5, 14, 0), "green"),
            "Room Fjord",
        ),
        event("one-on-one", "1:1 ada and grace", at(5, 13, 0), at(5, 13, 45), "green"),
        with(
            event("deploy", "Deploy juniper 2.1.0", at(5, 13, 30), at(5, 14, 15), "violet"),
            "api.example.org",
        ),
        CalendarEvent {
            muted: true,
            ..event("sync", "sync-inventory", at(4, 14, 0), at(4, 14, 45), "blue")
        },
        event("retro", "Retro", at(5, 16, 0), at(5, 17, 0), "green"),
        event("focus", "Focus: export formats", at(6, 10, 0), at(6, 12, 0), "teal"),
        event("rebuild", "rebuild-index", at(8, 3, 0), at(8, 4, 30), "blue"),
        all_day("away", "ada away", 23, 27, "jade"),
        event(
            "deploy-2",
            "Deploy harbor 1.4.1",
            at(12, 11, 0),
            at(12, 11, 30),
            "violet",
        ),
    ]
}

/// Thursday, November 5's events as a list, 384 wide (the web's `w-96`), the line at now between
/// the past and the rest.
pub fn day_agenda(_: &mut State, ui: &mut Ui) {
    let events = calendar_events();
    ui.allocate_ui(vec2(384.0, 0.0), |ui| {
        ui.set_width(384.0);
        DayAgenda::new("story-day-agenda", calendar_now().day, &events)
            .now(calendar_now())
            .show(ui);
    });
}

/// Two weeks from November 2 as one list, scrolled by the story's canvas.
fn agenda(ui: &mut Ui, key: &str, empty_days: EmptyDays) {
    let events = calendar_events();
    let days: Vec<Day> = (0..14).map(|d| Day::from_ymd(2026, 11, 2).plus(d)).collect();
    egui::ScrollArea::vertical()
        .id_salt(("story-agenda-scroll", key))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            Agenda::new(("story-agenda", key), &days, &events)
                .now(calendar_now())
                .empty_days(empty_days)
                .show(ui);
        });
}

pub fn agenda_days(_: &mut State, ui: &mut Ui) {
    agenda(ui, "days", EmptyDays::Hide);
}

pub fn agenda_empty_days(_: &mut State, ui: &mut Ui) {
    agenda(ui, "empty", EmptyDays::Show);
}

fn sender(name: &str) -> LetterSender {
    let mut sender = LetterSender::new(name).address(format!("{name}@example.org"));
    sender.image = picture_of(name);
    sender
}

/// The plan a letter in the thread carries.
const PLAN: &str = "The plan for Saturday:

1. **06:00** stop the scheduler and run `sync-inventory` once by hand
2. **08:00** switch the api to `harbor.example.org`
3. **09:00** start the scheduler again

I have attached the checklist and the cutover plan.";

/// A paragraph of a letter's body, in `text.sm`.
fn letter_text(ui: &mut Ui, text: &str) {
    let t = tokens(ui.ctx());
    ui.label(TextRole::Body.rich(&t, text).color(t.color("foreground")));
}

pub fn letter_folded(_: &mut State, ui: &mut Ui) {
    let linus = sender("linus");
    let words = "The cutover window looks right to me, but the scheduler needs to stop first.";
    Letter::new("story-letter-folded", &linus, "Yesterday, 17:05")
        .snippet(words)
        .show(ui, |ui| letter_text(ui, words));
}

pub fn letter_open(_: &mut State, ui: &mut Ui) {
    let grace = sender("grace");
    Letter::new("story-letter-open", &grace, "Today, 09:42")
        .to(["me", "linus", "margaret"])
        .attached(true)
        .default_open(true)
        .show(ui, |ui| {
            Markdown::new(PLAN).show(ui);
        });
}

pub fn letter_thread(state: &mut State, ui: &mut Ui) {
    let linus = sender("linus");
    let grace = sender("grace");
    for (id, from, to, time, words) in [
        (
            "first",
            &linus,
            ["grace", "me"],
            "Yesterday, 17:05",
            "Saturday works. The scheduler has to stop before sync-inventory runs.",
        ),
        (
            "second",
            &grace,
            ["linus", "me"],
            "Today, 08:10",
            "Agreed. I will write the plan up this morning.",
        ),
    ] {
        let mut open = state.letters_open.contains(&id);
        let response = Letter::new(("story-letter-thread", id), from, time)
            .to(to)
            .snippet(words)
            .open(&mut open)
            .show(ui, |ui| letter_text(ui, words));
        if response.toggled {
            state.letters_open.retain(|each| *each != id);
            if open {
                state.letters_open.push(id);
            }
        }
    }
    Letter::new(("story-letter-thread", "third"), &grace, "Today, 09:42")
        .to(["me", "linus", "margaret"])
        .attached(true)
        .foldable(false)
        .show(ui, |ui| {
            Markdown::new(PLAN).show(ui);
        });
}

/// A row's stat tiles: the runs' success rate, how many ran and how many fail now.
fn overview_cells(grid: &mut sokkel_egui::GridCells<'_>) {
    const RUNS: [f64; 8] = [38.0, 41.0, 44.0, 40.0, 46.0, 49.0, 45.0, 51.0];
    grid.cell(PanelSpan::Third, |ui| {
        StatPanel::new("Success rate", Some(99.3))
            .unit("%")
            .decimals(1)
            .sparkline(&RUNS)
            .show(ui);
    });
    grid.cell(PanelSpan::Third, |ui| {
        StatPanel::new("Runs", Some(3526.0))
            .color("chart-2")
            .sparkline(&RUNS)
            .show(ui);
    });
    grid.cell(PanelSpan::Third, |ui| {
        StatPanel::new("Failed now", Some(0.0)).show(ui);
    });
}

pub fn dashboard_rows(state: &mut State, ui: &mut Ui) {
    section(ui, "Open, collapsed, with an action, and held by the app");
    DashboardRow::new("story-row-overview", "Overview")
        .count(3)
        .show(ui, overview_cells);
    DashboardRow::new("story-row-workers", "Workers")
        .count(2)
        .default_open(false)
        .show(ui, overview_cells);
    DashboardRow::new("story-row-latency", "Latency")
        .count(2)
        .dense(false)
        .actions(|ui| {
            ui.add(
                Button::new("Add panel")
                    .icon(Icon::Plus)
                    .size(ButtonSize::Sm)
                    .variant(ButtonVariant::Ghost),
            );
        })
        .show(ui, |grid| {
            grid.cell(PanelSpan::Half, |ui| {
                StatPanel::new("api latency p95", Some(271.0)).unit("ms").show(ui);
            });
            grid.cell(PanelSpan::Half, |ui| {
                StatPanel::new("api latency p50", Some(74.0)).unit("ms").show(ui);
            });
        });
    DashboardRow::new("story-row-held", "Queues")
        .count(1200)
        .open(&mut state.row_open)
        .show(ui, overview_cells);
    section(ui, "Narrow, the title cut short");
    ui.scope(|ui| {
        ui.set_max_width(240.0);
        DashboardRow::new("story-row-narrow", "Nightly export and inventory sync")
            .count(4)
            .default_open(false)
            .actions(|ui| {
                ui.add(IconButton::new(Icon::Ellipsis, "Row actions"));
            })
            .show(ui, overview_cells);
    });
}

pub fn variables_bar(state: &mut State, ui: &mut Ui) {
    let projects: Vec<String> = ["harbor", "juniper", "larkspur"].map(String::from).to_vec();
    let jobs: Vec<String> = [
        "All",
        "nightly-export",
        "sync-inventory",
        "rebuild-index",
        "send-digest",
    ]
    .map(String::from)
    .to_vec();
    let presets = [
        ("1h", "Last hour"),
        ("24h", "Last 24 hours"),
        ("7d", "Last 7 days"),
        ("30d", "Last 30 days"),
    ];
    const INTERVALS: [u32; 4] = [0, 5, 10, 30];
    section(ui, "Two dropdowns and a toggle, the range and the refresh at the end");
    for (salt, width) in [("story-variables", f32::INFINITY), ("story-variables-narrow", 420.0)] {
        if width.is_finite() {
            section(ui, "Narrow, the chips wrapping and the end on a line of its own");
        }
        ui.scope(|ui| {
            ui.set_max_width(width.min(ui.available_width()));
            VariablesBar::new(salt)
                .variable(Variable::select("project", &mut state.bar_project, &projects))
                .variable(Variable::select("job", &mut state.bar_job, &jobs))
                .variable(Variable::toggle("live", &mut state.bar_live))
                .end(|ui| {
                    TimeRangePicker::new(&mut state.bar_range, &presets).show(ui);
                    sokkel_egui::RefreshControl::new(&mut state.bar_refresh, &mut state.bar_paused, &INTERVALS)
                        .show(ui);
                })
                .show(ui);
        });
    }
}
