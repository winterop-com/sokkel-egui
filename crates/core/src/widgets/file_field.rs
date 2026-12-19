//! A field that takes files, after sokkel-ui's `FileField`, and the files it holds listed as
//! cards, after sokkel-ui's `AttachmentList`.

use std::path::PathBuf;
use std::sync::Arc;

use egui::{Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

use super::{Button, ButtonSize, ButtonVariant, Field, format_size};
use crate::{Icon, TextRole, Weight, icons, tokens};

/// A file the person picked or dropped: its name and size, and where its bytes are.
#[derive(Clone, Debug, PartialEq)]
pub struct PickedFile {
    pub name: String,
    /// Its size in bytes.
    pub size: u64,
    /// Where it is on the disk, for a file picked or dropped from there.
    pub path: Option<PathBuf>,
    /// Its bytes, for a file that came with them (dropped on a web page, or made by the app).
    pub bytes: Option<Arc<[u8]>>,
}

impl PickedFile {
    /// A file on the disk, as a picker hands it back: its name and size read from there.
    pub fn from_path(path: impl Into<PathBuf>) -> Self {
        let path = path.into();
        let name = path
            .file_name()
            .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
        let size = std::fs::metadata(&path).map_or(0, |meta| meta.len());
        Self {
            name,
            size,
            path: Some(path),
            bytes: None,
        }
    }

    /// A file that came with its bytes and no place on the disk: dropped on a web page, or made
    /// by the app. Its size is its bytes'.
    pub fn from_bytes(name: impl Into<String>, bytes: impl Into<Arc<[u8]>>) -> Self {
        let bytes: Arc<[u8]> = bytes.into();
        Self {
            name: name.into(),
            size: bytes.len() as u64,
            path: None,
            bytes: Some(bytes),
        }
    }

    /// A file dropped on the window, its bytes read as it lands. Native only: a browser hands a
    /// dropped file's bytes over later, so on the web [`FileField`] reads them itself and takes
    /// the file once they are in, as [`PickedFile::from_bytes`].
    #[cfg(not(target_arch = "wasm32"))]
    pub fn from_dropped(file: &dyn egui::DroppedFile) -> Self {
        let path = file.path().to_path_buf();
        let name = path
            .file_name()
            .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
        let bytes: Option<Arc<[u8]>> = file.bytes().ok().map(Into::into);
        let size = bytes.as_ref().map_or_else(
            || std::fs::metadata(&path).map_or(0, |meta| meta.len()),
            |bytes| bytes.len() as u64,
        );
        Self {
            name,
            size,
            path: Some(path),
            bytes,
        }
    }

    /// Its bytes, from memory or read from the disk.
    pub fn read(&self) -> std::io::Result<Vec<u8>> {
        match (&self.bytes, &self.path) {
            (Some(bytes), _) => Ok(bytes.to_vec()),
            (None, Some(path)) => std::fs::read(path),
            (None, None) => Err(std::io::Error::new(std::io::ErrorKind::NotFound, "no bytes")),
        }
    }
}

/// What a file field takes, as the web's `accept`, `types`, `maxSize` and `maxFiles`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileLimits {
    /// Extensions (`.csv`) and MIME families (`image/*`); any file with none.
    pub accept: Vec<String>,
    /// The accepted types as said, such as `CSV, TSV or JSON`; named from `accept` when none.
    pub types: Option<String>,
    pub max_size: Option<u64>,
    pub max_files: Option<usize>,
}

impl FileLimits {
    /// The extensions `accept` lists, without their dot, as a picker's filter takes them.
    pub fn extensions(&self) -> Vec<String> {
        self.accept
            .iter()
            .filter_map(|part| part.trim().strip_prefix('.').map(str::to_lowercase))
            .collect()
    }

