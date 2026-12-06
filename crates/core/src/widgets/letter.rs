//! One letter in a thread of mail, after sokkel-ui's `Letter`.

use std::sync::Arc;

use egui::{
    Color32, Galley, Id, Rect, Response, Sense, Stroke, StrokeKind, TextWrapMode, Ui, UiBuilder, WidgetInfo,
    WidgetText, pos2, vec2,
};

use super::person::{paint_avatar, paint_picture};
use super::{AvatarSize, is_phone};
use crate::{Icon, TextRole, Tokens, icons, tokens};

/// Who sent a letter: a name, the address it came from and a picture, as sokkel-ui's
/// `LetterSender`.
#[derive(Clone, Debug, Default)]
pub struct LetterSender {
    pub name: String,
    pub address: Option<String>,
    /// Their picture, drawn over their initials once it has loaded.
    pub image: Option<egui::ImageSource<'static>>,
}

impl LetterSender {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            ..Default::default()
        }
    }

    pub fn address(mut self, address: impl Into<String>) -> Self {
        self.address = Some(address.into());
        self
    }

    pub fn image(mut self, image: impl Into<egui::ImageSource<'static>>) -> Self {
        self.image = Some(image.into());
        self
    }
}

/// The words a letter says (`letter.*`), English by default.
#[derive(Clone)]
pub struct LetterWords {
    /// The paperclip's name, when files came along.
    pub attached: String,
    /// The recipients read out as one line, given their names listed: `to me, linus, margaret`.
    pub to: Arc<dyn Fn(&str) -> String + Send + Sync>,
}

impl Default for LetterWords {
    fn default() -> Self {
        Self {
            attached: "Has attachments".into(),
            to: Arc::new(|names| format!("to {names}")),
        }
    }
}

impl std::fmt::Debug for LetterWords {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LetterWords")
            .field("attached", &self.attached)
            .finish_non_exhaustive()
    }
}

/// What a letter did this frame.
#[derive(Debug)]
pub struct LetterResponse {
    /// Whether it is open after this frame.
    pub open: bool,
    /// Whether a press on the head, or Enter or Space on it, folded or unfolded it this frame.
    pub toggled: bool,
    /// The head: a button while foldable.
    pub head: Response,
}

/// Below this width of the window the address is not drawn and the body is not indented.
const SM: f32 = 640.0;
/// The picture and the gap after it, the body's indent from `SM` up.
const AVATAR: f32 = 32.0;
const HEAD_GAP: f32 = 12.0;
/// Between the name line's pieces.
const LINE_GAP: f32 = 8.0;
const CLIP: f32 = 14.0;
const CLIP_GAP: f32 = 4.0;
const PAD_Y: f32 = 12.0;
/// The padding under an open letter.
const OPEN_FOOT: f32 = 20.0;
const BODY_TOP: f32 = 12.0;
const BODY_GAP: f32 = 16.0;

/// One letter in a thread of mail: a head with the sender's picture, their name, their address
/// while open, the time at the end with a paperclip before it when files came along, and under the
/// name the recipients while open or the letter's first words while folded. The body, the app's
/// own, follows under the head, lined up with the name from 640 up; a 1 rule in `border` under the
/// letter sets it apart from the next.
///
/// The head is a button that folds and unfolds the letter, reached by Tab, Enter or Space pressing
/// it, its focus ring from the keyboard only. Left to itself the letter holds whether it is open,
/// starting at [`Letter::default_open`]; [`Letter::open`] holds it from outside.
/// `foldable(false)` keeps it open, such as a thread's latest letter, and its head is no button.
#[must_use = "draw it with `.show(ui, body)`"]
pub struct Letter<'a> {
    id: Id,
    from: &'a LetterSender,
    to: Vec<String>,
    time: String,
    attached: bool,
    snippet: Option<String>,
    open: Option<&'a mut bool>,
    default_open: bool,
    foldable: bool,
    words: LetterWords,
}

impl<'a> Letter<'a> {
    pub fn new(
        id_salt: impl std::hash::Hash + std::fmt::Debug,
        from: &'a LetterSender,
        time: impl Into<String>,
    ) -> Self {
        Self {
            id: Id::unique(("sokkel-letter", id_salt)),
            from,
            to: Vec::new(),
            time: time.into(),
            attached: false,
            snippet: None,
            open: None,
            default_open: false,
            foldable: true,
            words: LetterWords::default(),
        }
    }

    /// The recipients' names, read out under the sender while the letter is open.
    pub fn to<S: Into<String>>(mut self, names: impl IntoIterator<Item = S>) -> Self {
        self.to = names.into_iter().map(Into::into).collect();
        self
    }

    /// Whether files came with it, marked by a paperclip before the time.
    pub fn attached(mut self, attached: bool) -> Self {
        self.attached = attached;
        self
    }

    /// The line under the sender while the letter is folded: its first words.
    pub fn snippet(mut self, snippet: impl Into<String>) -> Self {
        self.snippet = Some(snippet.into());
        self
    }

