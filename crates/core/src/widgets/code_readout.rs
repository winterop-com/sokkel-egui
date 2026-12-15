//! A short code shown to be read out or typed by hand elsewhere, after sokkel-ui's `CodeReadout`.

use egui::{Frame, Layout, Margin, Response, Sense, Stroke, Ui, UiBuilder, Widget, pos2, vec2};

use crate::{Catalog, Icon, TextRole, Weight, tokens};

/// The words a read-out code says: the word for a code that no longer works, and its copy
/// button's, which keep the copy button's own ids.
#[derive(Clone, Debug)]
pub struct CodeReadoutWords {
    /// Beside the label once the code no longer works (`codeReadout.expired`).
    pub expired: String,
    /// The copy button's name (`copyButton.copy`).
    pub copy: String,
    /// The copy button's name once it has copied (`copyButton.copied`).
    pub copied: String,
}

impl Default for CodeReadoutWords {
    fn default() -> Self {
        Self {
            expired: "Expired".into(),
            copy: "Copy".into(),
            copied: "Copied".into(),
        }
    }
}

impl CodeReadoutWords {
    /// The words under their message ids in `catalog`, English where it lacks them.
    pub fn from_catalog(catalog: &Catalog) -> Self {
        let english = Self::default();
        Self {
            expired: catalog.word("codeReadout.expired", &english.expired),
            copy: catalog.word("copyButton.copy", &english.copy),
            copied: catalog.word("copyButton.copied", &english.copied),
        }
    }
}

/// How large a read-out code is drawn, as the web's `size`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CodeReadoutSize {
    /// `text.statistic`.
    #[default]
    Md,
    /// `text.statistic-hero`: the one thing on a screen to read out.
    Lg,
}

/// Where a read-out code stands, as the web's `variant`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CodeReadoutVariant {
    /// In whatever holds it.
    #[default]
    Plain,
    /// A card of its own, as a stat's tile is.
    Tile,
}

/// A code's characters in groups of `size` for reading by eye, as the web's `codeChunks`: one
/// group without a size, or when it is as long as the code.
pub fn code_chunks(code: &str, size: Option<usize>) -> Vec<String> {
    let characters: Vec<char> = code.chars().collect();
    match size {
        Some(size) if size >= 1 && size < characters.len() => {
            characters.chunks(size).map(|chunk| chunk.iter().collect()).collect()
        }
        _ => vec![code.to_owned()],
    }
}

/// A code as a screen reader should say it, as the web's `spokenCode`: one character at a time,
/// so `481226` is not read as a number.
pub fn spoken_code(code: &str) -> String {
    code.chars()
        .filter(|c| !c.is_whitespace())
        .map(String::from)
        .collect::<Vec<_>>()
        .join(" ")
}

/// A short code shown to be read out or typed by hand elsewhere, such as a pairing or a pickup
/// code, after sokkel-ui's `CodeReadout`: its label over it (text.xs in the muted ink, or the
/// label's text in the foreground ink as a tile), a button at the label row's end that copies it,
/// the code large in the code face with its letters spaced widest and, with `group`, set in groups
/// half a character apart that wrap between them, and a `note` under it. A screen reader hears it
/// one character at a time. `expired` draws a code that no longer works in the faint ink, without
/// the copy button, and says so beside the label. `Tile` makes it a card of its own.
#[must_use = "add it with `ui.add(...)`"]
pub struct CodeReadout {
    value: String,
    label: String,
    note: Option<String>,
    group: Option<usize>,
    expired: bool,
    copy: bool,
    size: CodeReadoutSize,
    variant: CodeReadoutVariant,
    words: Option<CodeReadoutWords>,
}

