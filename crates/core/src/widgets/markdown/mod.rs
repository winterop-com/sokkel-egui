//! Text written in markdown, after sokkel-ui's `Markdown`: headings, paragraphs, bullet, numbered
//! and task lists, quotes and callouts, fenced code with a copy button, rules, tables, and in a
//! sentence bold, italic, struck and code, links, and with `links` the `[[links]]` between notes and
//! their `#tags`. Two scales: `message` (the default), whose headings stay within a reply, and
//! `document`, from a page title down. Images stand at their own size (an image inside a sentence
//! is its alt text and address), and footnotes are numbered references with their notes at the
//! end. Math is drawn as its source in the code face, a display formula as a code block without a
//! copy (proposal f62), and a diagram's fence as a code block (proposal f91). Text other people wrote is held to what the app allows (images,
//! link schemes, addresses, headings moved down, raw HTML), the app's own parts stand where the text
//! marks them, a streaming answer has its caret, and a text already read into its tree is drawn as
//! its text would be.

mod html;
mod inline;
mod parse;
mod tree;

use std::sync::Arc;

use egui::{
    Align, Color32, CornerRadius, FontSelection, Frame, Galley, Id, Margin, Pos2, Rect, Response, RichText, Sense,
    Shape, Stroke, StrokeKind, Ui, WidgetInfo, pos2, text::LayoutJob, vec2,
};

pub use inline::{Run, RunLink};
pub use parse::{
    Block, Callout, CalloutHead, ListItem, frontmatter_properties, heading_id, markdown_section, split_frontmatter,
};

use crate::{Icon, IconButton, TextRole, Tokens, icons, mono_font, mono_size, tokens};
use inline::Reading;
use parse::{ColumnAlign, UniqueIds};

/// Where the text is read, which sets its headings' sizes and the room between blocks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MarkdownScale {
    /// Within a message: the largest heading is a detail title.
    #[default]
    Message,
    /// A document's, from a page title down, its blocks parted as a page's.
    Document,
}

impl std::str::FromStr for MarkdownScale {
    type Err = String;

    /// The scale by the web's name for it: `message` or `document`.
    fn from_str(name: &str) -> Result<Self, Self::Err> {
        match name {
            "message" => Ok(Self::Message),
            "document" => Ok(Self::Document),
            _ => Err(format!("no markdown scale `{name}`")),
        }
    }
}

/// Where a measured text's column stands in the pane, as the web's `measureAlign`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MeasureAlign {
    /// The prose at the pane's start, beside full-width code.
    #[default]
    Start,
    /// The prose and code in a reading column in the middle of the pane.
    Center,
}

impl std::str::FromStr for MeasureAlign {
    type Err = String;

    /// The alignment by the web's name for it: `start` or `center`.
    fn from_str(name: &str) -> Result<Self, Self::Err> {
        match name {
            "start" => Ok(Self::Start),
            "center" => Ok(Self::Center),
            _ => Err(format!("no measure alignment `{name}`")),
        }
    }
}

/// How code inside a sentence is drawn, as the web's `inlineCode`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MarkdownInlineCode {
    /// In the code face on a `muted` chip, 4 each side (the default).
    #[default]
    Chip,
    /// The code face alone.
    Plain,
    /// On a faint `secondary` wash, 2 each side; in a table's cell the face alone.
    Wash,
}

impl std::str::FromStr for MarkdownInlineCode {
    type Err = String;

    /// The look by the web's name for it: `chip`, `plain` or `wash`.
    fn from_str(name: &str) -> Result<Self, Self::Err> {
        match name {
            "chip" => Ok(Self::Chip),
            "plain" => Ok(Self::Plain),
            "wash" => Ok(Self::Wash),
            _ => Err(format!("no inline code look `{name}`")),
        }
    }
}

/// What becomes of a YAML frontmatter block at the top of a text, as the web's `frontmatter`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MarkdownFrontmatter {
    /// Left out (the default).
    #[default]
    Hide,
    /// Shown above the text as YAML code.
    Show,
    /// Read as markdown, as CommonMark reads it: a rule, and its last line a heading. A tree's
    /// frontmatter is its `yaml` node, so with a tree it is left out.
    Markdown,
}

impl std::str::FromStr for MarkdownFrontmatter {
    type Err = String;

    /// The mode by the web's name for it: `hide`, `show` or `markdown`.
    fn from_str(name: &str) -> Result<Self, Self::Err> {
        match name {
            "hide" => Ok(Self::Hide),
            "show" => Ok(Self::Show),
            "markdown" => Ok(Self::Markdown),
            _ => Err(format!("no frontmatter mode `{name}`")),
        }
    }
}

/// What an address in the text is for, as the web's `MarkdownUrlUse`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkdownUrlUse {
    /// An image's source.
    Image,
    /// A link's target.
    Link,
}

/// Rewrites an address in the text before it is drawn, as the web's `resolveUrl`: a relative
/// attachment path pointed at the app's own server.
pub type MarkdownResolveUrl<'a> = &'a dyn Fn(&str, MarkdownUrlUse) -> String;

/// One of the app's own parts, drawn where the text has `<!-- part:ID -->`.
pub type MarkdownPart<'a> = &'a dyn Fn(&mut Ui);

/// The words markdown says: each callout's title, and its code blocks' copy button.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarkdownWords {
    pub note: String,
    pub tip: String,
    pub important: String,
    pub warning: String,
    pub caution: String,
    /// The copy button's name.
    pub copy: String,
    /// The copy button's name for a moment after a press.
    pub copied: String,
    /// What a screen reader calls a footnote's link back to where it is referred to,
    /// `{number}` its number.
    pub footnote_back: String,
}

impl Default for MarkdownWords {
    fn default() -> Self {
        Self {
            note: "Note".into(),
            tip: "Tip".into(),
            important: "Important".into(),
            warning: "Warning".into(),
            caution: "Caution".into(),
            copy: "Copy".into(),
            copied: "Copied".into(),
            footnote_back: "Back to reference {number}".into(),
        }
    }
}

/// What a press on the text asked for, and where its headings stand.
#[derive(Debug)]
pub struct MarkdownResponse {
    /// The whole text's area.
    pub response: Response,
    /// A `[[link]]` pressed: the note it names, and the heading after its `#`.
    pub opened: Option<(String, Option<String>)>,
    /// A `#tag` pressed, named without its `#`.
    pub tag: Option<String>,
    /// With [`Markdown::mentions`] and a mention that opens, the id of the person pressed.
    pub mention: Option<String>,
    /// An address pressed; it opens in a new tab too unless `open_urls(false)`.
    pub url: Option<String>,
    /// With `anchors`, each heading's id (as [`heading_id`] makes it, a repeated one numbered after
    /// the first) and where it stands, in order.
    pub headings: Vec<(String, Rect)>,
    /// With `line`, where the block drawn for it stands, for an app that scrolls by itself.
    pub reached: Option<Rect>,
}

/// How long the block a `line` brought into view stays marked, in seconds.
const REACHED: f64 = 2.0;

/// The line last opened at and the text it was opened in, kept so a draw for anything else keeps
/// the reader's place; and when it was opened, for the mark.
#[derive(Clone, Copy, Default)]
struct Opened {
    line: usize,
    text: u64,
    at: f64,
}

/// The text an embedded note draws, by the note's name and the heading after its `#`, as the web's
/// `links.embed`; `None` draws the embed as its link.
pub type MarkdownEmbed<'a> = &'a dyn Fn(&str, Option<&str>) -> Option<String>;

/// The words a `[[link]]` with no label of its own shows, by its target and the heading after its
/// `#`, as the web's `links.label`; `None` or empty words keep the link's own.
pub type MarkdownLinkLabel<'a> = &'a dyn Fn(&str, Option<&str>) -> Option<String>;

/// Text written in markdown, as sokkel-ui's `Markdown`: paragraphs and lists 8 apart, list items
/// 2, the room between blocks the larger of theirs as the web's margins collapse; headings from a
/// detail title down at the `message` scale, from a page title down at `document`.
pub struct Markdown<'a> {
    text: &'a str,
    scale: MarkdownScale,
    anchors: bool,
    exists: Option<&'a dyn Fn(&str) -> bool>,
    tags: bool,
    live: bool,
    highlight: &'a str,
    inline: Option<(TextRole, &'static str)>,
    reveal: Option<&'a str>,
    line: Option<usize>,
    open_urls: bool,
    words: MarkdownWords,
    measure: bool,
    measure_align: MeasureAlign,
    people: &'a [crate::mentions::MentionPerson],
    me: Option<&'a str>,
    mention_opens: bool,
    embed: Option<MarkdownEmbed<'a>>,
    link_label: Option<MarkdownLinkLabel<'a>>,
    frontmatter: MarkdownFrontmatter,
    images: bool,
    heading_offset: u8,
    inline_code: MarkdownInlineCode,
    link_schemes: Option<&'a [&'a str]>,
    resolve_url: Option<MarkdownResolveUrl<'a>>,
    streaming: bool,
    caret: bool,
    parts: &'a [(&'a str, MarkdownPart<'a>)],
    part_marker: &'a str,
    allow_html: bool,
    tree: Option<&'a serde_json::Value>,
    math: bool,
}

impl<'a> Markdown<'a> {
    pub fn new(text: &'a str) -> Self {
        Self {
            text,
            scale: MarkdownScale::Message,
            anchors: false,
            exists: None,
            tags: false,
            live: true,
            highlight: "",
            inline: None,
            reveal: None,
            line: None,
            open_urls: true,
            words: MarkdownWords::default(),
            measure: false,
            measure_align: MeasureAlign::Start,
            people: &[],
            me: None,
            mention_opens: false,
            embed: None,
            link_label: None,
            frontmatter: MarkdownFrontmatter::Hide,
            images: true,
            heading_offset: 0,
            inline_code: MarkdownInlineCode::Chip,
            link_schemes: None,
            resolve_url: None,
            streaming: false,
            caret: false,
            parts: &[],
            part_marker: "part",
            allow_html: false,
            tree: None,
            math: true,
        }
    }