    /// The accepted types as a reader names them, as the web's `typeNames`: an extension or a
    /// type's subtype in capitals, a family as `image files`, each once, joined by "or".
    pub fn types_said(&self) -> Option<String> {
        if let Some(types) = &self.types {
            return Some(types.clone());
        }
        let mut names: Vec<String> = Vec::new();
        for part in &self.accept {
            let part = part.trim().to_lowercase();
            let name = if let Some(extension) = part.strip_prefix('.') {
                extension.to_uppercase()
            } else if let Some(family) = part.strip_suffix("/*") {
                format!("{family} files")
            } else {
                part.split('/')
                    .nth(1)
                    .unwrap_or(&part)
                    .trim_start_matches("x-")
                    .to_uppercase()
            };
            if !names.contains(&name) {
                names.push(name);
            }
        }
        match names.len() {
            0 => None,
            1 => Some(names.remove(0)),
            2 => Some(format!("{} or {}", names[0], names[1])),
            _ => {
                let last = names.pop().unwrap_or_default();
                Some(format!("{}, or {last}", names.join(", ")))
            }
        }
    }

    /// Whether a file's name matches `accept`, as the web's `accepts` (a native file has no type
    /// to match a family by, so a family takes it by its extension's family when known).
    pub(crate) fn accepts(&self, file: &PickedFile) -> bool {
        if self.accept.is_empty() {
            return true;
        }
        let name = file.name.to_lowercase();
        self.accept.iter().any(|part| {
            let part = part.trim().to_lowercase();
            if part.starts_with('.') {
                name.ends_with(&part)
            } else if let Some(family) = part.strip_suffix("/*") {
                family_of(&name) == Some(family)
            } else {
                false
            }
        })
    }

    /// The limits said in one line under the zone, starting with a capital, as the web's
    /// `limitsText`: "CSV or YAML · up to 10.0 MB each · at most 5 files".
    pub fn said(&self, words: &FileFieldWords) -> String {
        let many = self.max_files != Some(1);
        let parts: Vec<String> = [
            self.types_said(),
            self.max_size.map(|size| {
                let limit = format_size(size);
                if many {
                    words.size_limit_each.replace("{}", &limit)
                } else {
                    words.size_limit.replace("{}", &limit)
                }
            }),
            self.max_files.map(|most| {
                if most == 1 {
                    words.one_file.clone()
                } else {
                    words.count_limit.replace("{}", &most.to_string())
                }
            }),
        ]
        .into_iter()
        .flatten()
        .filter(|part| !part.is_empty())
        .collect();
        let line = parts.join(" \u{b7} ");
        let mut chars = line.chars();
        match chars.next() {
            Some(first) => first.to_uppercase().chain(chars).collect(),
            None => line,
        }
    }
}

/// The files dropped on the window this frame, their bytes read from the disk as they land; none
/// when `take` is false (the widget `id` takes no files now).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn dropped_files(ctx: &egui::Context, _id: egui::Id, take: bool) -> Vec<PickedFile> {
    if !take {
        return Vec::new();
    }
    ctx.input(|i| {
        i.raw
            .dropped_files
            .iter()
            .map(|file| PickedFile::from_dropped(file.as_ref()))
            .collect()
    })
}

/// The files dropped on the page whose bytes the browser has handed over since the last frame. A
/// browser reads a dropped file only asynchronously and keeps its path to itself, so each file
/// dropped while `take` holds is read in the background into the widget `id`'s inbox and handed
/// back, with its bytes and no path, on the frame after it is in; a file the browser cannot read
/// is not handed back.
#[cfg(target_arch = "wasm32")]
pub(crate) fn dropped_files(ctx: &egui::Context, id: egui::Id, take: bool) -> Vec<PickedFile> {
    type Inbox = Arc<std::sync::Mutex<Vec<PickedFile>>>;
    let inbox: Inbox = ctx.data_mut(|data| data.get_temp_mut_or_default::<Inbox>(id.with("dropped")).clone());
    #[cfg(target_os = "unknown")]
    for file in ctx.input(|i| if take { i.raw.dropped_files.clone() } else { Vec::new() }) {
        let (ctx, inbox) = (ctx.clone(), inbox.clone());
        wasm_bindgen_futures::spawn_local(async move {
            let name = file.path().to_string_lossy().into_owned();
            if let Ok(bytes) = file.bytes_async().await {
                if let Ok(mut inbox) = inbox.lock() {
                    inbox.push(PickedFile::from_bytes(name, bytes));
                }
                ctx.request_repaint();
            }
        });
    }
    inbox
        .lock()
        .map(|mut inbox| std::mem::take(&mut *inbox))
        .unwrap_or_default()
}

