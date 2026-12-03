//! Where a message to people is written, after sokkel-ui's `MessageComposer` and sokkel-design's
//! `message-composer`: the formatting toolbar on top, the text, and a row with add, the text style
//! toggle, emoji, mention, the app's actions and a round Send.

use egui::text::{CCursor, CCursorRange, LayoutJob, TextFormat};
use egui::{
    Align, Color32, CornerRadius, Frame, Id, Key, Layout, Margin, Modifiers, Rect, Response, Sense, Stroke, StrokeKind,
    TextEdit, TextWrapMode, Ui, WidgetText, pos2, vec2,
};

use super::chat::{ComposerAttachment, ComposerWords, file_chip};
use super::{Checkbox, DropdownMenu, EmojiPicker, Markdown, MenuItem, Segmented};
use crate::mentions::MentionPerson;
use crate::{Icon, TextRole, Tokens, icons, tokens};

/// A formatting the toolbar offers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MessageFormat {
    Bold,
    Italic,
    Underline,
    Strike,
    Link,
    Ordered,
    Bullets,
    Code,
    CodeBlock,
}

impl MessageFormat {
    /// The markdown put before and after the selection; the code block has its own fence.
    fn marks(self) -> (&'static str, &'static str) {
        match self {
            MessageFormat::Bold => ("**", "**"),
            MessageFormat::Italic => ("_", "_"),
            MessageFormat::Underline => ("__", "__"),
            MessageFormat::Strike => ("~~", "~~"),
            MessageFormat::Link => ("[", "](https://)"),
            MessageFormat::Ordered => ("1. ", ""),
            MessageFormat::Bullets => ("- ", ""),
            MessageFormat::Code => ("`", "`"),
            MessageFormat::CodeBlock => ("```", "```"),
        }
    }

    fn icon(self) -> Icon {
        match self {
            MessageFormat::Bold => Icon::Bold,
            MessageFormat::Italic => Icon::Italic,
            MessageFormat::Underline => Icon::Underline,
            MessageFormat::Strike => Icon::Strikethrough,
            MessageFormat::Link => Icon::Link,
            MessageFormat::Ordered => Icon::ListOrdered,
            MessageFormat::Bullets => Icon::List,
            MessageFormat::Code => Icon::Code,
            MessageFormat::CodeBlock => Icon::SquareCode,
        }
    }
}

/// The toolbar's groups, in order: the text's look, links and lists, code.
const GROUPS: [&[MessageFormat]; 3] = [
    &[
        MessageFormat::Bold,
        MessageFormat::Italic,
        MessageFormat::Underline,
        MessageFormat::Strike,
    ],
    &[MessageFormat::Link, MessageFormat::Ordered, MessageFormat::Bullets],
    &[MessageFormat::Code, MessageFormat::CodeBlock],
];

/// A language the code block menu offers: the name its fence carries and what the menu calls it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FenceLanguage {
    pub id: String,
    pub label: String,
}

/// The languages the code block menu lists after Plain text, as the web's `CODE_LANGUAGES`.
pub fn fence_languages() -> Vec<FenceLanguage> {
    [
        ("json", "JSON"),
        ("yaml", "YAML"),
        ("sql", "SQL"),
        ("jq", "jq"),
        ("bash", "Shell"),
        ("typescript", "TypeScript"),
        ("python", "Python"),
        ("mermaid", "Mermaid"),
        ("javascript", "JavaScript"),
        ("tsx", "TSX"),
        ("jsx", "JSX"),
        ("html", "HTML"),
        ("css", "CSS"),
        ("markdown", "Markdown"),
        ("diff", "Diff"),
    ]
    .into_iter()
    .map(|(id, label)| FenceLanguage {
        id: id.into(),
        label: label.into(),
    })
    .collect()
}

/// A time the send menu offers, such as "Tomorrow" with "09:00" as its detail.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MessageSchedule {
    pub id: String,
    pub label: String,
    pub detail: Option<String>,
}

/// Whether the composer shows the text being written or the message it makes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MessageComposerMode {
    #[default]
    Write,
    Preview,
}

/// The words a message composer says, English by default.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MessageComposerWords {
    pub placeholder: String,
    pub send: String,
    pub send_later: String,
    /// The send menu's last entry, which hands the choice of time to the app.
    pub custom_time: String,
    pub also_send: String,
    pub attach: String,
    pub formatting: String,
    pub emoji: String,
    pub mention: String,
    pub more: String,
    /// The button holding the groups a narrow toolbar has no room for.
    pub more_formatting: String,
    /// What the Write and Preview choice is called, for a screen reader.
    pub mode: String,
    pub write: String,
    pub preview: String,
    pub nothing_to_preview: String,
    pub code_language: String,
    pub plain_text: String,
    pub bold: String,
    pub italic: String,
    pub underline: String,
    pub strike: String,
    pub link: String,
    pub ordered: String,
    pub bullets: String,
    pub code: String,
    pub code_block: String,
    /// The name of a held file's remove button.
    pub remove: String,
    /// The suggestions' name, and what they say when no one matches.
    pub people: String,
    pub no_one: String,
}

impl Default for MessageComposerWords {
    fn default() -> Self {
        Self {
            placeholder: "Message".into(),
            send: "Send".into(),
            send_later: "Schedule for later".into(),
            custom_time: "Custom time".into(),
            also_send: "Also send to".into(),
            attach: "Attach".into(),
            formatting: "Show or hide formatting".into(),
            emoji: "Emoji".into(),
            mention: "Mention someone".into(),
            more: "More".into(),
            more_formatting: "More formatting".into(),
            mode: "Write or preview".into(),
            write: "Write".into(),
            preview: "Preview".into(),
            nothing_to_preview: "Nothing to preview".into(),
            code_language: "Language".into(),
            plain_text: "Plain text".into(),
            bold: "Bold".into(),
            italic: "Italic".into(),
            underline: "Underline".into(),
            strike: "Strikethrough".into(),
            link: "Link".into(),
            ordered: "Numbered list".into(),
            bullets: "Bulleted list".into(),
            code: "Code".into(),
            code_block: "Code block".into(),
            remove: "Remove".into(),
            people: "People to mention".into(),
            no_one: "No one by that name".into(),
        }
    }
}

