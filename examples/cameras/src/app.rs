//! The camera watch inside the shell, as the web's `App.tsx`, as far as it is ported: the rail, the
//! top bar's trail and the bell with the alerts' inbox, the wall, the status line, the tour on a
//! first visit, and a critical alert told in the corner. The clock is the app's: the watch's
//! timers and the live pictures move with it.
//!
//! The sightings (`sightings`) list what the recording cameras saw, the alerts (`alerts`) every
//! alert the zones raised, and the zones (`zones`) every zone on every camera, each edited on its
//! camera's page.
//!
//! A camera's page has its panel beside it (`camera`), and the rail lists each camera. A camera
//! that records has its review (`review`), which an alert opened from the inbox or told in the
//! corner goes to at its moment.
//!
//! The settings (`preferences`) are a dialog over the page, opened by `settings` from the rail's
//! Settings, and by the account menu at the rail's foot, its Appearance at that section.
//!
//! The search palette (`palette`), from the top bar's search or Mod+K, holds the watch's commands,
//! the rail's places, a review for each camera that records, the look and the demo's reset. An
//! address the port does not know leads nowhere, as the web's does for one it does not know.

use eframe::egui::{self, Ui};
use serde::{Deserialize, Serialize};
use sokkel_egui::{
    AccountAction, AccountMenu, Appearance, Empty, Icon, Notice, NoticeTone, NotificationInbox, Page, Rail, RailEntry,
    RailGroup, Shell, ShellPart, StatusLine, StatusTone, TableState, Toast, Toaster, TopBar, Tour, TourSide, TourStep,
    close_toast, install, toast_acted, tour_target,
};

use crate::alerts::{Listed, alerts};
use crate::camera::{Ask, Looking, apply, camera_page, camera_panel, state_words, turn};
use crate::data::{AlertRow, AlertTone, ME, Watch, sending};
use crate::format::{format_ago, format_clock};
use crate::review::{Reviewing, review};
use crate::settings::{KeptSettings, Settings};
use crate::sightings::{Looked, sightings};
use crate::sim::world::{CAMERAS, CameraSpec, Label, camera_of};
use crate::wall::{SHOWN, wall};
use crate::zones::zones;

/// How often a held turn is drawn again, in milliseconds: a step of the view's.
const STEP_MS: u64 = 40;

/// 2026-11-30 14:03:22 UTC: the moment the app's screenshots are taken at.
pub const DEMO_START: i64 = 1_796_047_402_000;

/// The Tidevann mark the rail heads with.
pub const TIDEVANN_MARK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="64" height="64" fill="currentColor"><path d="M12 4c-1 1.8-3 3.5-3 5a3 3 0 0 0 6 0c0-1.5-2-3.2-3-5Z"/><path d="M5 13c2-2 4 2 7 0s5-2 7 0v1a7 7 0 0 1-14 0Z"/></svg>"#;

/// The places the address leads to: the wall, the cameras, the sightings, the alerts and the zones.
pub const PLACES: [&str; 5] = ["wall", "cameras", "sightings", "alerts", "zones"];

/// What the tour shows on a first visit.
pub fn tour_steps() -> Vec<TourStep> {
    vec![
        TourStep::new(
            "The camera watch",
            "Six cameras round harbor, juniper and larkspur. Their pictures are drawn live in the page, and a finder boxes what it sees in them.",
        ),
        TourStep::new(
            "The wall",
            "Every camera at once, each with its state and how many things it sees. Press a camera\u{2019}s name to take it large with its boxes drawn.",
        )
        .target("wall")
        .side(TourSide::Top),
        TourStep::new(
            "Alerts",
            "A zone that something enters, or a line it crosses, raises an alert here. Press one to see that moment again.",
        )
        .target("bell")
        .side(TourSide::Bottom),
        TourStep::new(
            "One camera",
            "Open a camera to turn it, follow a box, draw its zones and review its last half hour.",
        )
        .target("rail:camera-harbor-quay")
        .side(TourSide::Right),
    ]
}

