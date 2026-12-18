//! The blocks of a markdown text, as GitHub-flavored markdown reads them: headings (`#` and
//! underlined), paragraphs, bullet, numbered and task lists whose items hold blocks of their own,
//! quotes and the callouts written as quotes, fenced code, display math, rules and tables. Raw HTML
//! is read as paragraphs unless the app allows it. Linked notes are read as their vaults write them: a YAML frontmatter block at
//! the top and every HTML or `%%` comment are left out, a callout's marker may carry a title and
//! fold, and a `![[Note]]` alone on its lines embeds the note.

/// One block of a markdown text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Block {
    Heading(u8, String),
    Paragraph(String),
    /// A list's items, numbered from the first's number when `Some`.
    List(Option<u32>, Vec<ListItem>),
    /// A quote's blocks; a callout when its first line is `[!NOTE]`, `[!TIP]` and so on.
    Quote(Option<CalloutHead>, Vec<Block>),
    /// A `![[Note#Heading]]` standing alone: the note it names, and the heading after its `#`.
    Embed(String, Option<String>),
    /// A fenced block of code: the language its fence names (empty when none) and its text.
    Code(String, String),
    /// A horizontal rule.
    Rule,
    /// A table: each column's alignment, the head row's cells and the body's rows.
    Table(Vec<ColumnAlign>, Vec<String>, Vec<Vec<String>>),
    /// A footnote's definition, `[^label]: words`: its label and its blocks, drawn with the notes
    /// at the text's end rather than where it is written.
    Footnote(String, Vec<Block>),
    /// A display formula, `$$`, `\[` or a `math` fence on lines of their own: the formula, and the
    /// text as written (its lines joined by spaces), read as a paragraph where math is off; a
    /// fence's is empty, as it is a code block then.
    Math(String, String),
    /// `<!-- part:ID -->` on a line of its own between blank lines: the app's own part by its ID,
    /// read when the app gives parts.
    Part(String),
}

/// Where a part's marker stood in a sentence: its ID between these two marks, each of its
/// characters moved into a private plane so no markdown mark reads it.
const PART_OPEN: char = '\u{e001}';
const PART_CLOSE: char = '\u{e002}';
const PART_PLANE: u32 = 0xF0000;

/// A line break in a sentence, markdown's hard break (two spaces or a backslash ending a line) or
/// HTML's `br`: drawn as a new line, never as a space.
pub(super) const BREAK: char = '\u{e003}';

/// A paragraph's lines as one sentence: joined by a space, or by nothing after a line break, one
/// ending the last line dropped.
fn joined(lines: &[String]) -> String {
    let mut text = String::new();
    for (k, line) in lines.iter().enumerate() {
        if !text.is_empty() && !text.ends_with(BREAK) {
            text.push(' ');
        }
        // a backslash's break: the backslash goes, but at the paragraph's end it stays as written
        match line.strip_suffix(BREAK).and_then(|l| l.strip_suffix('\\')) {
            Some(bare) if k + 1 < lines.len() => {
                text.push_str(bare);
                text.push(BREAK);
            }
            _ => text.push_str(line),
        }
    }
    text.trim_end_matches(BREAK).to_owned()
}

/// A paragraph's line as it is kept: trimmed, a hard break at its end read as [`BREAK`].
fn kept_line(line: &str) -> String {
    let bare = line.trim_end_matches([' ', '\t']);
    let slashes = bare.len() - bare.trim_end_matches('\\').len();
    let trimmed = line.trim();
    if slashes % 2 == 1 {
        format!("{trimmed}{BREAK}")
    } else if line.ends_with("  ") && !trimmed.is_empty() {
        format!("{trimmed}{BREAK}")
    } else {
        trimmed.to_owned()
    }
}

/// A part's marker as it stands in a read sentence.
pub(super) fn part_mark(id: &str) -> String {
    let mut out = String::from(PART_OPEN);
    out.extend(id.chars().filter_map(|c| char::from_u32(PART_PLANE + c as u32)));
    out.push(PART_CLOSE);
    out
}

/// A sentence without the parts' marks in it, and the IDs of those parts in order.
pub(super) fn take_parts(text: &str) -> (String, Vec<String>) {
    if !text.contains(PART_OPEN) {
        return (text.to_owned(), Vec::new());
    }
    let mut kept = String::new();
    let mut ids = Vec::new();
    let mut id: Option<String> = None;
    for c in text.chars() {
        match (&mut id, c) {
            (None, PART_OPEN) => id = Some(String::new()),
            (Some(_), PART_CLOSE) => ids.extend(id.take()),
            (Some(id), c) => id.extend(char::from_u32((c as u32).wrapping_sub(PART_PLANE))),
            (None, c) => kept.push(c),
        }
    }
    (kept, ids)
}

/// A part's marker at the start of `rest`, `<!-- word:ID -->` with the ID of letters, digits,
/// `-`, `_`, `.` and `:`: the ID and the marker's length.
fn part_marker(rest: &str, word: &str) -> Option<(String, usize)> {
    let inner = rest.strip_prefix("<!--")?;
    let end = inner.find("-->")?;
    let body = inner[..end].trim();
    let id = body.strip_prefix(word)?.strip_prefix(':')?;
    (!id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || "-_.:".contains(c)))
        .then(|| (id.to_owned(), 4 + end + 3))
}

/// How a table's column stands its cells, as its delimiter row's colons say.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColumnAlign {
    #[default]
    Start,
    Center,
    End,
}

/// One item of a list: its blocks, the first paragraph set beside the marker, and whether it is a
/// task, checked or not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListItem {
    pub task: Option<bool>,
    pub blocks: Vec<Block>,
}

#[cfg(test)]
impl ListItem {
    /// An item of one paragraph.
    pub fn text(text: impl Into<String>) -> Self {
        Self {
            task: None,
            blocks: vec![Block::Paragraph(text.into())],
        }
    }
}

