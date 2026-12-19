//! A page's head and the states a page is in before its content: loading, refused, missing, not
//! answering, and empty, after sokkel-ui's `PageHeader` and `PageState`.

use egui::{Align, Frame, Layout, Margin, Stroke, Ui, vec2};

use super::spinner;
use crate::{Button, ButtonSize, ButtonVariant, Icon, IconButton, TextRole, icons, tokens};

/// The content's own padding for a page to sit in, after sokkel-ui's `Page`: the density's page
/// inset across (the wide one where the room is 640 or wider, the phone-sized one below it), the
/// page top over it and 40 under it, its parts the page gap apart.
pub struct Page;

impl Page {
    /// The page in a scroller of its own, as the shell's `main` scrolls a page taller than the
    /// window. A page that fills the window with a part that scrolls itself (a table) uses
    /// [`Page::show`] instead, so that part can take the room left.
    pub fn scroll<R>(ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> R {
        egui::ScrollArea::vertical()
            .id_salt("sokkel-page")
            .auto_shrink([false, false])
            .show(ui, |ui| Self::show(ui, content))
            .inner
    }

    pub fn show<R>(ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> R {
        // the room the page's scroller gives, its thin track included, as the web's `100cqi`
        let room = ui.available_width() + super::frame::scroll_gutter(&tokens(ui.ctx()));
        Self::show_in(ui, room, content)
    }

    /// The page in a scroller of its own inside a pane of a wider page (a split pane's side, the
    /// room beside a column), its inset read from `container`, the width of the shell's page it
    /// stands in, as the web's `cqi` reads the page's container rather than the pane.
    pub fn scroll_in<R>(ui: &mut Ui, container: f32, content: impl FnOnce(&mut Ui) -> R) -> R {
        egui::ScrollArea::vertical()
            .id_salt("sokkel-page")
            .auto_shrink([false, false])
            .show(ui, |ui| Self::show_in(ui, container, content))
            .inner
    }

    /// The page's padding for a page whose container is `container` wide.
    pub fn show_in<R>(ui: &mut Ui, container: f32, content: impl FnOnce(&mut Ui) -> R) -> R {
        let t = tokens(ui.ctx());
        let room = container;
        let inset = if room >= 640.0 {
            t.density("page-inset-wide")
        } else {
            t.density("page-inset-narrow")
        };
        Frame::new()
            .inner_margin(Margin {
                left: inset as i8,
                right: inset as i8,
                top: t.density("page-top") as i8,
                bottom: 40,
            })
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = t.density("page-gap");
                content(ui)
            })
            .inner
    }
}

/// A page's head: its title (with a count, and a code under it), a description, and the page's
/// actions at the end of the row.
pub struct PageHeader<'a> {
    title: String,
    count: Option<String>,
    code: Option<String>,
    description: Option<String>,
    back: Option<String>,
    chips: Vec<(String, crate::ChipTone)>,
    meta: Vec<String>,
    meta_row: bool,
    meta_line: Option<crate::MetaLine>,
    edit: Option<crate::InlineEdit>,
    edit_description: Option<crate::InlineEdit>,
    trail: Vec<crate::Crumb>,
    trail_in_top: bool,
    in_shell: bool,
    aside: Option<Tools<'a>>,
    lead: Option<Tools<'a>>,
    items: Vec<ToolbarItem>,
    primary: Option<ToolbarItem>,
    words_only: bool,
    actions_fill: Option<bool>,
    single_line: bool,
    words: PageHeaderWords,
}

/// Something drawn into the header's room: its aside, its lead.
type Tools<'a> = Box<dyn FnOnce(&mut Ui) + 'a>;

/// The words a page header says, English by default, after sokkel-ui's `PAGE_HEADER_WORDS`.
#[derive(Clone, Debug)]
pub struct PageHeaderWords {
    /// The back button's name, where [`PageHeader::back`] gives none.
    pub back: String,
    /// The trail's name.
    pub trail: String,
    /// The button that holds the items the header has no room for.
    pub more: String,
    /// The chevron that opens an item's related ways.
    pub more_ways: String,
}

impl Default for PageHeaderWords {
    fn default() -> Self {
        Self {
            back: "Back".into(),
            trail: "Where you are".into(),
            more: "More".into(),
            more_ways: "More ways".into(),
        }
    }
}

/// An action that gives way, after sokkel-ui's `ToolbarItem`: drawn as a button while the row has
/// room for it, and listed in More when it does not.
#[derive(Clone, Debug)]
pub struct ToolbarItem {
    /// What the app knows it by; a press answers it.
    pub id: String,
    /// Its name: its entry in More, and its face in the row unless `face` is given.
    pub label: String,
    /// A shorter face in the row, where the page names the rest: "New" here, "New job" in `label`.
    pub face: Option<String>,
    pub icon: Option<Icon>,
    pub disabled: bool,
    /// Why it cannot be used now: shut but reachable, the reason in its tooltip and under its entry.
    pub reason: Option<String>,
    /// It destroys: its entry in More in the critical ink.
    pub destructive: bool,
    /// Related ways to do it: a chevron beside it in the row opens them; in More they follow its
    /// own entry, set apart as a group.
    pub ways: Vec<String>,
}

impl ToolbarItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            face: None,
            icon: None,
            disabled: false,
            reason: None,
            destructive: false,
            ways: Vec::new(),
        }
    }

    pub fn face(mut self, face: impl Into<String>) -> Self {
        self.face = Some(face.into());
        self
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn reason(mut self, reason: impl Into<String>) -> Self {
        self.reason = Some(reason.into());
        self
    }

    pub fn destructive(mut self, destructive: bool) -> Self {
        self.destructive = destructive;
        self
    }

    pub fn ways(mut self, ways: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.ways = ways.into_iter().map(Into::into).collect();
        self
    }

    fn shut(&self) -> bool {
        self.disabled || self.reason.is_some()
    }
}

/// What a page header was asked this frame.
#[derive(Clone, Debug, Default)]
pub struct PageHeaderResponse {
    /// Its back button was pressed.
    pub back: bool,
    /// The title saved in place, with [`PageHeader::edit_title`].
    pub renamed: Option<String>,
    /// The description saved in place, with [`PageHeader::edit_description`].
    pub described: Option<String>,
    /// A link in the [`PageHeader::meta_line`] was pressed: its index among the line's items.
    pub meta_link: Option<usize>,
    /// A crumb of the [`PageHeader::trail`] that is a link was pressed: its index.
    pub crumb: Option<usize>,
    /// An item or the primary was pressed, in the row or in More: its id.
    pub item: Option<String>,
    /// One of an item's related ways was chosen: the item's id and the way's index.
    pub way: Option<(String, usize)>,
}