/// What is kept between visits: the look, the settings, up to when the zones were watched, and
/// the wall's camera taken large and the place it shows.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Kept {
    pub appearance: Appearance,
    pub toured: bool,
    pub checked: f64,
    pub focused: Option<String>,
    pub shown: usize,
    /// The kind the sightings show, as the web keeps `sightings-label`.
    #[serde(default)]
    pub sightings_shown: usize,
    /// How the finder's boxes are drawn and how alerts are told, as the web keeps `settings`.
    #[serde(default)]
    pub settings: Option<KeptSettings>,
}

pub struct CamerasApp {
    pub appearance: Appearance,
    pub watch: Watch,
    /// The address, split at its slashes.
    pub path: Vec<String>,
    /// The camera taken large on the wall, kept as the viewer moves between pages.
    pub focused: Option<String>,
    /// The place the wall shows, by its index in `SHOWN`.
    pub shown: usize,
    pub touring: bool,
    pub tour_step: usize,
    /// What the camera page holds: the detection followed, the zone chosen or drawn, the panel's
    /// tab and the turning.
    pub looking: Looking,
    /// Whether the camera's panel shows.
    pub panel_open: bool,
    /// What the review holds: where it stands by camera, whether it plays and how fast.
    pub reviewing: Reviewing,
    /// What the sightings hold: the kind shown and the sighting picked.
    pub looked: Looked,
    /// The search palette's query and highlighted row, while it is open.
    pub palette: Option<(String, usize)>,
    /// Whether the question before the demo's data go back is open.
    pub resetting: bool,
    /// Whether the settings are open over the page, and the section they show.
    pub settings_open: bool,
    pub settings_section: String,
    /// What the alerts page holds: which it shows, what is typed, and its table.
    pub listed: Listed,
    /// What the zones page holds: its table.
    pub zoned: TableState,
    /// The critical alerts told in the corner, by their toast: the camera and the moment its
    /// Review goes to.
    told: Vec<(u64, String, f64)>,
    started: i64,
    started_at: Option<f64>,
    elapsed: i64,
    held: bool,
    pub desktop: bool,
}