    /// Whether it is open, held by the app, as the web's `open` with `onOpenChange`: a press on the
    /// head writes it.
    pub fn open(mut self, open: &'a mut bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Whether a letter that holds itself starts open.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Whether a press on the head folds the letter; `false` keeps it open with a head that is no
    /// button.
    pub fn foldable(mut self, foldable: bool) -> Self {
        self.foldable = foldable;
        self
    }

    pub fn words(mut self, words: LetterWords) -> Self {
        self.words = words;
        self
    }

    /// Draws the letter, `body` under its head while it is open, its pieces 16 apart.
    pub fn show(mut self, ui: &mut Ui, body: impl FnOnce(&mut Ui)) -> LetterResponse {
        let t = tokens(ui.ctx());
        let window = ui.ctx().content_rect().width();
        let wide = window >= SM;
        let pad_x = if is_phone(ui.ctx()) { 16.0 } else { 24.0 };
        let held = match &self.open {
            Some(open) => **open,
            None => ui.data(|d| d.get_temp::<bool>(self.id)).unwrap_or(self.default_open),
        };
        let open = !self.foldable || held;

        let full = ui.available_width();
        let start = ui.cursor().min;
        let head_width = (full - 2.0 * pad_x).max(AVATAR);
        let column = (head_width - AVATAR - HEAD_GAP).max(1.0);
        let head_top = start.y + PAD_Y;
        let head_left = start.x + pad_x;

        let head = Head::lay_out(ui, &t, &self, open, wide, column);
        let head_rect = Rect::from_min_size(pos2(head_left, head_top), vec2(head_width, AVATAR.max(head.height())));
        let said = head.said(&self);
        let response = if self.foldable {
            let response = ui.interact(head_rect, self.id.with("head"), Sense::click());
            response.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, &said));
            ui.ctx()
                .accesskit_node_builder(response.id, |node| node.set_expanded(open));
            response
        } else {
            let response = ui.interact(head_rect, self.id.with("head"), Sense::hover());
            response.widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, &said));
            response
        };
        let toggled = self.foldable && response.clicked();
        let open_after = if toggled { !open } else { open };
        if self.foldable {
            match self.open.as_deref_mut() {
                Some(held) => *held = open_after,
                None => ui.data_mut(|d| {
                    d.insert_temp(self.id, open_after);
                }),
            }
        }

        if ui.is_rect_visible(head_rect) {
            head.paint(ui, &t, self.from, head_rect);
            if response.has_focus() {
                ui.painter().rect_stroke(
                    head_rect,
                    t.radius("control"),
                    Stroke::new(t.length("focus-ring-width"), t.color("ring")),
                    StrokeKind::Outside,
                );
            }
        }

        // the body as it was this frame: a press shows or hides it from the next
        let mut bottom = head_rect.bottom();
        if open {
            let indent = if wide { AVATAR + HEAD_GAP } else { 0.0 };
            let body_rect = Rect::from_min_size(
                pos2(head_left + indent, head_rect.bottom() + BODY_TOP),
                vec2((head_width - indent).max(1.0), ui.available_height().max(1.0)),
            );
            let mut child = ui.new_child(
                UiBuilder::new()
                    .id_salt(self.id.with("body"))
                    .max_rect(body_rect)
                    .layout(egui::Layout::top_down(egui::Align::Min)),
            );
            child.spacing_mut().item_spacing.y = BODY_GAP;
            body(&mut child);
            let used = child.min_rect();
            if used.height() > 0.0 {
                bottom = used.bottom();
            }
        }
        let foot = bottom + if open { OPEN_FOOT } else { PAD_Y };
        let rule = Rect::from_min_max(pos2(start.x, foot), pos2(start.x + full, foot + 1.0));
        ui.painter().rect_filled(rule, 0.0, t.color("border"));
        ui.advance_cursor_after_rect(Rect::from_min_max(start, rule.max));
        if toggled {
            ui.ctx().request_repaint();
        }
        LetterResponse {
            open: open_after,
            toggled,
            head: response,
        }
    }
}

/// The head's text, laid out to its column.
struct Head {
    name: Arc<Galley>,
    address: Option<Arc<Galley>>,
    time: Arc<Galley>,
    line: Option<(String, Arc<Galley>)>,
    /// The name line's height and its baseline from its top.
    line_tall: f32,
    baseline: f32,
    attached: bool,
}

