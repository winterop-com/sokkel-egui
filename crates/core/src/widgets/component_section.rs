//! One component of what an inspector shows, after sokkel-ui's `ComponentSection`.

use egui::{Id, Margin, Rect, Sense, Stroke, TextWrapMode, Ui, UiBuilder, WidgetText, pos2, vec2};

use super::{Button, ButtonSize, ButtonVariant, Checkbox, DropdownMenu, MenuItem};
use crate::{Icon, Weight, icons, tokens};

/// The words a component section says, each with an English default.
#[derive(Clone, Debug)]
pub struct ComponentSectionWords {
    /// The header's more button, which opens the menu (`componentSection.menu`).
    pub menu: String,
    /// The box that turns the component on and off (`componentSection.enabled`).
    pub enabled: String,
}

impl Default for ComponentSectionWords {
    fn default() -> Self {
        Self {
            menu: "More actions".into(),
            enabled: "Enabled".into(),
        }
    }
}

/// What a component section's header did this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentSectionResponse {
    /// The body folded (`false`) or unfolded (`true`), as the web's `onOpenChange`.
    pub open_change: Option<bool>,
    /// The box turned the component off or on, as the web's `onEnabledChange`.
    pub enabled_change: Option<bool>,
    /// The menu's entry chosen, by its index in the menu.
    pub menu: Option<usize>,
}

/// One component of the thing an inspector shows, such as a light or an audio source, after
/// sokkel-ui's `ComponentSection`: a header a control tall on `panel-ground`, 4 in at each side and
/// 6 between its pieces, with a chevron that folds the body, an optional box that turns the
/// component on and off, its icon and its title in `text.xs` at 500, and its more menu; under it the
/// component's rows, 8 in at the sides, 6 over and 8 under, 4 apart, and a `border` rule under the
/// whole. A press anywhere on the header folds it, save on the box and the menu. While the
/// component is off its title is muted and its body at `disabled-opacity`, still there to edit.
pub struct ComponentSection<'a> {
    id: Id,
    title: String,
    icon: Option<Icon>,
    open: Option<&'a mut bool>,
    default_open: bool,
    enabled: Option<&'a mut bool>,
    default_enabled: Option<bool>,
    menu: &'a [MenuItem],
    words: ComponentSectionWords,
}

impl<'a> ComponentSection<'a> {
    pub fn new(id: impl egui::AsIdSalt, title: impl Into<String>) -> Self {
        Self {
            id: Id::unique(id),
            title: title.into(),
            icon: None,
            open: None,
            default_open: true,
            enabled: None,
            default_enabled: None,
            menu: &[],
            words: ComponentSectionWords::default(),
        }
    }

