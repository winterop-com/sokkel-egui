//! The runs of a sentence: bold, italic, struck and code, links written `[words](address)`,
//! `<address>` or bare, and, when asked, `[[links]]` between notes, `#tags` and `@mentions`.

/// A run of a sentence and how it is set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    pub text: String,
    pub bold: bool,
    pub italic: bool,
    pub strike: bool,
    /// Highlighted, written `==words==`.
    pub marked: bool,
    pub code: bool,
    /// A formula, `$...$` or `\(...\)`, drawn as its source in the code face (proposal f62).
    pub math: bool,
    /// Where the run goes when pressed, if it is a link or a tag.
    pub link: Option<RunLink>,
}

/// Where a link goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunLink {
    /// A `[[link]]` to a note: the note it names, and the heading after its `#`.
    Note { target: String, heading: Option<String> },
    /// A `#tag`, named without its `#`.
    Tag(String),
    /// An `@handle` naming one of the people given: the person's id.
    Mention(String),
    /// A link to an address.
    Url(String),
    /// A footnote's reference, `[^label]`, by its label: drawn as its note's number when the text
    /// defines it, else as written.
    Footnote(String),
    /// An image, `![alt](address)`, by its address; the run's text is its alt text.
    Image(String),
    /// The link at a footnote's end back to where it is first referred to, by its number.
    FootnoteBack(usize),
}

/// What the reader takes as links besides markdown's own.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Reading<'p> {
    /// `[[links]]` between notes.
    pub notes: bool,
    /// `#tags`.
    pub tags: bool,
    /// `@handle`s of these people.
    pub people: &'p [crate::mentions::MentionPerson],
    /// `$...$` and `\(...\)` formulas.
    pub math: bool,
    /// The words a `[[link]]` with no label of its own shows, by its target and heading.
    pub label: Option<LinkLabel<'p>>,
}

/// The app's `links.label`, by a link's target and the heading after its `#`.
#[derive(Clone, Copy)]
pub(super) struct LinkLabel<'p>(pub &'p dyn Fn(&str, Option<&str>) -> Option<String>);

impl std::fmt::Debug for LinkLabel<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("LinkLabel")
    }
}

/// The runs of a sentence: `**bold**`, `*italic*` or `_italic_`, `~~struck~~`, `` `code` ``, and
/// links written `[words](address)`, `<address>` or as a bare `https://` or `www.` address; a mark
/// left open is read as written; a link whose scheme the web keeps from being live is its words.
#[cfg(test)]
pub fn runs(text: &str) -> Vec<Run> {
    let mut read = read(text, Reading::default());
    for run in &mut read {
        if matches!(&run.link, Some(RunLink::Url(address)) if !link_allowed(address, None)) {
            run.link = None;
        }
    }
    read
}

/// The schemes a link may have when the app lists none, as react-markdown keeps them, relative
/// links among them.
const DEFAULT_SCHEMES: [&str; 7] = ["http", "https", "irc", "ircs", "mailto", "xmpp", "relative"];

/// The scheme an address names, lowercased, as a browser reads it once it has dropped spaces and
/// control characters: `relative` for a path, a query or a fragment, and `//` for an address that
/// takes only the page's scheme.
fn scheme_of(href: &str) -> String {
    let bare: String = href.chars().filter(|c| *c > ' ' && *c != '\u{7f}').collect();
    if bare.starts_with("//") || bare.starts_with("\\\\") || bare.starts_with("/\\") || bare.starts_with("\\/") {
        return "//".into();
    }
    bare.split_once(':')
        .map(|(s, _)| s)
        .filter(|s| {
            s.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
                && s.chars().all(|c| c.is_ascii_alphanumeric() || "+.-".contains(c))
        })
        .map_or_else(|| "relative".into(), str::to_ascii_lowercase)
}

/// Whether an address runs code or carries a document of its own where it opens: a
/// `javascript:`, `vbscript:` or `data:` one, never live.
pub(super) fn never_live(href: &str) -> bool {
    matches!(scheme_of(href).as_str(), "javascript" | "vbscript" | "data")
}