impl CamerasApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let now = tidevann_shared::js::now_ms();
        let kept: Kept = cc
            .storage
            .and_then(|s| eframe::get_value(s, "cameras"))
            .unwrap_or_default();
        let mut app = Self::at(now, kept.appearance.clone());
        if let Some(settings) = &kept.settings {
            app.watch.settings = app.watch.settings.with(settings);
        }
        app.watch.settings.toured = kept.toured;
        app.watch.checked = kept.checked;
        app.focused = kept.focused.or(app.focused);
        app.shown = kept.shown.min(SHOWN.len() - 1);
        app.looked.shown = kept.sightings_shown.min(Label::ALL.len());
        app.touring = !kept.toured;
        app.held = false;
        app.desktop = true;
        app
    }

    /// The watch at a moment with its rows as they are seeded then, the clock held there, as the
    /// tests and the screenshots take it; the tour seen.
    pub fn at(now: i64, appearance: Appearance) -> Self {
        let settings = Settings {
            toured: true,
            ..Settings::default()
        };
        Self {
            appearance,
            watch: Watch::new(now, 0.0, settings),
            path: vec!["wall".to_owned()],
            focused: Some("harbor-gate".to_owned()),
            shown: 0,
            touring: false,
            tour_step: 0,
            looking: Looking::default(),
            panel_open: true,
            reviewing: Reviewing::default(),
            looked: Looked::default(),
            listed: Listed::default(),
            palette: None,
            resetting: false,
            settings_open: false,
            settings_section: String::new(),
            zoned: TableState::default(),
            told: Vec::new(),
            started: now,
            started_at: None,
            elapsed: 0,
            held: true,
            desktop: false,
        }
    }

    pub fn now(&self) -> i64 {
        self.started + self.elapsed
    }

    /// Moves a held clock on.
    pub fn wait(&mut self, ms: i64) {
        self.elapsed += ms;
    }

    /// Goes to an address, as the web's hash routes: the places, `cameras/<id>[/review]`.
    pub fn go(&mut self, path: &str) {
        let path = path.trim_start_matches('#').trim_matches('/');
        // the settings are a dialog over the page they were opened from, as the web's overlay
        // route, at the section the address names: `settings/appearance`
        if let Some(rest) = path
            .strip_prefix("settings")
            .filter(|rest| rest.is_empty() || rest.starts_with('/'))
        {
            self.settings_open = true;
            self.settings_section = rest.trim_start_matches('/').to_owned();
            return;
        }
        self.path = path.split('/').map(str::to_owned).collect();
    }

    /// The camera the address names, `cameras/<id>[/review]`.
    pub fn camera(&self) -> Option<&'static CameraSpec> {
        match self.path.as_slice() {
            [first, second, ..] if first == "cameras" => camera_of(second),
            _ => None,
        }
    }

    /// The place the address leads to, the wall when it names none.
    pub fn place(&self) -> &'static str {
        let first = self.path.first().map_or("", String::as_str);
        PLACES.iter().find(|place| **place == first).copied().unwrap_or("wall")
    }

    /// Whether the address is a camera's review, `cameras/<id>/review`.
    pub fn reviewing(&self) -> bool {
        self.camera().is_some() && self.path.len() == 3 && self.path[2] == "review"
    }

    /// Opens a camera's review at a moment, as the web's `reviewCamera`.
    pub fn review_camera(&mut self, camera: &str, at: f64) {
        self.reviewing.open_at(camera, at);
        self.go(&format!("cameras/{camera}/review"));
    }

    /// Whether the address leads nowhere: a place not known, `cameras` with no camera known, or
    /// anything past a camera but its review.
    fn missing(&self) -> bool {
        let first = self.path.first().map_or("", String::as_str);
        (!first.is_empty() && !PLACES.contains(&first))
            || (first == "cameras" && self.camera().is_none())
            || (first == "cameras" && self.path.len() > 2 && !self.reviewing())
            || (["wall", "sightings", "alerts", "zones"].contains(&first) && self.path.len() > 1)
    }

    /// The rail's groups, as the web's watch group as far as it is ported and its cameras, each
    /// with its state, and the one active.
    pub fn rail_groups(&self) -> (Vec<RailGroup>, String) {
        let watch = RailGroup::new(
            None,
            [
                RailEntry::new("wall", "Wall", Icon::Grid2x2).description("Every camera at once"),
                RailEntry::new("sightings", "Sightings", Icon::Images).description("What the finder saw"),
                {
                    let entry = RailEntry::new("alerts", "Alerts", Icon::BellRing).description("What the zones raised");
                    match self.open_alerts() {
                        0 => entry,
                        open => entry.count(open as u32),
                    }
                },
                RailEntry::new("zones", "Zones", Icon::Spline).description("Where the finder watches"),
            ],
        );
        let cameras = RailGroup::new(
            Some("Cameras"),
            CAMERAS.iter().map(|spec| {
                let entry = RailEntry::new(format!("camera-{}", spec.id), spec.name, Icon::Video);
                match self.watch.cameras.seen_get(spec.id) {
                    Some(row) => entry.description(state_words(row.state)),
                    None => entry,
                }
            }),
        );
        let active = if self.missing() {
            String::new()
        } else if let Some(spec) = self.camera() {
            format!("camera-{}", spec.id)
        } else {
            self.place().to_owned()
        };
        let system = RailGroup::new(
            None,
            [RailEntry::new("settings", "Settings", Icon::Settings).description("Finder, alerts, look")],
        );
        (vec![watch, cameras, system], active)
    }

    /// The trail, as the web's: the watch, then the place or the camera, and its review.
    pub fn trail(&self) -> Vec<(String, Option<String>)> {
        let mut trail = vec![("Camera watch".to_owned(), Some("wall".to_owned()))];
        if self.missing() {
            trail.push(("Not found".to_owned(), None));
        } else if let Some(spec) = self.camera() {
            if self.reviewing() {
                trail.push((spec.name.to_owned(), Some(format!("cameras/{}", spec.id))));
                trail.push(("Review".to_owned(), None));
            } else {
                trail.push((spec.name.to_owned(), None));
            }
        } else if self.place() == "sightings" {
            trail.push(("Sightings".to_owned(), None));
        } else if self.place() == "alerts" {
            trail.push(("Alerts".to_owned(), None));
        } else if self.place() == "zones" {
            trail.push(("Zones".to_owned(), None));
        } else {
            trail.push(("Wall".to_owned(), None));
        }
        trail
    }

    /// The inbox's notices: the 30 latest alerts, newest first.
    pub fn notices(&self) -> Vec<Notice> {
        let mut alerts: Vec<&AlertRow> = self.watch.alerts.seen().iter().collect();
        alerts.sort_by(|a, b| b.at.total_cmp(&a.at));
        alerts
            .into_iter()
            .take(30)
            .map(|alert| {
                let mut notice = Notice::new(
                    &alert.id,
                    format!("{} in {}", alert.label.words(), alert.zone_name),
                    format_ago(alert.at, self.watch.now()),
                )
                .tone(match alert.tone {
                    AlertTone::Warning => NoticeTone::Warning,
                    AlertTone::Critical => NoticeTone::Critical,
                })
                .unread(!alert.read);
                if let Some(spec) = camera_of(&alert.camera) {
                    notice = notice.body(spec.name);
                }
                notice
            })
            .collect()
    }

    /// How many alerts no one has taken.
    fn open_alerts(&self) -> usize {
        self.watch
            .alerts
            .seen()
            .iter()
            .filter(|alert| alert.acknowledged_by.is_none())
            .count()
    }

    /// Marks an alert read.
    fn read(&mut self, id: &str) {
        let watch = &mut self.watch;
        let _ = watch
            .alerts
            .update(&mut watch.clock, id, |row| row.read = true, crate::data::Job::Tell);
    }

    /// A critical alert told in the corner, with a way to its moment.
    fn notices_in_corner(&mut self, ctx: &egui::Context) {
        for acted in toast_acted(ctx) {
            if let Some(index) = self.told.iter().position(|(toast, _, _)| *toast == acted) {
                let (_, camera, at) = self.told.remove(index);
                close_toast(ctx, acted);
                self.review_camera(&camera, at);
            }
        }
        if let Some(alert) = self.watch.raised.take()
            && self.watch.settings.toasts
        {
            let camera = camera_of(&alert.camera).map_or(alert.camera.as_str(), |spec| spec.name);
            let toast = Toast::error(format!("{} in {}", alert.label.words(), alert.zone_name))
                .description(format!("{camera}, {}", format_clock(alert.at)))
                .timeout(Some(8.0))
                .action("Review")
                .show(ctx);
            self.told.push((toast, alert.camera.clone(), alert.at - 3.0));
        }
    }

    pub fn show(&mut self, ui: &mut Ui) {
        install(ui.ctx(), &self.appearance);
        let ctx = ui.ctx().clone();
        if !self.held {
            let time = ctx.input(|i| i.time);
            let since = *self.started_at.get_or_insert(time);
            self.elapsed = ((time - since) * 1000.0) as i64;
            // the live pictures move a few times a second, as the web's feeds draw them
            ctx.request_repaint_after(std::time::Duration::from_millis(66));
        }
        let now = self.now();
        self.watch.advance(now);
        let camera = if self.missing() { None } else { self.camera() };
        let reviewing = camera.is_some() && self.reviewing();
        if let Some(spec) = camera.filter(|_| reviewing) {
            if self.reviewing.step(&self.watch, spec.id, now) {
                ctx.request_repaint();
            }
        } else {
            self.reviewing.leave();
        }
        if let Some(spec) = camera.filter(|_| !reviewing) {
            turn(&mut self.watch, &mut self.looking, spec.id, now);
            if self.looking.turning.last.is_some() {
                ctx.request_repaint_after(std::time::Duration::from_millis(STEP_MS));
            }
        }
        self.notices_in_corner(&ctx);

        let missing = self.missing();
        let place = self.place();
        let (groups, mut active) = self.rail_groups();
        let was = active.clone();
        let crumbs = self.trail();
        let trail: Vec<&str> = crumbs.iter().map(|(label, _)| label.as_str()).collect();
        let notices = self.notices();
        let watch = &self.watch;
        let sending_count = watch.cameras.seen().iter().filter(|row| sending(Some(row))).count();
        let recording = watch
            .cameras
            .seen()
            .iter()
            .filter(|row| row.state == sokkel_egui::CameraState::Recording)
            .count();
        let open = watch
            .alerts
            .seen()
            .iter()
            .filter(|alert| alert.acknowledged_by.is_none())
            .count();

        let mut crumb = None;
        let mut inbox = None;
        let mut account = None;
        let mut searched = sokkel_egui::palette_shortcut(&ctx);
        let mut asked = crate::wall::WallAsked::default();
        let mut shown = self.shown;
        let focused = self.focused.clone();
        let looking = &self.looking;
        let mut page_asks = Vec::new();
        let mut panel_asks = Vec::new();
        let mut tab = looking.tab;
        let mut panel_open = self.panel_open;
        let mut review_asked = None;
        let reviewing_now = &mut self.reviewing;
        let looked = &mut self.looked;
        let listed = &mut self.listed;
        let zoned = &mut self.zoned;
        let mut zones_asked = None;
        let mut alerts_asked = None;
        let mut sightings_asked = None;
        let mut shell = Shell::new();
        if self.desktop {
            shell = shell.desktop(sokkel_egui::DesktopWindow::native());
        }
        if let Some(spec) = camera.filter(|_| !reviewing) {
            let (asks, tab) = (&mut panel_asks, &mut tab);
            shell = shell.panel(&mut panel_open, move |ui| {
                *asks = camera_panel(ui, watch, looking, tab, spec.id);
            });
        }
        shell.show_window(ui, |part, ui| match part {
            ShellPart::Rail => {
                ui.add(Rail::new("Camera watch", &groups, &mut active).mark(TIDEVANN_MARK));
            }
            ShellPart::RailFoot => {
                account = AccountMenu::new(ME.key())
                    .place("tidevann.example.org")
                    .appearance(true)
                    .show(ui);
            }
            ShellPart::Top => {
                let out = TopBar::new(&trail)
                    .linked(true)
                    .search("Search", "\u{2318}K")
                    .show(ui, |ui| {
                        let shown = NotificationInbox::new("alerts-inbox", &notices).openable(true).show(ui);
                        tour_target(ui.ctx(), "bell", shown.response.rect);
                        inbox = Some(shown);
                    });
                crumb = out.crumb;
                searched = out.search;
            }
            ShellPart::Page => {
                // the alerts' table fills the page and scrolls its own rows, as the web's `h-full`
                if place == "alerts" && !missing {
                    Page::show(ui, |ui| alerts_asked = Some(alerts(ui, watch, listed)));
                    return;
                }
                if place == "zones" && !missing {
                    Page::show(ui, |ui| zones_asked = Some(zones(ui, watch, zoned)));
                    return;
                }
                Page::scroll(ui, |ui| {
                    if missing {
                        Empty::new("Not found")
                            .description("Nothing is at this address.")
                            .show(ui, |_| {});
                    } else if let Some(spec) = camera.filter(|_| reviewing) {
                        review_asked = Some(review(ui, watch, reviewing_now, spec.id));
                    } else if let Some(spec) = camera {
                        page_asks = camera_page(ui, watch, looking, spec.id);
                    } else if place == "sightings" {
                        sightings_asked = Some(sightings(ui, watch, looked));
                    } else {
                        asked = wall(ui, watch, focused.as_deref(), &mut shown);
                    }
                });
            }
            ShellPart::Foot => {
                let mut line = StatusLine::new(format!("Live {}", format_clock(watch.now())))
                    .tone(StatusTone::Live)
                    .live(true)
                    .item("sending", format!("{sending_count} of {}", CAMERAS.len()))
                    .item("recording", recording)
                    .item("open alerts", open);
                if let Some(id) = &focused {
                    line = line.item("on the wall", camera_of(id).map_or(id.as_str(), |spec| spec.name));
                }
                ui.add(line);
            }
        });
        self.shown = shown;
        self.panel_open = panel_open;
        self.looking.tab = tab;
        if let Some(spec) = camera
            && review_asked.is_some_and(|asked| asked.live)
        {
            self.go(&format!("cameras/{}", spec.id));
        }
        if let Some(spec) = camera.filter(|_| !reviewing) {
            if page_asks.iter().any(|ask| matches!(ask, Ask::Review)) {
                self.go(&format!("cameras/{}/review", spec.id));
            }
            page_asks.extend(panel_asks);
            apply(&mut self.watch, &mut self.looking, spec.id, page_asks);
        }
        if let Some(asked) = alerts_asked {
            for id in &asked.take {
                self.watch.acknowledge(id);
            }
            if let Some(id) = &asked.read {
                self.read(id);
            }
            if let Some((camera, at)) = asked.review {
                self.review_camera(&camera, at);
            }
        }
        if let Some(asked) = zones_asked {
            if let Some(id) = asked.remove {
                self.watch.remove_zone(&id);
            }
            if let Some((camera, zone)) = asked.edit {
                self.looking.chosen = Some(zone);
                self.go(&format!("cameras/{camera}"));
            }
        }
        if let Some(asked) = sightings_asked {
            if let Some((id, tags)) = asked.tags {
                self.watch.tag(&id, tags);
            }
            if let Some((camera, at)) = asked.review {
                self.review_camera(&camera, at);
            }
        }
        if let Some(focus) = asked.focus {
            self.focused = focus;
        }
        if let Some(id) = asked.wake {
            self.watch.wake(&id);
        }
        if let Some(open) = asked.open {
            self.go(&format!("cameras/{open}"));
        }
        if active != was {
            match active.strip_prefix("camera-") {
                Some(id) => self.go(&format!("cameras/{id}")),
                None => self.go(&active),
            }
        }
        if let Some(index) = crumb
            && let Some((_, Some(href))) = crumbs.get(index)
        {
            self.go(&href.clone());
        }
        if let Some(inbox) = inbox {
            if let Some(id) = inbox.opened {
                self.read(&id);
                let alert = self.watch.alerts.seen().iter().find(|alert| alert.id == id);
                if let Some((camera, at)) = alert.map(|alert| (alert.camera.clone(), alert.at)) {
                    self.review_camera(&camera, at - 3.0);
                }
            }
            if inbox.mark_all_read {
                let unread: Vec<String> = self
                    .watch
                    .alerts
                    .seen()
                    .iter()
                    .filter(|alert| !alert.read)
                    .map(|alert| alert.id.clone())
                    .collect();
                for id in unread {
                    self.read(&id);
                }
            }
        }
        match account {
            Some(AccountAction::Settings) => self.go("settings"),
            Some(AccountAction::Appearance) => self.go("settings/appearance"),
            None => {}
        }
        if searched {
            self.palette = Some((String::new(), 0));
        }
        self.search_palette(&ctx, &groups);
        self.settings_dialog(&ctx);
        self.reset_question(&ctx);
        // the tour waits while the settings are open over it
        if !self.settings_open {
            let steps = tour_steps();
            let was_touring = self.touring;
            Tour::new("tour", &steps).show(&ctx, &mut self.touring, &mut self.tour_step);
            if was_touring && !self.touring {
                self.watch.settings.toured = true;
            }
        }
        Toaster::new().show(&ctx);
    }

    /// Everything as the demo started: the watch seeded anew now, what was kept dropped and the
    /// tour shown again; the look stays, as the web keeps it apart from the demo's data.
    pub(crate) fn reset_demo(&mut self) {
        let (appearance, desktop, held) = (self.appearance.clone(), self.desktop, self.held);
        let now = if held {
            self.now()
        } else {
            tidevann_shared::js::now_ms()
        };
        *self = Self::at(now, appearance);
        self.watch.settings.toured = false;
        self.touring = true;
        self.held = held;
        self.desktop = desktop;
    }

    /// What is kept between visits.
    pub fn kept(&self) -> Kept {
        Kept {
            appearance: self.appearance.clone(),
            toured: self.watch.settings.toured,
            checked: self.watch.checked,
            focused: self.focused.clone(),
            shown: self.shown,
            sightings_shown: self.looked.shown,
            settings: Some(self.watch.settings.kept()),
        }
    }
}

impl eframe::App for CamerasApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| self.show(ui));
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, "cameras", &self.kept());
    }
}