    /// Reads `$...$`, `\(...\)`, `$$` and `\[` blocks and `math` fences as formulas, drawn as their
    /// source in the code face, a display formula as a code block without a copy, egui having no TeX
    /// layout (proposal f62); off, every `$` is a dollar, as the web's `math`. On by default.
    pub fn math(mut self, math: bool) -> Self {
        self.math = math;
        self
    }

    /// The text already read into its tree, as the web's `tree` (sokkel-design's
    /// `schema/markdown-tree.schema.json`, read once on a server for every renderer): drawn in place
    /// of the text, which may be empty. What the app allows (`links`, `images`, `link_schemes`,
    /// `resolve_url`, `live`, `allow_html`) is held as it is drawn, as for text; without `links` a
    /// `[[link]]` or an embed is its words. Its `yaml` is the frontmatter `frontmatter` shows, and
    /// `line` reads the lines its nodes' `position` gives.
    pub fn tree(mut self, tree: &'a serde_json::Value) -> Self {
        self.tree = Some(tree);
        self
    }

    /// Reads raw HTML in the text and sanitizes it, as the web's `allowHtml` with GitHub's
    /// sanitizing: a script's or style's content is dropped, and as egui has no layout of HTML's
    /// own, what markdown has a look for is drawn in it: bold, italic, struck, code and `mark`
    /// highlighted, links, images, headings, rules, lists with an `input` checkbox as a task's box,
    /// `blockquote` a quote, `pre` a code block, `table` a table and `br` a line break. Every
    /// other element is its words alone, a block element's words a block of their own (proposal
    /// f93). Off, HTML is shown as typed; a comment is never drawn either way.
    pub fn allow_html(mut self, allow: bool) -> Self {
        self.allow_html = allow;
        self
    }

    /// The text is still arriving, as the web's `streaming`: a diagram and an unclosed `$$` block
    /// show their source until they complete, as they always do here; with [`Markdown::caret`] a
    /// caret stands after the last words.
    pub fn streaming(mut self, streaming: bool) -> Self {
        self.streaming = streaming;
        self
    }

    /// While streaming, a caret where the next words will land, as the web's `caret`: a 6 by 16
    /// block in the foreground 2 after the last words of the last paragraph, list item, table cell
    /// or code line, pulsing unless motion is off.
    pub fn caret(mut self, caret: bool) -> Self {
        self.caret = caret;
        self
    }

    /// The app's own parts by ID, as the web's `parts`, each drawn where the text has
    /// `<!-- part:ID -->`: in a block of its own, 12 above and below and the full width, where the
    /// marker stands on a line of its own between blank lines; a marker inside a sentence draws its
    /// part under the block it stands in, a galley holding glyphs only (proposal f92). A marker
    /// whose ID the app lacks draws nothing.
    pub fn parts(mut self, parts: &'a [(&'a str, MarkdownPart<'a>)]) -> Self {
        self.parts = parts;
        self
    }

    /// The word a part's marker starts with, as the web's `partMarker`: `part` by default, so a
    /// text written with `<!-- snippet:ID -->` takes `snippet`.
    pub fn part_marker(mut self, word: &'a str) -> Self {
        self.part_marker = word;
        self
    }

    /// Moves every heading down this many levels, to h6 at most, as the web's `headingOffset`: a
    /// `#` in a text set under the page's own headings is no second title. An h5 or h6 is set in
    /// the body's text.
    pub fn heading_offset(mut self, levels: u8) -> Self {
        self.heading_offset = levels;
        self
    }

    /// How code inside a sentence is drawn, as the web's `inlineCode`: on a chip (the default), the
    /// face alone, or on a faint wash.
    pub fn inline_code(mut self, look: MarkdownInlineCode) -> Self {
        self.inline_code = look;
        self
    }