/// Whether a link with this address is live under the app's `schemes`, as sokkel-ui's
/// `linkAllowed`: its scheme is listed, or it is relative and `relative` is listed; without a list,
/// react-markdown's safe schemes and relative links are. An empty address, and a `javascript:`,
/// `vbscript:` or `data:` one, never is; one starting with `//` only without a list.
pub(super) fn link_allowed(href: &str, schemes: Option<&[&str]>) -> bool {
    if href.trim().is_empty() {
        return false;
    }
    if never_live(href) {
        return false;
    }
    let scheme = scheme_of(href);
    if scheme == "//" {
        return schemes.is_none();
    }
    match schemes {
        Some(listed) => listed.iter().any(|s| s.eq_ignore_ascii_case(&scheme)),
        None => DEFAULT_SCHEMES.contains(&scheme.as_str()),
    }
}

/// A formula at `i`: `$...$` as Pandoc reads it (a non-space after the opening `$`, a non-space
/// before the closing one and no digit after it, so prices stay prices), `$$...$$` inside a
/// sentence, or `\(...\)`; the formula and where the text goes on after it.
fn formula_at(chars: &[char], i: usize) -> Option<(String, usize)> {
    let n = chars.len();
    if chars[i] == '\\' && chars.get(i + 1) == Some(&'(') {
        let end = (i + 2..n.saturating_sub(1)).find(|j| chars[*j] == '\\' && chars[*j + 1] == ')')?;
        return Some((chars[i + 2..end].iter().collect(), end + 2));
    }
    if chars[i] != '$' || (i > 0 && chars[i - 1] == '\\') {
        return None;
    }
    let ticks = if chars.get(i + 1) == Some(&'$') { 2 } else { 1 };
    let from = i + ticks;
    if chars.get(from).is_none_or(|c| c.is_whitespace() || *c == '$') {
        return None;
    }
    let mut j = from + 1;
    while j + ticks <= n {
        let closes = chars[j..j + ticks].iter().all(|c| *c == '$')
            && !chars[j - 1].is_whitespace()
            && chars[j - 1] != '\\'
            && !chars.get(j + ticks).is_some_and(char::is_ascii_digit)
            && !(ticks == 1 && chars.get(j + 1) == Some(&'$'));
        if closes {
            return Some((chars[from..j].iter().collect(), j + ticks));
        }
        j += 1;
    }
    None
}

/// The `)` closing a link's address that starts at `from`, past any parentheses balanced inside
/// it, as CommonMark reads `[words](a(b))`.
fn closing_paren(chars: &[char], from: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (j, c) in chars.iter().enumerate().skip(from) {
        match c {
            '(' => depth += 1,
            ')' if depth == 0 => return Some(j),
            ')' => depth -= 1,
            _ => {}
        }
    }
    None
}

/// The marks that may stand before a `#tag`.
fn opens_tag(c: char) -> bool {
    c.is_whitespace() || "([{\"'\u{201c}\u{2018}".contains(c)
}

/// A letter with its combining marks (so `#हिंदी` and `#नमस्ते` are one tag each), a digit, `_`, `/`
/// or `-`, as sokkel-design's markdown tree reads a tag.
fn tag_char(c: char) -> bool {
    use unicode_general_category::{GeneralCategory as G, get_general_category};
    c.is_alphanumeric()
        || matches!(c, '_' | '/' | '-')
        || matches!(
            get_general_category(c),
            G::NonspacingMark | G::SpacingMark | G::EnclosingMark
        )
}

/// The marks that may stand before a bare address.
fn opens_address(c: char) -> bool {
    c.is_whitespace() || "*_~(".contains(c)
}

pub(super) fn read(text: &str, reading: Reading<'_>) -> Vec<Run> {
    let chars: Vec<char> = text.chars().collect();
    let mut reader = Reader {
        chars: &chars,
        out: Vec::new(),
        current: String::new(),
        bold: false,
        italic: false,
        strike: false,
        marked: false,
    };
    reader.read(reading);
    reader.out
}

struct Reader<'a> {
    chars: &'a [char],
    out: Vec<Run>,
    current: String,
    bold: bool,
    italic: bool,
    strike: bool,
    marked: bool,
}

