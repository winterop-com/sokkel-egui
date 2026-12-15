//! People: an avatar in the person's kind color, and the account menu in the rail's foot, after
//! sokkel-ui's `PersonAvatar` and `AccountMenu`.

use egui::{Popup, PopupCloseBehavior, Rect, Response, Sense, Stroke, Ui, Widget, pos2, vec2};

use crate::{Icon, TextRole, Tokens, icons, tokens};

/// The kind colors, in the order a name's hash picks from, as sokkel-ui's `KIND_COLORS`.
const KINDS: [&str; 6] = ["blue", "violet", "green", "pink", "teal", "jade"];

/// The kind color a name wears, the same as sokkel-ui's `kindOf`: a hash of its letters.
pub fn kind_of(name: &str) -> &'static str {
    let mut hash: u32 = 0;
    for unit in name.encode_utf16() {
        hash = hash.wrapping_mul(31).wrapping_add(unit as u32);
    }
    KINDS[(hash % KINDS.len() as u32) as usize]
}

/// The letters an avatar shows: the first of up to two parts of the name before any `@`.
pub fn initials(name: &str, count: usize) -> String {
    name.split('@')
        .next()
        .unwrap_or_default()
        .split([' ', '.', '_', '-'])
        .filter(|part| !part.is_empty())
        .take(count)
        .filter_map(|part| part.chars().next())
        .collect::<String>()
        .to_uppercase()
}

/// How big an avatar is, as sokkel-ui's sizes: 16, 20, 24, 32, 36 and 64 across.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AvatarSize {
    Xxs,
    Xs,
    #[default]
    Sm,
    Md,
    Lg,
    /// 64 across, its letters at the page size, as a profile's own page heads with it.
    Xl,
}

impl AvatarSize {
    fn box_and_letters(self) -> (f32, usize, f32) {
        match self {
            AvatarSize::Xxs => (16.0, 1, 10.0),
            AvatarSize::Xs => (20.0, 1, 11.0),
            AvatarSize::Sm => (24.0, 2, 12.0),
            AvatarSize::Md => (32.0, 2, 14.0),
            AvatarSize::Lg => (36.0, 2, 14.0),
            AvatarSize::Xl => (64.0, 2, 24.0),
        }
    }
}

/// A person's avatar: their initials on their kind color's wash, or on the primary color for the
/// account it is, and their picture over the initials, cut round, once it has loaded.
#[must_use = "add it with `ui.add(...)`"]
pub struct PersonAvatar {
    name: String,
    size: AvatarSize,
    primary: bool,
    color: Option<String>,
    image: Option<egui::ImageSource<'static>>,
    fit: Option<(f32, f32)>,
}

impl PersonAvatar {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            size: AvatarSize::Sm,
            primary: false,
            color: None,
            image: None,
            fit: None,
        }
    }

    /// A size of its own in place of `size`'s: `side` across, its two letters at `letters`, as the
    /// web sizes an avatar to its container by a class (a call tile's picture follows the tile).
    pub fn fit(mut self, side: f32, letters: f32) -> Self {
        self.fit = Some((side, letters));
        self
    }

    /// The person's picture, drawn over the initials once it has loaded, as the web's `image`.
    pub fn image(mut self, image: impl Into<egui::ImageSource<'static>>) -> Self {
        self.image = Some(image.into());
        self
    }

    /// The kind color it wears, such as `teal`, in place of the one its name picks.
    pub fn color(mut self, kind: impl Into<String>) -> Self {
        self.color = Some(kind.into());
        self
    }

    pub fn size(mut self, size: AvatarSize) -> Self {
        self.size = size;
        self
    }

    /// The primary ground and its ink, as the signed-in account's avatar.
    pub fn primary(mut self) -> Self {
        self.primary = true;
        self
    }
}

pub(crate) fn paint_avatar(ui: &Ui, t: &Tokens, rect: Rect, name: &str, size: AvatarSize, primary: bool) {
    let (_, letters, text) = size.box_and_letters();
    paint_avatar_in(ui, t, rect, name, (letters, text), primary, kind_of(name));
}