impl Head {
    fn lay_out(ui: &Ui, t: &Tokens, letter: &Letter<'_>, open: bool, wide: bool, column: f32) -> Head {
        // text.sm is the body role, at 450 the action role; text.xs is the help role
        let xs = t.text(TextRole::Help.key());
        let muted = t.color("muted-foreground");
        let mut time_format = egui::TextFormat {
            font_id: egui::FontId::proportional(xs.size),
            color: muted,
            line_height: Some(xs.line_height),
            ..Default::default()
        };
        time_format.coords.push("wght", xs.weight);
        let job = crate::tabular_job(ui.ctx(), &letter.time, time_format);
        let time = ui.fonts_mut(|f| f.layout_job(job));
        let time_width = time.size().x + if letter.attached { CLIP + CLIP_GAP } else { 0.0 };

        let address = letter.from.address.as_deref().filter(|_| open && wide);
        let natural = |role: TextRole, text: &str| text_galley(ui, t, role, text, TextWrapMode::Extend, f32::INFINITY);
        let name_wide = natural(TextRole::Action, &letter.from.name).size().x;
        let address_wide = address.map_or(0.0, |a| natural(TextRole::Help, a).size().x);
        let gaps = LINE_GAP * if address.is_some() { 2.0 } else { 1.0 };
        let room = (column - time_width - gaps).max(1.0);
        // both shrink by the same share of their width, as flex items with `truncate` do
        let share = (room / (name_wide + address_wide)).min(1.0);
        let name = text_galley(
            ui,
            t,
            TextRole::Action,
            &letter.from.name,
            TextWrapMode::Truncate,
            (name_wide * share).max(1.0),
        );
        let address = address.map(|a| {
            text_galley(
                ui,
                t,
                TextRole::Help,
                a,
                TextWrapMode::Truncate,
                (address_wide * share).max(1.0),
            )
        });

        let line_text = if open {
            (!letter.to.is_empty()).then(|| (letter.words.to)(&letter.to.join(", ")))
        } else {
            letter.snippet.clone()
        };
        let line = line_text.map(|text| {
            let galley = text_galley(ui, t, TextRole::Body, &text, TextWrapMode::Truncate, column);
            (text, galley)
        });

        let pieces = [Some(&name), address.as_ref(), Some(&time)];
        let over = pieces.iter().flatten().map(|g| baseline(g)).fold(0.0, f32::max);
        let under = pieces
            .iter()
            .flatten()
            .map(|g| g.size().y - baseline(g))
            .fold(0.0, f32::max);
        Head {
            name,
            address,
            time,
            line,
            line_tall: over + under,
            baseline: over,
            attached: letter.attached,
        }
    }

    fn height(&self) -> f32 {
        self.line_tall + self.line.as_ref().map_or(0.0, |(_, g)| g.size().y)
    }

    /// What the head says to a screen reader: its pieces in the order drawn.
    fn said(&self, letter: &Letter<'_>) -> String {
        let mut said = vec![letter.from.name.clone()];
        if self.address.is_some()
            && let Some(address) = &letter.from.address
        {
            said.push(address.clone());
        }
        if letter.attached {
            said.push(letter.words.attached.clone());
        }
        said.push(letter.time.clone());
        if let Some((text, _)) = &self.line {
            said.push(text.clone());
        }
        said.join(" ")
    }

    fn paint(&self, ui: &Ui, t: &Tokens, from: &LetterSender, rect: Rect) {
        let painter = ui.painter();
        let avatar = Rect::from_min_size(rect.min, vec2(AVATAR, AVATAR));
        paint_avatar(ui, t, avatar, &from.name, AvatarSize::Md, false);
        if let Some(image) = &from.image {
            paint_picture(ui, avatar, image);
        }
        let left = avatar.right() + HEAD_GAP;
        let base = rect.top() + self.baseline;
        let on_base = |g: &Galley| base - baseline(g);
        let muted = t.color("muted-foreground");
        painter.galley(
            pos2(left, on_base(&self.name)),
            self.name.clone(),
            t.color("foreground"),
        );
        if let Some(address) = &self.address {
            painter.galley(
                pos2(left + self.name.size().x + LINE_GAP, on_base(address)),
                address.clone(),
                muted,
            );
        }
        let time_at = pos2(rect.right() - self.time.size().x, on_base(&self.time));
        painter.galley(time_at, self.time.clone(), Color32::PLACEHOLDER);
        if self.attached {
            let middle = time_at.y + self.time.size().y / 2.0;
            icons::paint(
                painter,
                pos2(time_at.x - CLIP_GAP - CLIP / 2.0, middle),
                Icon::Paperclip,
                CLIP,
                muted,
            );
        }
        if let Some((_, line)) = &self.line {
            painter.galley(pos2(left, rect.top() + self.line_tall), line.clone(), muted);
        }
    }
}

fn text_galley(ui: &Ui, t: &Tokens, role: TextRole, text: &str, wrap: TextWrapMode, room: f32) -> Arc<Galley> {
    WidgetText::from(role.rich(t, text)).into_galley(ui, Some(wrap), room, role.font(t))
}

/// A galley's first baseline, from its top.
fn baseline(galley: &Galley) -> f32 {
    galley
        .rows
        .first()
        .and_then(|row| row.row.glyphs.first().map(|g| row.pos.y + g.pos.y))
        .unwrap_or(galley.size().y)
}