impl Reader<'_> {
    fn push(&mut self) {
        if !self.current.is_empty() {
            self.out.push(Run {
                text: std::mem::take(&mut self.current),
                bold: self.bold,
                italic: self.italic,
                strike: self.strike,
                marked: self.marked,
                code: false,
                math: false,
                link: None,
            });
        }
    }

    fn closes(&self, from: usize, mark: &str) -> bool {
        let rest: String = self.chars[from.min(self.chars.len())..].iter().collect();
        rest.contains(mark)
    }

    fn starts(&self, at: usize, word: &str) -> bool {
        word.chars()
            .enumerate()
            .all(|(k, w)| self.chars.get(at + k).map(|c| c.to_ascii_lowercase()) == Some(w))
    }

    /// A link's runs in the current marks, its words read as a sentence of their own; without a
    /// link, the words alone.
    fn link(&mut self, words: &str, link: Option<RunLink>) {
        self.push();
        for mut run in read(words, Reading::default()) {
            run.bold |= self.bold;
            run.italic |= self.italic;
            run.strike |= self.strike;
            run.marked |= self.marked;
            run.link = link.clone();
            self.out.push(run);
        }
    }

    fn read(&mut self, reading: Reading<'_>) {
        let chars = self.chars;
        let n = chars.len();
        let mut i = 0;
        while i < n {
            let c = chars[i];
            // a formula, as Pandoc reads a `$`, or `\(...\)`
            if reading.math
                && let Some((formula, end)) = formula_at(chars, i)
            {
                self.push();
                self.out.push(Run {
                    text: formula,
                    bold: false,
                    italic: false,
                    strike: false,
                    marked: false,
                    code: false,
                    math: true,
                    link: None,
                });
                i = end;
                continue;
            }
            // an escaped mark is its character
            if c == '\\' && chars.get(i + 1).is_some_and(|next| next.is_ascii_punctuation()) {
                self.current.push(chars[i + 1]);
                i += 2;
                continue;
            }
            if c == '`' {
                let ticks = chars[i..].iter().take_while(|c| **c == '`').count();
                let mut close = None;
                let mut j = i + ticks;
                while j < n {
                    if chars[j] == '`' {
                        let run = chars[j..].iter().take_while(|c| **c == '`').count();
                        if run == ticks {
                            close = Some(j);
                            break;
                        }
                        j += run;
                    } else {
                        j += 1;
                    }
                }
                if let Some(close) = close {
                    self.push();
                    let mut code: String = chars[i + ticks..close].iter().collect();
                    if code.len() > 2 && code.starts_with(' ') && code.ends_with(' ') && !code.trim().is_empty() {
                        code = code[1..code.len() - 1].to_owned();
                    }
                    self.out.push(Run {
                        text: code,
                        bold: false,
                        italic: false,
                        strike: false,
                        marked: false,
                        code: true,
                        math: false,
                        link: None,
                    });
                    i = close + ticks;
                } else {
                    self.current.extend(std::iter::repeat_n('`', ticks));
                    i += ticks;
                }
                continue;
            }
            // an embed inside a sentence is its link, as the web draws one with no `embed`
            if reading.notes && c == '!' && chars.get(i + 1) == Some(&'[') && chars.get(i + 2) == Some(&'[') {
                i += 1;
                continue;
            }
            if reading.notes && c == '[' && chars.get(i + 1) == Some(&'[') {
                let end = (i + 2..n.saturating_sub(1)).find(|j| chars[*j] == ']' && chars[*j + 1] == ']');
                let inside: Option<String> = end.map(|end| chars[i + 2..end].iter().collect());
                if let (Some(end), Some(inside)) = (end, inside)
                    && !inside.contains(['[', ']', '\n'])
                {
                    let (name, label) = match inside.split_once('|') {
                        Some((name, label)) => (name, Some(label.trim()).filter(|l| !l.is_empty())),
                        None => (inside.as_str(), None),
                    };
                    let (target, heading) = match name.split_once('#') {
                        Some((target, heading)) => (target.trim(), Some(heading.trim()).filter(|h| !h.is_empty())),
                        None => (name.trim(), None),
                    };
                    if !target.is_empty() {
                        // the app's words for a link with no label of its own, drawn as text; none or
                        // empty keep the link's own
                        let given = label.is_none().then(|| {
                            reading
                                .label
                                .and_then(|label| (label.0)(target, heading))
                                .filter(|words| !words.trim().is_empty())
                        });
                        let words = match (label, given.flatten(), heading) {
                            (Some(label), _, _) => label.to_owned(),
                            (None, Some(words), _) => words,
                            (None, None, Some(heading)) => format!("{target} \u{203a} {heading}"),
                            (None, None, None) => target.to_owned(),
                        };
                        self.push();
                        self.out.push(Run {
                            text: words,
                            bold: self.bold,
                            italic: self.italic,
                            strike: self.strike,
                            marked: self.marked,
                            code: false,
                            math: false,
                            link: Some(RunLink::Note {
                                target: target.to_owned(),
                                heading: heading.map(str::to_owned),
                            }),
                        });
                        i = end + 2;
                        continue;
                    }
                }
            }
            // a footnote's reference, `[^label]`, not a definition's `[^label]:`
            if c == '['
                && chars.get(i + 1) == Some(&'^')
                && let Some(end) = (i + 2..n).find(|j| chars[*j] == ']')
                && end > i + 2
                && chars[i + 2..end].iter().all(|c| !c.is_whitespace() && *c != '[')
                && chars.get(end + 1) != Some(&':')
            {
                let label: String = chars[i + 2..end].iter().collect();
                self.push();
                self.out.push(Run {
                    text: label.clone(),
                    bold: false,
                    italic: false,
                    strike: false,
                    marked: false,
                    code: false,
                    math: false,
                    link: Some(RunLink::Footnote(label)),
                });
                i = end + 1;
                continue;
            }
            // an image, `![alt](address)`: its alt text, and its address
            if c == '!'
                && chars.get(i + 1) == Some(&'[')
                && chars.get(i + 2) != Some(&'[')
                && let Some(close) = (i + 2..n).find(|j| chars[*j] == ']')
                && chars.get(close + 1) == Some(&'(')
                && let Some(end) = closing_paren(chars, close + 2)
            {
                let alt: String = chars[i + 2..close].iter().collect();
                let inside: String = chars[close + 2..end].iter().collect();
                let inside = inside.trim();
                let address = inside.split_once([' ', '\t']).map_or(inside, |(a, _)| a);
                let address = address.trim_start_matches('<').trim_end_matches('>');
                self.push();
                self.out.push(Run {
                    text: alt,
                    bold: false,
                    italic: false,
                    strike: false,
                    marked: false,
                    code: false,
                    math: false,
                    link: Some(RunLink::Image(address.to_owned())),
                });
                i = end + 1;
                continue;
            }
            if c == '[' {
                // `[words](address)`: the words up to the matching `]`, the address up to `)`
                let mut depth = 0;
                let mut close = None;
                for (j, ch) in chars.iter().enumerate().skip(i) {
                    match ch {
                        '[' => depth += 1,
                        ']' => {
                            depth -= 1;
                            if depth == 0 {
                                close = Some(j);
                                break;
                            }
                        }
                        _ => {}
                    }
                }
                if let Some(close) = close
                    && chars.get(close + 1) == Some(&'(')
                    && let Some(end) = closing_paren(chars, close + 2)
                {
                    let words: String = chars[i + 1..close].iter().collect();
                    let inside: String = chars[close + 2..end].iter().collect();
                    let inside = inside.trim();
                    // a title after the address is left out
                    let address = inside.split_once([' ', '\t']).map_or(inside, |(a, _)| a);
                    let address = address.trim_start_matches('<').trim_end_matches('>');
                    self.link(&words, Some(RunLink::Url(address.to_owned())));
                    i = end + 1;
                    continue;
                }
            }
            if c == '<'
                && let Some(end) = (i + 1..n).find(|j| chars[*j] == '>')
            {
                let inside: String = chars[i + 1..end].iter().collect();
                let scheme = inside.split_once(':').map(|(s, _)| s);
                if !inside.contains([' ', '<'])
                    && scheme.is_some_and(|s| {
                        s.len() >= 2 && s.chars().all(|c| c.is_ascii_alphanumeric() || "+.-".contains(c))
                    })
                {
                    self.link(&inside.clone(), Some(RunLink::Url(inside)));
                    i = end + 1;
                    continue;
                }
            }
            if (i == 0 || opens_address(chars[i - 1]))
                && (self.starts(i, "https://") || self.starts(i, "http://") || self.starts(i, "www."))
            {
                let mut end = i;
                while end < n && !chars[end].is_whitespace() && chars[end] != '<' {
                    end += 1;
                }
                // trailing marks end the sentence, not the address; a `)` only when unmatched
                while end > i {
                    let last = chars[end - 1];
                    let opened = chars[i..end].iter().filter(|c| **c == '(').count();
                    let closed = chars[i..end].iter().filter(|c| **c == ')').count();
                    if "?!.,:*_~'\";".contains(last) || (last == ')' && closed > opened) {
                        end -= 1;
                    } else {
                        break;
                    }
                }
                let words: String = chars[i..end].iter().collect();
                let host = words.trim_start_matches("https://").trim_start_matches("http://");
                if host.contains('.') && !host.starts_with('.') {
                    let address = if words.to_ascii_lowercase().starts_with("www.") {
                        format!("http://{words}")
                    } else {
                        words.clone()
                    };
                    // the words are the address as written, marks and all
                    self.push();
                    self.out.push(Run {
                        text: words,
                        bold: self.bold,
                        italic: self.italic,
                        strike: self.strike,
                        marked: self.marked,
                        code: false,
                        math: false,
                        link: Some(RunLink::Url(address)),
                    });
                    i = end;
                    continue;
                }
            }
            if c == '@'
                && let Some(span) = crate::mentions::mention_at(chars, i, reading.people)
            {
                self.push();
                self.out.push(Run {
                    text: chars[span.start..span.end].iter().collect(),
                    bold: self.bold,
                    italic: self.italic,
                    strike: self.strike,
                    marked: self.marked,
                    code: false,
                    math: false,
                    link: Some(RunLink::Mention(span.id)),
                });
                i = span.end;
                continue;
            }
            if reading.tags && c == '#' && (i == 0 || opens_tag(chars[i - 1])) {
                let len = chars[i + 1..].iter().take_while(|c| tag_char(**c)).count();
                let tag: String = chars[i + 1..i + 1 + len].iter().collect();
                if tag.chars().any(|c| c.is_alphabetic() || c == '_') {
                    self.push();
                    self.out.push(Run {
                        text: format!("#{tag}"),
                        bold: self.bold,
                        italic: self.italic,
                        strike: self.strike,
                        marked: self.marked,
                        code: false,
                        math: false,
                        link: Some(RunLink::Tag(tag)),
                    });
                    i += 1 + len;
                    continue;
                }
            }
            if c == '=' && chars.get(i + 1) == Some(&'=') && (self.marked || self.closes(i + 2, "==")) {
                self.push();
                self.marked = !self.marked;
                i += 2;
                continue;
            }
            if c == '~' && chars.get(i + 1) == Some(&'~') && (self.strike || self.closes(i + 2, "~~")) {
                self.push();
                self.strike = !self.strike;
                i += 2;
                continue;
            }
            if c == '*' && chars.get(i + 1) == Some(&'*') && (self.bold || self.closes(i + 2, "**")) {
                self.push();
                self.bold = !self.bold;
                i += 2;
                continue;
            }
            if c == '*' && chars.get(i + 1) == Some(&'*') {
                // a pair of stars that opens nothing is read as written
                self.current.push_str("**");
                i += 2;
                continue;
            }
            if (c == '*' || c == '_') && (self.italic || self.closes(i + 1, &c.to_string())) {
                // an underscore inside a word is a word's, not a mark
                let inside = c == '_'
                    && i > 0
                    && chars[i - 1].is_alphanumeric()
                    && chars.get(i + 1).is_some_and(|n| n.is_alphanumeric());
                if !inside {
                    self.push();
                    self.italic = !self.italic;
                    i += 1;
                    continue;
                }
            }
            self.current.push(c);
            i += 1;
        }
        self.push();
    }
}