    /// The component's icon, before its title.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Whether the body shows, held by the app, as the web's `open`.
    pub fn open(mut self, open: &'a mut bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Whether the body shows at the start when `open` is not given: true by default.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Whether the component is on, held by the app, as the web's `enabled`: given, the header
    /// draws the box.
    pub fn enabled(mut self, enabled: &'a mut bool) -> Self {
        self.enabled = Some(enabled);
        self
    }

    /// Whether the component is on at the start when `enabled` is not given; given, the header
    /// draws the box.
    pub fn default_enabled(mut self, enabled: bool) -> Self {
        self.default_enabled = Some(enabled);
        self
    }

    /// What the header's more button offers, 192 wide at its end.
    pub fn menu(mut self, menu: &'a [MenuItem]) -> Self {
        self.menu = menu;
        self
    }

    pub fn words(mut self, words: ComponentSectionWords) -> Self {
        self.words = words;
        self
    }

    pub fn show(self, ui: &mut Ui, body: impl FnOnce(&mut Ui)) -> ComponentSectionResponse {
        let t = tokens(ui.ctx());
        let mut out = ComponentSectionResponse::default();
        let open_key = self.id.with("open");
        let enabled_key = self.id.with("enabled");
        let mut shown = match &self.open {
            Some(open) => **open,
            None => ui.data(|d| d.get_temp(open_key)).unwrap_or(self.default_open),
        };
        let toggles = self.enabled.is_some() || self.default_enabled.is_some();
        let mut on = match &self.enabled {
            Some(enabled) => **enabled,
            None => ui
                .data(|d| d.get_temp(enabled_key))
                .unwrap_or(self.default_enabled.unwrap_or(true)),
        };
        let width = ui.available_width();
        let (head, header) = ui.allocate_exact_size(vec2(width, t.density("control")), Sense::click());
        ui.painter().rect_filled(head, 0.0, t.color("panel-ground"));
        let mut x = head.left() + 4.0;
        let middle = head.center().y;
        // the chevron, the fold button
        let chevron_rect = Rect::from_center_size(pos2(x + 10.0, middle), vec2(20.0, 20.0));
        let chevron = ui.interact(chevron_rect, self.id.with("fold"), Sense::click());
        chevron.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, shown, &self.title));
        let lit = chevron.hovered() && !chevron.has_focus();
        // the chevron points right while folded and turns down over motion-fast as it opens
        let seconds = if ui.style().animation_time > 0.0 {
            t.duration("motion-fast").unwrap_or(150.0) / 1000.0
        } else {
            0.0
        };
        let turn = ui.ctx().animate_bool_with_time(self.id.with("turn"), shown, seconds);
        icons::paint_turned(
            ui.painter(),
            chevron_rect.center(),
            Icon::ChevronRight,
            14.0,
            t.color(if lit { "foreground" } else { "muted-foreground" }),
            turn * std::f32::consts::FRAC_PI_2,
        );
        super::focus_ring(ui.painter(), &t, chevron_rect, t.radius("sm"), &chevron);
        x = chevron_rect.right() + 6.0;
        if toggles {
            let mut ticked = on;
            let place = Rect::from_min_size(pos2(x, middle - 8.0), vec2(16.0, 16.0));
            ui.put(place, Checkbox::new(&mut ticked, &self.words.enabled).hide_label());
            if ticked != on {
                on = ticked;
                out.enabled_change = Some(on);
            }
            x = place.right() + 6.0;
        }
        if let Some(icon) = self.icon {
            icons::paint(
                ui.painter(),
                pos2(x + 7.0, middle),
                icon,
                14.0,
                t.color("muted-foreground"),
            );
            x += 14.0 + 6.0;
        }
        let menu_side = t.density("control-xs");
        let end = if self.menu.is_empty() {
            head.right() - 4.0
        } else {
            head.right() - 4.0 - menu_side - 6.0
        };
        let xs = t.text("xs");
        let title = WidgetText::from(xs.rich(&self.title).variation("wght", t.weight(Weight::Medium))).into_galley(
            ui,
            Some(TextWrapMode::Truncate),
            (end - x).max(0.0),
            xs.font(),
        );
        ui.painter().galley(
            pos2(x, middle - title.size().y / 2.0),
            title,
            t.color(if on { "foreground" } else { "muted-foreground" }),
        );
        if !self.menu.is_empty() {
            let place = Rect::from_center_size(
                pos2(head.right() - 4.0 - menu_side / 2.0, middle),
                vec2(menu_side, menu_side),
            );
            let trigger = ui.put(
                place,
                Button::new(&self.words.menu)
                    .icon(Icon::Ellipsis)
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Xs)
                    .square(true),
            );
            let trigger = super::tooltip(trigger, self.words.menu.clone());
            out.menu = DropdownMenu::new(self.menu).end(true).width(192.0).show(&trigger);
        }
        if chevron.clicked() || header.clicked() {
            shown = !shown;
            out.open_change = Some(shown);
        }
        let mut bottom = head.bottom();
        if shown {
            // the body right under the header
            let top = head.bottom();
            let mut inside = ui.new_child(
                UiBuilder::new()
                    .id_salt(self.id.with("body"))
                    .max_rect(Rect::from_min_size(pos2(head.left(), top), vec2(width, f32::INFINITY)))
                    .layout(egui::Layout::top_down(egui::Align::Min)),
            );
            if !on {
                inside.multiply_opacity(t.number("disabled-opacity").unwrap_or(super::DISABLED));
            }
            egui::Frame::new()
                .inner_margin(Margin {
                    left: 8,
                    right: 8,
                    top: 6,
                    bottom: 8,
                })
                .show(&mut inside, |ui| {
                    ui.set_width(width - 16.0);
                    ui.spacing_mut().item_spacing.y = 4.0;
                    body(ui);
                });
            bottom = inside.min_rect().bottom();
        }
        // 1 wide under the body, or under the header while folded, past its padding as the web's
        // border-b stands
        ui.allocate_rect(
            Rect::from_min_max(pos2(head.left(), head.bottom()), pos2(head.right(), bottom + 1.0)),
            Sense::hover(),
        );
        ui.painter()
            .hline(head.x_range(), bottom + 0.5, Stroke::new(1.0, t.color("border")));
        if let Some(open) = self.open {
            *open = shown;
        } else {
            ui.data_mut(|d| d.insert_temp(open_key, shown));
        }
        if let Some(enabled) = self.enabled {
            *enabled = on;
        } else if toggles {
            ui.data_mut(|d| d.insert_temp(enabled_key, on));
        }
        out
    }
}