/// A file's family by its extension, for an `image/*` in `accept`.
fn family_of(name: &str) -> Option<&'static str> {
    let extension = name.rsplit('.').next()?;
    match extension {
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "svg" | "avif" | "bmp" => Some("image"),
        "mp3" | "wav" | "ogg" | "flac" | "m4a" | "aac" => Some("audio"),
        "mp4" | "webm" | "mov" | "mkv" => Some("video"),
        "txt" | "csv" | "tsv" | "md" | "html" | "css" => Some("text"),
        _ => None,
    }
}

/// Why a file was not taken, as the web's `RefusalReason`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefusalReason {
    Type,
    Size,
    Count,
}

/// A file a field did not take, and why.
#[derive(Clone, Debug, PartialEq)]
pub struct FileRefusal {
    pub file: PickedFile,
    pub reason: RefusalReason,
}

/// The files `list` that `limits` take, with `held` files held already, and the ones refused, as
/// the web's `checkFiles`: a file of another type, then one too large, then one past the count.
pub fn check_files(
    list: impl IntoIterator<Item = PickedFile>,
    limits: &FileLimits,
    held: usize,
) -> (Vec<PickedFile>, Vec<FileRefusal>) {
    let mut taken = Vec::new();
    let mut refused = Vec::new();
    for file in list {
        let reason = if !limits.accepts(&file) {
            Some(RefusalReason::Type)
        } else if limits.max_size.is_some_and(|most| file.size > most) {
            Some(RefusalReason::Size)
        } else if limits.max_files.is_some_and(|most| held + taken.len() >= most) {
            Some(RefusalReason::Count)
        } else {
            None
        };
        match reason {
            None => taken.push(file),
            Some(reason) => refused.push(FileRefusal { file, reason }),
        }
    }
    (taken, refused)
}

/// The words a file field says, `{}` where a value goes.
#[derive(Clone, Debug)]
pub struct FileFieldWords {
    /// The button that opens the picker, for one file and for several.
    pub choose_one: String,
    pub choose_many: String,
    /// What the zone says it takes, for one file and for several.
    pub drop_one: String,
    pub drop_many: String,
    /// Said over the zone while files are dragged over the window.
    pub dropping: String,
    pub size_limit: String,
    pub size_limit_each: String,
    pub one_file: String,
    pub count_limit: String,
    /// A file of a type not taken, `{}` the types.
    pub wrong_type: String,
    /// A file larger than the limit: its size, then the limit.
    pub too_large: String,
    /// A file past the count, `{}` the limit, for one file and for several.
    pub too_many_one: String,
    pub too_many: String,
    /// The button that forgets a refused file.
    pub dismiss: String,
    /// The button that takes a file off the list.
    pub remove: String,
}

impl Default for FileFieldWords {
    fn default() -> Self {
        Self {
            choose_one: "Choose a file".into(),
            choose_many: "Choose files".into(),
            drop_one: "Drop a file here".into(),
            drop_many: "Drop files here".into(),
            dropping: "Drop to add".into(),
            size_limit: "up to {}".into(),
            size_limit_each: "up to {} each".into(),
            one_file: "one file".into(),
            count_limit: "at most {} files".into(),
            wrong_type: "wrong type: {} only".into(),
            too_large: "too large: {}, at most {}".into(),
            too_many_one: "too many: at most {} file".into(),
            too_many: "too many: at most {} files".into(),
            dismiss: "Dismiss {}".into(),
            remove: "Remove {}".into(),
        }
    }
}

impl FileFieldWords {
    /// Why a file was refused, said as the field says it, as the web's `refusalText`.
    pub fn refusal(&self, refusal: &FileRefusal, limits: &FileLimits) -> String {
        match refusal.reason {
            RefusalReason::Type => self.wrong_type.replace("{}", &limits.types_said().unwrap_or_default()),
            RefusalReason::Size => self
                .too_large
                .replacen("{}", &format_size(refusal.file.size), 1)
                .replacen("{}", &format_size(limits.max_size.unwrap_or(0)), 1),
            RefusalReason::Count => {
                let most = limits.max_files.unwrap_or(0);
                let said = if most == 1 { &self.too_many_one } else { &self.too_many };
                said.replace("{}", &most.to_string())
            }
        }
    }
}

/// The files a field holds and the ones it refused, held by the app between frames.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileFieldState {
    pub files: Vec<PickedFile>,
    pub refused: Vec<FileRefusal>,
}