    /// The schemes a link may have to be live, as the web's `linkSchemes` (`["https", "mailto"]`),
    /// `relative` standing for a path, a query or a fragment; any other link is drawn as its words.
    /// Without a list http, https, irc, ircs, mailto, xmpp and relative links are live, and one
    /// starting with `//` too; a `javascript:`, `vbscript:` or `data:` link never is.
    pub fn link_schemes(mut self, schemes: &'a [&'a str]) -> Self {
        self.link_schemes = Some(schemes);
        self
    }

    /// Rewrites each image's and link's address before it is drawn, as the web's `resolveUrl`: a
    /// relative path such as `attachments/pic.png` pointed at the app's own server. Links between
    /// notes and tags never come here. A link's result is then held to `link_schemes`; an image's
    /// may be a `blob:` or `data:image/` address, which the text itself can never give.
    pub fn resolve_url(mut self, resolve: MarkdownResolveUrl<'a>) -> Self {
        self.resolve_url = Some(resolve);
        self
    }

    /// Draws images, `![alt](address)`, each at its own size and at most the view's width, from
    /// egui's image loaders (the app installs them, as `egui_extras::install_image_loaders`); off,
    /// an image is its alt text and address, and nothing is fetched. On by default, as the web's
    /// `images`.
    pub fn images(mut self, images: bool) -> Self {
        self.images = images;
        self
    }

    /// Draws each `![[Note]]` standing alone as the text `embed` gives for the note and the heading
    /// after its `#` (as [`markdown_section`] cuts it), one level deep, as the web's `links.embed`;
    /// `None`, or no `embed`, draws the embed as its link in a frame.
    pub fn embed(mut self, embed: MarkdownEmbed<'a>) -> Self {
        self.embed = Some(embed);
        self
    }

    /// The words a `[[link]]` with no label of its own shows (a note's title for its path), as the
    /// web's `links.label`, drawn as text and never read as markdown; a `[[target|words]]` keeps its
    /// words, and `None` or empty words keep the link's own. A note embed drawn as its framed link
    /// shows them too. Only the words change: [`Markdown::links`], [`Markdown::embed`] and a press
    /// still get the target.
    pub fn link_label(mut self, label: MarkdownLinkLabel<'a>) -> Self {
        self.link_label = Some(label);
        self
    }

    /// Draws the YAML frontmatter as code above the text, as the web's `frontmatter="show"`; it is
    /// left out by default.
    pub fn frontmatter(mut self, shown: bool) -> Self {
        self.frontmatter = if shown {
            MarkdownFrontmatter::Show
        } else {
            MarkdownFrontmatter::Hide
        };
        self
    }

    /// What becomes of the YAML frontmatter, as the web's `frontmatter`: left out (the default),
    /// shown as YAML code above the text, or read as markdown.
    pub fn frontmatter_mode(mut self, mode: MarkdownFrontmatter) -> Self {
        self.frontmatter = mode;
        self
    }

    /// Holds paragraphs, lists, quotes and headings to the `reading-measure` token (68 of the
    /// body's `0` across) while code keeps the full width, as the web's `measure`.
    pub fn measure(mut self, measure: bool) -> Self {
        self.measure = measure;
        self
    }

    /// With [`Markdown::measure`], where the column stands, as the web's `measureAlign`: at the
    /// pane's start (the default), or in its middle with the code in the column too.
    pub fn measure_align(mut self, align: MeasureAlign) -> Self {
        self.measure_align = align;
        self
    }

    /// Heading sizes and the room between blocks: within a message (the default), or a document's.
    pub fn scale(mut self, scale: MarkdownScale) -> Self {
        self.scale = scale;
        self
    }

    /// Lists each heading's id and place in the response, for a table of contents.
    pub fn anchors(mut self, anchors: bool) -> Self {
        self.anchors = anchors;
        self
    }

    /// Draws `[[Note]]`, `[[Note|words]]` and `[[Note#Heading]]` as links to notes, a link to a note
    /// `exists` says is not there drawn faint; a press comes back in `opened`.
    pub fn links(mut self, exists: &'a dyn Fn(&str) -> bool) -> Self {
        self.exists = Some(exists);
        self
    }

    /// Draws each `@handle` of these people as a chip, as the web's `mentions`: padded 2 across at
    /// 500, on primary/12 in primary-ink, or on warning/20 in the foreground when it names `me`, the
    /// person's name on hover. Never read inside code or links; an `@` naming no one stays text.
    pub fn mentions(mut self, people: &'a [crate::mentions::MentionPerson], me: Option<&'a str>) -> Self {
        self.people = people;
        self.me = me;
        self
    }

    /// Makes each mention a button that follows the person, underlined under the pointer, its id
    /// coming back in `mention`, as the web's `onOpen`.
    pub fn mention_opens(mut self, opens: bool) -> Self {
        self.mention_opens = opens;
        self
    }

    /// Draws each `#tag` as a chip; a press comes back in `tag`. Off by default, as the web's tags
    /// are text without `onTag`.
    pub fn tags(mut self, tags: bool) -> Self {
        self.tags = tags;
        self
    }

    /// False draws every link as its words, a `[[link]]` as the words it shows, for text set inside
    /// something pressed as a whole.
    pub fn live(mut self, live: bool) -> Self {
        self.live = live;
        self
    }

    /// Marks each place these words stand in the text, in any case and outside code, as a search's
    /// matches are marked.
    pub fn highlight(mut self, words: &'a str) -> Self {
        self.highlight = words;
        self
    }

    /// Draws the text as one run in its container's type, `role` in the `ink` color token: each
    /// block laid out as its text, for one line such as a backlink's.
    pub fn inline(mut self, role: TextRole, ink: &'static str) -> Self {
        self.inline = Some((role, ink));
        self
    }

    /// Scrolls the heading with this text or id into view on the frame it is drawn.
    pub fn reveal(mut self, heading: Option<&'a str>) -> Self {
        self.reveal = heading;
        self
    }

    /// Opens the text at this line of its source (from 1), as a check naming `notes/x.md:174`
    /// does: the innermost block written across the line, or the first after it, is scrolled into
    /// view, marked for a moment and given the focus, once for each line and text.
    pub fn line(mut self, line: Option<usize>) -> Self {
        self.line = line;
        self
    }

    /// False leaves an address pressed to the caller, in `url`, rather than opening it in a new tab.
    pub fn open_urls(mut self, open: bool) -> Self {
        self.open_urls = open;
        self
    }

    pub fn words(mut self, words: MarkdownWords) -> Self {
        self.words = words;
        self
    }

    pub fn show(self, ui: &mut Ui) -> MarkdownResponse {
        let t = tokens(ui.ctx());
        let base = ui.next_auto_id();
        ui.skip_ahead_auto_ids(1);
        let (read, spans, yaml) = match self.tree {
            Some(tree) => {
                let read = tree::read(
                    tree,
                    tree::TreeReading {
                        notes: self.exists.is_some() && self.live,
                        parts: !self.parts.is_empty(),
                        html: self.allow_html,
                    },
                );
                (read.blocks, read.lines, read.yaml)
            }
            None => {
                let (read, spans) = parse::lined_with(
                    self.text,
                    (!self.parts.is_empty()).then_some(self.part_marker),
                    self.allow_html,
                    self.frontmatter == MarkdownFrontmatter::Markdown,
                );
                (read, spans, split_frontmatter(self.text).0.map(str::to_owned))
            }
        };
        let target = self.line.and_then(|line| parse::block_at(&read, &spans, line));
        let now = ui.input(|i| i.time);
        let opened_id = base.with("opened");
        let opened: Option<Opened> = ui.data(|d| d.get_temp(opened_id));
        let text_key = {
            use std::hash::{Hash, Hasher};
            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            self.text.hash(&mut hasher);
            if let (Some(tree), Some(_)) = (self.tree, self.line) {
                tree.to_string().hash(&mut hasher);
            }
            hasher.finish()
        };
        let fresh = target.is_some()
            && self
                .line
                .is_some_and(|line| opened.is_none_or(|o| o.line != line || o.text != text_key));
        let marked = target.is_some() && (fresh || opened.is_some_and(|o| now - o.at < REACHED));
        let reading = Reading {
            notes: self.exists.is_some() || !self.live,
            tags: self.tags && self.live,
            people: if self.live { self.people } else { &[] },
            math: self.math,
            label: self.link_label.map(inline::LinkLabel),
        };
        let mut draw = Draw {
            metrics: Metrics::of(self.scale, &t),
            t: t.clone(),
            md: &self,
            reading,
            ids: UniqueIds::default(),
            base,
            count: 0,
            lead: 0.0,
            first_baseline: None,
            opened: None,
            tag: None,
            mention: None,
            url: None,
            headings: Vec::new(),
            measure: self.measure.then(|| reading_measure(ui, &t)).flatten(),
            path: Vec::new(),
            target,
            marked,
            reached: None,
            notes: std::collections::HashMap::new(),
            cited: Vec::new(),
            backs: std::collections::VecDeque::new(),
            referred: std::collections::HashSet::new(),
            cell: false,
            pending: Vec::new(),
            last_end: None,
        };
        // the notes the text defines, the first of a label kept
        for block in &read {
            if let Block::Footnote(label, blocks) = block {
                draw.notes.entry(label.to_lowercase()).or_insert_with(|| blocks.clone());
            }
        }
        let spacing = ui.spacing().item_spacing.y;
        let response = ui
            .scope(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                if let Some((role, ink)) = self.inline {
                    let text = flat(&read);
                    let style = Style {
                        role,
                        wght: 0.0,
                        ink: t.color(ink),
                        line_height: None,
                    };
                    draw.sentence(ui, &text, &style);
                } else {
                    let pane = ui.available_width();
                    let mut read = read;
                    if self.frontmatter == MarkdownFrontmatter::Show
                        && let Some(yaml) = yaml
                    {
                        read.insert(0, Block::Code("yaml".into(), yaml));
                        // the block for `line` moves down one with the frontmatter over it
                        if let Some(first) = draw.target.as_mut().and_then(|path| path.first_mut()) {
                            *first += 1;
                        }
                    }
                    draw.blocks(ui, &read, t.color("foreground"), None);
                    // the caret after the last paragraph, list item, table cell or code line
                    let last = read.iter().rev().find(|block| !matches!(block, Block::Footnote(..)));
                    if self.streaming
                        && self.caret
                        && matches!(
                            last,
                            Some(Block::Paragraph(_) | Block::List(..) | Block::Table(..) | Block::Code(..))
                        )
                        && let Some(end) = draw.last_end
                    {
                        paint_caret(ui, &t, end);
                    }
                    draw.footnotes(ui, t.color("foreground"));
                    // measured, the view is the pane's width whatever its column's, as the web's is
                    if self.measure {
                        ui.set_min_width(pane);
                    }
                }
                ui.spacing_mut().item_spacing.y = spacing;
            })
            .response;
        if let Some(url) = &draw.url
            && self.open_urls
        {
            ui.ctx().open_url(egui::OpenUrl::new_tab(url));
        }
        // the block for `line`: focusable while it is the one, scrolled to and focused once
        let reached = draw.reached.take().map(|(rect, words)| {
            let block = ui.interact(rect, base.with("line"), Sense::focusable_noninteractive());
            block.widget_info(|| WidgetInfo::labeled(egui::Role::Paragraph, true, &words));
            if fresh && let Some(line) = self.line {
                ui.scroll_to_rect(rect, Some(Align::Center));
                block.request_focus();
                ui.data_mut(|d| {
                    d.insert_temp(
                        opened_id,
                        Opened {
                            line,
                            text: text_key,
                            at: now,
                        },
                    )
                });
            }
            if marked {
                let since = if fresh { 0.0 } else { opened.map_or(0.0, |o| now - o.at) };
                ui.ctx().request_repaint_after_secs((REACHED - since).max(0.0) as f32);
            }
            rect
        });
        MarkdownResponse {
            response,
            opened: draw.opened,
            tag: draw.tag,
            mention: draw.mention,
            url: draw.url,
            headings: draw.headings,
            reached,
        }
    }
}

/// The `reading-measure` token in points: its `ch` are the width of a `0` at the body's size, as
/// the web measures it on the body, so headings in a larger face stand on the same column.
fn reading_measure(ui: &Ui, t: &Tokens) -> Option<f32> {
    let word = t.word("reading-measure")?;
    let (count, unit) = word.split_at(word.find(|c: char| !(c.is_ascii_digit() || c == '.'))?);
    let count: f32 = count.parse().ok()?;
    match unit {
        "ch" => {
            let zero = egui::WidgetText::from(TextRole::Body.rich(t, "0")).into_galley(
                ui,
                Some(egui::TextWrapMode::Extend),
                f32::INFINITY,
                TextRole::Body.font(t),
            );
            Some(count * zero.size().x)
        }
        "px" => Some(count),
        _ => None,
    }
}

/// The text of blocks as one line, each block's text parted from the next by a space.
fn flat(read: &[Block]) -> String {
    let mut out: Vec<String> = Vec::new();
    for block in read {
        match block {
            Block::Heading(_, text) | Block::Paragraph(text) => out.push(text.clone()),
            Block::List(_, items) => out.extend(items.iter().map(|item| flat(&item.blocks))),
            Block::Quote(_, inner) => out.push(flat(inner)),
            Block::Embed(note, _) => out.push(note.clone()),
            Block::Code(_, code) | Block::Math(code, _) => out.push(format!("`{}`", code.replace('`', ""))),
            Block::Rule | Block::Footnote(..) | Block::Part(_) => {}
            Block::Table(_, head, rows) => {
                out.extend(
                    head.iter()
                        .chain(rows.iter().flatten())
                        .filter(|cell| !cell.is_empty())
                        .cloned(),
                );
            }
        }
    }
    out.retain(|s| !s.is_empty());
    out.join(" ")
}

/// The room around a block: above and below it.
type Room = (f32, f32);

/// What a scale sets: its headings' roles, room and weight; and the prose's leading.
struct Metrics {
    /// Levels 1 to 4: the role, the room around, and a weight of their own (0 for the role's).
    headings: [(TextRole, Room, f32); 4],
    /// The prose's relaxed leading, `leading-relaxed`, for body text.
    relaxed: f32,
}

/// `my-2`: paragraphs and lists.
const PARAGRAPH: Room = (8.0, 8.0);
/// `my-2`: quotes.
const QUOTE: Room = (8.0, 8.0);
/// `my-3`: callouts and code blocks.
const CALLOUT: Room = (12.0, 12.0);
const CODE: Room = (12.0, 12.0);
/// An embedded note's room, `my-3`.
const EMBED: Room = (12.0, 12.0);
/// `my-3`: the app's parts.
const PART: Room = (12.0, 12.0);
/// `my-4`: rules.
const RULE: Room = (16.0, 16.0);
/// `my-0.5`: list items.
const ITEM_GAP: f32 = 2.0;
/// `leading-relaxed`: a line 1.625 times its text's size.
const RELAXED: f32 = 1.625;
/// `pl-5`: a list's items stand this far in, their markers in the room before.
const LIST_INDENT: f32 = 20.0;
/// `border-l-2 pl-3`: a quote's rule and the room after it.
const QUOTE_RULE: f32 = 2.0;
const QUOTE_INDENT: f32 = 14.0;
/// `px-1`: a chip's room each side of its words.
const CHIP_PAD: f32 = 4.0;
/// `px-0.5`: the room each side of washed code.
const WASH_PAD: f32 = 2.0;
/// The room either side of a mention's chip, as the web's `px-0.5`.
const MENTION_PAD: f32 = 2.0;
/// `underline-offset-2`: a link's underline below the baseline, the face's own drop with it.
const UNDERLINE_DROP: f32 = 3.0;
/// `[&_[id]]:scroll-mt-4`: a revealed heading stands this far below the top.
const SCROLL_MARGIN: f32 = 16.0;
/// Where a note's link back goes in its last paragraph, a character no text writes.
const BACK: char = '\u{e000}';
/// A bullet's room before it in its list's indent.
const BULLET_INSET: f32 = 3.0;
/// A task's box, as the browser draws a checkbox: 13 square, 4 before and 3 after it, its foot 3
/// above the baseline.
const TASK_BOX: f32 = 13.0;

