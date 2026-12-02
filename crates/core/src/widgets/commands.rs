//! Palette groups built from what an app already has, after sokkel-ui's `lib/commands`: its places
//! from the rail's groups, and the look's parts (scheme, density, text size, theme) with the one in
//! use hinted.

use crate::{Appearance, CommandGroup, Icon, MenuItem, RailEntry, RailGroup, Scheme, ThemeInfo};

/// The places in `groups` as one palette group titled `title` ("Go to" in sokkel-ui), each command
/// `place-{id}` with the entry's label and icon, hinted by its description, a parent's own entries
/// after it hinted by theirs or else by its label; `None` when the groups hold no entries. A press entry ([`RailEntry::press`]) is listed as
/// a place is, and its command is run as the rail's press: see [`press_of`].
pub fn place_commands(groups: &[RailGroup], title: impl Into<String>) -> Option<CommandGroup> {
    let items: Vec<MenuItem> = groups
        .iter()
        .flat_map(|group| &group.entries)
        .flat_map(|entry| {
            // each hinted by its description, and a parent's own entries after it, hinted by their
            // own description or else by the parent's label
            let mut own = MenuItem::action(&entry.label)
                .icon(entry.icon)
                .id(format!("place-{}", entry.id));
            if let Some(description) = &entry.description {
                own = own.hint(description);
            }
            std::iter::once(own).chain(entry.entries.iter().map(|child| {
                MenuItem::action(&child.label)
                    .icon(entry.icon)
                    .hint(child.description.as_deref().unwrap_or(&entry.label))
                    .id(format!("place-{}", child.id))
            }))
        })
        .collect();
    (!items.is_empty()).then(|| CommandGroup::new(title, items))
}

/// The place a `place-{id}` command goes to.
pub fn place_of(command: &str) -> Option<&str> {
    command.strip_prefix("place-")
}

/// The press entry a `place-{id}` command stands for, among `groups` and the entries folded under
/// a parent: the palette runs it as the rail's [`presses`](crate::Rail::presses) does, and goes to
/// no place. `None` for a command of a place, or of no entry.
pub fn press_of<'g>(groups: &'g [RailGroup], command: &str) -> Option<&'g RailEntry> {
    let id = place_of(command)?;
    groups
        .iter()
        .flat_map(|group| &group.entries)
        .flat_map(|entry| std::iter::once(entry).chain(&entry.entries))
        .find(|entry| entry.id == id && entry.pressed.is_some())
}

/// The words the look's commands say, English by default.
#[derive(Clone, Debug)]
pub struct AppearanceCommandWords {
    pub scheme: String,
    pub light: String,
    pub dark: String,
    pub system: String,
    pub density: String,
    pub regular: String,
    pub compact: String,
    pub text_size: String,
    pub small: String,
    pub normal: String,
    pub large: String,
    pub larger: String,
    pub theme: String,
    /// The hint on the choice in use.
    pub current: String,
}

impl Default for AppearanceCommandWords {
    fn default() -> Self {
        Self {
            scheme: "Scheme".into(),
            light: "Light".into(),
            dark: "Dark".into(),
            system: "System".into(),
            density: "Density".into(),
            regular: "Regular".into(),
            compact: "Compact".into(),
            text_size: "Text size".into(),
            small: "Small".into(),
            normal: "Normal".into(),
            large: "Large".into(),
            larger: "Larger".into(),
            theme: "Theme".into(),
            current: "in use".into(),
        }
    }
}

/// The look's palette groups: Scheme (light, dark, the system's), Density (regular, compact), Text
/// size (small, normal, large, larger) and Theme (the `themes` given), the choice in use hinted. Run one with [`run_appearance_command`].
pub fn appearance_commands(
    appearance: &Appearance,
    themes: &[&ThemeInfo],
    words: &AppearanceCommandWords,
) -> Vec<CommandGroup> {
    let hint = |item: MenuItem, in_use: bool| if in_use { item.hint(&words.current) } else { item };
    let schemes = [
        (Scheme::Light, "light", &words.light, Icon::Sun),
        (Scheme::Dark, "dark", &words.dark, Icon::Moon),
        (Scheme::System, "system", &words.system, Icon::Monitor),
    ];
    let densities = [("regular", &words.regular), ("compact", &words.compact)];
    let sizes = [
        ("small", &words.small),
        ("normal", &words.normal),
        ("large", &words.large),
        ("larger", &words.larger),
    ];
    vec![
        CommandGroup::new(
            &words.scheme,
            schemes.map(|(scheme, id, label, icon)| {
                let item = MenuItem::action(label)
                    .icon(icon)
                    .id(format!("scheme-{id}"))
                    .keywords([&words.scheme, &words.theme]);
                hint(item, appearance.scheme == scheme)
            }),
        ),
        CommandGroup::new(
            &words.density,
            densities.map(|(id, label)| {
                let item = MenuItem::action(label)
                    .icon(Icon::Rows3)
                    .id(format!("density-{id}"))
                    .keywords([&words.density]);
                hint(item, appearance.density == id)
            }),
        ),
        CommandGroup::new(
            &words.text_size,
            sizes.map(|(id, label)| {
                let item = MenuItem::action(label)
                    .icon(Icon::ALargeSmall)
                    .id(format!("text-size-{id}"))
                    .keywords([words.text_size.as_str(), "font"]);
                hint(item, appearance.text_size == id)
            }),
        ),
        CommandGroup::new(
            &words.theme,
            themes.iter().map(|theme| {
                let item = MenuItem::action(&theme.label)
                    .icon(Icon::Palette)
                    .id(format!("theme-{}", theme.name))
                    .keywords([&words.theme]);
                hint(item, appearance.theme == theme.name)
            }),
        ),
    ]
}

/// Run a command [`appearance_commands`] made on `appearance`; false for a command that is not one.
pub fn run_appearance_command(appearance: &mut Appearance, command: &str) -> bool {
    if let Some(scheme) = command.strip_prefix("scheme-") {
        appearance.scheme = match scheme {
            "light" => Scheme::Light,
            "dark" => Scheme::Dark,
            _ => Scheme::System,
        };
    } else if let Some(size) = command.strip_prefix("text-size-") {
        appearance.text_size = size.to_owned();
    } else if let Some(density) = command.strip_prefix("density-") {
        appearance.density = density.to_owned();
    } else if let Some(theme) = command.strip_prefix("theme-") {
        appearance.theme = theme.to_owned();
    } else {
        return false;
    }
    true
}