impl FileFieldState {
    /// Files picked or dropped, checked against `limits`: those taken are added (in place of the
    /// one held, for a field of one file), the refused said until dismissed or the next come.
    /// True when the files held changed.
    pub fn add(&mut self, limits: &FileLimits, list: Vec<PickedFile>) -> bool {
        if list.is_empty() {
            return false;
        }
        let many = limits.max_files != Some(1);
        let (taken, refused) = check_files(list, limits, if many { self.files.len() } else { 0 });
        self.refused = refused;
        if taken.is_empty() {
            return false;
        }
        if many {
            self.files.extend(taken);
        } else {
            self.files = taken;
        }
        true
    }
}

/// What a file field did this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FileFieldResponse {
    /// Choose was pressed, or the zone: the app opens its picker and hands what is picked to
    /// [`FileFieldState::add`].
    pub choose: bool,
    /// The files held changed: some were dropped and taken, or one removed.
    pub changed: bool,
}

/// A field that takes files, as sokkel-ui's `FileField`: in a `Field` with its label and
/// description, a dashed zone on the field's ground with the cloud, what it takes and its limits,
/// and Choose at its end; a press on the zone or Choose asks the app's picker (egui has none of its
/// own), and files dropped on the window while it shows are checked and taken. A file that breaks
/// a limit is said under the zone with why until it is dismissed; the files taken are listed under
/// that as cards with their size and a remove button.
pub struct FileField<'a> {
    id: egui::Id,
    label: String,
    description: Option<String>,
    error: Option<String>,
    limits: &'a FileLimits,
    state: &'a mut FileFieldState,
    words: FileFieldWords,
}