impl Metrics {
    fn of(scale: MarkdownScale, t: &Tokens) -> Self {
        let relaxed = (TextRole::Body.font(t).size * RELAXED).round();
        let headings = match scale {
            MarkdownScale::Message => [
                (TextRole::DetailTitle, (20.0, 8.0), 0.0),
                (TextRole::SectionTitle, (16.0, 8.0), t.weight(crate::Weight::Semibold)),
                (TextRole::SectionTitle, (12.0, 6.0), 0.0),
                (TextRole::Head, (12.0, 4.0), 0.0),
            ],
            MarkdownScale::Document => [
                (TextRole::PageTitle, (24.0, 12.0), 0.0),
                (TextRole::DetailTitle, (20.0, 8.0), 0.0),
                (TextRole::SectionTitle, (16.0, 6.0), 0.0),
                (TextRole::Head, (12.0, 4.0), 0.0),
            ],
        };
        Self { headings, relaxed }
    }

    /// A heading's role, room and weight; an h5 or h6 is the body's text with no room of its own.
    fn heading(&self, level: u8) -> (TextRole, Room, f32) {
        if level > 4 {
            return (TextRole::Body, (0.0, 0.0), 0.0);
        }
        self.headings[(level.max(1) - 1) as usize]
    }
}

/// How a sentence is set.
struct Style {
    role: TextRole,
    /// A weight of its own on the `wght` axis; 0 for the role's.
    wght: f32,
    ink: Color32,
    /// A line height of its own; `None` for the role's.
    line_height: Option<f32>,
}

/// One run's place in a laid-out sentence, by character, and how it is drawn beyond its glyphs.
struct Span {
    from: usize,
    to: usize,
    /// A ground under the words: its color, corners and the room each side.
    ground: Option<(Color32, CornerRadius, f32)>,
    underline: Option<Color32>,
    link: Option<RunLink>,
    words: String,
}

/// One row's piece of a span: the glyphs' box from the face's top to its foot, and the baseline.
pub(crate) struct Piece {
    pub(crate) rect: Rect,
    pub(crate) baseline: f32,
}

/// Where a span's characters stand in a galley painted at `origin`, one piece per row.
pub(crate) fn pieces(galley: &Galley, origin: Pos2, from: usize, to: usize) -> Vec<Piece> {
    let mut out = Vec::new();
    let mut at = 0;
    for placed in &galley.rows {
        let glyphs = &placed.row.glyphs;
        let mut found: Option<Piece> = None;
        for (k, glyph) in glyphs.iter().enumerate() {
            let c = at + k;
            if c < from || c >= to {
                continue;
            }
            let top = origin.y + placed.pos.y + glyph.pos.y - glyph.font_ascent;
            let left = origin.x + placed.pos.x + glyph.pos.x;
            let rect = Rect::from_min_max(
                pos2(left, top),
                pos2(left + glyph.advance_width, top + glyph.font_height),
            );
            match &mut found {
                Some(piece) => piece.rect = piece.rect.union(rect),
                None => {
                    found = Some(Piece {
                        rect,
                        baseline: origin.y + placed.pos.y + glyph.pos.y,
                    })
                }
            }
        }
        out.extend(found);
        at += glyphs.len() + usize::from(placed.ends_with_newline);
    }
    out
}

/// Where a galley painted at `origin` ends: the right edge of its last glyph and that glyph's
/// baseline.
fn end_of(galley: &Galley, origin: Pos2) -> Option<Pos2> {
    galley.rows.iter().rev().find_map(|placed| {
        let glyph = placed.row.glyphs.last()?;
        Some(pos2(
            origin.x + placed.pos.x + glyph.pos.x + glyph.advance_width,
            origin.y + placed.pos.y + glyph.pos.y,
        ))
    })
}

/// The caret while streaming, as the web's `after:` box: 6 by 16 in the foreground, 2 after the
/// last words and 2 below their baseline, pulsing from 1 to half and back over two seconds unless
/// motion is off.
fn paint_caret(ui: &Ui, t: &Tokens, end: Pos2) {
    let rect = Rect::from_min_max(pos2(end.x + 2.0, end.y + 2.0 - 16.0), pos2(end.x + 8.0, end.y + 2.0));
    let breath = if super::sign_in_art::still(ui) {
        1.0
    } else {
        ui.ctx().request_repaint();
        0.75 + 0.25 * (ui.input(|i| i.time) as f32 * std::f32::consts::PI).cos()
    };
    ui.painter()
        .rect_filled(rect, 0.0, t.color("foreground").gamma_multiply(breath));
}

/// The state of one drawing: tokens, settings, and what was pressed and found.
struct Draw<'a> {
    t: Arc<Tokens>,
    metrics: Metrics,
    md: &'a Markdown<'a>,
    reading: Reading<'a>,
    ids: UniqueIds,
    base: Id,
    /// Sentences drawn so far, so each link's id is its own.
    count: usize,
    /// Room before the next sentence's first line, for a task's box.
    lead: f32,
    /// The first baseline the next sentence sets, when asked for.
    first_baseline: Option<f32>,
    opened: Option<(String, Option<String>)>,
    tag: Option<String>,
    mention: Option<String>,
    url: Option<String>,
    headings: Vec<(String, Rect)>,
    /// The reading column's width, for the outermost blocks alone, with `measure`.
    measure: Option<f32>,
    /// Where the block being drawn stands: its index in each block list around it, a list's item
    /// between the list and the item's blocks.
    path: Vec<usize>,
    /// The path of the block for `line`.
    target: Option<Vec<usize>>,
    /// Whether that block is marked, for the moment after it was opened at.
    marked: bool,
    /// Where it was drawn and its words.
    reached: Option<(Rect, String)>,
    /// The footnotes the text defines, by their labels in lower case.
    notes: std::collections::HashMap<String, Vec<Block>>,
    /// The footnotes referred to, in the order their first reference was drawn: each one's number
    /// is its place here and 1.
    cited: Vec<String>,
    /// The back links still to set, one at each note's end, by the note's number.
    backs: std::collections::VecDeque<usize>,
    /// The notes whose first reference has been drawn.
    referred: std::collections::HashSet<usize>,
    /// A table's cell is being drawn, where washed code stands bare.
    cell: bool,
    /// The parts whose markers stood in the sentences of the block being drawn, drawn under it.
    pending: Vec<String>,
    /// Where the last words drawn end: their right edge and their baseline, for the caret.
    last_end: Option<Pos2>,
}