impl CodeReadout {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            note: None,
            group: None,
            expired: false,
            copy: true,
            size: CodeReadoutSize::Md,
            variant: CodeReadoutVariant::Plain,
            words: None,
        }
    }

    /// A line under the code: what to do with it, or how long it works.
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// The characters in groups of this many, as `481 226`.
    pub fn group(mut self, group: usize) -> Self {
        self.group = Some(group);
        self
    }

    /// The code no longer works: faint, without its copy button, the expired word by its label.
    pub fn expired(mut self, expired: bool) -> Self {
        self.expired = expired;
        self
    }

    /// A button that copies the code; on by default.
    pub fn copy(mut self, copy: bool) -> Self {
        self.copy = copy;
        self
    }

    pub fn size(mut self, size: CodeReadoutSize) -> Self {
        self.size = size;
        self
    }

    pub fn variant(mut self, variant: CodeReadoutVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn words(mut self, words: CodeReadoutWords) -> Self {
        self.words = Some(words);
        self
    }
}

impl Widget for CodeReadout {
    fn ui(self, ui: &mut Ui) -> Response {
        let t = tokens(ui.ctx());
        let tile = self.variant == CodeReadoutVariant::Tile;
        if !tile {
            return self.body(ui);
        }
        Frame::new()
            .fill(t.color("card"))
            .stroke(Stroke::new(1.0, t.color("border-strong")))
            .corner_radius(t.radius("surface"))
            .inner_margin(Margin::same(16))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                self.body(ui)
            })
            .inner
    }
}

