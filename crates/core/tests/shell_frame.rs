//! The shell's frame as the app lays it out: with no foot there is no foot row, the account at the
//! rail's own foot and the page to the window's bottom edge, the page kept as the foot comes and
//! goes; `RailMode::Hidden` opens the rail as the drawer from the top bar's menu button at every
//! width, and `RailMode::Collapsed` narrows it until its mark widens it; below 768 with
//! `PhoneNav::Tabs` the rail's first places stand as a tab bar along the window's foot. A rail
//! taller than the window scrolls its places under its head.

use egui::{Rect, UiBuilder, pos2, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use sokkel_egui::{
    AccountMenu, Appearance, Icon, PhoneNav, Rail, RailEntry, RailGroup, RailMode, Shell, ShellPart, StatusLine,
    TextRole, TopBar, install, tokens,
};

struct Held {
    place: String,
    foot: bool,
    mode: RailMode,
    nav: PhoneNav,
    /// The page's own id, as the page's part saw it on the last pass.
    page_id: Option<egui::Id>,
    /// Where the page's part stood on the last pass.
    page: Option<Rect>,
    account: Option<Rect>,
    pressed: Option<String>,
    /// How many runs the page lists, so it scrolls.
    rows: usize,
    /// How far the page's scroller stood on the last pass, and where it is put on the first.
    offset: f32,
    start_at: Option<f32>,
    /// Whether the shell asked for the foot on the last pass.
    foot_asked: bool,
}

impl Default for Held {
    fn default() -> Self {
        Self {
            place: "runs".into(),
            foot: true,
            mode: RailMode::App,
            nav: PhoneNav::Drawer,
            page_id: None,
            page: None,
            account: None,
            pressed: None,
            rows: 6,
            offset: 0.0,
            start_at: None,
            foot_asked: false,
        }
    }
}

fn places() -> Vec<RailGroup> {
    vec![
        RailGroup::new(None, [RailEntry::new("overview", "Overview", Icon::LayoutDashboard)]),
        RailGroup::new(
            Some("Operate"),
            [
                RailEntry::new("runs", "Runs", Icon::Play).count(12),
                RailEntry::new("schedules", "Schedules", Icon::CalendarClock),
                RailEntry::new("alerts", "Alerts", Icon::Bell).unread(true),
            ],
        ),
        RailGroup::new(
            Some("Build"),
            [
                RailEntry::new("jobs", "Jobs", Icon::Box),
                RailEntry::new("focus", "Focus mode", Icon::Moon).press(false),
            ],
        ),
        RailGroup::new(Some("System"), [RailEntry::new("settings", "Settings", Icon::Settings)]),
    ]
}

fn shell(width: f32, height: f32, held: Held) -> Harness<'static, Held> {
    let appearance = Appearance::default();
    let groups = places();
    let mut harness = Harness::builder().with_size(vec2(width, height)).build_ui_state(
        move |ui, held: &mut Held| {
            install(ui.ctx(), &appearance);
            let t = tokens(ui.ctx());
            let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(width, height));
            let Held {
                place,
                foot,
                mode,
                nav,
                page_id,
                page,
                account,
                pressed,
                rows,
                offset,
                start_at,
                foot_asked,
            } = held;
            *foot_asked = false;
            Shell::new()
                .foot(*foot)
                .rail_mode(*mode)
                .phone_nav(*nav)
                .show(ui, rect, |part, ui| match part {
                    ShellPart::Rail => {
                        ui.add(Rail::new("Tidevann", &groups, place).presses(pressed));
                    }
                    ShellPart::RailFoot => {
                        *account = Some(ui.available_rect_before_wrap());
                        AccountMenu::new("ada").place("tidevann.example.org").show(ui);
                    }
                    ShellPart::Top => {
                        TopBar::new(&["Tidevann", "nightly-export"]).show(ui, |_| {});
                    }
                    ShellPart::Page => {
                        *page_id = Some(ui.scope_id());
                        *page = Some(ui.max_rect());
                        let mut scroller = egui::ScrollArea::vertical().id_salt("runs");
                        if let Some(at) = start_at.take() {
                            scroller = scroller.vertical_scroll_offset(at);
                        }
                        let scrolled = scroller.show(ui, |ui| {
                            for row in 0..*rows {
                                ui.label(
                                    TextRole::Body
                                        .rich(&t, format!("nightly-export run {row}"))
                                        .color(t.color("foreground")),
                                );
                                ui.add_space(24.0);
                            }
                        });
                        *offset = scrolled.state.clamped_offset().y;
                    }
                    ShellPart::Foot => {
                        *foot_asked = true;
                        ui.add(StatusLine::new("sync-inventory is running"));
                    }
                });
        },
        held,
    );
    harness.run_steps(4);
    harness
}

