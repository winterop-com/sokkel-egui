//! Raw HTML in a text the app allows it in, read as sokkel-ui reads it under `allowHtml` with
//! GitHub's sanitizing: a script's or style's content is dropped, an element the sanitizer keeps
//! that markdown has a look for is read as that look (bold, italic, struck, code, links, images,
//! headings, rules and list items), and every other element is its words alone, as egui has no
//! layout of HTML's own (proposal f93).

/// What is open across the lines of a text: the element whose content is dropped, the lists the
/// items stand in (numbered or not) and the links whose addresses close them.
#[derive(Default)]
pub(super) struct Html {
    dropping: Option<String>,
    lists: Vec<bool>,
    links: Vec<Option<String>>,
}

/// An element's tag: its name in lower case, whether it closes, and its attributes as written.
struct Tag<'a> {
    name: String,
    closing: bool,
    attributes: &'a str,
}

/// The tag at the start of `rest` (`<name ...>` or `</name>`), and its length.
fn tag_at(rest: &str) -> Option<(Tag<'_>, usize)> {
    let inner = rest.strip_prefix('<')?;
    let (closing, inner) = match inner.strip_prefix('/') {
        Some(after) => (true, after),
        None => (false, inner),
    };
    let name_len = inner
        .char_indices()
        .take_while(|(_, c)| c.is_ascii_alphanumeric() || *c == '-')
        .count();
    if name_len == 0 || !inner.starts_with(|c: char| c.is_ascii_alphabetic()) {
        return None;
    }
    let end = inner.find('>')?;
    if end < name_len {
        return None;
    }
    let after = &inner[name_len..end];
    if !after.is_empty() && !after.starts_with([' ', '\t', '/']) {
        return None;
    }
    let length = 1 + usize::from(closing) + end + 1;
    Some((
        Tag {
            name: inner[..name_len].to_ascii_lowercase(),
            closing,
            attributes: after,
        },
        length,
    ))
}

/// An attribute's value, quoted or bare.
fn attribute(attributes: &str, name: &str) -> Option<String> {
    let lower = attributes.to_ascii_lowercase();
    let mut from = 0;
    while let Some(found) = lower[from..].find(name) {
        let at = from + found;
        from = at + name.len();
        let before_ok = at == 0 || lower[..at].ends_with([' ', '\t', '\n']);
        let rest = attributes[at + name.len()..].trim_start();
        if !before_ok || !rest.starts_with('=') {
            continue;
        }
        let rest = rest[1..].trim_start();
        let value = match rest.chars().next() {
            Some(quote @ ('"' | '\'')) => rest[1..].split(quote).next().unwrap_or(""),
            _ => rest.split([' ', '\t', '/', '>']).next().unwrap_or(""),
        };
        return Some(value.to_owned());
    }
    None
}

/// Elements whose content is dropped with them.
const DROPPED: [&str; 2] = ["script", "style"];

impl Html {
    /// One line of the text with its HTML read: what is left is markdown. A line that held tags
    /// and no words is blank, so it parts the blocks around it.
    pub(super) fn line(&mut self, line: &str) -> String {
        let mut out = String::new();
        let mut rest = line;
        let mut tags = false;
        // code in a sentence keeps its tags as written
        let mut ticks: Option<usize> = None;
        while let Some(c) = rest.chars().next() {
            if let Some(open) = &self.dropping {
                let close = format!("</{open}");
                match rest.to_ascii_lowercase().find(&close) {
                    Some(at) => {
                        let after = &rest[at..];
                        let end = after.find('>').map_or(after.len(), |e| e + 1);
                        rest = &after[end..];
                        self.dropping = None;
                        tags = true;
                    }
                    None => {
                        tags = true;
                        rest = "";
                    }
                }
                continue;
            }
            if c == '`' {
                let run = rest.chars().take_while(|c| *c == '`').count();
                ticks = match ticks {
                    Some(open) if open == run => None,
                    None => Some(run),
                    other => other,
                };
                out.push_str(&rest[..run]);
                rest = &rest[run..];
                continue;
            }
            if c == '<'
                && ticks.is_none()
                && let Some((tag, length)) = tag_at(rest)
            {
                tags = true;
                out.push_str(&self.tag(&tag, out.trim().is_empty()));
                rest = &rest[length..];
                continue;
            }
            out.push(c);
            rest = &rest[c.len_utf8()..];
        }
        if tags && out.trim().is_empty() {
            return String::new();
        }
        out
    }