/// A run's text cut where `needle` stands, in any case: each piece and whether it is a match.
pub(super) fn marks(text: &str, needle: &str) -> Vec<(String, bool)> {
    let needle: Vec<char> = needle.trim().chars().flat_map(char::to_lowercase).collect();
    let chars: Vec<char> = text.chars().collect();
    let lower: Vec<char> = chars.iter().map(|c| c.to_lowercase().next().unwrap_or(*c)).collect();
    if needle.is_empty() || needle.len() > chars.len() {
        return vec![(text.to_owned(), false)];
    }
    let mut out = Vec::new();
    let mut at = 0;
    let mut i = 0;
    while i + needle.len() <= chars.len() {
        if lower[i..i + needle.len()] == needle[..] {
            if i > at {
                out.push((chars[at..i].iter().collect(), false));
            }
            out.push((chars[i..i + needle.len()].iter().collect(), true));
            i += needle.len();
            at = i;
        } else {
            i += 1;
        }
    }
    if at < chars.len() {
        out.push((chars[at..].iter().collect(), false));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shape(read: &[Run]) -> Vec<(&str, bool, bool, bool)> {
        read.iter()
            .map(|r| (r.text.as_str(), r.bold, r.italic, r.code))
            .collect()
    }

    #[test]
    fn runs_are_read() {
        let read = runs("Press **Edit** to move `nightly-export`, *now*; a sync_inventory stays, ** stays");
        assert_eq!(
            shape(&read),
            [
                ("Press ", false, false, false),
                ("Edit", true, false, false),
                (" to move ", false, false, false),
                ("nightly-export", false, false, true),
                (", ", false, false, false),
                ("now", false, true, false),
                ("; a sync_inventory stays, ** stays", false, false, false),
            ]
        );
    }

    #[test]
    fn links_notes_and_tags_are_read() {
        let read = super::read(
            "See [[Retry a run]], [[Runbooks#Steps]], [[harbor|the harbor]], [the **docs**](https://example.org/docs \"Docs\"), https://example.org/runs. and #welcome, not `[[code]]` nor #1",
            Reading {
                notes: true,
                tags: true,
                ..Default::default()
            },
        );
        let links: Vec<(&str, Option<&RunLink>)> = read
            .iter()
            .filter(|r| r.link.is_some())
            .map(|r| (r.text.as_str(), r.link.as_ref()))
            .collect();
        assert_eq!(
            links,
            [
                (
                    "Retry a run",
                    Some(&RunLink::Note {
                        target: "Retry a run".into(),
                        heading: None
                    })
                ),
                (
                    "Runbooks \u{203a} Steps",
                    Some(&RunLink::Note {
                        target: "Runbooks".into(),
                        heading: Some("Steps".into())
                    })
                ),
                (
                    "the harbor",
                    Some(&RunLink::Note {
                        target: "harbor".into(),
                        heading: None
                    })
                ),
                ("the ", Some(&RunLink::Url("https://example.org/docs".into()))),
                ("docs", Some(&RunLink::Url("https://example.org/docs".into()))),
                (
                    "https://example.org/runs",
                    Some(&RunLink::Url("https://example.org/runs".into()))
                ),
                ("#welcome", Some(&RunLink::Tag("welcome".into()))),
            ]
        );
        assert!(read.iter().any(|r| r.code && r.text == "[[code]]"));
        assert!(read.iter().any(|r| r.text.contains("#1")));
    }

    #[test]
    fn a_tag_reads_letters_with_their_combining_marks() {
        let read = super::read(
            "Tags: #हिंदी, #ภาษาไทย and #नमस्ते.",
            Reading {
                notes: false,
                tags: true,
                ..Default::default()
            },
        );
        let tags: Vec<&RunLink> = read.iter().filter_map(|r| r.link.as_ref()).collect();
        assert_eq!(
            tags,
            [
                &RunLink::Tag("हिंदी".into()),
                &RunLink::Tag("ภาษาไทย".into()),
                &RunLink::Tag("नमस्ते".into()),
            ]
        );
    }

    #[test]
    fn a_link_to_a_script_is_its_words() {
        let read = runs("[run](javascript:alert(1))");
        assert!(read.iter().all(|r| r.link.is_none()));
        // the address's parentheses are its own, balanced inside it
        assert_eq!(read.iter().map(|r| r.text.as_str()).collect::<String>(), "run");
        assert_eq!(
            runs("[docs](https://example.org/a_(b)) after")[0].link,
            Some(RunLink::Url("https://example.org/a_(b)".into()))
        );
    }

    #[test]
    fn formulas_are_read_as_pandoc_reads_a_dollar() {
        let math = Reading {
            math: true,
            ..Reading::default()
        };
        let text = "A share, $f = \\frac{n_\\text{failed}}{n}$, and \\(x^2\\); \"costs $5 and $10\" stays prices.";
        let read = read(text, math);
        let formulas: Vec<&str> = read.iter().filter(|r| r.math).map(|r| r.text.as_str()).collect();
        assert_eq!(formulas, ["f = \\frac{n_\\text{failed}}{n}", "x^2"]);
        assert!(
            read.iter()
                .any(|r| r.text.contains("\"costs $5 and $10\" stays prices."))
        );
        assert!(super::read("a $x$ b", Reading::default()).iter().all(|r| !r.math));
    }

    #[test]
    fn marks_are_found_in_any_case() {
        assert_eq!(
            marks("Started Start here.", "start here"),
            [
                ("Started ".to_owned(), false),
                ("Start here".to_owned(), true),
                (".".to_owned(), false)
            ]
        );
    }

    #[test]
    fn footnote_references_and_images_are_read() {
        let read = runs("Twice[^a] ![Runs by state](runs.svg) [^b]: not a reference");
        let links: Vec<(&str, Option<&RunLink>)> = read.iter().map(|r| (r.text.as_str(), r.link.as_ref())).collect();
        assert_eq!(
            links,
            vec![
                ("Twice", None),
                ("a", Some(&RunLink::Footnote("a".into()))),
                (" ", None),
                ("Runs by state", Some(&RunLink::Image("runs.svg".into()))),
                (" [^b]: not a reference", None),
            ]
        );
    }
}