/// The kinds of callout a quote becomes when its first line is `[!NOTE]`, `[!TIP]` and so on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Callout {
    Note,
    Tip,
    Important,
    Warning,
    Caution,
}

/// A callout's head: its kind, the title its marker's line gives (or a further marker's own word),
/// and, when the marker is followed by `-` or `+`, whether it starts open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CalloutHead {
    pub kind: Callout,
    pub title: Option<String>,
    pub fold: Option<bool>,
}

/// The kind each callout marker draws, as sokkel-ui's `CALLOUT_MARKERS`: GitHub's five as
/// themselves, and the further markers notes use as the one of the five nearest it.
fn callout_kind(marker: &str) -> Option<Callout> {
    Some(match marker {
        "note" | "info" | "todo" | "abstract" | "summary" | "tldr" | "example" | "quote" | "cite" => Callout::Note,
        "tip" | "hint" | "success" | "check" | "done" => Callout::Tip,
        "important" | "question" | "help" | "faq" => Callout::Important,
        "warning" | "attention" => Callout::Warning,
        "caution" | "danger" | "error" | "failure" | "fail" | "missing" | "bug" => Callout::Caution,
        _ => return None,
    })
}

/// A text's YAML frontmatter, as sokkel-ui's `splitFrontmatter`: `---` on the first line, lines
/// that read as properties, closed by `---` or `...` on a line of its own. Its YAML (`None` when
/// there is none) and the text after it.
pub fn split_frontmatter(text: &str) -> (Option<&str>, &str) {
    let Some(first) = text.lines().next() else {
        return (None, text);
    };
    if first.trim_end() != "---" {
        return (None, text);
    }
    let mut at = first.len()
        + text[first.len()..]
            .chars()
            .take_while(|c| *c == '\r' || *c == '\n')
            .take(1)
            .count();
    if text[first.len()..].starts_with("\r\n") {
        at = first.len() + 2;
    }
    let start = at;
    while at <= text.len() {
        let end = text[at..].find('\n').map_or(text.len(), |n| at + n);
        let line = text[at..end].trim_end_matches('\r');
        if line.trim_end() == "---" || line.trim_end() == "..." {
            let yaml = text[start..at].trim_end_matches(['\n', '\r']);
            if !yaml.trim().is_empty() && !yaml.lines().all(property_line) {
                return (None, text);
            }
            let after = (end + 1).min(text.len());
            return (Some(yaml), &text[after..]);
        }
        if end >= text.len() {
            break;
        }
        at = end + 1;
    }
    (None, text)
}

/// A line that reads as YAML properties: blank, a comment, indented, a list item, or a key of up
/// to four words and a colon, as sokkel-ui's `PROPERTY_LINE`.
fn property_line(line: &str) -> bool {
    if line.trim().is_empty() || line.starts_with(char::is_whitespace) || line.starts_with('#') {
        return true;
    }
    if line == "-" || line.starts_with("- ") {
        return true;
    }
    let keyed = |key: &str| {
        let words: Vec<&str> = key.split(' ').collect();
        words.len() <= 4
            && words
                .iter()
                .all(|w| !w.is_empty() && w.chars().all(|c| c.is_alphanumeric() || "_.-".contains(c)))
    };
    let Some((key, rest)) = line.split_once(':') else {
        return false;
    };
    let rest_ok = rest.is_empty() || rest.starts_with(char::is_whitespace);
    let quoted = (key.starts_with('"') && key.ends_with('"') && key.len() > 1)
        || (key.starts_with('\'') && key.ends_with('\'') && key.len() > 1);
    rest_ok && (quoted || keyed(key))
}

/// A frontmatter's properties in order, each value as one line, as the web reads them with its
/// YAML reader: a list (`[a, b]` or `- a` lines under the key) joined by commas, a quoted scalar
/// without its quotes, anything else as written.
pub fn frontmatter_properties(yaml: &str) -> Vec<(String, String)> {
    fn scalar(value: &str) -> String {
        let value = value.trim();
        let value = match value.find(" #") {
            Some(at) if !value.starts_with(['"', '\'']) => value[..at].trim_end(),
            _ => value,
        };
        if value.len() > 1
            && ((value.starts_with('"') && value.ends_with('"')) || (value.starts_with('\'') && value.ends_with('\'')))
        {
            return value[1..value.len() - 1].to_owned();
        }
        if value == "~" || value == "null" {
            return "null".into();
        }
        value.to_owned()
    }
    let mut out: Vec<(String, String)> = Vec::new();
    let mut items: Option<Vec<String>> = None;
    for line in yaml.lines() {
        if line.trim().is_empty() || line.trim_start().starts_with('#') {
            continue;
        }
        let trimmed = line.trim_start();
        if let Some(list) = items.as_mut()
            && (trimmed == "-" || trimmed.starts_with("- "))
        {
            list.push(scalar(trimmed.trim_start_matches('-')));
            continue;
        }
        if let Some(list) = items.take()
            && let Some(last) = out.last_mut()
        {
            last.1 = list.join(", ");
        }
        if line.starts_with(char::is_whitespace) {
            continue;
        }
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let key = scalar(key);
        let value = value.trim();
        if value.is_empty() {
            out.push((key, "null".into()));
            items = Some(Vec::new());
        } else if value.starts_with('[') && value.ends_with(']') {
            let inner = &value[1..value.len() - 1];
            let list: Vec<String> = inner.split(',').map(scalar).filter(|v| !v.is_empty()).collect();
            out.push((key, list.join(", ")));
        } else {
            out.push((key, scalar(value)));
        }
    }
    if let Some(list) = items
        && !list.is_empty()
        && let Some(last) = out.last_mut()
    {
        last.1 = list.join(", ");
    }
    out
}

