//! How fresh a reading is, after sokkel-ui's `Freshness`.

use egui::{Color32, Response, Sense, Stroke, StrokeKind, Ui, Widget, pos2, vec2};

use crate::{Day, TextRole, Zone, tokens};

const SECOND: f64 = 1000.0;
const MINUTE: f64 = 60.0 * SECOND;
const HOUR: f64 = 60.0 * MINUTE;
const DAY: f64 = 24.0 * HOUR;

/// How fresh a reading is: just in, a while ago, getting old, or too old to trust.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FreshnessState {
    Live,
    Recent,
    Stale,
    Lost,
}

impl FreshnessState {
    /// The state's name in the contract's paints (`freshness.base.<key>.words`).
    pub fn key(self) -> &'static str {
        match self {
            Self::Live => "live",
            Self::Recent => "rest",
            Self::Stale => "stale",
            Self::Lost => "lost",
        }
    }
}

/// Where a reading moves from one state to the next, in milliseconds of age.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FreshnessThresholds {
    /// Younger than this it is live: 5 seconds by default.
    pub live: f64,
    /// From this age it is stale, drawn quieter: a minute by default.
    pub stale: f64,
    /// From this age it is lost, drawn in the warning tone: five minutes by default.
    pub lost: f64,
}

impl Default for FreshnessThresholds {
    fn default() -> Self {
        Self {
            live: 5.0 * SECOND,
            stale: MINUTE,
            lost: 5.0 * MINUTE,
        }
    }
}

/// The words a freshness mark says, each with an English default; `{count}` and `{time}` are
/// filled in.
#[derive(Clone, Debug)]
pub struct FreshnessWords {
    /// Said while a reading is live.
    pub live: String,
    /// Said where there has been no reading at all.
    pub never: String,
    pub seconds: String,
    pub minutes: String,
    pub hours: String,
    pub days: String,
    /// The mark's tooltip: when the last reading came, the time spelled out.
    pub updated: String,
}

impl Default for FreshnessWords {
    fn default() -> Self {
        Self {
            live: "Live".into(),
            never: "No data".into(),
            seconds: "{count} s ago".into(),
            minutes: "{count} min ago".into(),
            hours: "{count} h ago".into(),
            days: "{count} d ago".into(),
            updated: "Updated {time}".into(),
        }
    }
}

/// A reading's state at an age in milliseconds, by the thresholds; no reading at all is lost.
pub fn freshness_of(age: Option<f64>, thresholds: FreshnessThresholds) -> FreshnessState {
    match age {
        Some(age) if age.is_finite() => {
            if age < thresholds.live {
                FreshnessState::Live
            } else if age < thresholds.stale {
                FreshnessState::Recent
            } else if age < thresholds.lost {
                FreshnessState::Stale
            } else {
                FreshnessState::Lost
            }
        }
        _ => FreshnessState::Lost,
    }
}

/// An age in words: live under the live threshold, then the largest whole unit it holds, "3 s
/// ago", "2 min ago"; no reading says `never`.
pub fn freshness_text(age: Option<f64>, words: &FreshnessWords, live: f64) -> String {
    let Some(age) = age.filter(|age| age.is_finite()) else {
        return words.never.clone();
    };
    let past = age.max(0.0);
    let (phrase, unit) = if past < live {
        return words.live.clone();
    } else if past < MINUTE {
        (&words.seconds, SECOND)
    } else if past < HOUR {
        (&words.minutes, MINUTE)
    } else if past < DAY {
        (&words.hours, HOUR)
    } else {
        (&words.days, DAY)
    };
    phrase.replace("{count}", &super::table::thousands((past / unit).floor() as usize))
}

/// How often a mark at this age reads the clock again, in milliseconds: each second under a
/// minute, every five under an hour, then each minute.
pub fn freshness_tick(age: f64) -> f64 {
    if age < MINUTE {
        SECOND
    } else if age < HOUR {
        5.0 * SECOND
    } else {
        MINUTE
    }
}

/// A moment in milliseconds since the epoch as `Intl.DateTimeFormat`'s medium time in English on
/// the UTC clock, `2:29:59 PM`, and its medium date before it with `date`: `Nov 20, 2026, 2:29:59 PM`.
pub fn freshness_time(at: i64, date: bool) -> String {
    freshness_time_in(at, date, "en-US", &Zone::utc())
}