impl Draw<'_> {
    /// A heading's level moved down by the offset, h6 at most.
    fn level(&self, level: u8) -> u8 {
        level.saturating_add(self.md.heading_offset).min(6)
    }

    fn room(&self, block: &Block, paragraph: Room) -> Room {
        match block {
            Block::Heading(level, _) => self.metrics.heading(self.level(*level)).1,
            Block::Paragraph(_) | Block::List(..) => paragraph,
            Block::Embed(..) => EMBED,
            Block::Quote(None, _) => QUOTE,
            Block::Quote(Some(_), _) => CALLOUT,
            Block::Code(..) | Block::Table(..) | Block::Math(..) => CODE,
            Block::Rule => RULE,
            Block::Part(_) => PART,
            Block::Footnote(..) => (0.0, 0.0),
        }
    }

    /// Blocks one under another in `ink`, the room between them as the scale sets it; `paragraph`
    /// gives paragraphs room of their own, as a callout's are 4 apart.
    fn blocks(&mut self, ui: &mut Ui, read: &[Block], ink: Color32, paragraph: Option<Room>) {
        let paragraph = paragraph.unwrap_or(PARAGRAPH);
        // the column holds the outermost blocks; those inside a quote or a list fill theirs
        let measure = self.measure.take();
        let center = self.md.measure_align == MeasureAlign::Center;
        let mut below: Option<f32> = None;
        for (index, block) in read.iter().enumerate() {
            // a footnote's definition is drawn with the notes at the text's end, and a part the
            // app lacks is nothing
            if matches!(block, Block::Footnote(..)) || matches!(block, Block::Part(id) if self.part(id).is_none()) {
                continue;
            }
            if self.path.is_empty() {
                self.last_end = None;
            }
            let (above, after) = self.room(block, paragraph);
            if let Some(below) = below {
                ui.add_space(below.max(above));
            }
            self.path.push(index);
            let here = self.target.as_ref() == Some(&self.path);
            let top = ui.cursor().top();
            // the mark goes under the block, so it is put in before the block is drawn
            let mark = (here && self.marked).then(|| ui.painter().add(Shape::Noop));
            // code and tables keep the pane's width, unless the column stands in the middle
            // the column the block was drawn in, when it was held to the measure
            let mut column = None;
            match measure.filter(|_| {
                center
                    || !matches!(
                        block,
                        Block::Code(..) | Block::Table(..) | Block::Math(..) | Block::Part(_)
                    )
            }) {
                Some(measure) => {
                    let mut rect = ui.available_rect_before_wrap();
                    let width = measure.min(rect.width());
                    if center {
                        rect.min.x += ((rect.width() - width) / 2.0).floor();
                    }
                    rect.set_width(width);
                    column = Some(rect);
                    ui.scope_builder(
                        egui::UiBuilder::new()
                            .max_rect(rect)
                            .layout(egui::Layout::top_down(Align::Min)),
                        |ui| self.block(ui, block, ink),
                    );
                }
                None => self.block(ui, block, ink),
            }
            if here {
                let room = column.unwrap_or_else(|| ui.max_rect());
                let rect = Rect::from_min_max(pos2(room.left(), top), pos2(room.right(), ui.min_rect().bottom()));
                if let Some(mark) = mark {
                    // `bg-warning/10`, `rounded-sm`
                    let t = &self.t;
                    ui.painter().set(
                        mark,
                        Shape::rect_filled(rect, t.radius("sm"), t.color_at("warning", 0.10)),
                    );
                }
                self.reached = Some((rect, flat(std::slice::from_ref(block))));
            }
            self.path.pop();
            below = Some(after);
            // the parts whose markers stood in the block's sentences, each under it
            for id in std::mem::take(&mut self.pending) {
                if let Some(part) = self.part(&id) {
                    ui.add_space(below.unwrap_or(0.0).max(PART.0));
                    ui.scope(|ui| part(ui));
                    below = Some(PART.1);
                }
            }
        }
        self.measure = measure;
    }

    /// The app's part with this ID.
    fn part(&self, id: &str) -> Option<MarkdownPart<'_>> {
        self.md.parts.iter().find(|(key, _)| *key == id).map(|(_, part)| *part)
    }

    fn block(&mut self, ui: &mut Ui, block: &Block, ink: Color32) {
        let t = self.t.clone();
        match block {
            Block::Heading(level, text) => {
                let level = self.level(*level);
                let (role, _, wght) = self.metrics.heading(level);
                let style = Style {
                    role,
                    wght,
                    ink,
                    // an h5 or h6 sets on the prose's relaxed lines
                    line_height: (level > 4).then_some(self.metrics.relaxed),
                };
                let (rect, words) = self.sentence(ui, text, &style);
                let id = self.ids.take(heading_id(&words));
                if let Some(reveal) = self.md.reveal
                    && (heading_id(reveal) == id || reveal == words)
                {
                    ui.scroll_to_rect(rect.with_min_y(rect.top() - SCROLL_MARGIN), Some(Align::TOP));
                }
                if self.md.anchors {
                    self.headings.push((id, rect));
                }
            }
            Block::Paragraph(text) => {
                let runs = self.runs(text);
                let picture = |r: &Run| matches!(&r.link, Some(RunLink::Image(address)) if !address.is_empty());
                let pictures = self.md.images
                    && runs.iter().any(picture)
                    && runs.iter().all(|r| picture(r) || r.text.trim().is_empty());
                if pictures {
                    self.images(ui, &runs);
                    return;
                }
                let style = Style {
                    role: TextRole::Body,
                    wght: 0.0,
                    ink,
                    line_height: Some(self.metrics.relaxed),
                };
                self.sentence(ui, text, &style);
            }
            Block::List(start, items) => self.list(ui, *start, items, ink),
            Block::Quote(None, inner) => {
                let shown = Frame::NONE
                    .inner_margin(Margin {
                        left: QUOTE_INDENT as i8,
                        ..Margin::ZERO
                    })
                    .show(ui, |ui| self.blocks(ui, inner, t.color("muted-foreground"), None));
                let rect = shown.response.rect;
                ui.painter().rect_filled(
                    Rect::from_min_size(rect.min, vec2(QUOTE_RULE, rect.height())),
                    0.0,
                    t.color("border-strong"),
                );
            }
            Block::Quote(Some(head), inner) => self.callout(ui, head, inner),
            Block::Embed(note, heading) => self.embed(ui, note, heading.as_deref(), ink),
            Block::Code(language, code) => self.code(ui, language, code, true),
            // a formula as its source, a code block without a copy (proposal f62)
            Block::Math(formula, _) if self.md.math => self.code(ui, "", formula, false),
            Block::Math(formula, written) if written.is_empty() => self.code(ui, "math", formula, true),
            Block::Math(_, written) => {
                let style = Style {
                    role: TextRole::Body,
                    wght: 0.0,
                    ink,
                    line_height: Some(self.metrics.relaxed),
                };
                self.sentence(ui, written, &style);
            }
            Block::Rule => {
                let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
                ui.painter().rect_filled(rect, 0.0, t.color("border"));
            }
            Block::Table(aligns, head, rows) => self.table(ui, aligns, head, rows, ink),
            Block::Part(id) => {
                if let Some(part) = self.part(id) {
                    ui.scope(|ui| part(ui));
                }
            }
            Block::Footnote(..) => {}
        }
    }

    /// A table: cells edged 1 in `border`, 10 across and 4 down, the head row on `muted` in the
    /// column head's text (left out when all its cells are empty), the columns as wide as their
    /// words ask, narrowed toward their longest word where the pane is short, and the table
    /// scrolling sideways inside itself past that.
    fn table(&mut self, ui: &mut Ui, aligns: &[ColumnAlign], head: &[String], rows: &[Vec<String>], ink: Color32) {
        let t = self.t.clone();
        let pad = vec2(10.0, 4.0);
        let with_head = head.iter().any(|cell| !cell.is_empty());
        let mut all: Vec<(bool, &[String])> = Vec::new();
        if with_head {
            all.push((true, head));
        }
        all.extend(rows.iter().map(|row| (false, row.as_slice())));
        let columns = aligns.len();
        // each column's width on one line, and its longest word, as the cells' plain text reads
        let measure = |ui: &Ui, text: &str, role: TextRole| -> (f32, f32) {
            let font = role.font(&t);
            let plain = flat(&parse::blocks(text));
            let whole = ui.painter().layout_no_wrap(plain.clone(), font.clone(), ink).size().x;
            let word = plain
                .split_whitespace()
                .map(|word| ui.painter().layout_no_wrap(word.to_owned(), font.clone(), ink).size().x)
                .fold(0.0, f32::max);
            (whole, word)
        };
        let mut natural = vec![0.0_f32; columns];
        let mut least = vec![0.0_f32; columns];
        for (is_head, row) in &all {
            let role = if *is_head { TextRole::ColumnHead } else { TextRole::Body };
            for (column, text) in row.iter().enumerate().take(columns) {
                let (whole, word) = measure(ui, text, role);
                natural[column] = natural[column].max(whole + pad.x * 2.0 + 2.0);
                least[column] = least[column].max(word + pad.x * 2.0 + 2.0);
            }
        }
        let room = ui.available_width();
        let total: f32 = natural.iter().sum();
        let widths: Vec<f32> = if total <= room {
            natural.clone()
        } else {
            // the room past each column's least shared as its words ask
            let floor: f32 = least.iter().sum();
            let spare = (room - floor).max(0.0);
            let asked: f32 = natural.iter().zip(&least).map(|(n, l)| n - l).sum::<f32>().max(1.0);
            natural
                .iter()
                .zip(&least)
                // the share past each least rounded down, so the columns never add up past the room
                .map(|(n, l)| l + ((n - l) * spare / asked).floor())
                .collect()
        };
        let width: f32 = widths.iter().sum();
        egui::ScrollArea::horizontal()
            .id_salt(("markdown-table", self.count))
            .auto_shrink([false, true])
            .show(ui, |ui| {
                ui.set_min_width(width);
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                let top = ui.cursor().top();
                let left = ui.cursor().left();
                let mut y = top;
                let mut lines: Vec<f32> = vec![y];
                for (is_head, row) in &all {
                    // the head row's ground goes under its cells, once their height is known
                    let ground = ui.painter().add(Shape::Noop);
                    let mut height: f32 = 0.0;
                    let mut x = left;
                    for (column, column_width) in widths.iter().enumerate() {
                        let text = row.get(column).map_or("", String::as_str);
                        let cell = Rect::from_min_size(
                            pos2(x + 1.0 + pad.x, y + 1.0 + pad.y),
                            vec2(column_width - pad.x * 2.0 - 2.0, f32::INFINITY),
                        );
                        let align = match aligns.get(column).copied().unwrap_or_default() {
                            ColumnAlign::Start => Align::Min,
                            ColumnAlign::Center => Align::Center,
                            ColumnAlign::End => Align::Max,
                        };
                        let shown = ui.scope_builder(
                            egui::UiBuilder::new()
                                .max_rect(cell)
                                .layout(egui::Layout::top_down(align)),
                            |ui| {
                                if !text.is_empty() {
                                    self.cell = true;
                                    let style = Style {
                                        role: if *is_head { TextRole::ColumnHead } else { TextRole::Body },
                                        wght: if *is_head { t.weight(crate::Weight::Medium) } else { 0.0 },
                                        ink: if *is_head { t.color("foreground") } else { ink },
                                        line_height: None,
                                    };
                                    self.sentence(ui, text, &style);
                                    self.cell = false;
                                }
                            },
                        );
                        height = height.max(shown.response.rect.height());
                        x += column_width;
                    }
                    let row_height = (height + pad.y * 2.0 + 1.0).max(1.0);
                    if *is_head {
                        ui.painter().set(
                            ground,
                            Shape::rect_filled(
                                Rect::from_min_size(pos2(left, y), vec2(width, row_height)),
                                0.0,
                                t.color("muted"),
                            ),
                        );
                    }
                    y += row_height;
                    lines.push(y);
                }
                // the edges: every row's and every column's, 1 wide in border
                let edge = Stroke::new(1.0, t.color("border"));
                let bottom = y + 1.0;
                for line in &lines {
                    ui.painter().hline(left..=left + width, *line + 0.5, edge);
                }
                let mut x = left;
                for column_width in std::iter::once(&0.0).chain(widths.iter()) {
                    x += column_width;
                    let at = if x >= left + width { x - 0.5 } else { x + 0.5 };
                    ui.painter().vline(at, top..=bottom, edge);
                }
                ui.allocate_rect(
                    Rect::from_min_max(pos2(left, top), pos2(left + width, bottom)),
                    Sense::hover(),
                );
            });
    }

    fn list(&mut self, ui: &mut Ui, start: Option<u32>, items: &[ListItem], ink: Color32) {
        let t = self.t.clone();
        let width = ui.available_width();
        for (i, item) in items.iter().enumerate() {
            if i > 0 {
                ui.add_space(ITEM_GAP);
            }
            let marker = match start {
                Some(n) => format!("{}.", n + i as u32),
                None => "\u{2022}".to_owned(),
            };
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                let (spot, _) = ui.allocate_exact_size(vec2(LIST_INDENT, 1.0), Sense::hover());
                if item.task.is_some() {
                    // the box, then the space the web sets after it
                    let space = ui.fonts_mut(|f| f.glyph_width(&TextRole::Body.font(&t), ' '));
                    self.lead = 4.0 + TASK_BOX + 3.0 + space;
                }
                // the item's first baseline, kept apart from an outer item's
                let outer = self.first_baseline.replace(f32::NAN);
                ui.vertical(|ui| {
                    ui.set_max_width(width - LIST_INDENT);
                    self.path.push(i);
                    self.blocks(ui, &item.blocks, ink, None);
                    self.path.pop();
                });
                let baseline = std::mem::replace(&mut self.first_baseline, outer).filter(|b| b.is_finite());
                self.lead = 0.0;
                let font = TextRole::Body.font(&t);
                // the marker on the item's first baseline: a numbered one and a space against
                // the text, a bullet 3 into the room, as the browser sets them
                let shown = if start.is_some() { format!("{marker} ") } else { marker };
                let galley = ui.painter().layout_no_wrap(shown, font, ink);
                let ascent = galley
                    .rows
                    .first()
                    .and_then(|r| r.row.glyphs.first())
                    .map_or(0.0, |g| g.pos.y);
                let top = baseline.map_or(spot.top(), |b| b - ascent);
                let left = if start.is_some() {
                    spot.right() - galley.size().x
                } else {
                    spot.left() + BULLET_INSET
                };
                ui.painter().galley(pos2(left, top), galley, ink);
                if let (Some(checked), Some(baseline)) = (item.task, baseline) {
                    let rect = Rect::from_min_size(
                        pos2(spot.right() + 4.0, baseline - 3.0 - TASK_BOX),
                        vec2(TASK_BOX, TASK_BOX),
                    );
                    self.task_box(ui, rect, checked);
                }
            });
        }
    }

    /// A task's box, as a disabled checkbox: checked filled in the accent with its check.
    fn task_box(&self, ui: &Ui, rect: Rect, checked: bool) {
        let t = &self.t;
        let dim = |c: Color32| super::dim(c, false);
        let (fill, edge) = if checked {
            (t.color("primary"), t.color("primary"))
        } else if t.dark {
            (t.color_at("input", 0.3), t.color("input"))
        } else {
            (Color32::TRANSPARENT, t.color("input"))
        };
        let painter = ui.painter();
        painter.rect(
            rect,
            t.radius("sm"),
            dim(fill),
            Stroke::new(1.0, dim(edge)),
            StrokeKind::Inside,
        );
        if checked {
            icons::paint(
                painter,
                rect.center(),
                Icon::Check,
                TASK_BOX - 2.0,
                dim(t.color("primary-foreground")),
            );
        }
    }

    /// A quote whose first line names a callout: a framed block in the kind's tint, its icon and
    /// title in the kind's ink, then the quote's blocks 4 apart. The title is the marker line's,
    /// or the kind's word; a callout that folds (`-` or `+` after its marker) is pressed open and
    /// shut by its title, a chevron at its end turning, its blocks under the title 26 in.
    fn callout(&mut self, ui: &mut Ui, head: &CalloutHead, inner: &[Block]) {
        let t = self.t.clone();
        let words = &self.md.words;
        let (icon, tone, ink, frame, word) = match head.kind {
            Callout::Note => (Icon::Info, "info", "info-ink", 0.45, &words.note),
            Callout::Tip => (Icon::Lightbulb, "good", "good-ink", 0.45, &words.tip),
            Callout::Important => (
                Icon::MessageSquareWarning,
                "kind-violet",
                "kind-violet-ink",
                0.45,
                &words.important,
            ),
            Callout::Warning => (Icon::TriangleAlert, "warning", "warning-ink", 0.5, &words.warning),
            Callout::Caution => (Icon::CircleAlert, "critical", "critical-ink", 0.45, &words.caution),
        };
        let title = head.title.clone().unwrap_or_else(|| word.clone());
        self.count += 1;
        let fold_id = self.base.with(("callout", self.count));
        let open = head
            .fold
            .map(|start| ui.data(|d| d.get_temp::<bool>(fold_id)).unwrap_or(start));
        let text_ink = t.color("foreground");
        let mut pressed = false;
        Frame::NONE
            .fill(t.color_at(tone, 0.08))
            .stroke(Stroke::new(1.0, t.color_at(tone, frame)))
            .corner_radius(t.radius("surface"))
            .inner_margin(Margin::symmetric(12, 10))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    let (spot, _) = ui.allocate_exact_size(vec2(16.0, 16.0 + 2.0), Sense::hover());
                    icons::paint(
                        ui.painter(),
                        pos2(spot.center().x, spot.top() + 2.0 + 8.0),
                        icon,
                        16.0,
                        t.color(ink),
                    );
                    ui.add_space(10.0);
                    ui.vertical(|ui| {
                        let style = Style {
                            role: TextRole::Body,
                            wght: t.weight(crate::Weight::Medium),
                            ink: t.color(ink),
                            line_height: Some(self.metrics.relaxed),
                        };
                        if let Some(open) = open {
                            // the title's line, its chevron at the end, pressed to fold
                            let room = ui.available_width();
                            let top = ui.cursor().top();
                            ui.scope_builder(
                                egui::UiBuilder::new().max_rect(Rect::from_min_size(
                                    ui.cursor().min,
                                    vec2((room - 26.0).max(0.0), f32::INFINITY),
                                )),
                                |ui| self.sentence(ui, &title.replace(['*', '_', '`', '[', '#'], ""), &style),
                            );
                            let line = Rect::from_min_max(
                                pos2(ui.min_rect().left(), top),
                                pos2(ui.min_rect().left() + room, ui.min_rect().bottom()),
                            );
                            let hit = ui.interact(line, fold_id.with("title"), Sense::click());
                            hit.widget_info(|| WidgetInfo::selected(egui::Role::Button, true, open, &title));
                            if hit.hovered() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            pressed = hit.clicked();
                            icons::paint(
                                ui.painter(),
                                pos2(line.right() - 8.0, top + 2.0 + 8.0),
                                if open { Icon::ChevronDown } else { Icon::ChevronRight },
                                16.0,
                                t.color(ink),
                            );
                            if open && !inner.is_empty() {
                                ui.add_space(4.0);
                                self.blocks(ui, inner, text_ink, Some((4.0, 4.0)));
                            }
                        } else {
                            self.sentence(ui, &title.replace(['*', '_', '`', '[', '#'], ""), &style);
                            if !inner.is_empty() {
                                ui.add_space(4.0);
                                self.blocks(ui, inner, text_ink, Some((4.0, 4.0)));
                            }
                        }
                    });
                });
            });
        if pressed && let Some(open) = open {
            ui.data_mut(|d| d.insert_temp(fold_id, !open));
        }
    }

    /// A `![[Note]]` embed standing alone: what the app's `embed` gives for it drawn one level deep,
    /// a 2 wide rule in `border-strong` at its start and 12 in, as the web's `border-l-2 pl-3`; or,
    /// with nothing given, its link in a frame of its own.
    fn embed(&mut self, ui: &mut Ui, note: &str, heading: Option<&str>, ink: Color32) {
        let t = self.t.clone();
        let drawn = self.md.embed.and_then(|embed| embed(note, heading));
        match drawn {
            Some(text) => {
                let shown = Frame::NONE
                    .inner_margin(Margin {
                        left: 14,
                        ..Margin::ZERO
                    })
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        let mut inner = Markdown::new(&text)
                            .scale(self.md.scale)
                            .tags(self.md.tags)
                            .live(self.md.live)
                            .images(self.md.images)
                            .inline_code(self.md.inline_code);
                        inner.link_schemes = self.md.link_schemes;
                        inner.resolve_url = self.md.resolve_url;
                        if let Some(exists) = self.md.exists {
                            inner = inner.links(exists);
                        }
                        inner.link_label = self.md.link_label;
                        inner.show(ui)
                    });
                let rect = shown.response.rect;
                ui.painter().rect_filled(
                    Rect::from_min_size(rect.min, vec2(2.0, rect.height())),
                    0.0,
                    t.color("border-strong"),
                );
                let inner = shown.inner;
                self.opened = self.opened.take().or(inner.opened);
                self.tag = self.tag.take().or(inner.tag);
                self.url = self.url.take().or(inner.url);
            }
            None => {
                let link = match heading {
                    Some(heading) => format!("[[{note}#{heading}]]"),
                    None => format!("[[{note}]]"),
                };
                let style = Style {
                    role: TextRole::Body,
                    wght: 0.0,
                    ink,
                    line_height: Some(self.metrics.relaxed),
                };
                let shown = Frame::NONE
                    .stroke(Stroke::new(1.0, t.color("border")))
                    .corner_radius(t.radius("sm"))
                    .inner_margin(Margin::symmetric(4, 0))
                    .show(ui, |ui| self.sentence(ui, &link, &style));
                let _ = shown;
            }
        }
    }

    /// Fenced code in the code face on the editor's ground, framed, scrolled sideways when wide,
    /// with a copy button over its corner under the pointer.
    fn code(&mut self, ui: &mut Ui, language: &str, code: &str, copy: bool) {
        let t = self.t.clone();
        self.count += 1;
        let id = self.base.with(("code", self.count));
        let body = TextRole::Body.font(&t).size;
        let font = mono_font(ui.ctx(), mono_size(&t, body), 400.0);
        let under = ui.painter().add(Shape::Noop);
        let shown = Frame::NONE
            .fill(t.color("editor-ground"))
            .stroke(Stroke::new(1.0, t.color("input")))
            .corner_radius(t.radius("surface"))
            .inner_margin(Margin::same(12))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                egui::ScrollArea::horizontal().id_salt(id).show(ui, |ui| {
                    let text = if code.is_empty() { " " } else { code };
                    let format = |color: Color32| egui::TextFormat {
                        font_id: font.clone(),
                        color,
                        line_height: Some(self.metrics.relaxed),
                        ..Default::default()
                    };
                    // a language the fence names is colored as the editor colors it
                    let tokens = super::code_editor::fence_language(language)
                        .map(|language| super::code_editor::highlight_tokens(language, text))
                        .unwrap_or_default();
                    let mut job = LayoutJob::default();
                    let mut at = 0;
                    for token in tokens {
                        if token.from < at || token.to > text.len() {
                            continue;
                        }
                        if token.from > at {
                            job.append(&text[at..token.from], 0.0, format(t.color("foreground")));
                        }
                        let ink = token
                            .kind
                            .ink()
                            .map_or_else(|| t.color("foreground"), |key| t.color(key));
                        job.append(&text[token.from..token.to], 0.0, format(ink));
                        at = token.to;
                    }
                    if at < text.len() {
                        job.append(&text[at..], 0.0, format(t.color("foreground")));
                    }
                    let galley = ui.painter().layout_job(job);
                    let (rect, _) = ui.allocate_exact_size(galley.size(), Sense::hover());
                    self.last_end = end_of(&galley, rect.min);
                    ui.painter().galley(rect.min, galley, t.color("foreground"));
                });
            });
        let rect = shown.response.rect;
        if t.dark {
            // the editor's ground washes the input's dark ground rather than replacing it
            ui.painter().set(
                under,
                Shape::rect_filled(rect, t.radius("surface"), t.color_at("input", 0.3)),
            );
        }
        let copied_id = id.with("copied");
        let now = ui.input(|i| i.time);
        let copied = ui
            .data(|d| d.get_temp::<f64>(copied_id))
            .is_some_and(|at| now - at < 1.5);
        let hovered = ui.rect_contains_pointer(rect);
        if copy && (hovered || copied) {
            let side = t.density("control-xs");
            let spot = Rect::from_min_size(pos2(rect.right() - 8.0 - side, rect.top() + 8.0), vec2(side, side));
            let radius = t.radius("control");
            let radius = CornerRadius::same(radius.nw.min(10));
            ui.painter().rect(
                spot,
                radius,
                t.color("background"),
                Stroke::new(1.0, t.color_at("foreground", 0.1)),
                StrokeKind::Outside,
            );
            let words = &self.md.words;
            let (icon, label) = if copied {
                (Icon::Check, &words.copied)
            } else {
                (Icon::Copy, &words.copy)
            };
            let pressed = ui
                .put(spot, IconButton::new(icon, label.clone()).xs())
                .on_hover_text(label);
            if pressed.clicked() {
                ui.ctx().copy_text(code.to_owned());
                ui.data_mut(|d| d.insert_temp(copied_id, now));
            }
            if copied {
                ui.ctx().request_repaint_after_secs(0.25);
            }
        }
    }

    /// The runs of a sentence as the drawing reads them: links dropped where they are not live.
    fn runs(&self, text: &str) -> Vec<Run> {
        // a line break is a new line of the sentence
        let text = text.replace(parse::BREAK, "\n");
        let mut read = inline::read(&text, self.reading);
        for run in &mut read {
            match &mut run.link {
                Some(RunLink::Url(address)) => {
                    // the app's address first, then held to the schemes it allows
                    let resolved = match self.md.resolve_url {
                        Some(resolve) => resolve(address, MarkdownUrlUse::Link),
                        None => address.clone(),
                    };
                    if inline::link_allowed(&resolved, self.md.link_schemes) {
                        *address = resolved;
                    } else {
                        run.link = None;
                    }
                }
                Some(RunLink::Image(address)) => *address = self.image_address(address),
                _ => {}
            }
            if !self.md.live && !matches!(run.link, Some(RunLink::Footnote(_) | RunLink::Image(_))) {
                run.link = None;
            }
        }
        read
    }

    /// An image's address as it is fetched, as the web's `urlTransform`: the app's address where
    /// it gives one, which may be a `blob:` or `data:image/` address the text itself never can;
    /// else any but a `javascript:`, `vbscript:`, `data:` or `blob:` one.
    fn image_address(&self, address: &str) -> String {
        let lower = |s: &str| s.trim().to_ascii_lowercase();
        let resolved = match self.md.resolve_url {
            Some(resolve) => resolve(address, MarkdownUrlUse::Image),
            None => address.to_owned(),
        };
        let own = resolved != address && !(lower(address).starts_with("blob:") || lower(address).starts_with("data:"));
        if own && (lower(&resolved).starts_with("blob:") || lower(&resolved).starts_with("data:image/")) {
            return resolved;
        }
        // egui's own loaders' schemes (`bytes://`, `file://`) fetch nothing a script could ride on
        if inline::never_live(&resolved) || lower(&resolved).starts_with("blob:") {
            String::new()
        } else {
            resolved
        }
    }

    /// A sentence's runs as they are drawn: an image inside words, or with images off, is its alt
    /// text and address; a footnote's reference its note's number, or as written when the text
    /// defines no such note; the mark at a note's end its link back.
    fn drawn_runs(&mut self, text: &str) -> Vec<Run> {
        let mut out = Vec::new();
        for mut run in self.runs(text) {
            let (bare, ids) = parse::take_parts(&run.text);
            if !ids.is_empty() {
                run.text = bare;
                self.pending.extend(ids);
                if run.text.is_empty() {
                    continue;
                }
            }
            match run.link.clone() {
                Some(RunLink::Image(address)) => {
                    let alt = run.text.trim();
                    let address = address.trim();
                    run.text = match (alt.is_empty(), address.is_empty()) {
                        (false, false) => format!("{alt} ({address})"),
                        (false, true) => alt.to_owned(),
                        _ => address.to_owned(),
                    };
                    run.link = None;
                }
                Some(RunLink::Footnote(label)) => {
                    let key = label.to_lowercase();
                    if self.notes.contains_key(&key) {
                        let number = match self.cited.iter().position(|c| *c == key) {
                            Some(at) => at + 1,
                            None => {
                                self.cited.push(key);
                                self.cited.len()
                            }
                        };
                        run.text = number.to_string();
                    } else {
                        run.text = format!("[^{label}]");
                        run.link = None;
                    }
                }
                _ => {}
            }
            if run.link.is_none()
                && let Some((before, after)) = run.text.split_once(BACK)
                && let Some(number) = self.backs.pop_front()
            {
                let after = after.to_owned();
                if !before.is_empty() {
                    out.push(Run {
                        text: before.to_owned(),
                        ..run.clone()
                    });
                }
                out.push(Run {
                    text: "\u{21a9}".into(),
                    bold: false,
                    italic: false,
                    strike: false,
                    marked: false,
                    code: false,
                    math: false,
                    link: Some(RunLink::FootnoteBack(number)),
                });
                if !after.is_empty() {
                    out.push(Run { text: after, ..run });
                }
                continue;
            }
            out.push(run);
        }
        out
    }

    /// A paragraph of images alone, each at its own size and at most the view's width, one under
    /// another as the browser wraps them in a narrow view.
    fn images(&mut self, ui: &mut Ui, runs: &[Run]) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
            for run in runs {
                if let Some(RunLink::Image(address)) = &run.link {
                    let width = ui.available_width().max(1.0);
                    ui.add(
                        egui::Image::new(address.clone())
                            .fit_to_original_size(1.0)
                            .max_width(width)
                            .alt_text(run.text.clone()),
                    );
                }
            }
        });
    }

    /// The notes referred to, at the text's end in the order their references came: a numbered
    /// list, each note ending in its link back.
    fn footnotes(&mut self, ui: &mut Ui, ink: Color32) {
        let mut drawn = 0;
        // a note may refer to a further one, drawn after it
        while drawn < self.cited.len() {
            let number = drawn + 1;
            let mut blocks = self.notes.get(&self.cited[drawn]).cloned().unwrap_or_default();
            match blocks.last_mut() {
                Some(Block::Paragraph(text)) => text.push(BACK),
                _ => blocks.push(Block::Paragraph(BACK.to_string())),
            }
            self.backs.push_back(number);
            ui.add_space(if drawn == 0 { PARAGRAPH.0 } else { ITEM_GAP });
            let top = ui.cursor().top();
            let item = ListItem { task: None, blocks };
            self.list(ui, Some(number as u32), std::slice::from_ref(&item), ink);
            let rect = Rect::from_min_max(
                pos2(ui.max_rect().left(), top),
                pos2(ui.max_rect().right(), ui.min_rect().bottom()),
            );
            ui.data_mut(|d| d.insert_temp(self.base.with(("footnote", number)), rect));
            drawn += 1;
        }
    }

    /// One sentence wrapped in the room there is: its glyphs, the grounds under its chips and marks,
    /// its links' underlines, and a press on a link kept. Returns its area and its words.
    fn sentence(&mut self, ui: &mut Ui, text: &str, style: &Style) -> (Rect, String) {
        let t = self.t.clone();
        self.count += 1;
        let size = style.role.font(&t).size;
        let line_height = style.line_height.unwrap_or_else(|| style.role.line_height(&t));
        let link_ink = t.color("primary-ink");
        let mut job = LayoutJob::default();
        let mut spans: Vec<Span> = Vec::new();
        let mut at = 0;
        let mut pad = std::mem::take(&mut self.lead);
        let mut after_note = false;
        for run in self.drawn_runs(text) {
            let pieces = if run.code || run.math || self.md.highlight.trim().is_empty() {
                vec![(run.text.clone(), false)]
            } else {
                inline::marks(&run.text, self.md.highlight)
            };
            for (piece, marked) in pieces {
                if piece.is_empty() {
                    continue;
                }
                let missing = matches!(&run.link, Some(RunLink::Note { target, .. }) if self.md.exists.is_some_and(|exists| !exists(target)));
                let mut ink = match &run.link {
                    Some(_) => link_ink,
                    None => style.ink,
                };
                // a mention of the reader stands on warning in the foreground
                let reader = matches!(&run.link, Some(RunLink::Mention(id)) if self.md.me == Some(id.as_str()));
                if reader {
                    ink = t.color("foreground");
                }
                if marked {
                    ink = t.color("primary-ink");
                }
                if missing {
                    ink = ink.gamma_multiply(0.6);
                }
                // code, and a formula as its source (proposal f62), in the code face
                let rich = if run.code || run.math {
                    RichText::new(&piece)
                        .font(mono_font(ui.ctx(), mono_size(&t, size), 400.0))
                        .color(ink)
                        .line_height(Some(line_height))
                } else {
                    let mut rich = style.role.rich(&t, &piece).color(ink);
                    if style.line_height.is_some() {
                        rich = rich.line_height(Some(line_height));
                    }
                    if run.bold {
                        rich = rich.variation("wght", t.weight(crate::Weight::Semibold));
                    } else if matches!(run.link, Some(RunLink::Mention(_))) {
                        rich = rich.variation("wght", t.weight(crate::Weight::Medium));
                    } else if style.wght > 0.0 {
                        rich = rich.variation("wght", style.wght);
                    }
                    if run.italic {
                        rich = rich.italics();
                    }
                    if run.strike {
                        rich = rich.strikethrough();
                    }
                    rich
                };
                let note = matches!(run.link, Some(RunLink::Footnote(_)));
                if note {
                    // a footnote's reference, superscript: at three quarters of the size, its
                    // baseline raised half its size, as the browser's `sup`; its box shorter than
                    // the line and set at its top. References side by side keep a gap, so they
                    // read as 2 3 and not 23
                    let small = (size * 0.75).round();
                    let mut alone = LayoutJob::default();
                    rich.size(small)
                        .append_to(&mut alone, ui.style(), FontSelection::Default, Align::Min);
                    // a run is one section
                    for section in alone.sections.into_iter().take(1) {
                        let mut format = section.format;
                        format.valign = Align::TOP;
                        format.line_height = Some((line_height - 8.0).max(small));
                        let room = if after_note { 4.0 } else { 0.0 };
                        job.append(&alone.text, room, format);
                    }
                } else {
                    rich.append_to(&mut job, ui.style(), FontSelection::Default, Align::Min);
                }
                after_note = note;
                let code = match (run.code, self.md.inline_code) {
                    (false, _) | (true, MarkdownInlineCode::Plain) => None,
                    (true, MarkdownInlineCode::Wash) if self.cell => None,
                    // `bg-muted px-1`
                    (true, MarkdownInlineCode::Chip) => Some((t.color("muted"), CHIP_PAD)),
                    // `bg-secondary px-0.5`
                    (true, MarkdownInlineCode::Wash) => Some((t.color("secondary"), WASH_PAD)),
                };
                let chip = if let Some((_, pad)) = code {
                    pad
                } else if matches!(run.link, Some(RunLink::Tag(_))) {
                    CHIP_PAD
                } else if matches!(run.link, Some(RunLink::Mention(_))) {
                    MENTION_PAD
                } else {
                    0.0
                };
                if let Some(section) = job.sections.last_mut() {
                    section.leading_space += pad + chip;
                }
                pad = chip;
                let ground = if let Some((color, pad)) = code {
                    Some((color, t.radius("sm"), pad))
                } else if run.code {
                    None
                } else if matches!(run.link, Some(RunLink::Tag(_))) {
                    Some((t.color_at("primary", 0.12), t.radius("sm"), CHIP_PAD))
                } else if reader {
                    Some((t.color_at("warning", 0.2), t.radius("sm"), MENTION_PAD))
                } else if matches!(run.link, Some(RunLink::Mention(_))) {
                    Some((t.color_at("primary", 0.12), t.radius("sm"), MENTION_PAD))
                } else if marked {
                    Some((t.color_at("primary", 0.15), t.radius("mini"), 0.0))
                } else if run.marked {
                    // `==words==`: `bg-warning/25`, in the text's own ink
                    Some((t.color_at("warning", 0.25), t.radius("mini"), 0.0))
                } else {
                    None
                };
                let underline = match &run.link {
                    Some(RunLink::Note { .. } | RunLink::Url(_) | RunLink::Footnote(_) | RunLink::FootnoteBack(_)) => {
                        Some(ink)
                    }
                    _ => None,
                };
                let count = piece.chars().count();
                spans.push(Span {
                    from: at,
                    to: at + count,
                    ground,
                    underline,
                    link: run.link.clone(),
                    words: piece,
                });
                at += count;
            }
        }
        if job.sections.is_empty() {
            style
                .role
                .rich(&t, " ")
                .append_to(&mut job, ui.style(), FontSelection::Default, Align::Min);
        }
        job.wrap.max_width = ui.available_width();
        let galley = ui.painter().layout_job(job);
        let words = galley.text().to_owned();
        let (rect, response) = ui.allocate_exact_size(galley.size(), Sense::hover());
        response.widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, galley.text()));
        if let Some(first) = &mut self.first_baseline
            && !first.is_finite()
        {
            *first = galley
                .rows
                .first()
                .and_then(|r| r.row.glyphs.first().map(|g| rect.top() + r.pos.y + g.pos.y))
                .unwrap_or(rect.top());
        }
        self.last_end = end_of(&galley, rect.min).or(self.last_end);
        if !ui.is_rect_visible(rect) {
            return (rect, words);
        }
        let origin = rect.min;
        for span in &spans {
            if let Some((color, radius, pad)) = span.ground {
                for piece in pieces(&galley, origin, span.from, span.to) {
                    ui.painter()
                        .rect_filled(piece.rect.expand2(vec2(pad, 0.0)), radius, color);
                }
            }
        }
        ui.painter().galley(origin, galley.clone(), style.ink);
        for span in &spans {
            if let Some(color) = span.underline {
                for piece in pieces(&galley, origin, span.from, span.to) {
                    let y = (piece.baseline + UNDERLINE_DROP).round() + 0.5;
                    ui.painter()
                        .hline(piece.rect.left()..=piece.rect.right(), y, Stroke::new(1.0, color));
                }
            }
        }
        // a press on a link: runs of one link side by side are one link
        let mut k = 0;
        while k < spans.len() {
            let Some(link) = spans[k].link.clone() else {
                k += 1;
                continue;
            };
            let mut end = k + 1;
            while end < spans.len() && spans[end].link.as_ref() == Some(&link) {
                end += 1;
            }
            let words: String = spans[k..end].iter().map(|s| s.words.as_str()).collect();
            for (row, piece) in pieces(&galley, origin, spans[k].from, spans[end - 1].to)
                .iter()
                .enumerate()
            {
                let pad = spans[k].ground.map_or(0.0, |g| g.2);
                // a mention is a button only when it opens; otherwise its person's name on hover
                let person = match &link {
                    RunLink::Mention(id) => self.md.people.iter().find(|p| &p.id == id),
                    _ => None,
                };
                let opens = (person.is_none() || self.md.mention_opens) && self.md.live;
                let hit = ui.interact(
                    piece.rect.expand2(vec2(pad, 0.0)),
                    self.base.with((self.count, k, row)),
                    if opens { Sense::click() } else { Sense::hover() },
                );
                // a link that wraps is named once, on its first row
                if row == 0 {
                    let role = match (person.is_some(), opens) {
                        (false, _) => egui::Role::Link,
                        (true, true) => egui::Role::Button,
                        (true, false) => egui::Role::Label,
                    };
                    let name = match &link {
                        RunLink::FootnoteBack(number) => {
                            self.md.words.footnote_back.replace("{number}", &number.to_string())
                        }
                        _ => words.clone(),
                    };
                    hit.widget_info(|| WidgetInfo::labeled(role, true, &name));
                }
                if hit.hovered() && opens {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    if person.is_some() {
                        let y = (piece.baseline + UNDERLINE_DROP).round() + 0.5;
                        let ink = if matches!(&link, RunLink::Mention(id) if self.md.me == Some(id.as_str())) {
                            t.color("foreground")
                        } else {
                            t.color("primary-ink")
                        };
                        ui.painter()
                            .hline(piece.rect.left()..=piece.rect.right(), y, Stroke::new(1.0, ink));
                    }
                }
                let hit = match person {
                    Some(person) => hit.on_hover_text(&person.name),
                    None => hit,
                };
                // a footnote's reference: the first of a note's stands where its link back goes
                if let RunLink::Footnote(_) = &link
                    && row == 0
                    && let Ok(number) = words.parse::<usize>()
                    && self.referred.insert(number)
                {
                    ui.data_mut(|d| d.insert_temp(self.base.with(("footnote-ref", number)), piece.rect));
                }
                if hit.clicked() {
                    match &link {
                        RunLink::Note { target, heading } => self.opened = Some((target.clone(), heading.clone())),
                        RunLink::Tag(tag) => self.tag = Some(tag.clone()),
                        RunLink::Url(url) => self.url = Some(url.clone()),
                        RunLink::Mention(id) => self.mention = Some(id.clone()),
                        RunLink::Footnote(_) | RunLink::FootnoteBack(_) => {
                            let to = match &link {
                                RunLink::FootnoteBack(number) => self.base.with(("footnote-ref", *number)),
                                _ => self.base.with(("footnote", words.parse::<usize>().unwrap_or(0))),
                            };
                            if let Some(rect) = ui.data(|d| d.get_temp::<Rect>(to)) {
                                ui.scroll_to_rect(rect.with_min_y(rect.top() - SCROLL_MARGIN), Some(Align::TOP));
                            }
                        }
                        RunLink::Image(_) => {}
                    }
                }
            }
            k = end;
        }
        (rect, words)
    }
}