impl<'a> FileField<'a> {
    pub fn new(
        id: impl std::hash::Hash + std::fmt::Debug,
        label: impl Into<String>,
        limits: &'a FileLimits,
        state: &'a mut FileFieldState,
    ) -> Self {
        Self {
            id: egui::Id::unique(("sokkel-file-field", id)),
            label: label.into(),
            description: None,
            error: None,
            limits,
            state,
            words: FileFieldWords::default(),
        }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn error(mut self, error: Option<String>) -> Self {
        self.error = error;
        self
    }

    pub fn words(mut self, words: FileFieldWords) -> Self {
        self.words = words;
        self
    }

    pub fn show(self, ui: &mut Ui) -> FileFieldResponse {
        let t = tokens(ui.ctx());
        let mut out = FileFieldResponse::default();
        let many = self.limits.max_files != Some(1);
        // files dragged over the window, and those dropped on it, are the field's
        let over = ui.input(|i| !i.raw.hovered_files.is_empty());
        let dropped = dropped_files(ui.ctx(), self.id, true);
        if self.state.add(self.limits, dropped) {
            out.changed = true;
        }
        let note = self.limits.said(&self.words);
        let mut field = Field::new(&self.label);
        if let Some(description) = &self.description {
            field = field.description(description);
        }
        field.error(self.error.clone()).show(ui, |ui| {
            // the zone: padded 12, the cloud 20, the words, Choose at the end, 12 apart
            let width = ui.available_width();
            let choose = if many {
                &self.words.choose_many
            } else {
                &self.words.choose_one
            };
            let button = Button::new(choose).variant(ButtonVariant::Outline).size(ButtonSize::Sm);
            let button_size = t.density("control-sm");
            let title_line = t.text("sm").line_height;
            let help_line = t.text("help").line_height;
            let words_height = title_line + if note.is_empty() { 0.0 } else { help_line };
            let height = 12.0 + words_height.max(button_size) + 12.0;
            let (zone, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
            let response = ui.interact(zone, self.id.with("zone"), Sense::click());
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &self.label));
            let ground = if over {
                t.color_at("primary", 0.05)
            } else if response.hovered() {
                t.color("hover")
            } else {
                t.color("field")
            };
            let edge = if over {
                t.color("primary")
            } else {
                t.color("border-strong")
            };
            let radius = t.radius("control");
            ui.painter().rect_filled(zone, radius, ground);
            dashed(ui, zone.shrink(0.5), Stroke::new(1.0, edge));
            let middle = zone.center().y;
            icons::paint(
                ui.painter(),
                pos2(zone.left() + 12.0 + 10.0, middle),
                Icon::CloudUpload,
                20.0,
                if over {
                    t.color("primary")
                } else {
                    t.color("muted-foreground")
                },
            );
            let left = zone.left() + 12.0 + 20.0 + 12.0;
            let galley = ui
                .painter()
                .layout_no_wrap(choose.clone(), TextRole::Action.font(&t), t.color("foreground"));
            let button_width = galley.size().x + 2.0 * 10.0;
            let room = (zone.right() - 12.0 - button_width - 12.0 - left).max(1.0);
            let top = middle - words_height / 2.0;
            let said = if over {
                &self.words.dropping
            } else if many {
                &self.words.drop_many
            } else {
                &self.words.drop_one
            };
            let title = egui::WidgetText::from(
                TextRole::Body
                    .rich(&t, said)
                    .variation("wght", t.weight(Weight::Medium)),
            )
            .into_galley(ui, Some(egui::TextWrapMode::Truncate), room, TextRole::Body.font(&t));
            ui.painter().galley(
                pos2(left, top + (title_line - title.size().y) / 2.0),
                title,
                t.color("foreground"),
            );
            if !note.is_empty() {
                let help = egui::WidgetText::from(TextRole::Help.rich(&t, &note)).into_galley(
                    ui,
                    Some(egui::TextWrapMode::Truncate),
                    room,
                    TextRole::Help.font(&t),
                );
                ui.painter().galley(
                    pos2(left, top + title_line + (help_line - help.size().y) / 2.0),
                    help,
                    t.color("muted-foreground"),
                );
            }
            let place = Rect::from_min_size(
                pos2(zone.right() - 12.0 - button_width, middle - button_size / 2.0),
                vec2(button_width, button_size),
            );
            let pressed = ui.put(place, button).clicked();
            if pressed || response.clicked() {
                out.choose = true;
            }
        });
        // the refused, each with why and a way to dismiss it
        let mut dismissed = None;
        for (at, refusal) in self.state.refused.iter().enumerate() {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                ui.label(icons::rich(Icon::CircleAlert, 14.0).color(t.color("critical-ink")));
                let width = (ui.available_width() - 8.0 - 24.0).max(1.0);
                let mut job = egui::text::LayoutJob::default();
                TextRole::Help
                    .rich(&t, &refusal.file.name)
                    .variation("wght", t.weight(Weight::Medium))
                    .color(t.color("foreground"))
                    .append_to(&mut job, ui.style(), egui::FontSelection::Default, egui::Align::Center);
                TextRole::Help
                    .rich(&t, format!(" {}", self.words.refusal(refusal, self.limits)))
                    .color(t.color("critical-ink"))
                    .append_to(&mut job, ui.style(), egui::FontSelection::Default, egui::Align::Center);
                job.wrap.max_width = width;
                ui.add(egui::Label::new(job).wrap());
                let said = self.words.dismiss.replace("{}", &refusal.file.name);
                if ui.add(super::IconButton::new(Icon::X, said).xs().glyph(14.0)).clicked() {
                    dismissed = Some(at);
                }
            });
        }
        if let Some(at) = dismissed {
            self.state.refused.remove(at);
        }
        if !self.state.files.is_empty() {
            ui.add_space(8.0);
            let listed: Vec<AttachmentFile> = self
                .state
                .files
                .iter()
                .map(|file| AttachmentFile::new(&file.name).detail(format_size(file.size)))
                .collect();
            let removed = AttachmentList::new(&listed)
                .removable(true)
                .remove_word(&self.words.remove)
                .show(ui);
            if let Some(at) = removed {
                self.state.files.remove(at);
                out.changed = true;
            }
        }
        out
    }
}

/// A rectangle's edge drawn dashed, 4 on and 3 off, as a CSS dashed border.
fn dashed(ui: &Ui, rect: Rect, stroke: Stroke) {
    let points = [
        rect.left_top(),
        rect.right_top(),
        rect.right_bottom(),
        rect.left_bottom(),
        rect.left_top(),
    ];
    ui.painter().extend(egui::Shape::dashed_line(&points, stroke, 4.0, 3.0));
}