/// A moment in milliseconds since the epoch as `Intl.DateTimeFormat`'s medium time in `locale` on
/// `zone`'s wall clock, and its medium date before it with `date`, as CLDR writes them for the
/// locales the library knows: en-US (`Nov 20, 2026, 2:29:59 PM`, also any other tag), en-GB
/// (`20 Nov 2026, 14:29:59`), nb-NO (also `nb`, `no` and `nn`: `20. nov. 2026, 14:29:59`), sv-SE
/// (`20 nov. 2026 14:29:59`), da-DK (`20. nov. 2026, 14.29.59`), de-DE (`20.11.2026, 14:29:59`),
/// fr-FR (`20 nov. 2026, 14:29:59`) and ja-JP (`2026/11/20 14:29:59`). egui has no `Intl`, so
/// these are carried here, as the money's locales are.
pub fn freshness_time_in(at: i64, date: bool, locale: &str, zone: &Zone) -> String {
    let at = at + zone.offset_at(at);
    let seconds = at.div_euclid(1000);
    let day = Day(seconds.div_euclid(86_400) as i32);
    let of_day = seconds.rem_euclid(86_400);
    let (hour, minute, second) = (of_day / 3600, of_day / 60 % 60, of_day % 60);
    let (year, month, dom) = day.ymd();
    let lower = locale.to_ascii_lowercase().replace('_', "-");
    let language = lower.split('-').next().unwrap_or("");
    let month_of = |names: [&'static str; 12]| -> &'static str { names[(month as usize).saturating_sub(1).min(11)] };
    let (time, written) = match language {
        "en" if lower.ends_with("-gb") => (
            format!("{hour:02}:{minute:02}:{second:02}"),
            format!(
                "{dom} {} {year}",
                month_of([
                    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sept", "Oct", "Nov", "Dec"
                ])
            ),
        ),
        "nb" | "no" | "nn" => (
            format!("{hour:02}:{minute:02}:{second:02}"),
            format!(
                "{dom}. {} {year}",
                month_of([
                    "jan.", "feb.", "mars", "apr.", "mai", "juni", "juli", "aug.", "sep.", "okt.", "nov.", "des."
                ])
            ),
        ),
        "sv" => (
            format!("{hour:02}:{minute:02}:{second:02}"),
            format!(
                "{dom} {} {year}",
                month_of([
                    "jan.", "feb.", "mars", "apr.", "maj", "juni", "juli", "aug.", "sep.", "okt.", "nov.", "dec."
                ])
            ),
        ),
        "da" => (
            format!("{hour:02}.{minute:02}.{second:02}"),
            format!(
                "{dom}. {} {year}",
                month_of([
                    "jan.", "feb.", "mar.", "apr.", "maj", "jun.", "jul.", "aug.", "sep.", "okt.", "nov.", "dec."
                ])
            ),
        ),
        "de" => (
            format!("{hour:02}:{minute:02}:{second:02}"),
            format!("{dom:02}.{month:02}.{year}"),
        ),
        "fr" => (
            format!("{hour:02}:{minute:02}:{second:02}"),
            format!(
                "{dom} {} {year}",
                month_of([
                    "janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.", "déc."
                ])
            ),
        ),
        "ja" => (
            format!("{hour}:{minute:02}:{second:02}"),
            format!("{year}/{month:02}/{dom:02}"),
        ),
        _ => {
            let (twelve, half) = match hour {
                0 => (12, "AM"),
                1..=11 => (hour, "AM"),
                12 => (12, "PM"),
                _ => (hour - 12, "PM"),
            };
            return if date {
                format!("{}, {twelve}:{minute:02}:{second:02} {half}", day.medium())
            } else {
                format!("{twelve}:{minute:02}:{second:02} {half}")
            };
        }
    };
    if !date {
        return time;
    }
    // Swedish and Japanese join the date and the time with a space, the others with a comma
    match language {
        "sv" | "ja" => format!("{written} {time}"),
        _ => format!("{written}, {time}"),
    }
}

/// Now, in milliseconds since the epoch.
fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64)
}

/// The live pulse, as the web's `animate-live`: 1 to 0.35 and back over 1.6 seconds, eased in and
/// out each way. Every live mark breathes on the one clock, so marks drawn together breathe
/// together; held at 1 while motion is off.
pub(crate) fn live_pulse(ui: &Ui) -> f32 {
    if super::sign_in_art::still(ui) {
        return 1.0;
    }
    ui.ctx().request_repaint();
    let phase = (ui.input(|i| i.time) / 1.6).fract() as f32;
    let ease = |t: f32| super::sign_in_art::css_ease(0.42, 0.0, 0.58, 1.0, t);
    let dim = if phase < 0.5 {
        ease(phase * 2.0)
    } else {
        1.0 - ease((phase - 0.5) * 2.0)
    };
    1.0 - 0.65 * dim
}

/// How fresh a reading is, as a console says it of a track or a sensor, after sokkel-ui's
/// `Freshness`: "Live" while it is just in, then "3 s ago", "2 min ago", drawn quieter once it is
/// stale and in the warning tone once it is lost, with the time of the reading in its tooltip
/// (in the locale and zone, its date too once a day old). One line in `text.help` with tabular
/// figures, never wrapping; a dot 6 across before the words, 6 apart, while live (pulsing), stale
/// (hollow) or lost.
///
/// Without `now` it reads the system clock and asks egui to draw again as often as its age needs:
/// each second under a minute, every five seconds under an hour, then each minute. egui draws
/// every mark in one pass, so a list of them shares one repaint, as the web's shared clock does.
#[must_use = "add it with `ui.add(...)`"]
pub struct Freshness {
    at: Option<i64>,
    now: Option<i64>,
    thresholds: FreshnessThresholds,
    dot: bool,
    words: FreshnessWords,
    locale: Option<String>,
    zone: Zone,
}