impl<'a> PageHeader<'a> {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            count: None,
            code: None,
            description: None,
            back: None,
            chips: Vec::new(),
            meta: Vec::new(),
            meta_row: false,
            meta_line: None,
            edit: None,
            edit_description: None,
            trail: Vec::new(),
            trail_in_top: true,
            in_shell: false,
            aside: None,
            lead: None,
            items: Vec::new(),
            primary: None,
            words_only: false,
            actions_fill: None,
            single_line: false,
            words: PageHeaderWords::default(),
        }
    }

    /// Small facts under the title and the description, 8 down, as the web's `meta` holding a
    /// `MetaLine`: its items at the text size with `sm`, a link among them answered as
    /// [`PageHeaderResponse::meta_link`].
    pub fn meta_line(mut self, line: crate::MetaLine) -> Self {
        self.meta_line = Some(line);
        self
    }

    /// The title edited where it stands, as sokkel-ui's `InlineEdit` with `variant="title"` in the
    /// header's `title`: `label` names its editor, and `validate` refuses a title with a message.
    /// The title saved comes back as [`PageHeaderResponse::renamed`].
    pub fn edit_title(mut self, label: impl Into<String>, validate: impl Fn(&str) -> Option<String> + 'static) -> Self {
        self.edit = Some(
            crate::InlineEdit::new(("page-title", &self.title), label, self.title.clone())
                .title()
                .validate(validate),
        );
        self
    }

    /// The description edited where it stands, as sokkel-ui's `InlineEdit` with
    /// `editor="multiline"` in the header's `description`: `label` names its editor, and
    /// `placeholder` stands for an empty one. The description saved comes back as
    /// [`PageHeaderResponse::described`].
    pub fn edit_description(mut self, label: impl Into<String>, placeholder: impl Into<String>) -> Self {
        let value = self.description.take().unwrap_or_default();
        self.edit_description = Some(
            crate::InlineEdit::new(("page-description", &self.title), label, value)
                .multiline(true)
                .placeholder(placeholder),
        );
        self
    }

    /// The description as an `InlineEdit` the app makes, standing where the description stands, as
    /// the web's `description` holding an `<InlineEdit>` of its own (one line, as a playlist's
    /// line under its name, where [`edit_description`](Self::edit_description) edits several).
    /// The description saved comes back as [`PageHeaderResponse::described`].
    pub fn description_edit(mut self, edit: crate::InlineEdit) -> Self {
        self.description = None;
        self.edit_description = Some(edit);
        self
    }

    /// A back button before the title, named `label` ("Back"): the way to the page this one is in.
    pub fn back(mut self, label: impl Into<String>) -> Self {
        self.back = Some(label.into());
        self
    }

    /// A chip under the description, 8 down: the thing's state (sokkel-ui's `meta` with a
    /// `StatusChip`); each call adds one more on the line.
    pub fn chip(mut self, label: impl Into<String>, tone: crate::ChipTone) -> Self {
        self.chips.push((label.into(), tone));
        self
    }

    /// Words after the chips on their line, muted, such as how long the thing has been open; each
    /// call adds more, 6 after the last.
    pub fn meta(mut self, meta: impl Into<String>) -> Self {
        self.meta.push(meta.into());
        self
    }

    /// The chips and the meta as one tight row, 6 apart, as an app's `Row gap="xs"` in the
    /// web's `meta`; 12 apart, the header's own gap, otherwise.
    pub fn meta_row(mut self, row: bool) -> Self {
        self.meta_row = row;
        self
    }

    /// How many the page lists, after its title in figures.
    pub fn count(mut self, count: impl ToString) -> Self {
        self.count = Some(count.to_string());
        self
    }

    /// The thing's code or id, in mono under the title. With an empty title the code is the title
    /// (the web's `identityOf`: the name, else the code), in the code face on one line.
    pub fn code(mut self, code: impl Into<String>) -> Self {
        self.code = Some(code.into());
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// The places above this page, the furthest first, drawn small over the title, a chevron after
    /// each; a crumb that is a link answers its press as [`PageHeaderResponse::crumb`]. In a shell
    /// ([`PageHeader::in_shell`]) the trail goes to the top bar instead.
    pub fn trail(mut self, crumbs: impl IntoIterator<Item = crate::Crumb>) -> Self {
        self.trail = crumbs.into_iter().collect();
        self
    }

    /// Inside a shell (the default there), states the trail for the shell's top bar rather than
    /// drawing it, as the web's `trailInTop`; `false` draws it here inside a shell too.
    pub fn trail_in_top(mut self, in_top: bool) -> Self {
        self.trail_in_top = in_top;
        self
    }

    /// The header stands in a [`Shell`](crate::Shell) whose top bar is
    /// [`TopBar::in_shell`](crate::TopBar::in_shell), as the web's `inShell` context: the trail is
    /// stated for that bar (ending at the place above this page) and not drawn here.
    pub fn in_shell(mut self, in_shell: bool) -> Self {
        self.in_shell = in_shell;
        self
    }

    /// A picture before the title block, centered on it down the side of every line, 12 before
    /// them: an avatar, a project's mark, artwork. After the back button where there is one.
    pub fn aside(mut self, aside: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.aside = Some(Box::new(aside));
        self
    }

    /// A part at the actions' start that is not a verb, such as a status chip; it never folds.
    pub fn lead(mut self, lead: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.lead = Some(Box::new(lead));
        self
    }

    /// Actions before the header's own that move, from the last, into More as the header narrows,
    /// drawn as outline buttons; the actions then take the room the title leaves.
    pub fn items(mut self, items: impl IntoIterator<Item = ToolbarItem>) -> Self {
        self.items = items.into_iter().collect();
        self
    }

    /// The primary action after the items and More, filled, never folding; its related ways under
    /// a chevron beside it.
    pub fn primary(mut self, primary: ToolbarItem) -> Self {
        self.primary = Some(primary);
        self
    }

    /// The items and the primary by their words alone, their icons kept for More.
    pub fn words_only(mut self, words_only: bool) -> Self {
        self.words_only = words_only;
        self
    }

    /// The actions take the room the title leaves rather than their own width, for one part that
    /// spans it and folds what does not fit. Set by [`PageHeader::items`] and
    /// [`PageHeader::primary`].
    pub fn actions_fill(mut self, fill: bool) -> Self {
        self.actions_fill = Some(fill);
        self
    }

    /// Keeps the title to one line, cut short with an ellipsis and the whole of it on hover.
    pub fn single_line(mut self, single_line: bool) -> Self {
        self.single_line = single_line;
        self
    }

    pub fn words(mut self, words: PageHeaderWords) -> Self {
        self.words = words;
        self
    }

    /// Draw the head, with `actions` laid out from the row's end.
    pub fn show(mut self, ui: &mut Ui, actions: impl FnOnce(&mut Ui)) -> PageHeaderResponse {
        let t = tokens(ui.ctx());
        let ink = t.color_or("page-title-ink", t.color("foreground"));
        let mut answer = PageHeaderResponse::default();
        let width = ui.available_width();
        // the actions' width and the aside's as last drawn
        let actions_id = ui.scope_id().with("page-header-actions");
        let aside_id = ui.scope_id().with("page-header-aside");
        let natural_id = ui.scope_id().with("page-header-natural");
        let actions_width: f32 = ui.data(|d| d.get_temp(actions_id)).unwrap_or(0.0);
        // in a shell the trail goes to the top bar, ending at the place above this page
        let to_top = self.trail_in_top && self.in_shell;
        if to_top && !self.trail.is_empty() {
            crate::state_shell_trail(ui.ctx(), &self.trail, true);
        }
        let trailed = !to_top && !self.trail.is_empty();
        let folding = !self.items.is_empty() || self.primary.is_some();
        let fill = self.actions_fill.unwrap_or(folding) || folding;
        // the code stands as the title where there is no name, on one line in the code face
        let code_title = self.title.is_empty() && self.edit.is_none() && self.code.is_some();
        let heading = if code_title {
            self.code.clone().unwrap_or_default()
        } else {
            self.title.clone()
        };
        let one_line = self.single_line || code_title;
        let title_font = if code_title {
            let spec = t.text(TextRole::PageTitle.key());
            crate::mono_font(ui.ctx(), crate::mono_size(&t, spec.size), spec.weight)
        } else {
            TextRole::PageTitle.font(&t)
        };
        // the lines start after the back button (8, or 12 beside an aside) and the aside (12)
        let beside = self.aside.is_some();
        let gap = if beside { 12.0 } else { 8.0 };
        let aside_width: f32 = if beside {
            ui.data(|d| d.get_temp(aside_id)).unwrap_or(0.0)
        } else {
            0.0
        };
        // the back button is IconButton at sm: control-sm square, a finger square on a phone
        let back_side = super::finger_tall(ui.ctx(), &t, t.density("control-sm"));
        let lines_x =
            if self.back.is_some() { back_side + gap } else { 0.0 } + if beside { aside_width + 12.0 } else { 0.0 };
        // the lines' own width, for actions that take the room the title leaves: the title with
        // its count, the trail, the code, the description to its measure, and the rest as last drawn
        let own = |ui: &Ui, text: egui::RichText, font: egui::FontId| {
            egui::WidgetText::from(text)
                .into_galley(ui, Some(egui::TextWrapMode::Extend), f32::INFINITY, font)
                .size()
                .x
        };
        let zero = ui.fonts_mut(|f| f.glyph_width(&TextRole::Body.font(&t), '0'));
        let mut natural: f32 = ui.data(|d| d.get_temp(natural_id)).unwrap_or(0.0);
        let title_own = own(
            ui,
            egui::RichText::new(&heading).font(title_font.clone()),
            title_font.clone(),
        ) + self.count.as_ref().map_or(0.0, |c| {
            8.0 + own(ui, TextRole::Help.rich(&t, c), TextRole::Help.font(&t))
        });
        natural = natural.max(title_own);
        if trailed {
            let crumbs: f32 = self
                .trail
                .iter()
                .map(|c| own(ui, TextRole::Help.rich(&t, &c.label), TextRole::Help.font(&t)) + 4.0 + 12.0 + 4.0)
                .sum();
            natural = natural.max(crumbs - 4.0);
        }
        if let Some(description) = &self.description {
            let wide = own(ui, TextRole::Body.rich(&t, description), TextRole::Body.font(&t));
            natural = natural.max(wide.min(65.0 * zero));
        }
        let block_own = lines_x + natural;
        let more = self.description.is_some()
            || self.edit_description.is_some()
            || !self.chips.is_empty()
            || !self.meta.is_empty()
            || self.meta_line.is_some();
        // how the row shares its width, by the header's own box
        // the actions take at least 128, or what they cannot fold away (the primary, More and the
        // lead) as last drawn
        let least = ui
            .data(|d| d.get_temp::<f32>(actions_id.with("least")))
            .unwrap_or(0.0)
            .max(128.0);
        let (wrapped, block_max, room) = if fill {
            if width >= 512.0 {
                // one line: the title its own width up to 60 percent, the actions the rest, at
                // least their least, both giving way by their bases where that is more than the row
                let basis = block_own.min(0.6 * width);
                let over = basis + 16.0 + least - width;
                let block = if over > 0.0 {
                    (basis - over * basis / (basis + least))
                        .min(width - 16.0 - least)
                        .max(0.0)
                } else {
                    basis
                };
                (false, block, width - 16.0 - block)
            } else if block_own + 16.0 + least > width {
                (true, width, width)
            } else {
                (false, block_own, width - 16.0 - block_own)
            }
        } else {
            // the actions wrap under the words once the words would have less than their basis
            // beside them: 16rem for words with more under the title; a title alone its own width
            // below 512 and 8rem from it
            let basis = if more {
                256.0
            } else if width >= 512.0 {
                128.0
            } else {
                block_own
            };
            let wrapped = actions_width > 0.0 && basis + 16.0 + actions_width > width;
            let block = if actions_width > 0.0 && !wrapped {
                (width - actions_width - 16.0).max(basis)
            } else {
                width
            };
            (wrapped, block, actions_width)
        };
        let words = self.words.clone();
        let items = std::mem::take(&mut self.items);
        let primary = self.primary.take();
        let words_only = self.words_only;
        let mut lead = self.lead.take();
        let mut actions = Some(actions);
        let mut aside = self.aside.take();
        let mut acted = ActionsAnswer::default();
        // the actions as one group from the row's end: the app's, the primary, More, the items that
        // fit and the lead; their width kept for the next frame
        let mut draw_actions = |ui: &mut Ui, room: f32| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let end = ui.cursor().right();
            if let Some(actions) = actions.take() {
                if fill && !folding {
                    // the app's part spans the room the lead leaves
                    let lead_width: f32 = ui.data(|d| d.get_temp(actions_id.with("lead"))).unwrap_or(0.0);
                    let span = (room - if lead.is_some() { lead_width + 8.0 } else { 0.0 }).max(0.0);
                    ui.allocate_ui_with_layout(
                        egui::vec2(span, ui.available_height()),
                        Layout::right_to_left(Align::Center),
                        |ui| {
                            ui.set_min_width(span);
                            actions(ui);
                        },
                    );
                } else {
                    actions(ui);
                }
            }
            if folding {
                let app = (end - ui.cursor().right()).max(0.0);
                acted = toolbar(
                    ui,
                    &items,
                    primary.as_ref(),
                    words_only,
                    &words,
                    room - app,
                    lead.is_some(),
                    actions_id,
                );
            }
            if let Some(lead) = lead.take() {
                let before = ui.cursor().right();
                // centered on the buttons' line
                ui.allocate_ui_with_layout(
                    egui::vec2(ui.available_width(), t.density("control-sm")),
                    Layout::right_to_left(Align::Center),
                    lead,
                );
                let took = (before - ui.cursor().right() - 8.0).max(0.0);
                remember(ui, actions_id.with("lead"), took);
            }
            if !fill {
                let drawn = if ui.min_rect().width() > 0.0 {
                    (end - ui.min_rect().left()).max(0.0)
                } else {
                    0.0
                };
                remember(ui, actions_id, drawn);
            }
        };
        let back_label = self
            .back
            .clone()
            .map(|label| if label.is_empty() { words.back.clone() } else { label });
        let trail_height = if trailed {
            t.text(TextRole::Help.key()).line_height
        } else {
            0.0
        };
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let start = ui.cursor().left();
            // the back button on the title's line, under the trail
            if let Some(label) = &back_label {
                // beside an editable title, centered on its words below the 2 it is padded down
                let line = TextRole::PageTitle.font(&t).size * 1.25 + if self.edit.is_some() { 4.0 } else { 0.0 };
                let (slot, _) = ui.allocate_exact_size(
                    egui::vec2(back_side, trail_height + line.max(back_side)),
                    egui::Sense::hover(),
                );
                let button = egui::Rect::from_center_size(
                    egui::pos2(slot.center().x, slot.top() + trail_height + line.max(back_side) / 2.0),
                    egui::vec2(back_side, back_side),
                );
                let corner = t.radius("control").at_most(12);
                let hit = ui.interact(button, ui.scope_id().with("page-back"), egui::Sense::click());
                hit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
                let glyph = if hit.hovered() {
                    ui.painter().rect_filled(button, corner, t.color("hover"));
                    t.color("foreground")
                } else {
                    t.color("muted-foreground")
                };
                icons::paint(ui.painter(), button.center(), Icon::ChevronLeft, 16.0, glyph);
                super::focus_ring(ui.painter(), &t, button, corner, &hit);
                answer.back = hit.clicked();
                ui.add_space(gap);
            }
            // the aside's room, drawn once the lines are, centered on them
            let aside_x = ui.cursor().left();
            if beside {
                ui.add_space(aside_width + 12.0);
            }
            let lines = (block_max - (ui.cursor().left() - start)).max(0.0);
            let block = ui.vertical(|ui| {
                ui.set_max_width(lines);
                let mut drawn: f32 = 0.0;
                // the code right under the title, the description 4 under what is over it
                ui.spacing_mut().item_spacing.y = 0.0;
                if trailed {
                    answer.crumb = page_trail(ui, &t, &self.trail, &words.trail);
                }
                // an editable title stands as its own inline edit
                let edit = self.edit.take();
                if let Some(edit) = edit {
                    // the count 8 after the title's editor, standing on its line
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        answer.renamed = edit.show(ui);
                        if let Some(count) = &self.count {
                            // on the title's baseline: its line's foot less the count's
                            let title = t.text(TextRole::PageTitle.key()).line_height;
                            let help = t.text(TextRole::Help.key()).line_height;
                            ui.vertical(|ui| {
                                ui.add_space((2.0 + title - help - 2.0).max(0.0));
                                ui.label(TextRole::Help.rich(&t, count).color(t.color("muted-foreground")));
                            });
                        }
                        drawn = drawn.max(ui.min_rect().width());
                    });
                } else {
                    // the title, and the count 8 after it standing on the title's baseline
                    let count = self.count.as_ref().map(|count| {
                        egui::WidgetText::from(TextRole::Help.rich(&t, count)).into_galley(
                            ui,
                            Some(egui::TextWrapMode::Extend),
                            f32::INFINITY,
                            TextRole::Help.font(&t),
                        )
                    });
                    let beside_count = count.as_ref().map_or(0.0, |c| 8.0 + c.size().x);
                    let mode = if one_line {
                        egui::TextWrapMode::Truncate
                    } else {
                        egui::TextWrapMode::Wrap
                    };
                    let rich = egui::RichText::new(&heading).font(title_font.clone());
                    let rich = if code_title {
                        rich
                    } else {
                        TextRole::PageTitle.rich(&t, &heading)
                    };
                    let title = egui::WidgetText::from(rich).into_galley(
                        ui,
                        Some(mode),
                        if one_line {
                            (ui.available_width() - beside_count).max(1.0)
                        } else {
                            ui.available_width()
                        },
                        title_font.clone(),
                    );
                    let width = title.size().x + beside_count;
                    let (row, hover) = ui.allocate_exact_size(egui::vec2(width, title.size().y), egui::Sense::hover());
                    let baseline = |galley: &egui::Galley| {
                        galley
                            .rows
                            .first()
                            .and_then(|r| r.glyphs.first().map(|g| r.pos.y + g.pos.y))
                            .unwrap_or(galley.size().y)
                    };
                    let line = baseline(&title);
                    let title_width = title.size().x;
                    // a title cut short says the whole of it on hover
                    if title.elided {
                        let _ = super::tooltip(hover, heading.clone());
                    }
                    if let Some(count) = count {
                        let at = egui::pos2(row.left() + title_width + 8.0, row.top() + line - baseline(&count));
                        ui.painter().galley(at, count, t.color("muted-foreground"));
                    }
                    ui.painter().galley(row.min, title, ink);
                }
                if let Some(code) = self.code.as_ref().filter(|_| !code_title) {
                    let mono = crate::mono_font(
                        ui.ctx(),
                        crate::mono_small_size(&t, TextRole::Help.font(&t).size),
                        400.0,
                    );
                    // cut short where it is wider than the lines, the whole of it on hover
                    let galley = egui::WidgetText::from(egui::RichText::new(code).font(mono.clone())).into_galley(
                        ui,
                        Some(egui::TextWrapMode::Truncate),
                        ui.available_width().max(1.0),
                        mono,
                    );
                    let elided = galley.elided;
                    let (place, hover) = ui.allocate_exact_size(galley.size(), egui::Sense::hover());
                    ui.painter().galley(place.min, galley, t.color("muted-foreground"));
                    if elided {
                        let _ = super::tooltip(hover, code.clone());
                    }
                }
                if let Some(edit) = self.edit_description.take() {
                    ui.add_space(4.0);
                    ui.set_max_width((65.0 * zero).min(ui.max_rect().width()));
                    // muted under the title, as the web's description the edit inherits its ink from
                    answer.described = edit.ink(t.color("muted-foreground")).show(ui);
                }
                if let Some(description) = &self.description {
                    ui.add_space(4.0);
                    // `max-w-prose`: 65 widths of "0" in the body's type
                    ui.set_max_width((65.0 * zero).min(ui.max_rect().width()));
                    ui.label(TextRole::Body.rich(&t, description).color(t.color("muted-foreground")));
                }
                if !self.chips.is_empty() || !self.meta.is_empty() {
                    // the chips and the meta, 6 down (layout.metaTop): 12 apart as the header's
                    // own `gap-x-3`, or 6 where the app gives them as one `Row gap="xs"`, wrapping
                    // with 4 between their lines (layout.metaRowGap)
                    ui.add_space(6.0);
                    // the line as tall as its chips, not a control's height: set before the row is made
                    let kept = ui.spacing().interact_size.y;
                    ui.spacing_mut().interact_size.y = 0.0;
                    let row = ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().interact_size.y = kept;
                        ui.spacing_mut().item_spacing = egui::vec2(if self.meta_row { 6.0 } else { 12.0 }, 4.0);
                        for (label, tone) in &self.chips {
                            ui.add(crate::Chip::new(label.clone()).tone(*tone));
                        }
                        for meta in &self.meta {
                            ui.label(TextRole::Help.rich(&t, meta).color(t.color("muted-foreground")));
                        }
                    });
                    drawn = drawn.max(row.response.rect.width());
                    ui.spacing_mut().interact_size.y = kept;
                }
                if let Some(line) = self.meta_line.take() {
                    // as the web's meta row in the text's own line height, 6 under what is over it
                    ui.add_space(6.0);
                    let before = ui.min_rect();
                    answer.meta_link = line.show_links(ui).pressed;
                    drawn = drawn.max(ui.min_rect().right() - before.left());
                }
                drawn
            });
            // the lines' own width where it is only known once drawn
            let drawn = block.inner;
            if (drawn - ui.data(|d| d.get_temp::<f32>(natural_id)).unwrap_or(0.0)).abs() > 0.5 {
                ui.data_mut(|d| d.insert_temp(natural_id, drawn));
                if fill {
                    ui.ctx().request_discard("a page header's lines were measured");
                }
            }
            let height = block.response.rect.height();
            if let Some(aside) = aside.take() {
                let place = egui::Rect::from_min_size(
                    egui::pos2(aside_x, block.response.rect.top()),
                    egui::vec2(lines.max(aside_width).max(1.0), height),
                );
                let mut cell = ui.new_child(
                    egui::UiBuilder::new()
                        .id_salt("page-header-aside")
                        .max_rect(place)
                        .layout(Layout::left_to_right(Align::Center)),
                );
                aside(&mut cell);
                let took = cell.min_rect();
                ui.expand_to_include_rect(took);
                if (took.width() - aside_width).abs() > 0.5 {
                    ui.data_mut(|d| d.insert_temp(aside_id, took.width()));
                    ui.ctx().request_discard("a page header's aside was measured");
                }
            }
            if wrapped {
                return;
            }
            // the actions at the row's end, level with the title block's foot
            let height = height.max(t.density("control-sm"));
            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), height),
                Layout::right_to_left(Align::Max),
                |ui| draw_actions(ui, room),
            );
        });
        // wrapped, the actions stand on a row of their own under the words, 12 down: filling the
        // row from its end where they fill, else from its start
        if wrapped {
            ui.add_space(12.0 - ui.spacing().item_spacing.y);
            let span = if fill { width } else { actions_width.min(width) };
            ui.allocate_ui_with_layout(
                egui::vec2(span, t.density("control-sm")),
                Layout::right_to_left(Align::Center),
                |ui| draw_actions(ui, width),
            );
        }
        answer.item = acted.item;
        answer.way = acted.way;
        answer
    }
}