/// The part of a text under the heading `heading` names, as sokkel-ui's `markdownSection`: from
/// the line after that heading (its words, or its id) to the next heading of its level or higher;
/// `None` when no heading has that name.
pub fn markdown_section(text: &str, heading: &str) -> Option<String> {
    let lines: Vec<&str> = text.lines().collect();
    let wanted = heading_id(heading);
    let mut fenced = false;
    let mut found: Option<(usize, usize)> = None;
    for (at, line) in lines.iter().enumerate() {
        if fence_open(line).is_some() {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        if let Some((level, words)) = atx(line) {
            match found {
                None if words.trim() == heading.trim() || heading_id(&words) == wanted => {
                    found = Some((at + 1, level as usize));
                }
                Some((start, of)) if (level as usize) <= of => {
                    return Some(lines[start..at].join("\n").trim().to_owned());
                }
                _ => {}
            }
        }
    }
    found.map(|(start, _)| lines[start..].join("\n").trim().to_owned())
}

/// The lines with the frontmatter and every comment (`<!-- ... -->`, `%% ... %%`) blanked outside
/// fenced code, keeping each line where it stood.
fn uncommented(text: &str, parts: Option<&str>, frontmatter: bool) -> Vec<String> {
    let (yaml, _) = split_frontmatter(text);
    // read as markdown, the frontmatter's lines are the text's own
    let skip = if frontmatter {
        0
    } else {
        yaml.map_or(0, |yaml| yaml.lines().count() + 2)
    };
    let mut out = Vec::new();
    let mut fence: Option<(char, usize)> = None;
    // the comment open across lines: its closing mark
    let mut open: Option<&str> = None;
    for (at, line) in text.lines().enumerate() {
        if at < skip {
            out.push(String::new());
            continue;
        }
        if open.is_none() {
            if let Some((mark, count)) = fence {
                if fence_close(line, mark, count) {
                    fence = None;
                }
                out.push(line.to_owned());
                continue;
            }
            if let Some((_, mark, count, _)) = fence_open(line) {
                fence = Some((mark, count));
                out.push(line.to_owned());
                continue;
            }
        }
        let mut kept = String::new();
        let mut rest = line;
        loop {
            if let Some(close) = open {
                match rest.find(close) {
                    Some(end) => {
                        rest = &rest[end + close.len()..];
                        open = None;
                    }
                    None => break,
                }
            } else {
                let html = rest.find("<!--");
                let percent = rest.find("%%");
                let first = match (html, percent) {
                    (Some(h), Some(p)) => Some(if h <= p { (h, "-->", 4) } else { (p, "%%", 2) }),
                    (Some(h), None) => Some((h, "-->", 4)),
                    (None, Some(p)) => Some((p, "%%", 2)),
                    (None, None) => None,
                };
                // a part's marker is kept, as a mark the sentence carries
                if let (Some((from, "-->", _)), Some(word)) = (first, parts)
                    && let Some((id, len)) = part_marker(&rest[from..], word)
                {
                    kept.push_str(&rest[..from]);
                    kept.push_str(&part_mark(&id));
                    rest = &rest[from + len..];
                    continue;
                }
                match first {
                    Some((from, close, len)) => {
                        kept.push_str(&rest[..from]);
                        rest = &rest[from + len..];
                        open = Some(close);
                    }
                    None => {
                        kept.push_str(rest);
                        break;
                    }
                }
            }
        }
        // a line that held only a comment is blank, so it parts no paragraph
        if kept.trim().is_empty() && kept.len() != line.len() {
            kept.clear();
        }
        out.push(kept);
    }
    out
}

/// The blocks of a markdown text.
pub fn blocks(text: &str) -> Vec<Block> {
    lined(text).0
}

/// The lines (from 1) a block was written on, and those of what it holds: a quote's blocks, a
/// list's items and an item's blocks, in the order the blocks hold them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Lines {
    pub first: usize,
    pub last: usize,
    pub inner: Vec<Lines>,
}

/// The blocks of a markdown text and the lines each was written on.
pub fn lined(text: &str) -> (Vec<Block>, Vec<Lines>) {
    lined_with(text, None, false, false)
}

/// The blocks and their lines, each `<!-- word:ID -->` read as the app's part where `parts` gives
/// the word, raw HTML outside code read where `html` allows it, and a frontmatter read as
/// markdown where `frontmatter` says so.
pub(super) fn lined_with(text: &str, parts: Option<&str>, html: bool, frontmatter: bool) -> (Vec<Block>, Vec<Lines>) {
    let lines: Vec<String> = uncommented(text, parts, frontmatter)
        .into_iter()
        .map(|line| line.replace('\t', "    "))
        .collect();
    if !html {
        return parse(&lines, 1);
    }
    let (read, origin): (Vec<String>, Vec<usize>) = with_html_lined(lines).into_iter().unzip();
    let (blocks, mut spans) = parse(&read, 1);
    remap(&mut spans, &origin);
    (blocks, spans)
}

/// The lines a block was read from, moved back to the lines of the text they were written on.
fn remap(spans: &mut [Lines], origin: &[usize]) {
    for span in spans {
        let at = |line: usize| origin.get(line.wrapping_sub(1)).map_or(line, |o| o + 1);
        span.first = at(span.first);
        span.last = at(span.last).max(span.first);
        remap(&mut span.inner, origin);
    }
}

/// The lines with their raw HTML read, fenced code kept as written.
pub(super) fn with_html(lines: Vec<String>) -> Vec<String> {
    with_html_lined(lines).into_iter().map(|(line, _)| line).collect()
}

/// A sentence's raw HTML read alone, as a tree's inline HTML is: every block element its words.
pub(super) fn inline_html(value: &str) -> String {
    let mut reader = super::html::Html::inline();
    reader.line(value, 0);
    reader
        .finish()
        .into_iter()
        .map(|(line, _)| line)
        .collect::<Vec<_>>()
        .concat()
}