#[test]
fn a_frame_with_no_foot_has_no_foot_row() {
    let mut harness = shell(
        1000.0,
        480.0,
        Held {
            foot: false,
            ..Default::default()
        },
    );
    let page = harness.state().page.expect("the page is drawn");
    assert_eq!(page.bottom(), 480.0, "the page reaches the window's bottom edge");
    let account = harness.state().account.expect("the account is drawn");
    assert_eq!(account.bottom(), 480.0, "the account at the rail's own foot");
    assert!(
        account.right() <= page.left(),
        "the account in the rail, not across the page"
    );
    assert!(!harness.state().foot_asked, "no foot is asked for");
    harness.snapshot("shell_no_foot");
}

#[test]
fn a_frame_with_a_foot_keeps_its_row() {
    let harness = shell(1000.0, 480.0, Held::default());
    let page = harness.state().page.expect("the page is drawn");
    assert!(page.bottom() < 480.0, "the foot row under the page");
    assert!(harness.state().foot_asked);
}

#[test]
fn the_page_keeps_its_place_as_the_foot_comes_and_goes() {
    let mut harness = shell(
        1000.0,
        480.0,
        Held {
            rows: 40,
            start_at: Some(300.0),
            ..Default::default()
        },
    );
    let id = harness.state().page_id;
    // the page scrolled down, then the foot taken away and brought back
    let scrolled = harness.state().offset;
    assert_eq!(scrolled, 300.0, "the page scrolled");
    harness.state_mut().foot = false;
    harness.run_steps(3);
    assert_eq!(harness.state().page_id, id, "the page keeps its id without the foot");
    assert_eq!(
        harness.state().offset,
        scrolled,
        "the page keeps its place without the foot"
    );
    harness.state_mut().foot = true;
    harness.run_steps(3);
    assert_eq!(harness.state().page_id, id);
    assert_eq!(harness.state().offset, scrolled, "and with the foot back");
}

#[test]
fn a_hidden_rail_opens_as_the_drawer_at_every_width() {
    let mut harness = shell(
        1000.0,
        480.0,
        Held {
            mode: RailMode::Hidden,
            ..Default::default()
        },
    );
    let page = harness.state().page.expect("the page is drawn");
    assert_eq!(page.left(), 0.0, "no rail in the frame");
    assert!(
        harness.query_by_label("Overview").is_none(),
        "the places wait in the drawer"
    );
    harness.snapshot("shell_rail_hidden");
    harness.get_by_label("Open the navigation").click();
    harness.run_steps(4);
    harness.get_by_label("Overview");
    harness.snapshot("shell_rail_hidden_drawer");
    // a place chosen closes the drawer and goes there
    harness.get_by_label("Jobs").click();
    harness.run_steps(4);
    assert_eq!(harness.state().place, "jobs");
    assert!(harness.query_by_label("Overview").is_none(), "the drawer closed");
    // Escape closes it too
    harness.get_by_label("Open the navigation").click();
    harness.run_steps(4);
    harness.key_press(egui::Key::Escape);
    harness.run_steps(4);
    assert!(harness.query_by_label("Overview").is_none());
}

#[test]
fn a_rail_narrowed_by_its_mode_widens_by_its_mark() {
    let mut harness = shell(
        1000.0,
        480.0,
        Held {
            mode: RailMode::Collapsed,
            ..Default::default()
        },
    );
    let narrow = harness.state().page.expect("the page is drawn").left();
    assert!(narrow < 80.0, "the rail narrowed to its icons");
    harness.get_by_label("Expand the navigation").click();
    harness.run_steps(4);
    let wide = harness.state().page.expect("the page is drawn").left();
    assert!(wide > 200.0, "the mark widened it");
    harness.get_by_label("Collapse the navigation").click();
    harness.run_steps(4);
    assert_eq!(harness.state().page.expect("the page is drawn").left(), narrow);
    // the mode let go, the rail is as the app holds it again: open
    harness.get_by_label("Expand the navigation").click();
    harness.run_steps(4);
    harness.state_mut().mode = RailMode::App;
    harness.run_steps(4);
    harness.state_mut().mode = RailMode::Collapsed;
    harness.run_steps(4);
    assert_eq!(
        harness.state().page.expect("the page is drawn").left(),
        narrow,
        "narrowed again once the mode comes back"
    );
}