impl MessageComposerWords {
    fn format(&self, format: MessageFormat) -> &str {
        match format {
            MessageFormat::Bold => &self.bold,
            MessageFormat::Italic => &self.italic,
            MessageFormat::Underline => &self.underline,
            MessageFormat::Strike => &self.strike,
            MessageFormat::Link => &self.link,
            MessageFormat::Ordered => &self.ordered,
            MessageFormat::Bullets => &self.bullets,
            MessageFormat::Code => &self.code,
            MessageFormat::CodeBlock => &self.code_block,
        }
    }
}

/// What the composer was asked this frame.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MessageComposerResponse {
    /// Enter or Send with something written or files held: the app sends the text and the files,
    /// and empties them.
    pub send: bool,
    /// Add: the app picks the files to hold.
    pub attach: bool,
    /// A held file's remove, by its id.
    pub removed: Option<String>,
    /// The emoji button, when the app answers it itself.
    pub emoji: bool,
    /// The mention button, when the app answers it itself.
    pub mention: bool,
    /// More, after the app's actions.
    pub more: bool,
    /// A time chosen from the send menu, by its id.
    pub schedule: Option<String>,
    /// The chevron with no times, or the send menu's Custom time.
    pub send_later: bool,
    /// The text changed.
    pub changed: bool,
}

/// The app's own buttons after the mention button.
type Actions<'a> = Box<dyn FnOnce(&mut Ui) + 'a>;

/// What the composer keeps between frames.
#[derive(Clone, Debug, Default)]
struct Held {
    formatting: Option<bool>,
    mode: MessageComposerMode,
    /// The selection, by characters, kept for a toolbar press or the emoji picked.
    selection: Option<(usize, usize)>,
    emoji: bool,
    /// The mention being typed: where its `@` stands, and the person chosen among the matches.
    mention: Option<(usize, usize)>,
    /// The text's height as last drawn, so a preview is at least as tall.
    text_height: f32,
}

/// Where a message to people is written, as at the foot of a team chat's channel: a box on the
/// field's ground edged in `border-strong` (in `ring` while its text has focus), rounded by
/// `radius-composer`. With the formatting shown, the toolbar's groups on top (those it has no room
/// for behind More formatting) and Write and Preview at its end; then the text, at least 40 tall
/// and growing to 240; then the row: add, the text style toggle, emoji, mention, the app's actions,
/// More, and Send at the end, with a chevron for the send menu beside it. Enter sends and
/// Shift+Enter breaks the line. A toolbar button wraps the selection in markdown; the code block
/// button puts it in a fence named for the language chosen. `@` suggests people at the caret.
pub struct MessageComposer<'a> {
    id: Id,
    text: &'a mut String,
    words: MessageComposerWords,
    attach: bool,
    files: &'a [ComposerAttachment],
    emoji_picker: bool,
    on_emoji: bool,
    people: Option<&'a [MentionPerson]>,
    on_mention: bool,
    actions: Option<Actions<'a>>,
    more: bool,
    schedule: &'a [MessageSchedule],
    send_later: bool,
    also_send_to: Option<String>,
    also_send: Option<&'a mut bool>,
    default_formatting: bool,
    preview: bool,
    languages: Vec<FenceLanguage>,
    disabled: bool,
    mentions_open: bool,
}

impl<'a> MessageComposer<'a> {
    pub fn new(id: impl egui::AsIdSalt, text: &'a mut String) -> Self {
        Self {
            id: Id::unique(id),
            text,
            words: MessageComposerWords::default(),
            attach: false,
            files: &[],
            emoji_picker: false,
            on_emoji: false,
            people: None,
            on_mention: false,
            actions: None,
            more: false,
            schedule: &[],
            send_later: false,
            also_send_to: None,
            also_send: None,
            default_formatting: true,
            preview: true,
            languages: fence_languages(),
            disabled: false,
            mentions_open: false,
        }
    }

    /// Offers add, which the app answers by picking files (`MessageComposerResponse::attach`).
    pub fn attach(mut self, on: bool) -> Self {
        self.attach = on;
        self
    }

    /// The files held to send, each with a remove, between the text and the row; Send is open
    /// with files and no text.
    pub fn files(mut self, files: &'a [ComposerAttachment]) -> Self {
        self.files = files;
        self
    }

    /// Offers the emoji button, which opens the emoji picker over the composer and puts the emoji
    /// picked in at the caret.
    pub fn emoji_picker(mut self, on: bool) -> Self {
        self.emoji_picker = on;
        self
    }

    /// Offers the emoji button, which the app answers itself.
    pub fn on_emoji(mut self, on: bool) -> Self {
        self.on_emoji = on;
        self
    }

    /// Suggests people at the caret as an `@` is typed or the mention button is pressed, and puts
    /// the one picked in as `@handle`.
    pub fn mentions(mut self, people: &'a [MentionPerson]) -> Self {
        self.people = Some(people);
        self
    }

    /// Opens the suggestions at the start on a mention the draft ends in, as the web's
    /// `mentions.defaultOpen`.
    pub fn mentions_open(mut self, open: bool) -> Self {
        self.mentions_open = open;
        self
    }

    /// Offers the mention button, which the app answers itself.
    pub fn on_mention(mut self, on: bool) -> Self {
        self.on_mention = on;
        self
    }

    /// More buttons after the mention button, such as [`composer_action`]s.
    pub fn actions(mut self, actions: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.actions = Some(Box::new(actions));
        self
    }

    /// Shows the More button after the actions.
    pub fn more(mut self, on: bool) -> Self {
        self.more = on;
        self
    }