/// The lines with their raw HTML read, each with the line of the text (from 0) it comes from.
fn with_html_lined(lines: Vec<String>) -> Vec<(String, usize)> {
    let mut reader = super::html::Html::default();
    let mut fence: Option<(char, usize)> = None;
    for (at, line) in lines.iter().enumerate() {
        if let Some((mark, count)) = fence {
            if fence_close(line, mark, count) {
                fence = None;
            }
            reader.as_written(line, at);
            continue;
        }
        if !reader.in_pre()
            && let Some((_, mark, count, _)) = fence_open(line)
        {
            fence = Some((mark, count));
            reader.as_written(line, at);
            continue;
        }
        reader.line(line, at);
    }
    reader.finish()
}

/// The block for `line`, as a path of indexes (a list's item standing between the list and the
/// item's blocks): the innermost block written across the line, a later one on the same lines
/// being the deeper, else the first written after it.
pub fn block_at(read: &[Block], spans: &[Lines], line: usize) -> Option<Vec<usize>> {
    #[derive(Default)]
    struct Found {
        within: Option<(usize, Vec<usize>)>,
        after: Option<(usize, Vec<usize>)>,
    }
    fn walk(read: &[Block], spans: &[Lines], line: usize, path: &mut Vec<usize>, found: &mut Found) {
        for (i, (block, span)) in read.iter().zip(spans).enumerate() {
            path.push(i);
            if span.first <= line && line <= span.last {
                if found
                    .within
                    .as_ref()
                    .is_none_or(|(width, _)| span.last - span.first <= *width)
                {
                    found.within = Some((span.last - span.first, path.clone()));
                }
            } else if span.first > line && found.after.as_ref().is_none_or(|(first, _)| span.first < *first) {
                found.after = Some((span.first, path.clone()));
            }
            match block {
                Block::Quote(_, inner) | Block::Footnote(_, inner) => walk(inner, &span.inner, line, path, found),
                Block::List(_, items) => {
                    for (j, (item, lines)) in items.iter().zip(&span.inner).enumerate() {
                        path.push(j);
                        walk(&item.blocks, &lines.inner, line, path, found);
                        path.pop();
                    }
                }
                _ => {}
            }
            path.pop();
        }
    }
    let mut found = Found::default();
    walk(read, spans, line, &mut Vec::new(), &mut found);
    found.within.or(found.after).map(|(_, path)| path)
}

fn indent(line: &str) -> usize {
    line.len() - line.trim_start_matches(' ').len()
}

fn blank(line: &str) -> bool {
    line.trim().is_empty()
}

/// A fence's opening line: its indent, its character, how many of them, and the language it names.
fn fence_open(line: &str) -> Option<(usize, char, usize, String)> {
    let at = indent(line);
    if at > 3 {
        return None;
    }
    let rest = &line[at..];
    let mark = rest.chars().next().filter(|c| *c == '`' || *c == '~')?;
    let count = rest.chars().take_while(|c| *c == mark).count();
    if count < 3 {
        return None;
    }
    let info = rest[count..].trim();
    if mark == '`' && info.contains('`') {
        return None;
    }
    let language = info.split_whitespace().next().unwrap_or("").to_owned();
    Some((at, mark, count, language))
}

fn fence_close(line: &str, mark: char, count: usize) -> bool {
    let trimmed = line.trim();
    indent(line) <= 3 && trimmed.chars().all(|c| c == mark) && trimmed.chars().count() >= count
}

/// A `#` heading: its level and its text without the closing `#`s.
fn atx(line: &str) -> Option<(u8, String)> {
    let at = indent(line);
    if at > 3 {
        return None;
    }
    let rest = &line[at..];
    let hashes = rest.chars().take_while(|c| *c == '#').count();
    if !(1..=6).contains(&hashes) {
        return None;
    }
    let body = &rest[hashes..];
    if !body.starts_with(' ') {
        return None;
    }
    let mut text = body.trim();
    let stripped = text.trim_end_matches('#');
    if stripped.is_empty() || stripped.ends_with(' ') {
        text = stripped.trim_end();
    }
    if text.is_empty() {
        return None;
    }
    Some((hashes as u8, text.to_owned()))
}

/// A rule: three or more `-`, `*` or `_`, alone on the line but for spaces.
fn rule(line: &str) -> bool {
    if indent(line) > 3 {
        return false;
    }
    let marks: Vec<char> = line.chars().filter(|c| *c != ' ').collect();
    marks.len() >= 3 && matches!(marks[0], '-' | '*' | '_') && marks.iter().all(|c| *c == marks[0])
}

/// A setext underline: `===` makes the paragraph above a level 1 heading, `---` a level 2 one.
fn setext(line: &str) -> Option<u8> {
    let trimmed = line.trim();
    if indent(line) > 3 || trimmed.is_empty() {
        return None;
    }
    if trimmed.chars().all(|c| c == '=') {
        Some(1)
    } else if trimmed.chars().all(|c| c == '-') {
        Some(2)
    } else {
        None
    }
}

fn quote_line(line: &str) -> bool {
    indent(line) <= 3 && line.trim_start().starts_with('>')
}

/// A quote line without its `>` and the one space after it.
fn unquote(line: &str) -> String {
    let rest = &line.trim_start()[1..];
    rest.strip_prefix(' ').unwrap_or(rest).to_owned()
}

/// A list item's marker: its number for a numbered one, the column its text starts at, and the
/// text after it on the marker's line.
struct Marker {
    number: Option<u32>,
    content: usize,
    rest: String,
}