/// A file in an attachment list: its name, a detail under it (its size) and its icon, or the
/// picture an image shows in its place (the web's `image`).
#[derive(Clone, Debug)]
pub struct AttachmentFile {
    pub name: String,
    pub detail: Option<String>,
    pub icon: Icon,
    /// The picture's texture and its size in pixels, cut to the tile's square.
    pub picture: Option<(egui::TextureId, egui::Vec2)>,
}

impl AttachmentFile {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            detail: None,
            icon: Icon::FileText,
            picture: None,
        }
    }

    /// The picture in the tile in place of the icon, as an image's.
    pub fn picture(mut self, texture: &egui::TextureHandle) -> Self {
        self.picture = Some((texture.id(), texture.resolution_vec2()));
        self
    }

    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = icon;
        self
    }
}

/// Files as cards in a row that wraps, 8 apart, as sokkel-ui's `AttachmentList`: each on the card
/// with its edge, a square of `muted` with the file's icon (or its picture), its name at medium
/// weight over its detail in the help's muted, and a remove button when `removable`. In the `md`
/// size the square is 40, 8 in, the name in the body's type; `small`, as the web's `sm`, 32, 6 in,
/// 10 to the name in the help's. At least 160 wide, as wide as its name, never wider than the row.
pub struct AttachmentList<'a> {
    files: &'a [AttachmentFile],
    removable: bool,
    remove: String,
    small: bool,
    end: bool,
}

impl<'a> AttachmentList<'a> {
    pub fn new(files: &'a [AttachmentFile]) -> Self {
        Self {
            files,
            removable: false,
            remove: FileFieldWords::default().remove,
            small: false,
            end: false,
        }
    }

    /// The web's `size="sm"`: a 32 square 6 in, the name in the help's type.
    pub fn small(mut self, small: bool) -> Self {
        self.small = small;
        self
    }

    /// The row against its end, as a message aligned to the end holds its files.
    pub fn end(mut self, end: bool) -> Self {
        self.end = end;
        self
    }

    /// Each card with a button that takes it off, as the web's `onRemove`.
    pub fn removable(mut self, removable: bool) -> Self {
        self.removable = removable;
        self
    }

    /// The remove button's name, `{}` the file's.
    pub fn remove_word(mut self, word: impl Into<String>) -> Self {
        self.remove = word.into();
        self
    }