    /// The times the send menu offers, beside Send.
    pub fn schedule(mut self, times: &'a [MessageSchedule]) -> Self {
        self.schedule = times;
        self
    }

    /// Offers the chevron beside Send: with times, the send menu's last entry; without, it asks
    /// for a time at once.
    pub fn send_later(mut self, on: bool) -> Self {
        self.send_later = on;
        self
    }

    /// A reply in a thread can also go to its channel: a checkbox, the words and the channel.
    pub fn also_send(mut self, channel: impl Into<String>, checked: &'a mut bool) -> Self {
        self.also_send_to = Some(channel.into());
        self.also_send = Some(checked);
        self
    }

    /// Whether the toolbar starts shown (on by default).
    pub fn default_formatting(mut self, on: bool) -> Self {
        self.default_formatting = on;
        self
    }

    /// Offers Write and Preview at the toolbar's end (on by default).
    pub fn preview(mut self, on: bool) -> Self {
        self.preview = on;
        self
    }

    /// The languages the code block menu lists after Plain text.
    pub fn fence_languages(mut self, languages: Vec<FenceLanguage>) -> Self {
        self.languages = languages;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn words(mut self, words: MessageComposerWords) -> Self {
        self.words = words;
        self
    }

    pub fn show(mut self, ui: &mut Ui) -> MessageComposerResponse {
        let t = tokens(ui.ctx());
        let id = self.id;
        let field_id = id.with("text");
        let mut held: Held = ui.data(|d| d.get_temp(id)).unwrap_or_else(|| {
            let mut first = Held::default();
            if self.mentions_open && self.people.is_some() {
                let end = char_len(self.text);
                first.selection = Some((end, end));
                first.mention = typed_mention(self.text, end).map(|at| (at, 0));
            }
            first
        });
        let formatting = *held.formatting.get_or_insert(self.default_formatting);
        let previewing = self.preview && held.mode == MessageComposerMode::Preview;
        let mut out = MessageComposerResponse::default();
        let empty = self.text.trim().is_empty() && self.files.is_empty();
        let focused = ui.memory(|m| m.has_focus(field_id));
        // the suggestions' keys come first, then Enter sends; Shift+Enter breaks the line
        let matches = self.matches(&held);
        if focused && let Some((at, chosen)) = held.mention {
            let (down, up, pick, close) = ui.input_mut(|i| {
                (
                    i.consume_key(Modifiers::NONE, Key::ArrowDown),
                    i.consume_key(Modifiers::NONE, Key::ArrowUp),
                    i.consume_key(Modifiers::NONE, Key::Enter) || i.consume_key(Modifiers::NONE, Key::Tab),
                    i.consume_key(Modifiers::NONE, Key::Escape),
                )
            });
            let last = matches.len().saturating_sub(1);
            if down {
                held.mention = Some((at, (chosen + 1).min(last)));
            }
            if up {
                held.mention = Some((at, chosen.saturating_sub(1)));
            }
            if close {
                held.mention = None;
            }
            if pick && let Some(person) = held.mention.and_then(|(_, c)| matches.get(c)) {
                let handle = format!("@{} ", person.handle_of());
                let caret = held.selection.map_or(char_len(self.text), |s| s.1);
                let next = format!(
                    "{}{}{}",
                    char_slice(self.text, 0, at),
                    handle,
                    char_slice(self.text, caret, usize::MAX)
                );
                *self.text = next;
                let end = at + handle.chars().count();
                set_selection(ui, field_id, end, end);
                held.mention = None;
                out.changed = true;
            }
        } else if focused
            && !self.disabled
            && ui.input_mut(|i| !i.modifiers.shift && i.consume_key(Modifiers::NONE, Key::Enter))
            && !empty
        {
            out.send = true;
        }

        let width = ui.available_width();
        let edge = if focused {
            t.color("ring")
        } else {
            t.color("border-strong")
        };
        let opacity = if self.disabled { 0.6 } else { 1.0 };
        let frame = Frame::new()
            .fill(t.color("field").gamma_multiply(opacity))
            .stroke(Stroke::new(1.0, edge.gamma_multiply(opacity)))
            .corner_radius(t.radius("composer"));
        let shown = frame.show(ui, |ui| {
            let inner = width - 2.0;
            ui.set_width(inner);
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            if formatting {
                self.toolbar_row(ui, &t, &mut held, inner, field_id);
            }
            // the text, or while previewing the message it makes in its place
            let text_rect = if previewing {
                self.preview_pane(ui, &t, &held, inner)
            } else {
                self.text_field(ui, &t, field_id, inner, &mut held, &mut out)
            };
            if !previewing {
                held.text_height = text_rect.height();
            }
            if let Some(people) = self.people
                && !previewing
                && let Some((_, chosen)) = held.mention
            {
                self.suggestions(
                    ui, &t, people, &matches, chosen, text_rect, &mut held, field_id, &mut out,
                );
            }
            if !self.files.is_empty() {
                let remove = ComposerWords {
                    remove: self.words.remove.clone(),
                    ..ComposerWords::default()
                };
                Frame::NONE
                    .inner_margin(Margin {
                        left: 12,
                        right: 12,
                        top: 0,
                        bottom: 8,
                    })
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                            for file in self.files {
                                if file_chip(ui, &t, file, &remove) && !self.disabled {
                                    out.removed = Some(file.id.clone());
                                }
                            }
                        });
                    });
            }
            if let (Some(channel), Some(checked)) = (&self.also_send_to, self.also_send.as_deref_mut()) {
                Frame::NONE
                    .inner_margin(Margin {
                        left: 12,
                        right: 12,
                        top: 0,
                        bottom: 4,
                    })
                    .show(ui, |ui| {
                        ui.spacing_mut().interact_size.y = 16.0;
                        ui.horizontal(|ui| {
                            ui.set_height(16.0);
                            ui.spacing_mut().item_spacing.x = 8.0;
                            // the box named by its words and the channel, which stand beside it
                            let named = format!("{} {channel}", self.words.also_send);
                            ui.add(Checkbox::new(checked, named).hide_label());
                            ui.spacing_mut().item_spacing.x = 4.0;
                            ui.label(
                                TextRole::Help
                                    .rich(&t, &self.words.also_send)
                                    .line_height(Some(t.text("xs").line_height))
                                    .color(t.color("muted-foreground")),
                            );
                            ui.label(
                                TextRole::Help
                                    .rich(&t, channel)
                                    .line_height(Some(t.text("xs").line_height))
                                    .color(t.color("foreground"))
                                    .variation("wght", 450.0),
                            );
                        });
                    });
            }
            self.row(ui, &t, &mut held, field_id, empty, previewing, &mut out);
        });
        let rect = shown.response.rect;
        if focused {
            ui.painter().rect_stroke(
                rect,
                t.radius("composer"),
                Stroke::new(1.0, t.color("ring")),
                StrokeKind::Inside,
            );
        }
        if out.send {
            held.mode = MessageComposerMode::Write;
            held.mention = None;
            ui.memory_mut(|m| m.request_focus(field_id));
        }
        ui.data_mut(|d| d.insert_temp(id, held));
        out
    }

    /// The people whose handle or name the mention being typed matches: a start of the handle or
    /// the name first, then a later word's start, then a part.
    fn matches(&self, held: &Held) -> Vec<MentionPerson> {
        let (Some(people), Some((at, _))) = (self.people, held.mention) else {
            return Vec::new();
        };
        let caret = held.selection.map_or(char_len(self.text), |s| s.1);
        let query = char_slice(self.text, at + 1, caret).to_lowercase();
        let mut ranked: Vec<(usize, usize, &MentionPerson)> = people
            .iter()
            .enumerate()
            .filter_map(|(index, person)| {
                let handle = person.handle_of().to_lowercase();
                let name = person.name.to_lowercase();
                let rank = if handle.starts_with(&query) || name.starts_with(&query) {
                    0
                } else if name.split_whitespace().any(|word| word.starts_with(&query)) {
                    1
                } else if handle.contains(&query) || name.contains(&query) {
                    2
                } else {
                    return None;
                };
                Some((rank, index, person))
            })
            .collect();
        ranked.sort_by_key(|(rank, index, _)| (*rank, *index));
        ranked.into_iter().map(|(_, _, person)| person.clone()).collect()
    }

    /// The toolbar and, at its end, Write and Preview: 6 in, 4 down, 8 apart.
    fn toolbar_row(&mut self, ui: &mut Ui, t: &Tokens, held: &mut Held, inner: f32, field_id: Id) {
        let wide = inner >= 448.0;
        let segmented_width = if self.preview && wide {
            // the two words on the segmented choice, measured as it draws them
            let words = [&self.words.write, &self.words.preview]
                .iter()
                .map(|word| text_width(ui, t, word) + 24.0)
                .sum::<f32>()
                + 6.0;
            words + 2.0
        } else if self.preview {
            28.0 + 2.0
        } else {
            0.0
        };
        Frame::NONE
            .inner_margin(Margin {
                left: 6,
                right: 6,
                top: 4,
                bottom: 0,
            })
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    let room = inner - 12.0 - 4.0 - if self.preview { segmented_width + 8.0 } else { 0.0 };
                    let fit = fit_groups(room);
                    let disabled = self.disabled || held.mode == MessageComposerMode::Preview;
                    ui.add_space(2.0);
                    for (index, group) in GROUPS.iter().take(fit).enumerate() {
                        if index > 0 {
                            group_rule(ui, t);
                        }
                        for format in group.iter() {
                            if *format == MessageFormat::CodeBlock {
                                let trigger =
                                    composer_action(ui, format.icon(), self.words.format(*format), false, !disabled);
                                if let Some(language) = self.code_menu(&trigger) {
                                    self.fence(ui, field_id, held, &language);
                                }
                            } else if composer_action(ui, format.icon(), self.words.format(*format), false, !disabled)
                                .clicked()
                            {
                                self.wrap(ui, field_id, held, *format);
                            }
                        }
                    }
                    if fit < GROUPS.len() {
                        if fit > 0 {
                            group_rule(ui, t);
                        }
                        let trigger =
                            composer_action(ui, Icon::Ellipsis, &self.words.more_formatting, false, !disabled);
                        // the groups with no room, the code block's languages after them
                        let mut items = Vec::new();
                        let mut formats = Vec::new();
                        for (index, group) in GROUPS.iter().enumerate().skip(fit) {
                            if index > fit {
                                items.push(MenuItem::Separator);
                                formats.push(None);
                            }
                            for format in group.iter().filter(|f| **f != MessageFormat::CodeBlock) {
                                items.push(MenuItem::action(self.words.format(*format)).icon(format.icon()));
                                formats.push(Some(*format));
                            }
                        }
                        let languages_from = items.len();
                        let fences = GROUPS.iter().skip(fit).any(|g| g.contains(&MessageFormat::CodeBlock));
                        if fences {
                            items.extend(self.language_items());
                        }
                        if let Some(index) = DropdownMenu::new(&items).width(208.0).show(&trigger) {
                            if index < languages_from {
                                if let Some(Some(format)) = formats.get(index) {
                                    self.wrap(ui, field_id, held, *format);
                                }
                            } else if let Some(language) = self.language_at(index - languages_from) {
                                self.fence(ui, field_id, held, &language);
                            }
                        }
                    }
                    if self.preview {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.add_space(2.0);
                            let previewing = held.mode == MessageComposerMode::Preview;
                            if wide {
                                let mut chosen = usize::from(previewing);
                                let before = chosen;
                                ui.add_enabled(
                                    !self.disabled,
                                    Segmented::new(&mut chosen, [self.words.write.clone(), self.words.preview.clone()]),
                                )
                                .widget_info(|| {
                                    egui::WidgetInfo::labeled(egui::Role::RadioGroup, true, &self.words.mode)
                                });
                                if chosen != before {
                                    self.set_mode(ui, field_id, held, chosen == 1);
                                }
                            } else if composer_action(ui, Icon::Eye, &self.words.preview, previewing, !self.disabled)
                                .clicked()
                            {
                                self.set_mode(ui, field_id, held, !previewing);
                            }
                        });
                    }
                });
            });
    }

    /// The code block menu's entries: words.codeLanguage over Plain text, then each language with
    /// its fence name at the row's end.
    fn language_items(&self) -> Vec<MenuItem> {
        let mut items = vec![
            MenuItem::Label(self.words.code_language.clone()),
            MenuItem::action(self.words.plain_text.clone()),
            MenuItem::Separator,
        ];
        items.extend(
            self.languages
                .iter()
                .map(|language| MenuItem::action(language.label.clone()).hint(language.id.clone())),
        );
        items
    }

    /// The fence name of the language item at `index` among [`Self::language_items`]; Plain text
    /// is the empty name.
    fn language_at(&self, index: usize) -> Option<String> {
        match index {
            1 => Some(String::new()),
            at if at >= 3 => self.languages.get(at - 3).map(|l| l.id.clone()),
            _ => None,
        }
    }

    fn code_menu(&self, trigger: &Response) -> Option<String> {
        let items = self.language_items();
        DropdownMenu::new(&items)
            .width(208.0)
            .show(trigger)
            .and_then(|index| self.language_at(index))
    }

    fn set_mode(&self, ui: &Ui, field_id: Id, held: &mut Held, preview: bool) {
        held.mode = if preview {
            MessageComposerMode::Preview
        } else {
            MessageComposerMode::Write
        };
        // back to Write, the text takes the focus with its selection where it was
        if !preview {
            let (start, end) = held.selection.unwrap_or((char_len(self.text), char_len(self.text)));
            set_selection(ui, field_id, start, end);
        }
    }

    /// Wraps the selection in a format's markdown, the selection kept inside it.
    fn wrap(&mut self, ui: &Ui, field_id: Id, held: &mut Held, format: MessageFormat) {
        let (open, close) = format.marks();
        self.replace(ui, field_id, held, open, close);
    }

    /// Puts the selection in a fence named for `language`, on lines of its own.
    fn fence(&mut self, ui: &Ui, field_id: Id, held: &mut Held, language: &str) {
        let (start, end) = held.selection.unwrap_or((char_len(self.text), char_len(self.text)));
        let before = char_slice(self.text, 0, start);
        let after = char_slice(self.text, end, usize::MAX);
        let lead = if before.is_empty() || before.ends_with('\n') {
            ""
        } else {
            "\n"
        };
        let trail = if after.is_empty() || after.starts_with('\n') {
            ""
        } else {
            "\n"
        };
        self.replace(
            ui,
            field_id,
            held,
            &format!("{lead}```{language}\n"),
            &format!("\n```{trail}"),
        );
    }

    fn replace(&mut self, ui: &Ui, field_id: Id, held: &mut Held, open: &str, close: &str) {
        let (start, end) = held.selection.unwrap_or((char_len(self.text), char_len(self.text)));
        let (start, end) = (start.min(end), start.max(end));
        let next = format!(
            "{}{open}{}{close}{}",
            char_slice(self.text, 0, start),
            char_slice(self.text, start, end),
            char_slice(self.text, end, usize::MAX)
        );
        *self.text = next;
        let opened = open.chars().count();
        held.selection = Some((start + opened, end + opened));
        set_selection(ui, field_id, start + opened, end + opened);
    }

    /// The text: no frame of its own, 12 across and 8 down on a 24 line, at least 40 tall and
    /// growing to 240, then scrolling.
    fn text_field(
        &mut self,
        ui: &mut Ui,
        t: &Tokens,
        field_id: Id,
        inner: f32,
        held: &mut Held,
        out: &mut MessageComposerResponse,
    ) -> Rect {
        let body = TextRole::Body.font(t);
        let ink = t.color("foreground");
        let hint = TextRole::Body
            .rich(t, &self.words.placeholder)
            .color(t.color("muted-foreground"));
        let mut layouter = |ui: &Ui, text: &dyn egui::TextBuffer, wrap: f32| {
            let mut job = LayoutJob::single_section(
                text.as_str().to_owned(),
                TextFormat {
                    font_id: body.clone(),
                    color: ink,
                    line_height: Some(24.0),
                    valign: Align::Center,
                    ..Default::default()
                },
            );
            job.wrap.max_width = wrap;
            ui.fonts_mut(|f| f.layout_job(job))
        };
        let response = egui::ScrollArea::vertical()
            .id_salt(field_id.with("scroll"))
            .max_height(240.0)
            .min_scrolled_height(0.0)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                ui.set_width(inner);
                let edit = TextEdit::multiline(self.text)
                    .id(field_id)
                    .hint_text(hint)
                    .font(body.clone())
                    .layouter(&mut layouter)
                    .desired_rows(1)
                    .desired_width(inner - 24.0)
                    .min_size(vec2(inner, 40.0))
                    .frame(Frame::NONE.inner_margin(Margin::symmetric(12, 8)))
                    .interactive(!self.disabled);
                let shown = edit.show(ui);
                let named = (*shown.response).clone().accessible_name(&self.words.placeholder);
                let _ = named;
                if shown.response.changed() {
                    out.changed = true;
                }
                // the selection kept for the toolbar and the emoji, and the mention being typed
                if let Some(range) = shown.cursor_range {
                    let (a, b): (usize, usize) = (range.primary.index.into(), range.secondary.index.into());
                    held.selection = Some((a.min(b), a.max(b)));
                    if self.people.is_some() && shown.response.changed() {
                        held.mention = typed_mention(self.text, range.primary.index.into()).map(|at| (at, 0));
                    }
                }
                shown.response.rect
            });
        response.inner_rect.intersect(response.inner)
    }

    /// While previewing: the message drawn as a sent one is, in the text's place, at least as tall
    /// as the text was, scrolling past 384.
    fn preview_pane(&self, ui: &mut Ui, t: &Tokens, held: &Held, inner: f32) -> Rect {
        let shown = egui::ScrollArea::vertical()
            .id_salt(self.id.with("preview"))
            .max_height(384.0)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                Frame::NONE.inner_margin(Margin::symmetric(12, 8)).show(ui, |ui| {
                    ui.set_width(inner - 24.0);
                    ui.set_min_height((held.text_height - 16.0).max(24.0));
                    if self.text.trim().is_empty() {
                        ui.label(
                            TextRole::Body
                                .rich(t, &self.words.nothing_to_preview)
                                .color(t.color("muted-foreground")),
                        );
                    } else {
                        Markdown::new(self.text).show(ui);
                    }
                })
            });
        shown.inner_rect
    }

    /// The people the mention being typed matches, 256 wide and at most 256 tall, 4 under the text.
    #[allow(clippy::too_many_arguments)]
    fn suggestions(
        &mut self,
        ui: &mut Ui,
        t: &Tokens,
        _people: &[MentionPerson],
        matches: &[MentionPerson],
        chosen: usize,
        text: Rect,
        held: &mut Held,
        field_id: Id,
        out: &mut MessageComposerResponse,
    ) {
        let at = pos2(text.left() + 12.0, text.bottom() + 4.0);
        egui::Area::new(self.id.with("mentions"))
            .order(egui::Order::Foreground)
            .fixed_pos(at)
            .show(ui.ctx(), |ui| {
                super::menu::popover_frame(t).show(ui, |ui| {
                    ui.set_width(256.0 - 10.0);
                    ui.ctx().accesskit_node_builder(ui.unique_id(), |node| {
                        node.set_role(egui::accesskit::Role::ListBox);
                        node.set_label(self.words.people.clone());
                    });
                    if matches.is_empty() {
                        ui.label(
                            TextRole::Body
                                .rich(t, &self.words.no_one)
                                .color(t.color("muted-foreground")),
                        );
                        return;
                    }
                    egui::ScrollArea::vertical().max_height(256.0 - 10.0).show(ui, |ui| {
                        for (index, person) in matches.iter().enumerate() {
                            let (row, hit) = ui
                                .allocate_exact_size(vec2(ui.available_width(), t.density("control")), Sense::click());
                            hit.widget_info(|| {
                                egui::WidgetInfo::selected(egui::Role::Button, true, index == chosen, &person.name)
                            });
                            let lit = index == chosen || hit.hovered();
                            if lit {
                                ui.painter().rect_filled(row, t.radius("md"), t.color("accent"));
                            }
                            let ink = if lit {
                                t.color("accent-foreground")
                            } else {
                                t.color("popover-foreground")
                            };
                            let name = WidgetText::from(TextRole::Body.rich(t, &person.name)).into_galley(
                                ui,
                                Some(TextWrapMode::Truncate),
                                row.width() - 16.0,
                                TextRole::Body.font(t),
                            );
                            let name_width = name.size().x;
                            ui.painter().galley(
                                pos2(row.left() + 8.0, row.center().y - name.size().y / 2.0),
                                name,
                                ink,
                            );
                            let handle = WidgetText::from(TextRole::Help.rich(t, format!("@{}", person.handle_of())))
                                .into_galley(
                                    ui,
                                    Some(TextWrapMode::Truncate),
                                    (row.width() - name_width - 32.0).max(1.0),
                                    TextRole::Help.font(t),
                                );
                            ui.painter().galley(
                                pos2(row.left() + 16.0 + name_width, row.center().y - handle.size().y / 2.0),
                                handle,
                                if lit { ink } else { t.color("muted-foreground") },
                            );
                            if hit.clicked()
                                && let Some((at, _)) = held.mention
                            {
                                let caret = held.selection.map_or(char_len(self.text), |s| s.1);
                                let put = format!("@{} ", person.handle_of());
                                *self.text = format!(
                                    "{}{}{}",
                                    char_slice(self.text, 0, at),
                                    put,
                                    char_slice(self.text, caret, usize::MAX)
                                );
                                let end = at + put.chars().count();
                                set_selection(ui, field_id, end, end);
                                held.mention = None;
                                out.changed = true;
                            }
                        }
                    });
                });
            });
    }

    /// The row under the text, 8 in and 6 under, 2 apart.
    #[allow(clippy::too_many_arguments)]
    fn row(
        &mut self,
        ui: &mut Ui,
        t: &Tokens,
        held: &mut Held,
        field_id: Id,
        empty: bool,
        previewing: bool,
        out: &mut MessageComposerResponse,
    ) {
        Frame::NONE
            .inner_margin(Margin {
                left: 8,
                right: 8,
                top: 0,
                bottom: 6,
            })
            .show(ui, |ui| {
                ui.spacing_mut().interact_size.y = 28.0;
                ui.horizontal(|ui| {
                    ui.set_height(28.0);
                    ui.spacing_mut().item_spacing.x = 2.0;
                    if self.attach {
                        if add_button(ui, t, &self.words.attach, !self.disabled).clicked() {
                            out.attach = true;
                        }
                        ui.add_space(2.0);
                    }
                    let formatting = held.formatting.unwrap_or(true);
                    if composer_action(ui, Icon::CaseSensitive, &self.words.formatting, formatting, true).clicked() {
                        if formatting {
                            held.mode = MessageComposerMode::Write;
                        }
                        held.formatting = Some(!formatting);
                    }
                    if self.emoji_picker {
                        let trigger = composer_action(
                            ui,
                            Icon::Smile,
                            &self.words.emoji,
                            held.emoji,
                            !self.disabled && !previewing,
                        );
                        if trigger.clicked() {
                            held.emoji = !held.emoji;
                        }
                        if held.emoji {
                            self.emoji_popup(ui, t, &trigger, held, field_id, out);
                        }
                    } else if self.on_emoji
                        && composer_action(ui, Icon::Smile, &self.words.emoji, false, true).clicked()
                    {
                        out.emoji = true;
                    }
                    if self.people.is_some() {
                        if composer_action(
                            ui,
                            Icon::AtSign,
                            &self.words.mention,
                            false,
                            !self.disabled && !previewing,
                        )
                        .clicked()
                        {
                            // an @ at the caret, and the suggestions open on it
                            let (start, end) = held.selection.unwrap_or((char_len(self.text), char_len(self.text)));
                            let before = char_slice(self.text, 0, start);
                            let space = if before.is_empty() || before.ends_with(char::is_whitespace) {
                                ""
                            } else {
                                " "
                            };
                            let put = format!("{space}@");
                            *self.text = format!("{before}{put}{}", char_slice(self.text, end, usize::MAX));
                            let caret = start + put.chars().count();
                            held.selection = Some((caret, caret));
                            held.mention = Some((caret - 1, 0));
                            set_selection(ui, field_id, caret, caret);
                            out.changed = true;
                        }
                    } else if self.on_mention
                        && composer_action(ui, Icon::AtSign, &self.words.mention, false, true).clicked()
                    {
                        out.mention = true;
                    }
                    if let Some(actions) = self.actions.take() {
                        actions(ui);
                    }
                    if self.more && composer_action(ui, Icon::Ellipsis, &self.words.more, false, true).clicked() {
                        out.more = true;
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        let later = !self.schedule.is_empty() || self.send_later;
                        if later {
                            let chevron = later_button(ui, t, &self.words.send_later, empty);
                            if self.schedule.is_empty() {
                                if chevron.clicked() {
                                    out.send_later = true;
                                }
                            } else {
                                let mut items = vec![MenuItem::Label(self.words.send_later.clone())];
                                items.extend(self.schedule.iter().map(|time| {
                                    let item = MenuItem::action(time.label.clone());
                                    match &time.detail {
                                        Some(detail) => item.hint(detail.clone()),
                                        None => item,
                                    }
                                }));
                                if self.send_later {
                                    items.push(MenuItem::Separator);
                                    items.push(MenuItem::action(self.words.custom_time.clone()));
                                }
                                if let Some(index) = DropdownMenu::new(&items).end(true).show(&chevron) {
                                    if (1..=self.schedule.len()).contains(&index) {
                                        out.schedule = Some(self.schedule[index - 1].id.clone());
                                    } else if index > self.schedule.len() {
                                        out.send_later = true;
                                    }
                                }
                            }
                        }
                        if send_button(ui, t, &self.words.send, empty || self.disabled, later).clicked() {
                            out.send = true;
                        }
                    });
                });
            });
    }

    /// The emoji picker over the composer, its pick going in at the caret as it was.
    fn emoji_popup(
        &mut self,
        ui: &Ui,
        t: &Tokens,
        trigger: &Response,
        held: &mut Held,
        field_id: Id,
        out: &mut MessageComposerResponse,
    ) {
        let _ = t;
        let area = egui::Area::new(self.id.with("emoji"))
            .order(egui::Order::Foreground)
            .pivot(egui::Align2::LEFT_BOTTOM)
            .fixed_pos(trigger.rect.left_top() - vec2(0.0, 4.0))
            .show(ui.ctx(), |ui| {
                super::popup_frame(&tokens(ui.ctx())).show(ui, |ui| EmojiPicker::new(self.id.with("picker")).show(ui))
            });
        let picked = area.inner.inner;
        if let Some((emoji, _)) = picked.picked {
            let (start, end) = held.selection.unwrap_or((char_len(self.text), char_len(self.text)));
            *self.text = format!(
                "{}{}{}",
                char_slice(self.text, 0, start),
                emoji,
                char_slice(self.text, end, usize::MAX)
            );
            let at = start + emoji.chars().count();
            held.selection = Some((at, at));
            held.emoji = false;
            set_selection(ui, field_id, at, at);
            out.changed = true;
        }
        let pressed_outside = ui.input(|i| i.pointer.any_pressed())
            && ui
                .input(|i| i.pointer.interact_pos())
                .is_some_and(|at| !area.response.rect.contains(at) && !trigger.rect.contains(at));
        if picked.close || pressed_outside {
            held.emoji = false;
        }
    }
}

