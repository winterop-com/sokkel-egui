//! What the app has told the viewer, behind a bell, after sokkel-ui's `NotificationInbox`.

use egui::{
    Align2, Color32, CornerRadius, Id, Key, Margin, Order, Rect, Response, Sense, Stroke, StrokeKind, TextWrapMode, Ui,
    WidgetText, pos2, vec2,
};

use crate::{Button, ButtonSize, ButtonVariant, Icon, IconButton, TextRole, Weight, icons, tokens};

/// How a notice stands out: a neutral one, or one in a status tone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NoticeTone {
    #[default]
    Neutral,
    Good,
    Warning,
    Critical,
}

/// One notice in the inbox.
#[derive(Clone, Debug, Default)]
pub struct Notice {
    pub id: String,
    pub title: String,
    /// A line under the title.
    pub body: Option<String>,
    /// When it came, as the app writes it ("4 min ago").
    pub when: String,
    pub tone: NoticeTone,
    /// Not read yet: marked with a dot, and counted on the bell.
    pub unread: bool,
}

impl Notice {
    pub fn new(id: impl Into<String>, title: impl Into<String>, when: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            when: when.into(),
            ..Self::default()
        }
    }

    pub fn body(mut self, body: impl Into<String>) -> Self {
        self.body = Some(body.into());
        self
    }

    pub fn tone(mut self, tone: NoticeTone) -> Self {
        self.tone = tone;
        self
    }

    pub fn unread(mut self, unread: bool) -> Self {
        self.unread = unread;
        self
    }
}

/// The words an inbox says, each with an English default; `{count}` is filled in.
#[derive(Clone, Debug)]
pub struct NotificationInboxWords {
    /// The bell's name with nothing unread (`notificationInbox.bell`, =0).
    pub bell: String,
    /// The bell's name with some unread (`notificationInbox.bell`, other).
    pub bell_unread: String,
    /// The inbox's title (`notificationInbox.title`).
    pub title: String,
    /// `notificationInbox.markAllRead`.
    pub mark_all_read: String,
    /// Said when there is nothing in the inbox (`notificationInbox.empty`).
    pub empty: String,
    /// Said to a screen reader of a notice not read yet (`notificationInbox.unread`).
    pub unread: String,
}

impl Default for NotificationInboxWords {
    fn default() -> Self {
        Self {
            bell: "Notifications".into(),
            bell_unread: "Notifications, {count} unread".into(),
            title: "Notifications".into(),
            mark_all_read: "Mark all as read".into(),
            empty: "You are all caught up".into(),
            unread: "Unread".into(),
        }
    }
}

/// What the inbox did this frame.
#[derive(Debug)]
pub struct InboxResponse {
    /// The bell's response.
    pub response: Response,
    /// A notice pressed, by its id: the app opens what it is about and marks it read.
    pub opened: Option<String>,
    /// Mark all as read was pressed.
    pub mark_all_read: bool,
}

/// A notification inbox, as sokkel-ui's `NotificationInbox`: a ghost bell (the control's size) that
/// carries a small round critical count of the unread over its top end, and opens a panel 320 wide
/// aligned to its end. The panel's head says the title and, while any is unread and
/// [`mark_all_read`](NotificationInbox::mark_all_read) is on, Mark all as read; under it the
/// notices (no taller than 384, scrolling), each with its tone's dot, its title (450 while
/// unread), a line and when it came, the unread on `primary` at 5 percent with a dot at the end. With
/// [`openable`](NotificationInbox::openable) each notice is a button whose press comes back in
/// [`InboxResponse::opened`], leaving the inbox open. An empty inbox says so. Escape and a press
/// away close it.
pub struct NotificationInbox<'a> {
    id: Id,
    notices: &'a [Notice],
    openable: bool,
    mark_all: bool,
    default_open: bool,
    words: NotificationInboxWords,
}

impl<'a> NotificationInbox<'a> {
    pub fn new(id: impl egui::AsIdSalt, notices: &'a [Notice]) -> Self {
        Self {
            id: Id::unique(id),
            notices,
            openable: false,
            mark_all: false,
            default_open: false,
            words: NotificationInboxWords::default(),
        }
    }

    /// Makes each notice a button the app opens and marks read, as the web's `onOpen`.
    pub fn openable(mut self, openable: bool) -> Self {
        self.openable = openable;
        self
    }

    /// Shows Mark all as read while any is unread, as the web's `onMarkAllRead`.
    pub fn mark_all_read(mut self, shown: bool) -> Self {
        self.mark_all = shown;
        self
    }

