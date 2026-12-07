//! The app's catalog of words, as sokkel-ui's `LocaleProvider` holds it: each message by its id
//! (`filterBar.add`, `filterChip.clear`), as sokkel-design's `messages/en.json` lists them. A part
//! reads its words from the catalog installed on the context, then English; words an instance is
//! given stand over both.

use std::collections::HashMap;
use std::sync::Arc;

use egui::{Context, Id};

/// Messages by id, each a plain word or a phrase naming its arguments in braces (`Remove {field}`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Catalog {
    messages: HashMap<String, String>,
}

impl Catalog {
    pub fn new(messages: impl IntoIterator<Item = (impl Into<String>, impl Into<String>)>) -> Self {
        Self {
            messages: messages
                .into_iter()
                .map(|(id, text)| (id.into(), text.into()))
                .collect(),
        }
    }

    /// A catalog as sokkel-design's `messages/<locale>.json` writes one: one object of ids to messages.
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        let messages: HashMap<String, String> = serde_json::from_str(json)?;
        Ok(Self { messages })
    }

    /// The message under `id`, if the catalog holds it.
    pub fn get(&self, id: &str) -> Option<&str> {
        self.messages.get(id).map(String::as_str)
    }

    /// The message under `id`, or `english` where the catalog lacks it.
    pub fn word(&self, id: &str, english: &str) -> String {
        self.get(id).unwrap_or(english).to_owned()
    }

    /// Makes this the catalog every part under `ctx` reads its words from.
    pub fn install(self, ctx: &Context) {
        ctx.data_mut(|d| d.insert_temp(Self::key(), Arc::new(self)));
    }

    /// The catalog installed on `ctx`, or an empty one: every part then says its English.
    pub fn of(ctx: &Context) -> Arc<Catalog> {
        ctx.data(|d| d.get_temp::<Arc<Catalog>>(Self::key()))
            .unwrap_or_default()
    }

    fn key() -> Id {
        Id::unique("sokkel-egui-catalog")
    }
}

/// A phrase with its arguments filled in: each `{name}` in `message` by its value.
pub fn say(message: &str, args: &[(&str, &str)]) -> String {
    let mut said = message.to_owned();
    for (name, value) in args {
        said = said.replace(&format!("{{{name}}}"), value);
    }
    said
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_catalog_says_its_messages_and_english_where_it_lacks_one() {
        let catalog = Catalog::from_json(r#"{"filterBar.add": "Filtrer", "filterBar.remove": "Fjern {field}"}"#)
            .expect("a catalog");
        assert_eq!(catalog.word("filterBar.add", "Filter"), "Filtrer");
        assert_eq!(catalog.word("filterBar.clear", "Clear all"), "Clear all");
        assert_eq!(
            say(
                &catalog.word("filterBar.remove", "Remove {field}"),
                &[("field", "Kind")]
            ),
            "Fjern Kind"
        );
    }
}
