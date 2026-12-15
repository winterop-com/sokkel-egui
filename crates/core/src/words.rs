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

/// Makes `tag` (a BCP 47 locale, `nb-NO`) the app's locale, as sokkel-ui's `LocaleProvider` gives
/// it: the locale a part writes sums in when it is not given one of its own.
pub fn install_locale(ctx: &Context, tag: impl Into<String>) {
    let tag: String = tag.into();
    ctx.data_mut(|d| d.insert_temp(locale_key(), Arc::new(tag)));
}

/// The app's locale: the one installed with [`install_locale`], else `en-US`, as the web's.
pub fn locale(ctx: &Context) -> String {
    ctx.data(|d| d.get_temp::<Arc<String>>(locale_key()))
        .map_or_else(|| "en-US".to_owned(), |tag| tag.as_ref().clone())
}

fn locale_key() -> Id {
    Id::unique("sokkel-egui-locale")
}

/// The two forms of a message that counts in ICU's plural (`Enter at most {count, plural, one {#
/// decimal} other {# decimals}}`), each with `{count}` where the count goes; a message without a
/// plural is both forms.
pub fn plural_forms(message: &str) -> (String, String) {
    let Some(start) = message.find(", plural,").and_then(|at| message[..at].rfind('{')) else {
        return (message.to_owned(), message.to_owned());
    };
    let name = &message[start + 1..message[start..].find(',').map_or(start, |at| start + at)];
    // the plural's end: the brace that closes the one opened at `start`
    let mut depth = 0;
    let mut end = message.len();
    for (at, c) in message[start..].char_indices() {
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    end = start + at;
                    break;
                }
            }
            _ => {}
        }
    }
    let body = &message[start..end];
    let form = |key: &str| {
        let open = body.find(&format!("{key} {{"))? + key.len() + 2;
        let close = body[open..].find('}')? + open;
        Some(body[open..close].replace('#', &format!("{{{name}}}")))
    };
    let (before, after) = (&message[..start], message.get(end + 1..).unwrap_or(""));
    let other = form("other").unwrap_or_default();
    let one = form("one").unwrap_or_else(|| other.clone());
    (format!("{before}{one}{after}"), format!("{before}{other}{after}"))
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

    #[test]
    fn a_plural_message_gives_its_two_forms() {
        assert_eq!(
            plural_forms("Enter at most {count, plural, one {# decimal} other {# decimals}}"),
            (
                "Enter at most {count} decimal".to_owned(),
                "Enter at most {count} decimals".to_owned()
            )
        );
        assert_eq!(plural_forms("Total"), ("Total".to_owned(), "Total".to_owned()));
    }
}