impl CodeReadout {
    fn body(self, ui: &mut Ui) -> Response {
        let t = tokens(ui.ctx());
        let ctx = ui.ctx().clone();
        let words = self
            .words
            .clone()
            .unwrap_or_else(|| CodeReadoutWords::from_catalog(&Catalog::of(&ctx)));
        let tile = self.variant == CodeReadoutVariant::Tile;
        let id = ui.make_persistent_id(("code-readout", &self.value, &self.label));
        let width = ui.available_width();
        let top = ui.cursor().min;
        let mut bottom = top.y;
        // the label row: the label and the expired word 8 after it, wrapping, the copy button at
        // its end, 24 square and not adding to the row's height (the web's `-my-1`)
        let copies = self.copy && !self.expired;
        let button = if copies { t.density("control-xs") } else { 0.0 };
        let room = (width - if copies { button + 8.0 } else { 0.0 }).max(0.0);
        let xs = t.text("xs");
        let label_text = if tile {
            TextRole::Label.rich(&t, &self.label).color(t.color("foreground"))
        } else {
            xs.rich(&self.label).color(t.color("muted-foreground"))
        };
        let mut job = egui::text::LayoutJob::default();
        let style = ui.style().clone();
        label_text.append_to(&mut job, &style, egui::FontSelection::Default, egui::Align::BOTTOM);
        if self.expired {
            xs.rich(format!("\u{2002}\u{2009}{}", words.expired))
                .variation("wght", t.weight(Weight::Medium))
                .color(t.color("muted-foreground"))
                .append_to(&mut job, &style, egui::FontSelection::Default, egui::Align::BOTTOM);
        }
        job.wrap.max_width = room;
        let label = ui.fonts_mut(|f| f.layout_job(job));
        let label_rect = egui::Rect::from_min_size(top, label.size());
        ui.painter()
            .galley(label_rect.min, label.clone(), t.color("foreground"));
        let said_label = if self.expired {
            format!("{} {}", self.label, words.expired)
        } else {
            self.label.clone()
        };
        ui.interact(label_rect, id.with("label"), Sense::hover())
            .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &said_label));
        bottom = bottom.max(label_rect.bottom());
        if copies {
            let copied_id = id.with("copied");
            let copied_at: Option<f64> = ui.data(|d| d.get_temp(copied_id));
            let now = ui.input(|i| i.time);
            let copied = copied_at.is_some_and(|at| now - at < 1.5);
            let word = if copied { &words.copied } else { &words.copy };
            let spot = egui::Rect::from_center_size(
                pos2(top.x + width - button / 2.0, label_rect.center().y),
                vec2(button, button),
            );
            // a child that takes no room of the column, so the button overhangs the row as the web's
            // `-my-1` lets it
            let mut child = ui.new_child(UiBuilder::new().max_rect(spot));
            let hit =
                child.add(super::IconButton::new(if copied { Icon::Check } else { Icon::Copy }, word.clone()).xs());
            if hit.clicked() {
                ui.ctx().copy_text(self.value.clone());
                ui.data_mut(|d| d.insert_temp(copied_id, now));
            }
            if copied {
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(200));
            }
        }
        // the code: 4 under the row (8 in a tile), in the code face, spaced widest, its groups half
        // a character apart, wrapping between groups
        let role = match self.size {
            CodeReadoutSize::Md => TextRole::Statistic,
            CodeReadoutSize::Lg => TextRole::StatisticHero,
        };
        let spec = t.text(role.key());
        let font = crate::code_font(&ctx, &t, role);
        let ink = t.color(if self.expired { "faint" } else { "foreground" });
        let format = egui::TextFormat {
            font_id: font.clone(),
            line_height: Some(spec.line_height),
            extra_letter_spacing: 0.1 * font.size,
            color: ink,
            ..Default::default()
        };
        let chunks: Vec<_> = code_chunks(&self.value, self.group)
            .into_iter()
            .map(|chunk| {
                let mut job = crate::tabular_job(&ctx, &chunk, format.clone());
                job.wrap.max_width = f32::INFINITY;
                ui.fonts_mut(|f| f.layout_job(job))
            })
            .collect();
        let space = font.size / 2.0;
        let mut x = top.x;
        let mut y = bottom + if tile { 8.0 } else { 4.0 };
        let code_top = y;
        let line = spec.line_height;
        for (at, chunk) in chunks.iter().enumerate() {
            let w = chunk.size().x;
            if at > 0 && x + w > top.x + width {
                x = top.x;
                y += line;
            }
            ui.painter()
                .galley(pos2(x, y + (line - chunk.size().y) / 2.0), chunk.clone(), ink);
            x += w + space;
        }
        let code_rect = egui::Rect::from_min_max(pos2(top.x, code_top), pos2(top.x + width, y + line));
        let spoken = spoken_code(&self.value);
        ui.interact(code_rect, id.with("code"), Sense::hover())
            .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &spoken));
        bottom = code_rect.bottom();
        // the note under it, 4 apart: text.xs, or the help's text in a tile, in the muted ink
        if let Some(note) = &self.note {
            let text = if tile {
                TextRole::Help.rich(&t, note)
            } else {
                xs.rich(note)
            };
            let child = egui::Rect::from_min_max(pos2(top.x, bottom + 4.0), pos2(top.x + width, f32::INFINITY));
            let drawn = ui
                .scope_builder(
                    UiBuilder::new()
                        .max_rect(child)
                        .layout(Layout::top_down(egui::Align::Min)),
                    |ui| ui.add(egui::Label::new(text.color(t.color("muted-foreground"))).wrap()),
                )
                .response
                .rect;
            bottom = drawn.bottom();
        }
        let whole = egui::Rect::from_min_max(top, pos2(top.x + width, bottom));
        ui.allocate_rect(whole, Sense::hover())
    }
}

#[cfg(test)]
mod tests {
    use super::{code_chunks, spoken_code};

    #[test]
    fn a_code_is_grouped_and_spoken_a_character_at_a_time() {
        assert_eq!(code_chunks("481226", Some(3)), ["481", "226"]);
        assert_eq!(code_chunks("481226", None), ["481226"]);
        assert_eq!(code_chunks("481226", Some(6)), ["481226"]);
        assert_eq!(code_chunks("H4RB7Q2", Some(4)), ["H4RB", "7Q2"]);
        assert_eq!(spoken_code("481 226"), "4 8 1 2 2 6");
    }
}