/// Keeps a width for the next frame, drawing again when it moved.
fn remember(ui: &Ui, id: egui::Id, width: f32) {
    let was: f32 = ui.data(|d| d.get_temp(id)).unwrap_or(0.0);
    if (width - was).abs() > 0.5 {
        ui.data_mut(|d| d.insert_temp(id, width));
        ui.ctx().request_repaint();
    }
}

/// The places above a page, small over its title: each crumb muted (a link the foreground's ink
/// under the pointer), a 12 chevron after every one, 4 apart. Answers the link pressed.
fn page_trail(ui: &mut Ui, t: &crate::Tokens, crumbs: &[crate::Crumb], name: &str) -> Option<usize> {
    let mut pressed = None;
    let kept = ui.spacing().interact_size.y;
    ui.spacing_mut().interact_size.y = 0.0;
    let row = ui.horizontal(|ui| {
        ui.spacing_mut().interact_size.y = kept;
        ui.spacing_mut().item_spacing.x = 4.0;
        let line = t.text(TextRole::Help.key()).line_height;
        for (i, crumb) in crumbs.iter().enumerate() {
            let plain = TextRole::Help.rich(t, &crumb.label);
            let plain = if crumb.code {
                let spec = t.text(TextRole::Help.key());
                plain.font(crate::mono_font(
                    ui.ctx(),
                    crate::mono_small_size(t, spec.size),
                    spec.weight,
                ))
            } else {
                plain
            };
            let galley = egui::WidgetText::from(plain).into_galley(
                ui,
                Some(egui::TextWrapMode::Extend),
                f32::INFINITY,
                TextRole::Help.font(t),
            );
            let size = egui::vec2(galley.size().x, line.max(galley.size().y));
            let sense = if crumb.link {
                egui::Sense::click()
            } else {
                egui::Sense::hover()
            };
            let (place, hit) = ui.allocate_exact_size(size, sense);
            let mut ink = t.color("muted-foreground");
            if crumb.link {
                hit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, &crumb.label));
                if hit.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    ink = t.color("foreground");
                }
                super::focus_ring(ui.painter(), t, place, t.radius("sm"), &hit);
                if hit.clicked() {
                    pressed = Some(i);
                }
            }
            let top = place.center().y - galley.size().y / 2.0;
            ui.painter().galley(egui::pos2(place.left(), top), galley, ink);
            let (chevron, _) = ui.allocate_exact_size(egui::vec2(12.0, line), egui::Sense::hover());
            icons::paint(
                ui.painter(),
                chevron.center(),
                Icon::ChevronRight,
                12.0,
                t.color("faint"),
            );
        }
    });
    row.response
        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Group, true, name));
    ui.spacing_mut().interact_size.y = kept;
    pressed
}

