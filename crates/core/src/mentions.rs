//! Mentions in a message's text, after sokkel-ui's `lib/mentions`: a person is mentioned as `@` and
//! their handle (`@ada`), read alike wherever a text shows them.

/// A person a text can mention.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MentionPerson {
    pub id: String,
    /// The name shown on hover and in suggestions: "Ada Berg".
    pub name: String,
    /// What follows the `@` in the text: letters, digits, `.`, `_` and `-`; the id without one.
    pub handle: Option<String>,
}

impl MentionPerson {
    pub fn new(id: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            handle: None,
        }
    }

    pub fn handle(mut self, handle: impl Into<String>) -> Self {
        self.handle = Some(handle.into());
        self
    }

    /// The handle the person is mentioned by: their own, or their id.
    pub fn handle_of(&self) -> &str {
        self.handle.as_deref().unwrap_or(&self.id)
    }
}

/// A character a handle is made of: a letter with its marks, a digit, `.`, `_` or `-`.
pub(crate) fn handle_char(c: char) -> bool {
    use unicode_general_category::{GeneralCategory as G, get_general_category};
    c.is_alphanumeric()
        || "._-".contains(c)
        || matches!(
            get_general_category(c),
            G::NonspacingMark | G::SpacingMark | G::EnclosingMark
        )
}

/// Whether the character before an `@` lets it start a mention: the start, a space, or an opening
/// mark.
pub(crate) fn opens(before: Option<char>) -> bool {
    before.is_none_or(|c| c.is_whitespace() || "([{\"'\u{201c}\u{2018}".contains(c))
}

/// One mention in a text: where its `@` starts and its handle ends, in characters, and the id of
/// the person it names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MentionSpan {
    pub start: usize,
    pub end: usize,
    pub id: String,
}

/// The mention whose `@` stands at `at` in `chars`, if it names one of `people`: its handle read
/// in any case, a full stop or a dash after it not its own.
pub(crate) fn mention_at(chars: &[char], at: usize, people: &[MentionPerson]) -> Option<MentionSpan> {
    if chars.get(at) != Some(&'@') || !opens(at.checked_sub(1).map(|i| chars[i])) {
        return None;
    }
    let mut end = at + 1 + chars[at + 1..].iter().take_while(|c| handle_char(**c)).count();
    while end > at + 1 && "._-".contains(chars[end - 1]) {
        end -= 1;
    }
    let handle: String = chars[at + 1..end].iter().collect::<String>().to_lowercase();
    if handle.is_empty() {
        return None;
    }
    let person = people.iter().find(|p| p.handle_of().to_lowercase() == handle)?;
    Some(MentionSpan {
        start: at,
        end,
        id: person.id.clone(),
    })
}

/// Every mention of one of `people` in the text, in order.
pub fn mention_spans(text: &str, people: &[MentionPerson]) -> Vec<MentionSpan> {
    let chars: Vec<char> = text.chars().collect();
    let mut spans = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        match mention_at(&chars, i, people) {
            Some(span) => {
                i = span.end;
                spans.push(span);
            }
            None => i += 1,
        }
    }
    spans
}

/// The ids of the people the text mentions, each once, in the order first mentioned.
pub fn mentions_in(text: &str, people: &[MentionPerson]) -> Vec<String> {
    let mut ids: Vec<String> = Vec::new();
    for span in mention_spans(text, people) {
        if !ids.contains(&span.id) {
            ids.push(span.id);
        }
    }
    ids
}

#[cfg(test)]
mod tests {
    use super::*;

    fn people() -> Vec<MentionPerson> {
        vec![
            MentionPerson::new("ada", "Ada Berg"),
            MentionPerson::new("u-7", "Grace Lind").handle("grace.l"),
        ]
    }

    #[test]
    fn mentions_are_read_as_sokkel_ui_reads_them() {
        let text = "@Ada and (@grace.l). Mail ada@example.org, ask @linus or @ada-";
        let spans = mention_spans(text, &people());
        let ids: Vec<&str> = spans.iter().map(|s| s.id.as_str()).collect();
        // an address's @ and a handle naming no one start none; a full stop or dash after is not
        // the handle's own
        assert_eq!(ids, ["ada", "u-7", "ada"]);
        let words: Vec<String> = spans
            .iter()
            .map(|s| text.chars().skip(s.start).take(s.end - s.start).collect())
            .collect();
        assert_eq!(words, ["@Ada", "@grace.l", "@ada"]);
        assert_eq!(mentions_in(text, &people()), ["ada", "u-7"]);
    }
}
