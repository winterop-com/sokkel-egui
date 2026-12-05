//! A notice of trouble on a line, as a traffic page lists them, after sokkel-ui's `ServiceNotice`.

use egui::{Color32, Id, Response, Sense, Stroke, TextWrapMode, Ui, WidgetText, pos2, vec2};

use super::{ChipHue, LineBadge, Unfoldable};
use crate::{Icon, TextRole, Tokens, icons, tokens};

/// What a notice tells of: something that happened, work under way, or work planned ahead.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ServiceNoticeKind {
    Incident,
    Work,
    #[default]
    Planned,
}

impl ServiceNoticeKind {
    /// The kind's state in the contract's paints (`service-notice.base.<key>.mark`): planned is
    /// `rest`.
    pub fn key(self) -> &'static str {
        match self {
            Self::Incident => "incident",
            Self::Work => "work",
            Self::Planned => "rest",
        }
    }
}

/// A line a notice may touch: its code, its color, and where it runs.
#[derive(Clone, Debug)]
pub struct ServiceNoticeLine {
    pub code: String,
    pub hue: Option<ChipHue>,
    /// Where it runs, said after the code.
    pub name: Option<String>,
}

impl ServiceNoticeLine {
    pub fn new(code: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            hue: None,
            name: None,
        }
    }

    pub fn hue(mut self, hue: ChipHue) -> Self {
        self.hue = Some(hue);
        self
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }
}

/// A link out of a notice, opening another site.
#[derive(Clone, Debug)]
pub struct ServiceNoticeLink {
    pub label: String,
    pub href: String,
}

impl ServiceNoticeLink {
    pub fn new(label: impl Into<String>, href: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            href: href.into(),
        }
    }
}

/// The words a service notice says, each with an English default.
#[derive(Clone, Debug)]
pub struct ServiceNoticeWords {
    pub from: String,
    pub to: String,
    pub updated: String,
    /// The head of the lines it may touch.
    pub lines: String,
    /// The head of the stations it may touch.
    pub stations: String,
    /// The head of the links out, such as to each operator.
    pub links: String,
    /// Said of a link that leaves for another site.
    pub leaves: String,
    /// Each kind's name, said before the title to a screen reader.
    pub incident: String,
    pub work: String,
    pub planned: String,
}

impl Default for ServiceNoticeWords {
    fn default() -> Self {
        Self {
            from: "From".into(),
            to: "To".into(),
            updated: "Updated".into(),
            lines: "Lines that may be affected".into(),
            stations: "Stations that may be affected".into(),
            links: "More about your journey".into(),
            leaves: "Opens another site".into(),
            incident: "Incident".into(),
            work: "Work under way".into(),
            planned: "Planned work".into(),
        }
    }
}

impl ServiceNoticeWords {
    /// A kind's name.
    pub fn kind(&self, kind: ServiceNoticeKind) -> &str {
        match kind {
            ServiceNoticeKind::Incident => &self.incident,
            ServiceNoticeKind::Work => &self.work,
            ServiceNoticeKind::Planned => &self.planned,
        }
    }
}

/// What a notice did in a frame.
pub struct ServiceNoticeResponse {
    /// Whether it is unfolded after this frame.
    pub open: bool,
    /// The address of the link out followed this frame.
    pub followed: Option<String>,
}

/// A notice of trouble on a line, as a traffic page lists them, after sokkel-ui's
/// `ServiceNotice`: an [`Unfoldable`] whose row is the kind's mark (a dot 10 across, critical for
/// an incident, warning for work under way, info for planned work) and the stretch, the kind's
/// name said before it to a screen reader; folded, its times under it (From, To and Updated, each
/// word in muted-foreground before its value in tabular figures, 12 apart, wrapping whole).
/// Unfolded it holds, 12 apart: the times first, what happens at most a reading measure (65
/// figures) wide, then the lines (each its badge and where it runs), the stations joined by
/// commas, and the links out, each under its head in the help text and muted-foreground. A link
/// is in primary-ink with the external mark, underlined under the pointer, and says to a screen
/// reader that it opens another site.
///
/// Enter and Space on its row unfold and fold it; Tab reaches the row, then each link while
/// unfolded.
pub struct ServiceNotice<'a> {
    id: Id,
    title: String,
    kind: ServiceNoticeKind,
    from: Option<String>,
    to: Option<String>,
    updated: Option<String>,
    body: Option<String>,
    lines: Vec<ServiceNoticeLine>,
    stations: Vec<String>,
    links: Vec<ServiceNoticeLink>,
    open: Option<&'a mut bool>,
    default_open: bool,
    words: ServiceNoticeWords,
}

impl<'a> ServiceNotice<'a> {
    /// A notice keyed by `id` about the stretch or station `title`.
    pub fn new(id: impl egui::AsIdSalt, title: impl Into<String>, kind: ServiceNoticeKind) -> Self {
        Self {
            id: Id::unique(id),
            title: title.into(),
            kind,
            from: None,
            to: None,
            updated: None,
            body: None,
            lines: Vec::new(),
            stations: Vec::new(),
            links: Vec::new(),
            open: None,
            default_open: false,
            words: ServiceNoticeWords::default(),
        }
    }