#[test]
fn a_phone_has_the_rails_first_places_as_tabs() {
    let mut harness = shell(
        390.0,
        720.0,
        Held {
            nav: PhoneNav::Tabs,
            ..Default::default()
        },
    );
    // the first four places with an icon, the place shown marked
    let tabs = ["Overview", "Runs", "Schedules", "Alerts"];
    for tab in tabs {
        let node = harness.get_by_label(tab);
        assert!(node.rect().top() > 600.0, "{tab} along the window's foot");
    }
    assert!(harness.query_by_label("Jobs").is_none(), "four tabs by default");
    let page = harness.state().page.expect("the page is drawn");
    let runs = harness.get_by_label("Runs").rect();
    assert!(
        page.bottom() + 46.0 <= runs.top() + 0.5,
        "the tabs under the status line"
    );
    harness.snapshot("shell_phone_tabs");
    // a tab goes to its place
    harness.get_by_label("Schedules").click();
    harness.run_steps(4);
    assert_eq!(harness.state().place, "schedules");
    // the drawer still holds the whole rail and the account
    harness.get_by_label("Open the navigation").click();
    harness.run_steps(4);
    harness.get_by_label("Settings");
}

#[test]
fn a_rail_taller_than_the_window_scrolls_its_places() {
    let appearance = Appearance::default();
    let groups: Vec<RailGroup> = (0..4)
        .map(|g| {
            RailGroup::new(
                Some(["Operate", "Build", "Watch", "System"][g]),
                (0..5).map(move |e| RailEntry::new(format!("place-{g}-{e}"), format!("Place {g}.{e}"), Icon::Box)),
            )
        })
        .collect();
    let mut harness = Harness::builder().with_size(vec2(240.0, 400.0)).build_ui_state(
        move |ui, place: &mut String| {
            install(ui.ctx(), &appearance);
            let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(240.0, 400.0));
            ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
                ui.add(Rail::new("Tidevann", &groups, place));
            });
        },
        "place-0-0".to_owned(),
    );
    harness.run_steps(3);
    let last = harness.get_by_label("Place 3.4").rect();
    assert!(last.top() > 400.0, "the last place below the window");
    harness.hover_at(pos2(120.0, 200.0));
    harness.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: vec2(0.0, -2000.0),
        modifiers: egui::Modifiers::NONE,
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
    });
    harness.run_steps(8);
    let last = harness.get_by_label("Place 3.4").rect();
    assert!(last.bottom() <= 400.0, "scrolled into view");
    // the head stays: the name at the top
    let first = harness.get_by_label("Place 0.0").rect();
    assert!(first.bottom() < 46.0, "the first place scrolled under the head");
    harness.snapshot("rail_scroll");
}

#[test]
fn a_strip_taller_than_the_window_scrolls_its_places_over_its_foot() {
    let appearance = Appearance::default();
    let groups: Vec<RailGroup> = (0..3)
        .map(|g| {
            RailGroup::new(
                None,
                (0..4).map(move |e| RailEntry::new(format!("place-{g}-{e}"), format!("Place {g}.{e}"), Icon::Box)),
            )
        })
        .collect();
    let mut harness = Harness::builder().with_size(vec2(72.0, 480.0)).build_ui_state(
        move |ui, place: &mut String| {
            install(ui.ctx(), &appearance);
            let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(72.0, 480.0));
            ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
                ui.add(Rail::new("Tidevann", &groups, place).strip(true).foot(|ui| {
                    AccountMenu::new("ada").show(ui);
                }));
            });
        },
        "place-0-0".to_owned(),
    );
    harness.run_steps(4);
    let account = harness.get_by_label("Account").rect();
    let last = harness.get_by_label("Place 2.3").rect();
    assert!(
        last.top() > account.top(),
        "the last place past the foot before scrolling"
    );
    harness.hover_at(pos2(36.0, 200.0));
    harness.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: vec2(0.0, -5000.0),
        modifiers: egui::Modifiers::NONE,
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Unknown,
    });
    harness.run_steps(8);
    let last = harness.get_by_label("Place 2.3").rect();
    assert!(
        last.bottom() <= account.top(),
        "scrolled into view over the foot: {last:?}"
    );
    harness.snapshot("rail_strip_scroll");
}