fn list_marker(line: &str) -> Option<Marker> {
    let at = indent(line);
    if at > 3 {
        return None;
    }
    let s = &line[at..];
    let first = s.chars().next()?;
    let (number, width) = if matches!(first, '-' | '*' | '+') {
        (None, 1)
    } else {
        let digits = s.chars().take_while(|c| c.is_ascii_digit()).count();
        if !(1..=9).contains(&digits) || !matches!(s[digits..].chars().next(), Some('.' | ')')) {
            return None;
        }
        (Some(s[..digits].parse().ok()?), digits + 1)
    };
    let after = &s[width..];
    if after.trim().is_empty() {
        return Some(Marker {
            number,
            content: at + width + 1,
            rest: String::new(),
        });
    }
    if !after.starts_with(' ') {
        return None;
    }
    let spaces = after.chars().take_while(|c| *c == ' ').count();
    // five or more spaces start indented code: the text starts one space after the marker
    let spaces = if spaces > 4 { 1 } else { spaces };
    let content = at + width + spaces;
    Some(Marker {
        number,
        content,
        rest: line[content..].to_owned(),
    })
}

/// Whether a line starts a block of its own, so it ends a paragraph rather than continuing it.
/// A table row's cells: split on the pipes that are not escaped or inside code, the outer pipes
/// dropped, each cell trimmed and its escaped pipes kept as pipes.
fn cells(line: &str) -> Vec<String> {
    let line = line.trim();
    let line = line.strip_prefix('|').unwrap_or(line);
    let line = if line.ends_with('|') && !line.ends_with("\\|") {
        &line[..line.len() - 1]
    } else {
        line
    };
    let mut out = Vec::new();
    let mut cell = String::new();
    let mut code = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek() == Some(&'|') => {
                cell.push('|');
                chars.next();
            }
            '`' => {
                code = !code;
                cell.push(c);
            }
            '|' if !code => out.push(std::mem::take(&mut cell).trim().to_owned()),
            _ => cell.push(c),
        }
    }
    out.push(cell.trim().to_owned());
    out
}

/// A table's delimiter row: each column's alignment, `---`, `:--`, `--:` or `:-:`.
fn delimiter(line: &str) -> Option<Vec<ColumnAlign>> {
    if !line.contains('-') || !(line.contains('|') || line.trim().starts_with(':') || line.trim().starts_with('-')) {
        return None;
    }
    cells(line)
        .iter()
        .map(|cell| {
            let start = cell.starts_with(':');
            let end = cell.ends_with(':');
            let dashes = cell.trim_matches(':');
            (!dashes.is_empty() && dashes.chars().all(|c| c == '-')).then_some(match (start, end) {
                (true, true) => ColumnAlign::Center,
                (false, true) => ColumnAlign::End,
                _ => ColumnAlign::Start,
            })
        })
        .collect()
}

/// A table starting at `lines[at]`: its head row, then its delimiter row of as many cells.
fn table_start(lines: &[String], at: usize) -> Option<Vec<ColumnAlign>> {
    let head = lines.get(at)?;
    if !head.contains('|') {
        return None;
    }
    let aligns = delimiter(lines.get(at + 1)?)?;
    (aligns.len() == cells(head).len()).then_some(aligns)
}

fn starts_block(line: &str) -> bool {
    fence_open(line).is_some() || atx(line).is_some() || rule(line) || quote_line(line) || list_marker(line).is_some()
}

/// A callout's marker at the start of a quote's first line: its head, the rest of the line its
/// title, `-` or `+` after the marker folding it.
/// A footnote's definition opening a line, `[^label]: words`: its label and the words after.
fn footnote_start(line: &str) -> Option<(String, String)> {
    if indent(line) > 3 {
        return None;
    }
    let rest = line.trim_start().strip_prefix("[^")?;
    let (label, after) = rest.split_once("]:")?;
    if label.is_empty() || label.contains(char::is_whitespace) || label.contains(['[', ']']) {
        return None;
    }
    Some((label.to_owned(), after.trim().to_owned()))
}

fn callout(text: &str) -> Option<CalloutHead> {
    let rest = text.strip_prefix("[!")?;
    let close = rest.find(']')?;
    let named = rest[..close].to_lowercase();
    let kind = callout_kind(&named)?;
    let mut after = &rest[close + 1..];
    let fold = match after.chars().next() {
        Some('-') => Some(false),
        Some('+') => Some(true),
        _ => None,
    };
    if fold.is_some() {
        after = &after[1..];
    }
    let title = after.trim();
    let title = if !title.is_empty() {
        Some(title.to_owned())
    } else if !matches!(named.as_str(), "note" | "tip" | "important" | "warning" | "caution") {
        let mut chars = named.chars();
        chars.next().map(|first| first.to_uppercase().chain(chars).collect())
    } else {
        None
    };
    Some(CalloutHead { kind, title, fold })
}

/// A paragraph that is only an embed, `![[Note#Heading]]`: the note and the heading.
fn embed(text: &str) -> Option<(String, Option<String>)> {
    let inner = text.trim().strip_prefix("![[")?.strip_suffix("]]")?;
    if inner.contains("]]") || inner.contains("[[") {
        return None;
    }
    let target = inner.split('|').next().unwrap_or(inner);
    let (note, heading) = match target.split_once('#') {
        Some((note, heading)) => (note, Some(heading.trim().to_owned())),
        None => (target, None),
    };
    let note = note.trim();
    (!note.is_empty()).then(|| (note.to_owned(), heading))
}

