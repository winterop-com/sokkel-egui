//! A text already read into its tree (sokkel-design's `schema/markdown-tree.schema.json`, mdast
//! with the nodes linked notes add), taken as the blocks the view draws, as the web's `tree`: what
//! the tree says is kept, and what the app allows is held as it is drawn. A sentence's nodes are
//! written for the view's own sentence reader with every mark the text held escaped, so only the
//! tree's nodes make links, tags and marks; no node's `data` is read.

use serde_json::Value;

use super::parse::{Block, Callout, CalloutHead, ColumnAlign, Lines, ListItem, part_mark};

/// How the tree is held as it is drawn.
#[derive(Clone, Copy, Default)]
pub(super) struct TreeReading {
    /// `[[links]]` and embeds are links, else their words.
    pub notes: bool,
    /// The app gives parts: a part's node is kept.
    pub parts: bool,
    /// Raw HTML is read, else shown as typed.
    pub html: bool,
}

/// What a tree gives the view: its blocks, the lines each was written on where the tree keeps
/// them, and its frontmatter's YAML.
pub(super) struct Read {
    pub blocks: Vec<Block>,
    pub lines: Vec<Lines>,
    pub yaml: Option<String>,
}

fn kind(node: &Value) -> &str {
    node.get("type").and_then(Value::as_str).unwrap_or("")
}

fn field<'v>(node: &'v Value, name: &str) -> Option<&'v str> {
    node.get(name).and_then(Value::as_str)
}

fn children(node: &Value) -> &[Value] {
    node.get("children")
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

/// The lines a node was written on, from its `position`, else none known.
fn lines_of(node: &Value) -> Lines {
    let line = |end: &str| {
        node.pointer(&format!("/position/{end}/line"))
            .and_then(Value::as_u64)
            .map_or(0, |n| n as usize)
    };
    Lines {
        first: line("start"),
        last: line("end"),
        inner: Vec::new(),
    }
}

/// The tree's blocks, read as `reading` holds them.
pub(super) fn read(tree: &Value, reading: TreeReading) -> Read {
    let mut definitions = std::collections::HashMap::new();
    collect_definitions(tree, &mut definitions);
    let writer = Writer {
        reading,
        definitions: &definitions,
    };
    let mut yaml = None;
    let (blocks, lines) = writer.blocks(children(tree), &mut yaml);
    Read { blocks, lines, yaml }
}

fn collect_definitions(node: &Value, out: &mut std::collections::HashMap<String, String>) {
    if kind(node) == "definition"
        && let (Some(id), Some(url)) = (field(node, "identifier"), field(node, "url"))
    {
        out.entry(id.to_lowercase()).or_insert_with(|| url.to_owned());
    }
    for child in children(node) {
        collect_definitions(child, out);
    }
}

struct Writer<'d> {
    reading: TreeReading,
    definitions: &'d std::collections::HashMap<String, String>,
}

/// Every mark the sentence reader reads, escaped so the words stand as written.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\\' | '`' | '*' | '_' | '~' | '=' | '[' | ']' | '(' | ')' | '!' | '#' | '<' | '>' | '|' => {
                out.push('\\');
                out.push(c);
            }
            '\n' => out.push(' '),
            _ => out.push(c),
        }
    }
    out
}

/// An address as a link's parentheses take it.
fn address(url: &str) -> String {
    url.replace(' ', "%20").replace(')', "%29")
}

/// Code in a sentence, its fence longer than any run of ticks inside it.
fn code(value: &str) -> String {
    let mut longest = 0;
    let mut run = 0;
    for c in value.chars() {
        run = if c == '`' { run + 1 } else { 0 };
        longest = longest.max(run);
    }
    let ticks = "`".repeat(longest + 1);
    if longest > 0 || (value.starts_with(' ') && value.ends_with(' ')) {
        format!("{ticks} {value} {ticks}")
    } else {
        format!("{ticks}{value}{ticks}")
    }
}