    /// Draws the cards; the place of the one whose remove button was pressed.
    pub fn show(self, ui: &mut Ui) -> Option<usize> {
        let t = tokens(ui.ctx());
        let mut removed = None;
        let (inset, square, gap, role) = if self.small {
            (6.0, 32.0, 10.0, TextRole::Help)
        } else {
            (8.0, 40.0, 8.0, TextRole::Body)
        };
        let layout = if self.end {
            egui::Layout::right_to_left(egui::Align::Center).with_main_wrap(true)
        } else {
            egui::Layout::left_to_right(egui::Align::Center).with_main_wrap(true)
        };
        // as `horizontal_wrapped`: the row as tall as its cards, not the room left under it
        ui.allocate_ui_with_layout(vec2(ui.available_width(), 0.0), layout, |ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
            // against the end the row is laid from its end, so the files are taken last first
            let order: Vec<usize> = if self.end {
                (0..self.files.len()).rev().collect()
            } else {
                (0..self.files.len()).collect()
            };
            for at in order {
                let file = &self.files[at];
                let name_text =
                    || egui::WidgetText::from(role.rich(&t, &file.name).variation("wght", t.weight(Weight::Medium)));
                // measured in the face it is drawn in, at medium weight
                let name_width = name_text()
                    .into_galley(ui, Some(egui::TextWrapMode::Extend), f32::INFINITY, role.font(&t))
                    .size()
                    .x
                    .ceil();
                let detail_width = file.detail.as_ref().map_or(0.0, |detail| {
                    ui.painter()
                        .layout_no_wrap(detail.clone(), TextRole::Help.font(&t), t.color("foreground"))
                        .size()
                        .x
                });
                let action = if self.removable { 8.0 + 24.0 } else { 0.0 };
                let width = (inset + square + gap + name_width.max(detail_width) + action + inset)
                    .max(160.0)
                    .min(ui.available_width().max(160.0));
                let (card, _) = ui.allocate_exact_size(vec2(width, inset + square + inset), Sense::hover());
                let painter = ui.painter();
                painter.rect(
                    card,
                    t.radius("surface"),
                    t.color("card"),
                    Stroke::new(1.0, t.color("border")),
                    StrokeKind::Inside,
                );
                let media = Rect::from_min_size(card.min + vec2(inset, inset), vec2(square, square));
                painter.rect_filled(media, t.radius("lg"), t.color("muted"));
                match file.picture {
                    Some((texture, size)) if size.x > 0.0 && size.y > 0.0 => {
                        // the picture cut to the square from its middle, as `object-cover`
                        let side = size.x.min(size.y);
                        let uv = Rect::from_center_size(pos2(0.5, 0.5), vec2(side / size.x, side / size.y));
                        egui::Image::new((texture, media.size()))
                            .uv(uv)
                            .corner_radius(t.radius("lg"))
                            .paint_at(ui, media);
                    }
                    _ => icons::paint(painter, media.center(), file.icon, 16.0, t.color("foreground")),
                }
                let left = media.right() + gap;
                let room = (card.right() - inset - action - left).max(1.0);
                let name = name_text().into_galley(ui, Some(egui::TextWrapMode::Truncate), room, role.font(&t));
                let detail = file.detail.as_ref().map(|detail| {
                    egui::WidgetText::from(TextRole::Help.rich(&t, detail)).into_galley(
                        ui,
                        Some(egui::TextWrapMode::Truncate),
                        room,
                        TextRole::Help.font(&t),
                    )
                });
                let tall = name.size().y + detail.as_ref().map_or(0.0, |d| 2.0 + d.size().y);
                let mut y = card.center().y - tall / 2.0;
                let name_height = name.size().y;
                ui.painter().galley(pos2(left, y), name, t.color("card-foreground"));
                y += name_height + 2.0;
                if let Some(detail) = detail {
                    ui.painter().galley(pos2(left, y), detail, t.color("muted-foreground"));
                }
                if self.removable {
                    let spot =
                        Rect::from_center_size(pos2(card.right() - inset - 12.0, card.center().y), vec2(24.0, 24.0));
                    let said = self.remove.replace("{}", &file.name);
                    let pressed = ui
                        .put(spot, super::IconButton::new(Icon::X, said).xs().glyph(16.0))
                        .clicked();
                    if pressed {
                        removed = Some(at);
                    }
                }
            }
        });
        removed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(name: &str, size: u64) -> PickedFile {
        PickedFile {
            name: name.into(),
            size,
            path: None,
            bytes: None,
        }
    }

    #[test]
    fn files_are_checked_as_the_web_checks_them() {
        let limits = FileLimits {
            accept: vec![".csv".into(), ".json".into()],
            types: Some("CSV or JSON".into()),
            max_size: Some(1000),
            max_files: Some(1),
        };
        let (taken, refused) = check_files(
            [
                file("a.csv", 10),
                file("b.png", 10),
                file("c.json", 5000),
                file("d.CSV", 1),
            ],
            &limits,
            0,
        );
        assert_eq!(taken, [file("a.csv", 10)]);
        let reasons: Vec<RefusalReason> = refused.iter().map(|one| one.reason).collect();
        assert_eq!(
            reasons,
            [RefusalReason::Type, RefusalReason::Size, RefusalReason::Count]
        );
        let words = FileFieldWords::default();
        assert_eq!(words.refusal(&refused[1], &limits), "too large: 5.0 KB, at most 1.0 KB");
        assert_eq!(limits.said(&words), "CSV or JSON \u{b7} up to 1.0 KB \u{b7} one file");
    }

    #[test]
    fn a_file_with_bytes_is_sized_by_them_and_read_from_them() {
        let file = PickedFile::from_bytes("runs.csv", b"job,state\n".to_vec());
        assert_eq!(file.name, "runs.csv");
        assert_eq!(file.size, 10);
        assert_eq!(file.path, None);
        assert_eq!(file.read().unwrap(), b"job,state\n");
    }

    #[test]
    fn the_types_are_named_from_accept() {
        let limits = FileLimits {
            accept: vec![".csv".into(), "text/csv".into(), "image/*".into()],
            ..Default::default()
        };
        assert_eq!(limits.types_said().as_deref(), Some("CSV or image files"));
        assert_eq!(limits.extensions(), ["csv"]);
    }
}