/// The initials, `letters` of them at the size `text`, on the kind's wash (or the primary) in `rect`.
fn paint_avatar_in(
    ui: &Ui,
    t: &Tokens,
    rect: Rect,
    name: &str,
    (letters, text): (usize, f32),
    primary: bool,
    kind: &str,
) {
    let (ground, ink) = if primary {
        (t.color("primary"), t.color("primary-foreground"))
    } else {
        (
            t.color_at(&format!("kind-{kind}"), 0.15),
            t.color(&format!("kind-{kind}-ink")),
        )
    };
    let painter = ui.painter();
    painter.circle_filled(rect.center(), rect.width() / 2.0, ground);
    let rich = egui::RichText::new(initials(name, letters))
        .size(text)
        .variation("wght", t.weight(crate::Weight::Semibold));
    let galley = egui::WidgetText::from(rich).into_galley(
        ui,
        Some(egui::TextWrapMode::Extend),
        f32::INFINITY,
        egui::FontSelection::Default,
    );
    painter.galley(rect.center() - galley.size() / 2.0, galley, ink);
}

/// A person's picture over their initials in `rect`, cut round; nothing until it has loaded, and
/// nothing when it cannot be, so the initials stay.
pub(crate) fn paint_picture(ui: &Ui, rect: Rect, image: &egui::ImageSource<'static>) {
    let picture = egui::Image::new(image.clone())
        .corner_radius(rect.width() / 2.0)
        .show_loading_spinner(false);
    if let Ok(egui::load::TexturePoll::Ready { .. }) = picture.load_for_size(ui.ctx(), rect.size()) {
        picture.paint_at(ui, rect);
    }
}

impl Widget for PersonAvatar {
    fn ui(self, ui: &mut Ui) -> Response {
        let t = tokens(ui.ctx());
        let (side, letters, text) = self.size.box_and_letters();
        let (side, letters, text) = match self.fit {
            Some((side, text)) => (side, 2, text),
            None => (side, letters, text),
        };
        let (rect, response) = ui.allocate_exact_size(vec2(side, side), Sense::hover());
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, &self.name));
        if ui.is_rect_visible(rect) {
            let kind = self.color.as_deref().unwrap_or_else(|| kind_of(&self.name));
            paint_avatar_in(ui, &t, rect, &self.name, (letters, text), self.primary, kind);
            if let Some(image) = &self.image {
                paint_picture(ui, rect, image);
            }
        }
        response
    }
}

/// What the account menu was asked this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccountAction {
    Settings,
    /// Open the settings at Appearance, where the theme and the scheme are chosen.
    Appearance,
}

/// The words the account menu says, English by default.
#[derive(Clone, Debug)]
pub struct AccountWords {
    pub settings: String,
    pub appearance: String,
    /// The trigger's name for assistive technology.
    pub account: String,
}

impl Default for AccountWords {
    fn default() -> Self {
        Self {
            settings: "Settings".into(),
            appearance: "Appearance".into(),
            account: "Account".into(),
        }
    }
}

/// The signed-in account in the rail's foot: its avatar and name, opening a menu above it with the
/// account, Settings and Appearance. The menu has no scheme of its own: light and dark are chosen in
/// the settings and the command palette.
pub struct AccountMenu {
    name: String,
    place: Option<String>,
    appearance: bool,
    words: AccountWords,
    local: bool,
}