/// A button of the composer's toolbar or row, as the web's `MessageComposerAction`: 28 round, its
/// icon 16 in `muted-foreground`; hovered on `hover` in `foreground`, pressed in `foreground`.
/// Pass it to [`MessageComposer::actions`] for more actions after the mention button.
pub fn composer_action(ui: &mut Ui, icon: Icon, label: &str, pressed: bool, enabled: bool) -> Response {
    let t = tokens(ui.ctx());
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(vec2(28.0, 28.0), sense);
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, enabled, pressed, label));
    let hot = enabled && response.hovered();
    if hot {
        ui.painter().circle_filled(rect.center(), 14.0, t.color("hover"));
    }
    let ink = if hot || pressed {
        t.color("foreground")
    } else {
        t.color("muted-foreground")
    };
    icons::paint(ui.painter(), rect.center(), icon, 16.0, super::dim(ink, enabled));
    super::focus_ring(ui.painter(), &t, rect, CornerRadius::same(14), &response);
    response.on_hover_text(label)
}

/// Add: 28 round on `secondary`, a plus 16 in `muted-foreground`.
fn add_button(ui: &mut Ui, t: &Tokens, label: &str, enabled: bool) -> Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(vec2(28.0, 28.0), sense);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, label));
    ui.painter().circle_filled(rect.center(), 14.0, t.color("secondary"));
    let ink = if enabled && response.hovered() {
        t.color("foreground")
    } else {
        t.color("muted-foreground")
    };
    icons::paint(ui.painter(), rect.center(), Icon::Plus, 16.0, super::dim(ink, enabled));
    super::focus_ring(ui.painter(), t, rect, CornerRadius::same(14), &response);
    response.on_hover_text(label)
}