/// What a page header's items answered.
#[derive(Default)]
struct ActionsAnswer {
    item: Option<String>,
    way: Option<(String, usize)>,
}

/// An item as the row draws it, from the end: a button, or a split button with a chevron for its
/// related ways. Answers its press and a way chosen.
fn item_button(
    ui: &mut Ui,
    item: &ToolbarItem,
    filled: bool,
    words_only: bool,
    words: &PageHeaderWords,
) -> ActionsAnswer {
    let mut answer = ActionsAnswer::default();
    let variant = if filled {
        ButtonVariant::Default
    } else {
        ButtonVariant::Outline
    };
    let face = item.face.clone().unwrap_or_else(|| item.label.clone());
    let mut button = Button::new(face)
        .variant(variant)
        .size(ButtonSize::Sm)
        .enabled(!item.disabled);
    if let Some(icon) = item.icon.filter(|_| !words_only) {
        button = button.icon(icon);
    }
    if let Some(reason) = &item.reason {
        button = button.reason(reason.clone());
    }
    if item.ways.is_empty() {
        if ui.add(button).clicked() {
            answer.item = Some(item.id.clone());
        }
        return answer;
    }
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        // from the end: the chevron, then the button it belongs to
        let chevron = ui.add(
            Button::new(&words.more_ways)
                .icon(Icon::ChevronDown)
                .square(true)
                .variant(variant)
                .size(ButtonSize::Sm)
                .enabled(!item.shut())
                .grouped(crate::GroupPlace::Last),
        );
        if ui.add(button.grouped(crate::GroupPlace::First)).clicked() {
            answer.item = Some(item.id.clone());
        }
        let ways: Vec<crate::MenuItem> = item.ways.iter().map(crate::MenuItem::action).collect();
        if let Some(way) = crate::DropdownMenu::new(&ways).end(true).show(&chevron) {
            answer.way = Some((item.id.clone(), way));
        }
    });
    answer
}