impl AccountMenu {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            place: None,
            appearance: false,
            words: AccountWords::default(),
            local: false,
        }
    }

    /// A local account, no one signed in, as the web's `local`: the avatar a person's outline on
    /// the muted ground, not the name's initial on the primary.
    pub fn local(mut self, local: bool) -> Self {
        self.local = local;
        self
    }

    /// Where the account is signed in, in mono under its name in the menu.
    pub fn place(mut self, place: impl Into<String>) -> Self {
        self.place = Some(place.into());
        self
    }

    /// Offer Appearance after Settings, which the app answers by opening its settings at
    /// Appearance, as the web's `onAppearance`.
    pub fn appearance(mut self, appearance: bool) -> Self {
        self.appearance = appearance;
        self
    }

    pub fn words(mut self, words: AccountWords) -> Self {
        self.words = words;
        self
    }

    /// The account's avatar: its initial on the primary, or a local one's outline on the muted ground,
    /// the icon 62% of the disc.
    fn paint_avatar(&self, ui: &Ui, t: &Tokens, rect: Rect, size: AvatarSize) {
        if self.local {
            ui.painter()
                .circle_filled(rect.center(), rect.width() / 2.0, t.color("muted"));
            icons::paint(
                ui.painter(),
                rect.center(),
                Icon::User,
                (rect.width() * 0.62).round(),
                t.color("muted-foreground"),
            );
        } else {
            paint_avatar(ui, t, rect, &self.name, size, true);
        }
    }

    /// The compact face a strip's foot draws, after the web's account in `RailStripFoot`: the
    /// avatar alone on a square tile as large as the strip's other foot controls (`control-lg`
    /// with labels, its avatar 32; `control` without, its avatar 24), the name in a tooltip beside
    /// it, and the menu opening beside the strip, level with its foot.
    fn show_compact(self, ui: &mut Ui, labels: bool) -> Option<AccountAction> {
        let t = tokens(ui.ctx());
        let (side, avatar, size) = if labels {
            (t.density("control-lg"), 32.0, AvatarSize::Md)
        } else {
            (t.density("control"), 24.0, AvatarSize::Sm)
        };
        let (tile, trigger) = ui.allocate_exact_size(vec2(side, side), Sense::click());
        trigger.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &self.words.account));
        let popup_id = trigger.id.with("menu");
        let open = Popup::is_id_open(ui.ctx(), popup_id);
        if trigger.hovered() || open {
            ui.painter().rect_filled(tile, t.radius("md"), t.color("hover"));
        }
        super::focus_ring(ui.painter(), &t, tile, t.radius("md"), &trigger);
        self.paint_avatar(
            ui,
            &t,
            Rect::from_center_size(tile.center(), vec2(avatar, avatar)),
            size,
        );
        let trigger = if open {
            trigger
        } else {
            super::tooltip_aside(trigger, self.name.clone(), egui::RectAlign::RIGHT)
        };
        let mut action = None;
        let frame = super::popup_frame(&t).inner_margin(egui::Margin::same(4));
        Popup::menu(&trigger)
            .id(popup_id)
            .frame(frame)
            .align(egui::RectAlign::RIGHT_END)
            .gap(8.0)
            .width(252.0)
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| action = self.menu(ui, &t));
        action
    }

    /// The menu's rows: the account with its avatar, name and place, Settings and Appearance.
    fn menu(&self, ui: &mut Ui, t: &Tokens) -> Option<AccountAction> {
        let mut action = None;
        ui.set_width(244.0);
        ui.spacing_mut().item_spacing.y = 0.0;
        // the account: its avatar, name and where it is signed in
        let (head, _) = ui.allocate_exact_size(vec2(244.0, 58.0), Sense::hover());
        let big = Rect::from_center_size(pos2(head.left() + 8.0 + 16.0, head.center().y), vec2(32.0, 32.0));
        self.paint_avatar(ui, t, big, AvatarSize::Md);
        let text_x = big.right() + 10.0;
        let name = egui::WidgetText::from(TextRole::Action.rich(t, &self.name)).into_galley(
            ui,
            Some(egui::TextWrapMode::Truncate),
            180.0,
            TextRole::Action.font(t),
        );
        let name_h = name.size().y;
        let top = if self.place.is_some() {
            head.center().y - name_h
        } else {
            head.center().y - name_h / 2.0
        };
        ui.painter()
            .galley(pos2(text_x, top), name, t.color("popover-foreground"));
        if let Some(place) = &self.place {
            // in the code face at `text-xs`, as the web's `font-mono text-xs`
            let mono = crate::mono_font(ui.ctx(), crate::mono_small_size(t, t.text("xs").size), 400.0);
            ui.painter().text(
                pos2(text_x, top + name_h + 2.0),
                egui::Align2::LEFT_TOP,
                place,
                mono,
                t.color("muted-foreground"),
            );
        }
        separator(ui, t);
        if menu_row(ui, t, Some(Icon::Settings), &self.words.settings, false).clicked() {
            action = Some(AccountAction::Settings);
            ui.close();
        }
        if self.appearance && menu_row(ui, t, Some(Icon::Palette), &self.words.appearance, false).clicked() {
            action = Some(AccountAction::Appearance);
            ui.close();
        }
        action
    }

    /// Fill the rail's foot cell with the account; returns what its menu was asked. In a strip's
    /// foot ([`Rail::foot`](crate::Rail::foot)) it draws its compact face instead.
    pub fn show(self, ui: &mut Ui) -> Option<AccountAction> {
        if let Some(labels) = super::frame::strip_foot(ui.ctx()) {
            return self.show_compact(ui, labels);
        }
        let t = tokens(ui.ctx());
        let cell = ui.available_rect_before_wrap();
        ui.painter()
            .rect_filled(cell, egui::CornerRadius::ZERO, t.color("sidebar"));
        ui.painter().hline(
            cell.x_range(),
            cell.top() + 0.5,
            Stroke::new(1.0, t.color("border-strong")),
        );
        ui.painter().vline(
            cell.right() - 0.5,
            cell.y_range(),
            Stroke::new(1.0, t.color("border-strong")),
        );
        let row = Rect::from_min_max(cell.min + vec2(6.0, 4.0), cell.max - vec2(7.0, 4.0));
        // an id of its own wherever it stands, so two frames on one page keep their menus apart
        let trigger = ui.interact(row, ui.auto_id_with(("account", &self.name)), Sense::click());
        // a collapsed rail's cell holds the avatar alone
        let narrow = cell.width() < 120.0;
        trigger.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &self.words.account));
        let popup_id = trigger.id.with("menu");
        if trigger.hovered() || Popup::is_id_open(ui.ctx(), popup_id) {
            ui.painter().rect_filled(row, t.radius("md"), t.color("hover"));
        }
        // the frame's keyboard focus, the button's
        super::focus_ring(ui.painter(), &t, row, t.radius("md"), &trigger);
        let avatar_at = if narrow {
            row.center()
        } else {
            pos2(row.left() + 10.0 + 12.0, row.center().y)
        };
        let avatar = Rect::from_center_size(avatar_at, vec2(24.0, 24.0));
        self.paint_avatar(ui, &t, avatar, AvatarSize::Sm);
        if !narrow {
            let name = egui::WidgetText::from(TextRole::Action.rich(&t, &self.name)).into_galley(
                ui,
                Some(egui::TextWrapMode::Truncate),
                row.width() - 70.0,
                TextRole::Action.font(&t),
            );
            ui.painter().galley(
                pos2(avatar.right() + 10.0, row.center().y - name.size().y / 2.0),
                name,
                t.color("foreground"),
            );
            icons::paint(
                ui.painter(),
                pos2(row.right() - 14.0, row.center().y),
                Icon::ChevronsUpDown,
                16.0,
                t.color("muted-foreground"),
            );
        }

        let mut action = None;
        let frame = super::popup_frame(&t).inner_margin(egui::Margin::same(4));
        // 4 in from the trigger's start, as the web's `alignOffset`
        Popup::menu(&trigger)
            .anchor(trigger.rect.with_min_x(trigger.rect.left() + 4.0))
            .id(popup_id)
            .frame(frame)
            .align(egui::RectAlign::TOP_START)
            .gap(4.0)
            .width(252.0)
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| action = self.menu(ui, &t));
        action
    }
}