/// Send: 28 round, its arrow 16; on `primary` with something to send, `faint` with no ground and
/// shut while empty. Beside the chevron, only its start is round.
fn send_button(ui: &mut Ui, t: &Tokens, label: &str, shut: bool, paired: bool) -> Response {
    let sense = if shut { Sense::hover() } else { Sense::click() };
    let (rect, response) = ui.allocate_exact_size(vec2(28.0, 28.0), sense);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, !shut, label));
    let corners = if paired {
        CornerRadius {
            nw: 14,
            sw: 14,
            ne: 0,
            se: 0,
        }
    } else {
        CornerRadius::same(14)
    };
    let ink = if shut {
        t.color("faint")
    } else {
        let ground = if response.hovered() {
            t.color_at("primary", 0.9)
        } else {
            t.color("primary")
        };
        ui.painter().rect_filled(rect, corners, ground);
        t.color("primary-foreground")
    };
    icons::paint(ui.painter(), rect.center(), Icon::SendHorizontal, 16.0, ink);
    super::focus_ring(ui.painter(), t, rect, corners, &response);
    response.on_hover_text(label)
}

/// The chevron beside Send: 28 tall, its end round, ruled from Send in `primary-foreground` at 25
/// percent; `faint` with no ground while there is nothing to send.
fn later_button(ui: &mut Ui, t: &Tokens, label: &str, empty: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(4.0 + 14.0 + 6.0, 28.0), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    let corners = CornerRadius {
        nw: 0,
        sw: 0,
        ne: 14,
        se: 14,
    };
    let ink = if empty {
        t.color("faint")
    } else {
        let ground = if response.hovered() {
            t.color_at("primary", 0.9)
        } else {
            t.color("primary")
        };
        ui.painter().rect_filled(rect, corners, ground);
        ui.painter().vline(
            rect.left() + 0.5,
            rect.y_range(),
            Stroke::new(1.0, t.color("primary-foreground").gamma_multiply(0.25)),
        );
        t.color("primary-foreground")
    };
    icons::paint(
        ui.painter(),
        pos2(rect.left() + 4.0 + 7.0, rect.center().y),
        Icon::ChevronDown,
        14.0,
        ink,
    );
    super::focus_ring(ui.painter(), t, rect, corners, &response);
    response.on_hover_text(label)
}