/// The blocks of `lines`, the first of which is line `base` of the text, and the lines of each.
fn parse(lines: &[String], base: usize) -> (Vec<Block>, Vec<Lines>) {
    let mut out = Vec::new();
    let mut spans: Vec<Lines> = Vec::new();
    let mut paragraph: Vec<String> = Vec::new();
    // the index of the paragraph's first line
    let mut from = 0;
    let span = |first: usize, last: usize| Lines {
        first: base + first,
        last: base + last,
        inner: Vec::new(),
    };
    let flush = |paragraph: &mut Vec<String>, out: &mut Vec<Block>, spans: &mut Vec<Lines>, from: usize| {
        if !paragraph.is_empty() {
            let text = joined(paragraph);
            let (bare, ids) = take_parts(&text);
            out.push(match embed(&text) {
                Some((note, heading)) => Block::Embed(note, heading),
                None if bare.trim().is_empty() && ids.len() == 1 => Block::Part(ids[0].clone()),
                None => Block::Paragraph(text),
            });
            spans.push(span(from, from + paragraph.len() - 1));
            paragraph.clear();
        }
    };
    let mut i = 0;
    while i < lines.len() {
        let line = &lines[i];
        if blank(line) {
            flush(&mut paragraph, &mut out, &mut spans, from);
            i += 1;
            continue;
        }
        if !paragraph.is_empty()
            && let Some(level) = setext(line)
        {
            out.push(Block::Heading(level, joined(&paragraph)));
            spans.push(span(from, i));
            paragraph.clear();
            i += 1;
            continue;
        }
        // a display formula: `$$` or `\[` alone on a line, to its closing line or the end
        if let Some(close) = match line.trim() {
            "$$" => Some("$$"),
            "\\[" => Some("\\]"),
            _ => None,
        } {
            flush(&mut paragraph, &mut out, &mut spans, from);
            let opened = i;
            let mut body = Vec::new();
            i += 1;
            while i < lines.len() && lines[i].trim() != close {
                body.push(lines[i].trim().to_owned());
                i += 1;
            }
            let mut written = vec![line.trim().to_owned()];
            written.extend(body.iter().cloned());
            if i < lines.len() {
                written.push(close.to_owned());
            }
            spans.push(span(opened, i.min(lines.len() - 1)));
            i += 1;
            out.push(Block::Math(body.join("\n"), written.join(" ")));
            continue;
        }
        if let Some((at, mark, count, language)) = fence_open(line) {
            flush(&mut paragraph, &mut out, &mut spans, from);
            let opened = i;
            let mut body = Vec::new();
            i += 1;
            while i < lines.len() && !fence_close(&lines[i], mark, count) {
                let inner = &lines[i];
                let strip = indent(inner).min(at);
                body.push(inner[strip..].to_owned());
                i += 1;
            }
            // the closing fence, when there is one, is the block's last line
            spans.push(span(opened, i.min(lines.len() - 1)));
            i += 1;
            let code = body.join("\n");
            // a math fence is a formula, written as nothing else: where math is off it is code
            out.push(if language == "math" {
                Block::Math(code, String::new())
            } else {
                Block::Code(language, code)
            });
            continue;
        }
        if let Some((level, text)) = atx(line) {
            flush(&mut paragraph, &mut out, &mut spans, from);
            out.push(Block::Heading(level, text));
            spans.push(span(i, i));
            i += 1;
            continue;
        }
        if paragraph.is_empty()
            && let Some(aligns) = table_start(lines, i)
        {
            let head = cells(line);
            let width = aligns.len();
            let fit = |mut row: Vec<String>| {
                row.resize(width, String::new());
                row
            };
            let mut rows = Vec::new();
            let head_at = i;
            i += 2;
            // the body: each line after, until a blank one or another block
            while i < lines.len() && !blank(&lines[i]) && !starts_block(&lines[i]) {
                rows.push(fit(cells(&lines[i])));
                i += 1;
            }
            out.push(Block::Table(aligns, head, rows));
            spans.push(span(head_at, i - 1));
            continue;
        }
        if rule(line) {
            flush(&mut paragraph, &mut out, &mut spans, from);
            out.push(Block::Rule);
            spans.push(span(i, i));
            i += 1;
            continue;
        }
        if quote_line(line) {
            flush(&mut paragraph, &mut out, &mut spans, from);
            let opened = i;
            let mut inner: Vec<String> = Vec::new();
            while i < lines.len() {
                let next = &lines[i];
                if quote_line(next) {
                    inner.push(unquote(next));
                } else if !blank(next) && inner.last().is_some_and(|last| !blank(last)) && !starts_block(next) {
                    // a lazy line goes on with the quote's paragraph
                    inner.push(next.trim_start().to_owned());
                } else {
                    break;
                }
                i += 1;
            }
            // a callout's marker and title take the quote's first line
            let head = inner.first().and_then(|line| callout(line.trim()));
            let skip = usize::from(head.is_some());
            let (read, held) = parse(&inner[skip..], base + opened + skip);
            let kind = head;
            out.push(Block::Quote(kind, read));
            spans.push(Lines {
                inner: held,
                ..span(opened, i - 1)
            });
            continue;
        }
        if let Some((label, first)) = footnote_start(line) {
            flush(&mut paragraph, &mut out, &mut spans, from);
            let opened = i;
            // its words: the rest of its line, then lines indented 4 and lazy lines of its paragraph
            let mut inner: Vec<String> = vec![first];
            i += 1;
            while i < lines.len() {
                let next = &lines[i];
                if blank(next) {
                    if lines
                        .get(i + 1)
                        .is_some_and(|after| !blank(after) && indent(after) >= 4)
                    {
                        inner.push(String::new());
                    } else {
                        break;
                    }
                } else if indent(next) >= 4 {
                    inner.push(next[4..].to_owned());
                } else if inner.last().is_some_and(|last| !blank(last))
                    && !starts_block(next)
                    && footnote_start(next).is_none()
                {
                    inner.push(next.trim().to_owned());
                } else {
                    break;
                }
                i += 1;
            }
            let (read, held) = parse(&inner, base + opened);
            out.push(Block::Footnote(label, read));
            spans.push(Lines {
                inner: held,
                ..span(opened, i - 1)
            });
            continue;
        }
        if let Some(marker) = list_marker(line)
            // a numbered item interrupts a paragraph only when it counts from 1
            && (paragraph.is_empty() || marker.number.is_none_or(|n| n == 1))
        {
            flush(&mut paragraph, &mut out, &mut spans, from);
            let opened = i;
            let mut item: Vec<String> = vec![marker.rest.clone()];
            i += 1;
            while i < lines.len() {
                let next = &lines[i];
                if blank(next) {
                    item.push(String::new());
                } else if indent(next) >= marker.content {
                    item.push(next[marker.content..].to_owned());
                } else if item.last().is_some_and(|last| !blank(last)) && !starts_block(next) {
                    // a lazy line goes on with the item's paragraph
                    item.push(next.trim_start().to_owned());
                } else {
                    break;
                }
                i += 1;
            }
            while item.len() > 1 && item.last().is_some_and(|last| blank(last)) {
                item.pop();
            }
            let mut task = None;
            let first = item[0].clone();
            for (mark, checked) in [("[ ]", false), ("[x]", true), ("[X]", true)] {
                if let Some(rest) = first.strip_prefix(mark)
                    && rest.starts_with([' ', '\t'])
                    && !rest.trim().is_empty()
                {
                    task = Some(checked);
                    item[0] = rest.trim_start().to_owned();
                }
            }
            let (blocks, held) = parse(&item, base + opened);
            let read = ListItem { task, blocks };
            let lines = Lines {
                inner: held,
                ..span(opened, opened + item.len() - 1)
            };
            match (out.last_mut(), spans.last_mut()) {
                (Some(Block::List(kind, items)), Some(list)) if kind.is_some() == marker.number.is_some() => {
                    items.push(read);
                    list.last = lines.last;
                    list.inner.push(lines);
                }
                _ => {
                    out.push(Block::List(marker.number, vec![read]));
                    spans.push(Lines {
                        inner: vec![lines.clone()],
                        ..lines
                    });
                }
            }
            continue;
        }
        if paragraph.is_empty() {
            from = i;
        }
        paragraph.push(kept_line(line));
        i += 1;
    }
    flush(&mut paragraph, &mut out, &mut spans, from);
    (out, spans)
}