    /// Whether the inbox is open when first drawn, as the web's `defaultOpen`.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    pub fn words(mut self, words: NotificationInboxWords) -> Self {
        self.words = words;
        self
    }

    pub fn show(self, ui: &mut Ui) -> InboxResponse {
        let t = tokens(ui.ctx());
        let open_id = self.id.with("open");
        let mut open: bool = ui.data(|d| d.get_temp(open_id)).unwrap_or(self.default_open);
        let unread = self.notices.iter().filter(|notice| notice.unread).count();
        let name = if unread == 0 {
            self.words.bell.clone()
        } else {
            self.words.bell_unread.replace("{count}", &unread.to_string())
        };
        let bell = ui.add(IconButton::new(Icon::Bell, name).md().pressed(open));
        if unread > 0 {
            paint_count(ui, &t, bell.rect, unread);
        }
        if bell.clicked() {
            open = !open;
        }
        let mut opened = None;
        let mut mark_all_read = false;
        if open {
            let panel = egui::Area::new(self.id.with("panel"))
                .order(Order::Foreground)
                .pivot(Align2::RIGHT_TOP)
                .fixed_pos(pos2(bell.rect.right(), bell.rect.bottom() + 4.0))
                .show(ui.ctx(), |ui| {
                    super::popup_frame(&t).show(ui, |ui| {
                        ui.set_width(320.0 - 2.0);
                        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                        mark_all_read = self.head(ui, &t, unread);
                        if self.notices.is_empty() {
                            self.empty(ui, &t);
                        } else {
                            opened = self.list(ui, &t);
                        }
                    });
                });
            let away = ui.input(|i| {
                i.pointer.any_pressed()
                    && i.pointer
                        .interact_pos()
                        .is_some_and(|at| !bell.rect.contains(at) && !panel.response.rect.contains(at))
            });
            if away || ui.input(|i| i.key_pressed(Key::Escape)) {
                open = false;
            }
        }
        ui.data_mut(|d| d.insert_temp(open_id, open));
        InboxResponse {
            response: bell,
            opened,
            mark_all_read,
        }
    }

    /// The head: the title, and Mark all as read at its end; true when that was pressed.
    fn head(&self, ui: &mut Ui, t: &crate::Tokens, unread: usize) -> bool {
        let mut pressed = false;
        egui::Frame::NONE.inner_margin(Margin::symmetric(12, 8)).show(ui, |ui| {
            ui.set_width(320.0 - 2.0 - 24.0);
            ui.horizontal(|ui| {
                ui.set_min_height(t.density("control-xs"));
                ui.label(
                    TextRole::Action
                        .rich(t, &self.words.title)
                        .color(t.color("popover-foreground")),
                );
                if self.mark_all && unread > 0 {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        pressed = ui
                            .add(
                                Button::new(&self.words.mark_all_read)
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Xs),
                            )
                            .clicked();
                    });
                }
            });
        });
        let edge = ui.min_rect();
        ui.painter()
            .hline(edge.x_range(), edge.bottom() - 0.5, Stroke::new(1.0, t.color("border")));
        pressed
    }

    /// The bell struck through over the empty words.
    fn empty(&self, ui: &mut Ui, t: &crate::Tokens) {
        egui::Frame::NONE
            .inner_margin(Margin::symmetric(12, 32))
            .show(ui, |ui| {
                ui.set_width(320.0 - 2.0 - 24.0);
                ui.vertical_centered(|ui| {
                    let (rect, _) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::hover());
                    icons::paint(
                        ui.painter(),
                        rect.center(),
                        Icon::BellOff,
                        20.0,
                        t.color("muted-foreground"),
                    );
                    ui.add_space(8.0);
                    ui.label(
                        TextRole::Body
                            .rich(t, &self.words.empty)
                            .color(t.color("muted-foreground")),
                    );
                });
            });
    }

    /// The notices, scrolling past 384; the one pressed.
    fn list(&self, ui: &mut Ui, t: &crate::Tokens) -> Option<String> {
        let mut opened = None;
        egui::ScrollArea::vertical()
            .id_salt(self.id.with("list"))
            .max_height(384.0)
            .show(ui, |ui| {
                egui::Frame::NONE.inner_margin(Margin::same(4)).show(ui, |ui| {
                    let width = 320.0 - 2.0 - 8.0;
                    ui.set_width(width);
                    for notice in self.notices {
                        if self.notice(ui, t, notice, width) {
                            opened = Some(notice.id.clone());
                        }
                    }
                });
            });
        opened
    }

    /// One notice, padded 10 across and 8 down; true when pressed.
    fn notice(&self, ui: &mut Ui, t: &crate::Tokens, notice: &Notice, width: f32) -> bool {
        // the words' column: after the 8 dot and 10 of gap, before the unread dot and its gap
        let column = width - 20.0 - 8.0 - 10.0 - if notice.unread { 18.0 } else { 0.0 };
        let sm = TextRole::Body;
        let mut title = sm.rich(t, &notice.title);
        title = if notice.unread {
            title
                .variation("wght", t.weight(Weight::Medium))
                .color(t.color("foreground"))
        } else {
            title.color(t.color_at("foreground", 0.9))
        };
        let title = WidgetText::from(title).into_galley(ui, Some(TextWrapMode::Wrap), column, sm.font(t));
        let body = notice.body.as_ref().map(|body| {
            WidgetText::from(TextRole::Help.rich(t, body).color(t.color("muted-foreground"))).into_galley(
                ui,
                Some(TextWrapMode::Wrap),
                column,
                TextRole::Help.font(t),
            )
        });
        let xs2 = t.text("2xs");
        let when = WidgetText::from(
            egui::RichText::new(&notice.when)
                .size(xs2.size)
                .line_height(Some(xs2.line_height))
                .color(t.color("muted-foreground")),
        )
        .into_galley(
            ui,
            Some(TextWrapMode::Wrap),
            column,
            egui::FontId::proportional(xs2.size),
        );
        let words = title.size().y + body.as_ref().map_or(0.0, |b| 2.0 + b.size().y) + 2.0 + when.size().y;
        let sense = if self.openable { Sense::click() } else { Sense::hover() };
        let (row, hit) = ui.allocate_exact_size(vec2(width, words + 16.0), sense);
        let label = if notice.unread {
            format!("{}: {}", self.words.unread, notice.title)
        } else {
            notice.title.clone()
        };
        hit.widget_info(|| {
            let role = if self.openable {
                egui::Role::Button
            } else {
                egui::Role::ListItem
            };
            egui::WidgetInfo::labeled(role, true, &label)
        });
        let radius = t.radius("control");
        let painter = ui.painter();
        if self.openable && hit.hovered() {
            painter.rect_filled(row, radius, t.color("hover"));
        } else if notice.unread {
            painter.rect_filled(row, radius, t.color_at("primary", 0.05));
        }
        if hit.has_focus() {
            painter.rect_stroke(
                row,
                radius,
                Stroke::new(t.length("focus-ring-width"), t.color_at("ring", 0.5)),
                StrokeKind::Outside,
            );
        }
        // the tone's dot, 6 down, level with the title's first line
        let mark: Color32 = match notice.tone {
            NoticeTone::Neutral => t.color_at("muted-foreground", 0.5),
            NoticeTone::Good => t.color("good"),
            NoticeTone::Warning => t.color("warning"),
            NoticeTone::Critical => t.color("critical"),
        };
        let top = row.top() + 8.0;
        painter.circle_filled(pos2(row.left() + 10.0 + 4.0, top + 6.0 + 4.0), 4.0, mark);
        let x = row.left() + 10.0 + 8.0 + 10.0;
        let mut y = top;
        let title_height = title.size().y;
        painter.galley(pos2(x, y), title, t.color("foreground"));
        y += title_height + 2.0;
        if let Some(body) = body {
            let height = body.size().y;
            painter.galley(pos2(x, y), body, t.color("muted-foreground"));
            y += height + 2.0;
        }
        painter.galley(pos2(x, y), when, t.color("muted-foreground"));
        if notice.unread {
            painter.circle_filled(pos2(row.right() - 10.0 - 4.0, top + 6.0 + 4.0), 4.0, t.color("primary"));
        }
        hit.clicked()
    }
}

/// The count of the unread over the bell's top end: small (16 tall), round, critical, growing into
/// a capsule past one digit, `99+` past 99.
fn paint_count(ui: &Ui, t: &crate::Tokens, bell: Rect, count: usize) {
    let spec = t.text("2xs");
    let words = if count > 99 {
        "99+".to_owned()
    } else {
        count.to_string()
    };
    let figure = WidgetText::from(
        egui::RichText::new(words)
            .size(spec.size)
            .line_height(Some(spec.line_height))
            .variation("wght", t.weight(Weight::Semibold)),
    )
    .into_galley(
        ui,
        Some(TextWrapMode::Extend),
        f32::INFINITY,
        egui::FontId::proportional(spec.size),
    );
    let width = (figure.size().x + 8.0).max(16.0);
    // 2 past the bell's top and end
    let badge = Rect::from_min_size(pos2(bell.right() + 2.0 - width, bell.top() - 2.0), vec2(width, 16.0));
    let painter = ui.painter();
    painter.rect_filled(badge, CornerRadius::same(8), t.color("critical"));
    painter.galley(
        badge.center() - figure.size() / 2.0,
        figure,
        t.color("critical-foreground"),
    );
}