/// A rule 1 wide and 16 tall between two groups, 4 either side.
fn group_rule(ui: &mut Ui, t: &Tokens) {
    let (rect, _) = ui.allocate_exact_size(vec2(9.0, 28.0), Sense::hover());
    ui.painter().vline(
        rect.center().x,
        (rect.center().y - 8.0)..=(rect.center().y + 8.0),
        Stroke::new(1.0, t.color("border")),
    );
}

/// How many groups the toolbar has room for in `room`, the rest behind More: each group its
/// buttons 28 and 2 apart, a 9 rule before every group but the first, 2 between pieces.
fn fit_groups(room: f32) -> usize {
    let width = |index: usize| {
        let buttons = GROUPS[index].len() as f32;
        let rule = if index > 0 { 9.0 + 2.0 } else { 0.0 };
        rule + buttons * 28.0 + (buttons - 1.0) * 2.0
    };
    let more = 9.0 + 2.0 + 28.0;
    let all: f32 = (0..GROUPS.len()).map(|i| width(i) + 2.0).sum();
    if all <= room {
        return GROUPS.len();
    }
    let mut used = 0.0;
    for index in 0..GROUPS.len() {
        let next = used + width(index) + 2.0;
        if next + more > room {
            return index;
        }
        used = next;
    }
    GROUPS.len()
}