impl Freshness {
    /// A mark for a reading that came at `at`, in milliseconds since the epoch; `None` for no
    /// reading yet.
    pub fn new(at: Option<i64>) -> Self {
        Self {
            at,
            now: None,
            thresholds: FreshnessThresholds::default(),
            dot: true,
            words: FreshnessWords::default(),
            locale: None,
            zone: Zone::utc(),
        }
    }

    /// The locale the tooltip's time is written in, as the web's `locale`; without it the app's
    /// ([`crate::install_locale`]), else en-US. See [`freshness_time_in`] for the locales known.
    pub fn locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = Some(locale.into());
        self
    }

    /// The zone the tooltip's time is read in, as the web's `timeZone`; UTC without it, since egui
    /// cannot read the system's zone.
    pub fn zone(mut self, zone: Zone) -> Self {
        self.zone = zone;
        self
    }

    /// The moment to count from, in milliseconds since the epoch; without it, the system clock.
    pub fn now(mut self, now: i64) -> Self {
        self.now = Some(now);
        self
    }

    /// Where it turns from live to recent, stale and lost.
    pub fn thresholds(mut self, thresholds: FreshnessThresholds) -> Self {
        self.thresholds = thresholds;
        self
    }

    /// The dot before the words; on by default.
    pub fn dot(mut self, dot: bool) -> Self {
        self.dot = dot;
        self
    }

    pub fn words(mut self, words: FreshnessWords) -> Self {
        self.words = words;
        self
    }

    /// The state it is drawn in at the moment it counts from.
    pub fn state(&self) -> FreshnessState {
        freshness_of(self.age(self.now.unwrap_or_else(now_ms)), self.thresholds)
    }

    fn age(&self, now: i64) -> Option<f64> {
        self.at.map(|at| (now - at) as f64)
    }
}

impl Widget for Freshness {
    fn ui(self, ui: &mut Ui) -> Response {
        let t = tokens(ui.ctx());
        let now = self.now.unwrap_or_else(now_ms);
        let age = self.age(now);
        if self.now.is_none()
            && let Some(age) = age
        {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(freshness_tick(age.max(0.0)) as u64));
        }
        let state = freshness_of(age, self.thresholds);
        let text = freshness_text(age, &self.words, self.thresholds.live);
        let paint = |piece: &str| t.paint(&format!("freshness.base.{}.{piece}", state.key()));
        let ink = paint("words")
            .and_then(|p| p.ink)
            .unwrap_or_else(|| t.color("muted-foreground"));
        let help = t.text("help");
        let mut format = egui::TextFormat {
            font_id: TextRole::Help.font(&t),
            color: ink,
            line_height: Some(help.line_height),
            ..Default::default()
        };
        format.coords.push("wght", help.weight);
        let job = crate::tabular_job(ui.ctx(), &text, format);
        let galley = ui.fonts_mut(|f| f.layout_job(job));
        let dot = paint("dot").filter(|p| self.dot && (p.ground.is_some() || p.edge.is_some()));
        let size = 6.0;
        let lead = if dot.is_some() { size + 6.0 } else { 0.0 };
        let (rect, response) = ui.allocate_exact_size(
            vec2(lead + galley.size().x, galley.size().y.max(help.line_height)),
            Sense::hover(),
        );
        if ui.is_rect_visible(rect) {
            if let Some(dot) = dot {
                let center = pos2(rect.left() + size / 2.0, rect.center().y);
                if let Some(ground) = dot.ground {
                    let alpha = if state == FreshnessState::Live {
                        live_pulse(ui)
                    } else {
                        1.0
                    };
                    ui.painter()
                        .circle_filled(center, size / 2.0, ground.gamma_multiply(alpha));
                } else if let Some(edge) = dot.edge {
                    // a hollow dot: a 1 border inside the 6 box, as the web's `border`
                    ui.painter().rect_stroke(
                        egui::Rect::from_center_size(center, vec2(size, size)),
                        size / 2.0,
                        Stroke::new(1.0, edge),
                        StrokeKind::Inside,
                    );
                }
            }
            ui.painter().galley(
                pos2(rect.left() + lead, rect.center().y - galley.size().y / 2.0),
                galley,
                Color32::PLACEHOLDER,
            );
        }
        let tip = self.at.map(|at| {
            let date = age.is_some_and(|age| age >= DAY);
            let locale = self.locale.clone().unwrap_or_else(|| crate::locale(ui.ctx()));
            self.words
                .updated
                .replace("{time}", &freshness_time_in(at, date, &locale, &self.zone))
        });
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_role(egui::accesskit::Role::Time);
            node.set_label(text.clone());
            if let Some(tip) = &tip {
                node.set_description(tip.clone());
            }
        });
        match tip {
            Some(tip) => response.on_hover_text(tip),
            None => response,
        }
    }
}