/// The id a heading is given under `anchors`: its text lowercased, spaces as dashes, punctuation
/// dropped, as sokkel-ui's `headingId` makes it.
pub fn heading_id(text: &str) -> String {
    let kept: String = text
        .replace(BREAK, " ")
        .to_lowercase()
        .trim()
        .chars()
        .filter(|c| c.is_alphanumeric() || c.is_whitespace() || *c == '-')
        .collect();
    kept.split_whitespace().collect::<Vec<_>>().join("-")
}

/// Gives each heading id once: the first heading of a text keeps it, and each later one with the
/// same text takes `-1`, `-2` and so on after it, as GitHub numbers them.
#[derive(Default)]
pub(super) struct UniqueIds(std::collections::HashMap<String, usize>);

impl UniqueIds {
    pub(super) fn take(&mut self, id: String) -> String {
        let mut out = id.clone();
        while self.0.contains_key(&out) {
            let count = self.0.get(&id).copied().unwrap_or(0) + 1;
            self.0.insert(id.clone(), count);
            out = format!("{id}-{count}");
        }
        self.0.insert(out.clone(), 0);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOTE: &str = "# Checks\n\nThe first paragraph.\n\n- one\n- two\n- three\n\nA paragraph\nover two lines.\n\n```json\n{\"a\": 1}\n```\n\n> [!NOTE]\n> held\n>\n> - deep\n";

    #[test]
    fn each_block_knows_its_lines() {
        let (_, spans) = lined(NOTE);
        let tops: Vec<(usize, usize)> = spans.iter().map(|s| (s.first, s.last)).collect();
        assert_eq!(tops, [(1, 1), (3, 3), (5, 7), (9, 10), (12, 14), (16, 19)]);
        let items: Vec<(usize, usize)> = spans[2].inner.iter().map(|s| (s.first, s.last)).collect();
        assert_eq!(items, [(5, 5), (6, 6), (7, 7)]);
        // the callout's marker line is no block of its own
        let held: Vec<(usize, usize)> = spans[5].inner.iter().map(|s| (s.first, s.last)).collect();
        assert_eq!(held, [(17, 17), (19, 19)]);
        assert_eq!(
            spans[5].inner[1].inner[0].inner[0].first, 19,
            "the item's paragraph inside"
        );
    }

    #[test]
    fn a_line_finds_the_innermost_block_or_the_next() {
        let (read, spans) = lined(NOTE);
        let at = |line| block_at(&read, &spans, line);
        assert_eq!(at(3), Some(vec![1]));
        assert_eq!(at(6), Some(vec![2, 1, 0]), "the second item's paragraph");
        assert_eq!(at(10), Some(vec![3]));
        assert_eq!(at(4), Some(vec![2]), "between blocks, the list after");
        assert_eq!(at(13), Some(vec![4]), "inside the code");
        assert_eq!(at(19), Some(vec![5, 1, 0, 0]), "deep in the callout's list");
        assert_eq!(at(40), None, "past the end");
    }

    #[test]
    fn blocks_are_read() {
        let read =
            blocks("### Hand-over\n\nThe person on call\nhands over.\n\n1. Read the log\n2. Retry\n- one\n- two");
        assert_eq!(
            read,
            [
                Block::Heading(3, "Hand-over".into()),
                Block::Paragraph("The person on call hands over.".into()),
                Block::List(Some(1), vec![ListItem::text("Read the log"), ListItem::text("Retry")]),
                Block::List(None, vec![ListItem::text("one"), ListItem::text("two")]),
            ]
        );
    }

    #[test]
    fn an_indented_line_goes_on_with_its_item() {
        let read = blocks("- Each job has a note: [[nightly-export]]\n  and [[import-orders]].\n- The projects");
        assert_eq!(
            read,
            [Block::List(
                None,
                vec![
                    ListItem::text("Each job has a note: [[nightly-export]] and [[import-orders]]."),
                    ListItem::text("The projects"),
                ]
            )]
        );
    }

    #[test]
    fn tasks_nested_lists_quotes_code_and_rules_are_read() {
        let read = blocks(
            "- [x] Read the log\n- [ ] Ask linus\n  - first\n- [ ]\n\n> [!WARNING]\n> Never retry twice.\n\n> Said once\n\n```sh\nretry --step validate\n```\n\n---\nUnder\n===",
        );
        assert_eq!(
            read,
            [
                Block::List(
                    None,
                    vec![
                        ListItem {
                            task: Some(true),
                            blocks: vec![Block::Paragraph("Read the log".into())]
                        },
                        ListItem {
                            task: Some(false),
                            blocks: vec![
                                Block::Paragraph("Ask linus".into()),
                                Block::List(None, vec![ListItem::text("first")])
                            ]
                        },
                        ListItem::text("[ ]"),
                    ]
                ),
                Block::Quote(
                    Some(CalloutHead {
                        kind: Callout::Warning,
                        title: None,
                        fold: None
                    }),
                    vec![Block::Paragraph("Never retry twice.".into())]
                ),
                Block::Quote(None, vec![Block::Paragraph("Said once".into())]),
                Block::Code("sh".into(), "retry --step validate".into()),
                Block::Rule,
                Block::Heading(1, "Under".into()),
            ]
        );
    }

    #[test]
    fn tables_read_their_columns_alignments_and_rows() {
        let text = "| Job | Runs | State |\n|:--|--:|:-:|\n| nightly-export | 31 | `ok \\| late` |\n| sync-inventory | 4 |\nAfter";
        assert_eq!(
            blocks(text),
            vec![Block::Table(
                vec![ColumnAlign::Start, ColumnAlign::End, ColumnAlign::Center],
                vec!["Job".into(), "Runs".into(), "State".into()],
                vec![
                    vec!["nightly-export".into(), "31".into(), "`ok | late`".into()],
                    vec!["sync-inventory".into(), "4".into(), String::new()],
                    vec!["After".into(), String::new(), String::new()],
                ]
            ),]
        );
        // a delimiter row of the wrong width is no table
        assert_eq!(
            blocks("a | b\n--|--|--"),
            vec![Block::Paragraph("a | b --|--|--".into())]
        );
    }

    #[test]
    fn heading_ids_are_made_once() {
        let mut ids = UniqueIds::default();
        assert_eq!(ids.take(heading_id("Start here!")), "start-here");
        assert_eq!(ids.take(heading_id("Start  here")), "start-here-1");
        assert_eq!(ids.take(heading_id("Start here")), "start-here-2");
    }

    #[test]
    fn a_vaults_notes_read_as_the_web_reads_them() {
        let text = "---\nowner: grace\napplies-to: [nightly-export, import-orders]\n---\n# Retry\n\n<!-- hidden -->\n\nA ==mark== %%gone%% here.\n\n> [!question]- Why?\n> Because.\n\n![[Retry a run#Steps]]\n";
        let (yaml, body) = split_frontmatter(text);
        assert_eq!(yaml, Some("owner: grace\napplies-to: [nightly-export, import-orders]"));
        assert!(body.starts_with("# Retry"));
        assert_eq!(
            frontmatter_properties(yaml.unwrap_or("")),
            [
                ("owner".to_owned(), "grace".to_owned()),
                ("applies-to".to_owned(), "nightly-export, import-orders".to_owned())
            ]
        );
        assert_eq!(
            blocks(text),
            [
                Block::Heading(1, "Retry".into()),
                Block::Paragraph("A ==mark==  here.".into()),
                Block::Quote(
                    Some(CalloutHead {
                        kind: Callout::Important,
                        title: Some("Why?".into()),
                        fold: Some(false)
                    }),
                    vec![Block::Paragraph("Because.".into())]
                ),
                Block::Embed("Retry a run".into(), Some("Steps".into())),
            ]
        );
        assert_eq!(split_frontmatter("---\nA sentence, not properties.\n---\n").0, None);
        assert_eq!(
            markdown_section("# A\n\n## Steps\n\n1. one\n\n## After\n\nno", "Steps").as_deref(),
            Some("1. one")
        );
    }

    #[test]
    fn a_frontmatter_read_as_markdown_is_a_rule_and_a_heading() {
        let text = "---\ntitle: Hand-over\n---\nThe person on call.";
        assert_eq!(blocks(text), vec![Block::Paragraph("The person on call.".into())]);
        assert_eq!(
            lined_with(text, None, false, true).0,
            vec![
                Block::Rule,
                Block::Heading(2, "title: Hand-over".into()),
                Block::Paragraph("The person on call.".into()),
            ]
        );
    }

    #[test]
    fn display_formulas_are_read_on_lines_of_their_own() {
        assert_eq!(
            blocks("$$\n\\bar{t} = t_i\n$$\n\n\\[\n\\sigma^2\n\\]\n\n```math\nx^2\n```"),
            vec![
                Block::Math("\\bar{t} = t_i".into(), "$$ \\bar{t} = t_i $$".into()),
                Block::Math("\\sigma^2".into(), "\\[ \\sigma^2 \\]".into()),
                Block::Math("x^2".into(), String::new()),
            ]
        );
    }

    #[test]
    fn footnote_definitions_are_read_apart() {
        assert_eq!(
            blocks("Retried twice[^retries].\n\n[^retries]: Set in the job's\n    retry block.\n\nAfter."),
            vec![
                Block::Paragraph("Retried twice[^retries].".into()),
                Block::Footnote(
                    "retries".into(),
                    vec![Block::Paragraph("Set in the job's retry block.".into())]
                ),
                Block::Paragraph("After.".into()),
            ]
        );
    }
}