    /// When it starts, as the app writes it.
    pub fn from(mut self, from: impl Into<String>) -> Self {
        self.from = Some(from.into());
        self
    }

    /// When it ends, as the app writes it; an incident may have none yet.
    pub fn to(mut self, to: impl Into<String>) -> Self {
        self.to = Some(to.into());
        self
    }

    /// When it was last changed, as the app writes it.
    pub fn updated(mut self, updated: impl Into<String>) -> Self {
        self.updated = Some(updated.into());
        self
    }

    /// What happens, in a sentence or two.
    pub fn body(mut self, body: impl Into<String>) -> Self {
        self.body = Some(body.into());
        self
    }

    pub fn lines(mut self, lines: impl Into<Vec<ServiceNoticeLine>>) -> Self {
        self.lines = lines.into();
        self
    }

    pub fn stations(mut self, stations: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.stations = stations.into_iter().map(Into::into).collect();
        self
    }

    /// Links out for more, such as to each operator; each opens another site.
    pub fn links(mut self, links: impl Into<Vec<ServiceNoticeLink>>) -> Self {
        self.links = links.into();
        self
    }

    /// Unfolded as the app holds it: a press on the row turns `open`, as the web's `open` with
    /// `onOpenChange`; without it the notice holds its own.
    pub fn open(mut self, open: &'a mut bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Unfolded the first time it is drawn.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    pub fn words(mut self, words: ServiceNoticeWords) -> Self {
        self.words = words;
        self
    }

    pub fn show(self, ui: &mut Ui) -> ServiceNoticeResponse {
        let t = tokens(ui.ctx());
        let paint = |state: &str, piece: &str| t.paint(&format!("service-notice.base.{state}.{piece}"));
        let mark = paint(self.kind.key(), "mark")
            .and_then(|p| p.mark)
            .unwrap_or_else(|| t.color("info"));
        let muted = t.color("muted-foreground");
        let times_ink = paint("rest", "times").and_then(|p| p.ink).unwrap_or(muted);
        let head_ink = paint("rest", "head").and_then(|p| p.ink).unwrap_or(muted);
        let link_ink = paint("rest", "link")
            .and_then(|p| p.ink)
            .unwrap_or_else(|| t.color("primary-ink"));
        let times: Vec<(String, String)> = [
            (&self.words.from, &self.from),
            (&self.words.to, &self.to),
            (&self.words.updated, &self.updated),
        ]
        .into_iter()
        .filter_map(|(word, value)| value.as_ref().map(|value| (word.clone(), value.clone())))
        .collect();

        let mut own = ui.data(|d| d.get_temp::<bool>(self.id)).unwrap_or(self.default_open);
        let open = match self.open {
            Some(held) => held,
            None => &mut own,
        };
        let mut followed = None;
        {
            let folded_times = times.clone();
            let open_times = times;
            let fold = Unfoldable::new(self.id.with("row"), &self.title)
                .label(format!("{}: {}", self.words.kind(self.kind), self.title))
                .dot(mark)
                .open(&mut *open)
                .summary_ui(move |ui| {
                    // folded, the times wholly in the summary's muted ink
                    times_flow(ui, &folded_times, times_ink, times_ink);
                });
            let body = self.body;
            let lines = self.lines;
            let stations = self.stations;
            let links = self.links;
            let words = &self.words;
            let followed = &mut followed;
            fold.show(ui, |ui| {
                let t = tokens(ui.ctx());
                ui.spacing_mut().item_spacing.y = 12.0;
                let foreground = ui.visuals().text_color();
                if !open_times.is_empty() {
                    times_flow(ui, &open_times, times_ink, foreground);
                }
                if let Some(body) = &body {
                    let measure = 65.0 * ui.fonts_mut(|f| f.glyph_width(&TextRole::Body.font(&t), '0'));
                    let width = ui.available_width().min(measure);
                    let galley = WidgetText::from(TextRole::Body.rich(&t, body)).into_galley(
                        ui,
                        Some(TextWrapMode::Wrap),
                        width,
                        TextRole::Body.font(&t),
                    );
                    let (rect, said) = ui.allocate_exact_size(galley.size(), Sense::hover());
                    said.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, body));
                    ui.painter().galley(rect.min, galley, foreground);
                }
                if !lines.is_empty() {
                    section(ui, &t, &words.lines, head_ink, |ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        for line in &lines {
                            // one row as tall as its text, the badge and where it runs 8 apart
                            let row = vec2(ui.available_width(), TextRole::Body.line_height(&t));
                            ui.allocate_ui_with_layout(row, egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                ui.spacing_mut().item_spacing.x = 8.0;
                                let mut badge = LineBadge::new(&line.code);
                                if let Some(hue) = line.hue {
                                    badge = badge.hue(hue);
                                }
                                if let Some(name) = &line.name {
                                    badge = badge.name(name);
                                }
                                ui.add(badge);
                                if let Some(name) = &line.name {
                                    ui.add(
                                        egui::Label::new(TextRole::Body.rich(&t, name).color(foreground)).truncate(),
                                    );
                                }
                            });
                        }
                    });
                }
                if !stations.is_empty() {
                    section(ui, &t, &words.stations, head_ink, |ui| {
                        ui.add(egui::Label::new(TextRole::Body.rich(&t, stations.join(", ")).color(foreground)).wrap());
                    });
                }
                if !links.is_empty() {
                    section(ui, &t, &words.links, head_ink, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = vec2(16.0, 4.0);
                            ui.spacing_mut().interact_size.y = TextRole::Body.line_height(&t);
                            for link in &links {
                                if link_out(ui, &t, link, &words.leaves, link_ink).clicked() {
                                    ui.ctx().open_url(egui::OpenUrl::new_tab(&link.href));
                                    *followed = Some(link.href.clone());
                                }
                            }
                        });
                    });
                }
            });
        }
        let open = *open;
        ui.data_mut(|d| d.insert_temp(self.id, own));
        ServiceNoticeResponse { open, followed }
    }
}