/// How wide `draw` lays out, measured out of sight.
/// Where More is measured, past every item.
const MORE: usize = usize::MAX;
/// Where the primary is measured.
const PRIMARY: usize = usize::MAX - 1;

/// The width `draw` takes, drawn unseen in a child known by `place`: an item's index, or [`MORE`]
/// and [`PRIMARY`].
fn measure(ui: &mut Ui, place: usize, draw: impl FnOnce(&mut Ui)) -> f32 {
    let mut hidden = ui.new_child(
        egui::UiBuilder::new()
            .id_salt(("page-header-measure", place))
            .max_rect(egui::Rect::from_min_size(
                ui.max_rect().min,
                egui::vec2(10_000.0, 100.0),
            ))
            .layout(Layout::left_to_right(Align::Center))
            .invisible(),
    );
    hidden.spacing_mut().item_spacing.x = 8.0;
    draw(&mut hidden);
    hidden.min_rect().width()
}

/// The items, More and the primary from the row's end, after sokkel-ui's `Toolbar` with
/// `itemVariant="outline"`: as many items as fit `room` stay in the row, the rest move, from the
/// last, into More.
#[allow(clippy::too_many_arguments, reason = "the header's parts, handed down once")]
fn toolbar(
    ui: &mut Ui,
    items: &[ToolbarItem],
    primary: Option<&ToolbarItem>,
    words_only: bool,
    words: &PageHeaderWords,
    room: f32,
    led: bool,
    id: egui::Id,
) -> ActionsAnswer {
    let mut answer = ActionsAnswer::default();
    let widths: Vec<f32> = items
        .iter()
        .enumerate()
        .map(|(i, item)| {
            measure(ui, i, |ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                let _ = item_button(ui, item, false, words_only, words);
            })
        })
        .collect();
    let more_width = measure(ui, MORE, |ui| {
        ui.add(IconButton::new(Icon::Ellipsis, &words.more).outline());
    });
    let last = primary.map_or(0.0, |primary| {
        8.0 + measure(ui, PRIMARY, |ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let _ = item_button(ui, primary, true, words_only, words);
        })
    });
    let lead: f32 = if led {
        ui.data(|d| d.get_temp::<f32>(id.with("lead"))).unwrap_or(0.0) + 8.0
    } else {
        0.0
    };
    let fit = fit_count(&widths, room - lead - last, 8.0, more_width);
    let more_least = if items.is_empty() { 0.0 } else { more_width };
    remember(ui, id.with("least"), lead + last + more_least);
    if let Some(primary) = primary {
        let pressed = item_button(ui, primary, true, words_only, words);
        answer.item = answer.item.or(pressed.item);
        answer.way = answer.way.or(pressed.way);
    }
    if fit < items.len() {
        // More lists the folded items in order, an item with ways as a group set apart by rules
        let mut entries = Vec::new();
        let mut targets: Vec<Option<(usize, Option<usize>)>> = Vec::new();
        for (index, item) in items.iter().enumerate().skip(fit) {
            let grouped = !item.ways.is_empty();
            if grouped && !entries.is_empty() {
                entries.push(crate::MenuItem::Separator);
                targets.push(None);
            }
            let mut entry = crate::MenuItem::action(&item.label).disabled(item.disabled);
            if let Some(icon) = item.icon {
                entry = entry.icon(icon);
            }
            if let Some(reason) = &item.reason {
                entry = entry.disabled_because(reason.clone());
            }
            if item.destructive {
                entry = entry.destructive();
            }
            entries.push(entry);
            targets.push(Some((index, None)));
            for (way, label) in item.ways.iter().enumerate() {
                entries.push(crate::MenuItem::action(label).disabled(item.shut()));
                targets.push(Some((index, Some(way))));
            }
            if grouped && index + 1 < items.len() {
                entries.push(crate::MenuItem::Separator);
                targets.push(None);
            }
        }
        let trigger = ui.add(IconButton::new(Icon::Ellipsis, &words.more).outline());
        if let Some(chosen) = crate::DropdownMenu::new(&entries).end(true).width(192.0).show(&trigger)
            && let Some(Some((index, way))) = targets.get(chosen)
        {
            let id = items[*index].id.clone();
            match way {
                Some(way) => answer.way = Some((id, *way)),
                None => answer.item = Some(id),
            }
        }
    }
    for item in items[..fit].iter().rev() {
        let pressed = item_button(ui, item, false, words_only, words);
        answer.item = answer.item.or(pressed.item);
        answer.way = answer.way.or(pressed.way);
    }
    answer
}