impl Writer<'_> {
    fn blocks(&self, nodes: &[Value], yaml: &mut Option<String>) -> (Vec<Block>, Vec<Lines>) {
        let mut blocks = Vec::new();
        let mut lines = Vec::new();
        for node in nodes {
            let mut span = lines_of(node);
            let block = match kind(node) {
                "yaml" => {
                    *yaml = field(node, "value").map(str::to_owned);
                    None
                }
                "paragraph" => {
                    let inner = children(node);
                    match inner {
                        [only] if kind(only) == "embed" && field(only, "kind") == Some("note") => self.note_embed(only),
                        [only] if kind(only) == "part" => self.part(only),
                        _ => Some(Block::Paragraph(self.sentence(inner))),
                    }
                }
                "embed" if field(node, "kind") == Some("note") => self.note_embed(node),
                "embed" => Some(Block::Paragraph(self.inline(node))),
                "part" => self.part(node),
                "heading" => Some(Block::Heading(
                    node.get("depth").and_then(Value::as_u64).unwrap_or(1).clamp(1, 6) as u8,
                    self.sentence(children(node)),
                )),
                "thematicBreak" => Some(Block::Rule),
                "blockquote" => {
                    let (inner, held) = self.blocks(children(node), yaml);
                    span.inner = held;
                    Some(Block::Quote(None, inner))
                }
                "callout" => {
                    let title = children(node)
                        .iter()
                        .find(|child| kind(child) == "calloutTitle")
                        .map(|title| self.sentence(children(title)));
                    let rest: Vec<Value> = children(node)
                        .iter()
                        .filter(|child| kind(child) != "calloutTitle")
                        .cloned()
                        .collect();
                    let (inner, held) = self.blocks(&rest, yaml);
                    span.inner = held;
                    let kind = match field(node, "kind") {
                        Some("tip") => Callout::Tip,
                        Some("important") => Callout::Important,
                        Some("warning") => Callout::Warning,
                        Some("caution") => Callout::Caution,
                        _ => Callout::Note,
                    };
                    let fold = match field(node, "fold") {
                        Some("open") => Some(true),
                        Some("closed") => Some(false),
                        _ => None,
                    };
                    Some(Block::Quote(Some(CalloutHead { kind, title, fold }), inner))
                }
                "list" => {
                    let start = node
                        .get("ordered")
                        .and_then(Value::as_bool)
                        .unwrap_or(false)
                        .then(|| node.get("start").and_then(Value::as_u64).unwrap_or(1) as u32);
                    let mut items = Vec::new();
                    for item in children(node) {
                        let mut item_span = lines_of(item);
                        let (inner, held) = self.blocks(children(item), yaml);
                        item_span.inner = held;
                        span.inner.push(item_span);
                        items.push(ListItem {
                            task: item.get("checked").and_then(Value::as_bool),
                            blocks: inner,
                        });
                    }
                    Some(Block::List(start, items))
                }
                "code" => Some(Block::Code(
                    field(node, "lang").unwrap_or("").to_owned(),
                    field(node, "value").unwrap_or("").to_owned(),
                )),
                // math is its source, as the view draws a text's (proposal f62)
                "math" => Some(Block::Paragraph(format!(
                    "$$ {} $$",
                    escape(field(node, "value").unwrap_or(""))
                ))),
                "html" => {
                    let value = field(node, "value").unwrap_or("");
                    if self.reading.html {
                        let read: Vec<String> = super::parse::with_html(value.lines().map(str::to_owned).collect());
                        let text = read.join("\n");
                        let (inner, _) = super::parse::lined(&text);
                        for block in inner {
                            blocks.push(block);
                            lines.push(lines_of(node));
                        }
                        None
                    } else {
                        Some(Block::Paragraph(escape(value)))
                    }
                }
                "footnoteDefinition" => {
                    let label = field(node, "label")
                        .or_else(|| field(node, "identifier"))
                        .unwrap_or("")
                        .to_owned();
                    let (inner, held) = self.blocks(children(node), yaml);
                    span.inner = held;
                    Some(Block::Footnote(label, inner))
                }
                "table" => {
                    let aligns: Vec<ColumnAlign> = node
                        .get("align")
                        .and_then(Value::as_array)
                        .map(|list| {
                            list.iter()
                                .map(|a| match a.as_str() {
                                    Some("center") => ColumnAlign::Center,
                                    Some("right") => ColumnAlign::End,
                                    _ => ColumnAlign::Start,
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    let mut rows: Vec<Vec<String>> = children(node)
                        .iter()
                        .map(|row| children(row).iter().map(|cell| self.sentence(children(cell))).collect())
                        .collect();
                    let width = aligns.len().max(rows.iter().map(Vec::len).max().unwrap_or(0));
                    let mut aligns = aligns;
                    aligns.resize(width, ColumnAlign::Start);
                    for row in &mut rows {
                        row.resize(width, String::new());
                    }
                    let head = if rows.is_empty() {
                        vec![String::new(); width]
                    } else {
                        rows.remove(0)
                    };
                    Some(Block::Table(aligns, head, rows))
                }
                // a definition is read where a reference names it
                _ => None,
            };
            if let Some(block) = block {
                blocks.push(block);
                lines.push(span);
            }
        }
        (blocks, lines)
    }

    fn note_embed(&self, node: &Value) -> Option<Block> {
        let target = field(node, "target")?.to_owned();
        if self.reading.notes {
            Some(Block::Embed(target, field(node, "heading").map(str::to_owned)))
        } else {
            Some(Block::Paragraph(self.sentence(children(node))))
        }
    }

    fn part(&self, node: &Value) -> Option<Block> {
        let id = field(node, "id")?;
        self.reading.parts.then(|| Block::Part(id.to_owned()))
    }

    /// A sentence's nodes written for the sentence reader.
    fn sentence(&self, nodes: &[Value]) -> String {
        nodes.iter().map(|node| self.inline(node)).collect()
    }

    fn inline(&self, node: &Value) -> String {
        let inner = || self.sentence(children(node));
        match kind(node) {
            "text" => escape(field(node, "value").unwrap_or("")),
            "emphasis" => format!("*{}*", inner()),
            "strong" => format!("**{}**", inner()),
            "delete" => format!("~~{}~~", inner()),
            "highlight" => format!("=={}==", inner()),
            "inlineCode" => code(field(node, "value").unwrap_or("")),
            "inlineMath" => format!("${}$", escape(field(node, "value").unwrap_or(""))),
            "break" => " ".into(),
            "link" => format!("[{}]({})", inner(), address(field(node, "url").unwrap_or(""))),
            "image" => format!(
                "![{}]({})",
                field(node, "alt").unwrap_or("").replace(['[', ']'], ""),
                address(field(node, "url").unwrap_or(""))
            ),
            "linkReference" | "imageReference" => {
                let url = field(node, "identifier").and_then(|id| self.definitions.get(&id.to_lowercase()));
                match (kind(node), url) {
                    ("linkReference", Some(url)) => format!("[{}]({})", inner(), address(url)),
                    ("imageReference", Some(url)) => format!(
                        "![{}]({})",
                        field(node, "alt").unwrap_or("").replace(['[', ']'], ""),
                        address(url)
                    ),
                    ("linkReference", None) => format!("\\[{}\\]", inner()),
                    _ => escape(&format!("![{}]", field(node, "alt").unwrap_or(""))),
                }
            }
            "footnoteReference" => {
                let label = field(node, "label").or_else(|| field(node, "identifier")).unwrap_or("");
                format!("[^{label}]")
            }
            "wikiLink" => {
                let target = field(node, "target").unwrap_or("");
                if self.reading.notes && !target.contains(['[', ']', '|']) {
                    let heading = field(node, "heading").map(|h| format!("#{h}")).unwrap_or_default();
                    let label = field(node, "label").map(|l| format!("|{l}")).unwrap_or_default();
                    format!("[[{target}{heading}{label}]]")
                } else {
                    inner()
                }
            }
            "embed" => match field(node, "kind") {
                Some("image") => format!(
                    "![{}]({})",
                    field(node, "alt").unwrap_or("").replace(['[', ']'], ""),
                    address(field(node, "target").unwrap_or(""))
                ),
                _ => {
                    let target = field(node, "target").unwrap_or("");
                    if self.reading.notes && !target.contains(['[', ']', '|']) {
                        let heading = field(node, "heading").map(|h| format!("#{h}")).unwrap_or_default();
                        format!("[[{target}{heading}|{}]]", self.plain(children(node)))
                    } else {
                        inner()
                    }
                }
            },
            "tag" => format!("#{}", field(node, "tag").unwrap_or("")),
            "part" => {
                if self.reading.parts {
                    field(node, "id").map(part_mark).unwrap_or_default()
                } else {
                    String::new()
                }
            }
            "html" => {
                let value = field(node, "value").unwrap_or("");
                if self.reading.html {
                    super::parse::with_html(vec![value.replace('\n', " ")]).concat()
                } else {
                    escape(value)
                }
            }
            _ => inner(),
        }
    }

    /// The words of a sentence's nodes, without marks, for a link's label.
    fn plain(&self, nodes: &[Value]) -> String {
        nodes
            .iter()
            .map(|node| match field(node, "value") {
                Some(value) => value.replace(['[', ']', '|'], ""),
                None => self.plain(children(node)),
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn blocks(tree: Value, notes: bool) -> Vec<Block> {
        read(
            &tree,
            TreeReading {
                notes,
                ..TreeReading::default()
            },
        )
        .blocks
    }

    #[test]
    fn a_tree_reads_into_the_blocks_its_text_does() {
        let tree = json!({"type": "root", "children": [
            {"type": "yaml", "value": "tags: [ops]"},
            {"type": "heading", "depth": 2, "children": [{"type": "text", "value": "Hand-over"}]},
            {"type": "paragraph", "children": [
                {"type": "text", "value": "Retry "},
                {"type": "strong", "children": [{"type": "text", "value": "nightly-export"}]},
                {"type": "text", "value": " at "},
                {"type": "inlineCode", "value": "09:00"},
                {"type": "text", "value": "."}
            ]},
            {"type": "list", "ordered": false, "children": [
                {"type": "listItem", "checked": true, "children": [{"type": "paragraph", "children": [{"type": "text", "value": "Rotate the keys"}]}]}
            ]},
            {"type": "code", "lang": "sh", "value": "tidevann runs retry"},
            {"type": "thematicBreak"}
        ]});
        let read = read(&tree, TreeReading::default());
        assert_eq!(read.yaml.as_deref(), Some("tags: [ops]"));
        assert_eq!(
            read.blocks,
            super::super::parse::blocks(
                "## Hand-over\n\nRetry **nightly-export** at `09:00`.\n\n- [x] Rotate the keys\n\n```sh\ntidevann runs retry\n```\n\n---"
            )
        );
    }

    #[test]
    fn words_stand_as_written_and_only_nodes_make_links() {
        let tree = json!({"type": "root", "children": [
            {"type": "paragraph", "children": [{"type": "text", "value": "Not *bold*, not #a-tag, not [[a link]]."}]}
        ]});
        let runs = super::super::inline::runs(match &blocks(tree, true)[0] {
            Block::Paragraph(text) => text,
            other => panic!("{other:?}"),
        });
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0].text, "Not *bold*, not #a-tag, not [[a link]].");
    }

    #[test]
    fn notes_callouts_and_embeds_are_read_as_the_app_allows() {
        let tree = json!({"type": "root", "children": [
            {"type": "callout", "kind": "important", "marker": "question", "fold": "closed", "children": [
                {"type": "calloutTitle", "children": [{"type": "text", "value": "Why?"}]},
                {"type": "paragraph", "children": [
                    {"type": "wikiLink", "target": "Retry a run", "heading": "Steps", "children": [{"type": "text", "value": "Retry a run \u{203a} Steps"}]}
                ]}
            ]},
            {"type": "embed", "kind": "note", "target": "nightly-export", "children": [{"type": "text", "value": "nightly-export"}]}
        ]});
        let with = blocks(tree.clone(), true);
        assert_eq!(
            with,
            vec![
                Block::Quote(
                    Some(CalloutHead {
                        kind: Callout::Important,
                        title: Some("Why?".into()),
                        fold: Some(false)
                    }),
                    vec![Block::Paragraph("[[Retry a run#Steps]]".into())]
                ),
                Block::Embed("nightly-export".into(), None),
            ]
        );
        let without = blocks(tree, false);
        assert_eq!(
            without[1],
            Block::Paragraph("nightly-export".into()),
            "an embed without links is its words"
        );
    }
}