/// The times, each its word in `word_ink` before its value in tabular figures in `value_ink`, 12
/// apart, wrapping whole onto lines 2 apart.
fn times_flow(ui: &mut Ui, times: &[(String, String)], word_ink: Color32, value_ink: Color32) {
    let t = tokens(ui.ctx());
    let help = t.text("help");
    let format = |color: Color32| {
        let mut format = egui::TextFormat {
            font_id: TextRole::Help.font(&t),
            color,
            line_height: Some(help.line_height),
            ..Default::default()
        };
        format.coords.push("wght", help.weight);
        format
    };
    let galleys: Vec<_> = times
        .iter()
        .map(|(word, value)| {
            let mut job = egui::text::LayoutJob::default();
            job.append(word, 0.0, format(word_ink));
            let figures = crate::tabular_job(ui.ctx(), &format!(" {value}"), format(value_ink));
            for section in figures.sections {
                job.append(
                    &figures.text[section.byte_range.start.0..section.byte_range.end.0],
                    section.leading_space,
                    section.format,
                );
            }
            (format!("{word} {value}"), ui.fonts_mut(|f| f.layout_job(job)))
        })
        .collect();
    let width = ui.available_width();
    // lay them out first, to know how tall the flow is
    let mut places = Vec::with_capacity(galleys.len());
    let (mut x, mut y, mut line) = (0.0_f32, 0.0_f32, 0.0_f32);
    for (_, galley) in &galleys {
        let size = galley.size();
        if x > 0.0 && x + size.x > width {
            x = 0.0;
            y += line + 2.0;
            line = 0.0;
        }
        places.push(vec2(x, y));
        x += size.x + 12.0;
        line = line.max(size.y);
    }
    let (rect, _) = ui.allocate_exact_size(vec2(width, y + line), Sense::hover());
    for ((said, galley), place) in galleys.into_iter().zip(places) {
        let at = rect.min + place;
        let hit = ui.interact(
            egui::Rect::from_min_size(at, galley.size()),
            ui.unique_id().with(("service-notice-time", &said)),
            Sense::hover(),
        );
        hit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &said));
        ui.painter().galley(at, galley, Color32::PLACEHOLDER);
    }
}

/// A section's head in the help text and `ink`, then what it holds 6 under it.
fn section(ui: &mut Ui, t: &Tokens, head: &str, ink: Color32, content: impl FnOnce(&mut Ui)) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 6.0;
        ui.label(TextRole::Help.rich(t, head).color(ink));
        content(ui);
    });
}

/// A link out: its label in `ink` and the external mark 12 across, 4 apart, underlined under the
/// pointer, named with `leaves` for a screen reader.
fn link_out(ui: &mut Ui, t: &Tokens, link: &ServiceNoticeLink, leaves: &str, ink: Color32) -> Response {
    let galley = WidgetText::from(TextRole::Body.rich(t, &link.label)).into_galley(
        ui,
        Some(TextWrapMode::Extend),
        f32::INFINITY,
        TextRole::Body.font(t),
    );
    let size = vec2(galley.size().x + 4.0 + 12.0, galley.size().y);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let said = format!("{} ({leaves})", link.label);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, &said));
    let baseline = galley
        .rows
        .first()
        .and_then(|row| Some(rect.top() + row.pos.y + row.glyphs.first()?.pos.y))
        .unwrap_or(rect.bottom());
    let text_width = galley.size().x;
    ui.painter().galley(rect.min, galley, ink);
    icons::paint(
        ui.painter(),
        pos2(rect.left() + text_width + 4.0 + 6.0, rect.center().y),
        Icon::ExternalLink,
        12.0,
        ink,
    );
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        // underline-offset-2: 2 under the baseline
        ui.painter().hline(
            rect.left()..=rect.left() + text_width,
            baseline + 2.0,
            Stroke::new(1.0, ink),
        );
    }
    super::focus_ring(ui.painter(), t, rect.expand(2.0), t.radius("mini"), &response);
    response.on_hover_text(format!("{} ({leaves})", link.href))
}