/// How many of `widths` fit `room` with `gap` between each two, keeping room for More whenever
/// any are left out, as sokkel-ui's `fitCount`.
fn fit_count(widths: &[f32], room: f32, gap: f32, more: f32) -> usize {
    let all = widths.iter().sum::<f32>() + gap * widths.len().saturating_sub(1) as f32;
    if all <= room {
        return widths.len();
    }
    let mut used = more;
    let mut count = 0;
    for width in widths {
        if used + gap + width > room {
            break;
        }
        used += gap + width;
        count += 1;
    }
    count
}

/// Whether a failed read stops the page (`Critical`) or is about a part the page stands without.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PageStateTone {
    #[default]
    Critical,
    Warning,
}

/// What a failed read's heading is to a screen reader, as the web's `headingLevel`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PageStateHeading {
    /// A plain line.
    #[default]
    Plain,
    /// The page's own heading, where the state stands in for a whole page (a record that failed
    /// to load), so the page still has one.
    H1,
    /// A part's heading under the page's own.
    H2,
}

/// The words a page state says, English by default.
#[derive(Clone, Debug)]
pub struct PageStateWords {
    pub loading: String,
    pub refused: String,
    pub missing: String,
    pub unreachable: String,
    pub part_refused: String,
    pub retry: String,
}