    /// What a tag becomes; `starts` when nothing but tags stands before it on its line.
    fn tag(&mut self, tag: &Tag<'_>, starts: bool) -> String {
        let name = tag.name.as_str();
        if DROPPED.contains(&name) {
            if !tag.closing && !tag.attributes.trim_end().ends_with('/') {
                self.dropping = Some(tag.name.clone());
            }
            return String::new();
        }
        match (name, tag.closing) {
            ("b" | "strong", _) => "**".into(),
            ("i" | "em", _) => "*".into(),
            ("del" | "s" | "strike", _) => "~~".into(),
            ("code" | "kbd" | "samp" | "tt", _) => "`".into(),
            ("br", _) => " ".into(),
            ("a", false) => {
                let href = attribute(tag.attributes, "href");
                let opens = href.is_some();
                self.links.push(href);
                if opens { "[".into() } else { String::new() }
            }
            ("a", true) => match self.links.pop().flatten() {
                Some(href) => format!("]({})", href.replace(' ', "%20").replace(')', "%29")),
                None => String::new(),
            },
            ("img", false) => match attribute(tag.attributes, "src") {
                Some(src) => {
                    let alt = attribute(tag.attributes, "alt")
                        .unwrap_or_default()
                        .replace([']', '['], "");
                    format!("![{alt}]({})", src.replace(' ', "%20").replace(')', "%29"))
                }
                None => String::new(),
            },
            ("hr", false) if starts => "---".into(),
            ("h1" | "h2" | "h3" | "h4" | "h5" | "h6", false) if starts => {
                let level = usize::from(name.as_bytes()[1] - b'0');
                format!("{} ", "#".repeat(level))
            }
            ("ul" | "ol", false) => {
                self.lists.push(name == "ol");
                String::new()
            }
            ("ul" | "ol", true) => {
                self.lists.pop();
                String::new()
            }
            ("li", false) if starts => {
                let depth = self.lists.len().saturating_sub(1);
                let indent = "   ".repeat(depth);
                if self.lists.last() == Some(&true) {
                    format!("{indent}1. ")
                } else {
                    format!("{indent}- ")
                }
            }
            _ => String::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    fn read(text: &str) -> Vec<String> {
        super::super::parse::with_html(text.lines().map(str::to_owned).collect())
    }

    #[test]
    fn marks_markdown_has_are_read_as_its_own() {
        assert_eq!(
            read("A <b>bold</b>, <em>leaning</em> and <del>gone</del> <kbd>Ctrl</kbd> word."),
            ["A **bold**, *leaning* and ~~gone~~ `Ctrl` word."]
        );
        assert_eq!(
            read(r#"See <a href="https://example.org/runs">the runs</a> and <img src="chart.png" alt="Runs">."#),
            ["See [the runs](https://example.org/runs) and ![Runs](chart.png)."]
        );
    }

    #[test]
    fn scripts_go_and_other_elements_leave_their_words() {
        assert_eq!(
            read("<div align=\"center\">\n<script>\nalert(1)\n</script>\nKept <span>words</span>\n</div>"),
            ["", "", "", "", "Kept words", ""]
        );
        assert_eq!(
            read("<ul>\n<li>First</li>\n<li>Second</li>\n</ul>"),
            ["", "- First", "- Second", ""]
        );
        assert_eq!(read("<h2>Hand-over</h2>"), ["## Hand-over"]);
    }

    #[test]
    fn code_keeps_its_tags() {
        assert_eq!(read("Write `<b>` for bold."), ["Write `<b>` for bold."]);
    }
}