fn separator(ui: &mut Ui, t: &Tokens) {
    ui.add_space(4.0);
    let rect = ui.available_rect_before_wrap();
    ui.painter().hline(
        (rect.left() - 4.0)..=(rect.right() + 4.0),
        rect.top(),
        Stroke::new(1.0, t.color("border")),
    );
    ui.add_space(5.0);
}

/// One row of a menu: an icon, a label and a check when it is the one chosen.
pub(crate) fn menu_row(ui: &mut Ui, t: &Tokens, icon: Option<Icon>, label: &str, checked: bool) -> Response {
    // a control tall, a finger tall on a phone, as every list of choices
    let height = super::choice_row_height(ui.ctx(), t);
    let (row, hit) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    hit.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, checked, label));
    if hit.hovered() || hit.has_focus() {
        ui.painter().rect_filled(row, t.radius("md"), t.color("hover"));
    }
    let mut x = row.left() + 8.0;
    if let Some(glyph) = icon {
        icons::paint(
            ui.painter(),
            pos2(x + 8.0, row.center().y),
            glyph,
            16.0,
            t.color("muted-foreground"),
        );
        // the icon, then 10 to the label
        x += 16.0 + 10.0;
    }
    let galley = egui::WidgetText::from(TextRole::Body.rich(t, label)).into_galley(
        ui,
        Some(egui::TextWrapMode::Truncate),
        row.right() - x - 30.0,
        TextRole::Body.font(t),
    );
    ui.painter().galley(
        pos2(x, row.center().y - galley.size().y / 2.0),
        galley,
        t.color("popover-foreground"),
    );
    if checked {
        icons::paint(
            ui.painter(),
            pos2(row.right() - 14.0, row.center().y),
            Icon::Check,
            16.0,
            t.color("popover-foreground"),
        );
    }
    hit
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_match_sokkel_ui() {
        // the hash sokkel-ui's kindOf computes: ada 96414 % 6 = 0, grace 98615224 % 6 = 4
        assert_eq!(kind_of("ada"), "blue");
        assert_eq!(kind_of("grace"), "teal");
        assert_eq!(kind_of("linus"), "pink");
        assert_eq!(initials("ada", 1), "A");
        assert_eq!(initials("margaret.hamilton@example.org", 2), "MH");
    }
}