impl Default for PageStateWords {
    fn default() -> Self {
        Self {
            loading: "Loading".into(),
            refused: "The server refused this read".into(),
            missing: "Nothing is there".into(),
            unreachable: "The server is not answering".into(),
            part_refused: "Part of this page could not be read".into(),
            retry: "Try again".into(),
        }
    }
}

#[derive(Clone, Debug)]
enum Kind {
    Loading,
    Refused,
    Missing,
    Unreachable,
    Empty(String),
}

/// What a page shows in place of its content: loading, a failed read (refused, missing, or no
/// answer) with its detail, its problems and a retry, or empty. In a framed box by default.
pub struct PageState {
    kind: Kind,
    detail: Option<String>,
    problems: Vec<String>,
    tone: PageStateTone,
    framed: bool,
    retry: bool,
    heading: PageStateHeading,
    words: PageStateWords,
}

impl PageState {
    fn of(kind: Kind) -> Self {
        Self {
            kind,
            detail: None,
            problems: Vec::new(),
            tone: PageStateTone::Critical,
            framed: true,
            retry: false,
            heading: PageStateHeading::Plain,
            words: PageStateWords::default(),
        }
    }

    pub fn loading() -> Self {
        Self::of(Kind::Loading)
    }

    /// The server refused the read; `detail` says what it said.
    pub fn refused(detail: impl Into<String>) -> Self {
        Self::of(Kind::Refused).detail(detail)
    }

    /// The thing is not there (a 404): an absence, not a refusal.
    pub fn missing(detail: impl Into<String>) -> Self {
        Self::of(Kind::Missing).detail(detail)
    }

    /// No answer came.
    pub fn unreachable(detail: impl Into<String>) -> Self {
        Self::of(Kind::Unreachable).detail(detail)
    }

    pub fn empty(message: impl Into<String>) -> Self {
        Self::of(Kind::Empty(message.into()))
    }

    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// The problems a refusal listed, one line each.
    pub fn problems(mut self, problems: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.problems = problems.into_iter().map(Into::into).collect();
        self
    }

    pub fn tone(mut self, tone: PageStateTone) -> Self {
        self.tone = tone;
        self
    }

    /// No box of its own, for a state inside a panel.
    pub fn framed(mut self, framed: bool) -> Self {
        self.framed = framed;
        self
    }

    /// Offer Try again under a failed read.
    pub fn retry(mut self, retry: bool) -> Self {
        self.retry = retry;
        self
    }

    /// What a failure's heading is: a plain line (the default), the page's `H1` where the state
    /// stands in for the whole page, or a part's `H2`.
    pub fn heading_level(mut self, heading: PageStateHeading) -> Self {
        self.heading = heading;
        self
    }

    pub fn words(mut self, words: PageStateWords) -> Self {
        self.words = words;
        self
    }

