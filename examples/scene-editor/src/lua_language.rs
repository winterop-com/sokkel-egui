//! Lua for the script editor, as the web's `defineLanguage({ ...lua })` gives CodeMirror's legacy
//! Lua mode: a plugin language of the code editor, coloring its keywords, strings, numbers and
//! comments (its built-ins are tagged there but the editor's theme draws them as plain text).

use sokkel_egui::plugins::{PluginLanguage, SokkelPlugin};
use sokkel_egui::{CodeTag, CodeToken};

/// What `CodeLanguage::Plugin` calls it.
pub const LUA: &str = "lua";

const KEYWORDS: [&str; 22] = [
    "and", "break", "elseif", "false", "nil", "not", "or", "return", "true", "function", "end", "if", "then", "else",
    "do", "while", "repeat", "until", "for", "in", "local", "goto",
];

/// A document's tokens as the code editor colors them.
pub fn lua_tokens(text: &str) -> Vec<CodeToken> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut at = 0;
    let push = |out: &mut Vec<CodeToken>, from: usize, to: usize, kind: CodeTag| out.push(CodeToken { from, to, kind });
    while at < bytes.len() {
        let c = bytes[at];
        if text[at..].starts_with("--") {
            let end = text[at..].find('\n').map_or(text.len(), |n| at + n);
            push(&mut out, at, end, CodeTag::Comment);
            at = end;
        } else if c == b'"' || c == b'\'' {
            let mut end = at + 1;
            while end < bytes.len() && bytes[end] != c && bytes[end] != b'\n' {
                end += if bytes[end] == b'\\' { 2 } else { 1 };
            }
            let end = (end + 1).min(bytes.len());
            push(&mut out, at, end, CodeTag::String);
            at = end;
        } else if c.is_ascii_digit() || (c == b'.' && bytes.get(at + 1).is_some_and(u8::is_ascii_digit)) {
            let end = at
                + text[at..]
                    .find(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '.'))
                    .unwrap_or(text.len() - at);
            push(&mut out, at, end, CodeTag::Number);
            at = end;
        } else if c.is_ascii_alphabetic() || c == b'_' {
            let end = at
                + text[at..]
                    .find(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '_'))
                    .unwrap_or(text.len() - at);
            let word = &text[at..end];
            if KEYWORDS.contains(&word) {
                push(&mut out, at, end, CodeTag::Keyword);
            }
            at = end;
        } else {
            at += text[at..].chars().next().map_or(1, char::len_utf8);
        }
    }
    out
}

/// The example's plugin: Lua for the script editor.
pub fn lua_plugin() -> SokkelPlugin {
    SokkelPlugin {
        name: "scene-editor",
        languages: vec![PluginLanguage::new(LUA, lua_tokens).media_types(["text/x-lua"])],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keywords_strings_numbers_and_comments_are_told_apart() {
        let text = "local speed = 40 -- deg\nprint(\"a\" .. speed)";
        let kinds: Vec<(&str, CodeTag)> = lua_tokens(text).iter().map(|t| (&text[t.from..t.to], t.kind)).collect();
        assert_eq!(
            kinds,
            vec![
                ("local", CodeTag::Keyword),
                ("40", CodeTag::Number),
                ("-- deg", CodeTag::Comment),
                ("\"a\"", CodeTag::String),
            ]
        );
    }
}