fn text_width(ui: &Ui, t: &Tokens, text: &str) -> f32 {
    ui.fonts_mut(|f| {
        f.layout_no_wrap(text.to_owned(), TextRole::Body.font(t), Color32::WHITE)
            .size()
            .x
    })
}

/// The `@` of a mention being typed just before `caret`: one that opens a mention, followed by
/// a handle's characters only.
fn typed_mention(text: &str, caret: usize) -> Option<usize> {
    let chars: Vec<char> = text.chars().collect();
    let mut at = caret.min(chars.len());
    while at > 0 {
        let c = chars[at - 1];
        if c == '@' {
            let before = at.checked_sub(2).map(|i| chars[i]);
            return crate::mentions::opens(before).then_some(at - 1);
        }
        if !crate::mentions::handle_char(c) {
            return None;
        }
        at -= 1;
    }
    None
}

fn char_len(text: &str) -> usize {
    text.chars().count()
}

/// The characters from `start` to `end` (clamped) of `text`.
fn char_slice(text: &str, start: usize, end: usize) -> String {
    text.chars().skip(start).take(end.saturating_sub(start)).collect()
}

/// Puts the text's selection from `start` to `end`, by characters, and the focus in it.
fn set_selection(ui: &Ui, field_id: Id, start: usize, end: usize) {
    let mut state = egui::text_edit::TextEditState::load(ui.ctx(), field_id).unwrap_or_default();
    state
        .cursor
        .set_char_range(Some(CCursorRange::two(CCursor::new(start), CCursor::new(end))));
    state.store(ui.ctx(), field_id);
    ui.memory_mut(|m| m.request_focus(field_id));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_group_fits_a_wide_toolbar_and_the_last_go_behind_more() {
        assert_eq!(fit_groups(1000.0), 3);
        // the text group alone, then More
        assert_eq!(fit_groups(4.0 * 28.0 + 3.0 * 2.0 + 2.0 + 39.0), 1);
        assert_eq!(fit_groups(20.0), 0);
    }

    #[test]
    fn an_at_opens_a_mention_after_a_space_only() {
        assert_eq!(typed_mention("hi @ad", 6), Some(3));
        assert_eq!(typed_mention("mail@ad", 7), None);
        assert_eq!(typed_mention("@", 1), Some(0));
        assert_eq!(typed_mention("hi @ad x", 8), None);
    }
}