    /// Draw the state; true when Try again was pressed. Loading is said politely, a failure as an
    /// alert (politely in the warning tone).
    pub fn show(self, ui: &mut Ui) -> bool {
        let t = tokens(ui.ctx());
        let warning = self.tone == PageStateTone::Warning;
        let failed = matches!(self.kind, Kind::Refused | Kind::Missing | Kind::Unreachable);
        let (ground, edge) = match (self.framed, failed && warning) {
            (false, _) => (egui::Color32::TRANSPARENT, egui::Color32::TRANSPARENT),
            (true, true) => (t.color_at("warning", 0.08), t.color_at("warning", 0.35)),
            (true, false) => (t.color("card"), t.color("border-strong")),
        };
        let margin = if self.framed {
            Margin::symmetric(16, 24)
        } else {
            let pad = t.density("panel-pad") as i8;
            Margin::symmetric(pad, 12)
        };
        let mut pressed = false;
        let said_id = ui.next_auto_id().with("page-state-said");
        Frame::new()
            .fill(ground)
            .stroke(Stroke::new(1.0, edge))
            .corner_radius(t.radius("surface"))
            .inner_margin(margin)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing = vec2(12.0, 4.0);
                    let muted = t.color("muted-foreground");
                    match &self.kind {
                        Kind::Loading => {
                            let (rect, _) = ui.allocate_exact_size(vec2(16.0, 20.0), egui::Sense::hover());
                            spinner(ui, ui.painter(), rect.center(), 6.0, muted);
                            let word = ui.label(TextRole::Body.rich(&t, &self.words.loading).color(muted));
                            super::announce(ui, said_id, word.rect, false, &self.words.loading);
                        }
                        Kind::Empty(message) => {
                            ui.label(TextRole::Body.rich(&t, message).color(muted));
                        }
                        kind => {
                            let (icon, ink) = if warning {
                                (Icon::TriangleAlert, t.color("warning-ink"))
                            } else {
                                (Icon::CircleAlert, t.color("destructive"))
                            };
                            // the mark 2 down, its center at 10, level with the heading's first line
                            let (rect, _) = ui.allocate_exact_size(vec2(16.0, 20.0), egui::Sense::hover());
                            icons::paint(
                                ui.painter(),
                                egui::pos2(rect.center().x, rect.top() + 10.0),
                                icon,
                                16.0,
                                ink,
                            );
                            ui.vertical(|ui| {
                                let heading = match kind {
                                    Kind::Unreachable => &self.words.unreachable,
                                    Kind::Missing => &self.words.missing,
                                    _ if warning => &self.words.part_refused,
                                    _ => &self.words.refused,
                                };
                                let head = ui.label(TextRole::Action.rich(&t, heading).color(t.color("foreground")));
                                let level = match self.heading {
                                    PageStateHeading::Plain => None,
                                    PageStateHeading::H1 => Some(1),
                                    PageStateHeading::H2 => Some(2),
                                };
                                if let Some(level) = level {
                                    ui.ctx().accesskit_node_builder(head.id, |node| {
                                        node.set_role(egui::accesskit::Role::Heading);
                                        node.set_level(level);
                                    });
                                }
                                let mut said = heading.clone();
                                if let Some(detail) = &self.detail {
                                    prose(ui, &t, detail, muted, TextRole::Help);
                                    said = format!("{said}. {}", detail.replace('`', ""));
                                }
                                if !self.problems.is_empty() {
                                    // the discs hang in the list's 16 at its start, so a wrapped
                                    // line starts under its own words
                                    let spacing = ui.spacing().item_spacing.y;
                                    ui.spacing_mut().item_spacing.y = 0.0;
                                    ui.add_space(spacing);
                                    for problem in &self.problems {
                                        ui.horizontal_top(|ui| {
                                            ui.spacing_mut().item_spacing.x = 0.0;
                                            ui.add_space(16.0);
                                            let disc = ui.painter().layout_no_wrap(
                                                "\u{2022} ".into(),
                                                TextRole::Help.font(&t),
                                                muted,
                                            );
                                            let at = ui.cursor().min;
                                            ui.painter().galley(egui::pos2(at.x - disc.size().x, at.y), disc, muted);
                                            prose(ui, &t, problem, muted, TextRole::Help);
                                        });
                                        said = format!("{said} {}", problem.replace('`', ""));
                                    }
                                    ui.spacing_mut().item_spacing.y = spacing;
                                }
                                let words_rect = ui.min_rect();
                                super::announce(ui, said_id, words_rect, !warning, &said);
                                if self.retry {
                                    ui.add_space(8.0);
                                    let button = Button::new(self.words.retry.clone())
                                        .variant(ButtonVariant::Outline)
                                        .size(ButtonSize::Sm)
                                        .icon(Icon::RotateCw);
                                    pressed = ui.add(button).clicked();
                                }
                            });
                        }
                    }
                });
            });
        pressed
    }
}

/// Written words in `role`, their backticked parts in the code face on a muted chip padded 4
/// across, as the web's `ProseText`; an unmatched last backtick is drawn as written.
pub(crate) fn prose(ui: &mut Ui, t: &crate::Tokens, text: &str, ink: egui::Color32, role: TextRole) {
    const CHIP_PAD: f32 = 4.0;
    let parts: Vec<&str> = text.split('`').collect();
    let closed = parts.len() % 2 == 1;
    let mut job = egui::text::LayoutJob::default();
    let mut codes = Vec::new();
    let mut at = 0;
    let mut pad = 0.0;
    for (index, part) in parts.iter().enumerate() {
        let code = index % 2 == 1 && (closed || index < parts.len() - 1);
        let words = if index % 2 == 1 && !code {
            format!("`{part}")
        } else {
            (*part).to_owned()
        };
        if words.is_empty() {
            continue;
        }
        let rich = if code {
            egui::RichText::new(&words).font(crate::code_font(ui.ctx(), t, role))
        } else {
            role.rich(t, &words)
        };
        rich.color(ink)
            .append_to(&mut job, ui.style(), egui::FontSelection::Default, Align::Min);
        if let Some(section) = job.sections.last_mut() {
            section.leading_space += pad + if code { CHIP_PAD } else { 0.0 };
        }
        pad = if code { CHIP_PAD } else { 0.0 };
        let count = words.chars().count();
        if code {
            codes.push((at, at + count));
        }
        at += count;
    }
    if job.sections.is_empty() {
        return;
    }
    job.wrap.max_width = ui.available_width();
    let galley = ui.painter().layout_job(job);
    let (rect, response) = ui.allocate_exact_size(galley.size(), egui::Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, galley.text()));
    if !ui.is_rect_visible(rect) {
        return;
    }
    for &(from, to) in &codes {
        for piece in super::markdown::pieces(&galley, rect.min, from, to) {
            ui.painter().rect_filled(
                piece.rect.expand2(vec2(CHIP_PAD, 0.0)),
                t.radius("sm"),
                t.color("muted"),
            );
        }
    }
    ui.painter().galley(rect.min, galley, ink);
}
