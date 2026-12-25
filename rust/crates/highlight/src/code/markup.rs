//! HTML and its relatives, with the languages that can be inside of them.

use super::{Found, Quote, Reader, prefix, quoted, read};
use crate::{
    Token,
    languages::{self, Language},
};

const VALUES: [Quote; 2] = [
    Quote { open: "\"", close: "\"", escapes: false, spans_lines: true },
    Quote { open: "'", close: "'", escapes: false, spans_lines: true },
];

pub(super) fn page(code: &str, start: usize, found: &mut Found) {
    found.start = start;
    let mut position = 0;
    while let Some(offset) = code[position..].find(['<', '&']) {
        position += offset;
        let rest = &code[position..];
        if let Some((length, token)) = whole(rest) {
            found.add(position, position + length, token);
            position += length;
            continue;
        }
        let Some(name) = tag_name(rest) else {
            position += 1;
            continue;
        };
        let end = position + tag(rest, position, name, found);
        position = end;
        let inner = match rest[1..name].to_ascii_lowercase().as_str() {
            "script" => "js",
            "style" => "css",
            _ => continue,
        };
        // The rest of the page is no code if this goes on without an end, or has none inside.
        let closing = if inner == "js" { "</script" } else { "</style" };
        let length = code[end..].find(closing).filter(|_| !code[..end].ends_with("/>")).unwrap_or(0);
        read(languages::find(inner), &code[end..end + length], start + end, found);
        found.start = start;
        position += length;
    }
}

/// What has no parts of its own.
fn whole(rest: &str) -> Option<(usize, Token)> {
    let until = |end: &str| rest.find(end).map(|index| index + end.len());
    if rest.starts_with("<!--") {
        return Some((until("-->")?, Token::Comment));
    }
    if rest.starts_with("<![CDATA[") {
        return Some((until("]]>")?, Token::Text));
    }
    if rest.starts_with("<!") || rest.starts_with("<?") {
        return Some((until(">")?, Token::Keyword));
    }
    let name = prefix(rest.strip_prefix('&')?, |char| char.is_ascii_alphanumeric() || char == '#');
    (name > 0 && rest[1 + name..].starts_with(';')).then_some((name + 2, Token::Number))
}

/// The end of `<tag` or `</tag`.
fn tag_name(rest: &str) -> Option<usize> {
    let name = rest.strip_prefix("</").or(rest.strip_prefix('<'))?;
    let length = prefix(name, |char| char.is_ascii_alphanumeric() || matches!(char, ':' | '-' | '.' | '_'));
    name.starts_with(|char: char| char.is_ascii_alphabetic()).then_some(rest.len() - name.len() + length)
}

/// Returns the length of the whole tag.
fn tag(rest: &str, start: usize, name: usize, found: &mut Found) -> usize {
    found.add(start, start + name, Token::Property);
    let mut position = name;
    let mut is_value = false;
    while let Some(next) = rest[position..].chars().next() {
        let here = &rest[position..];
        let string = || VALUES.iter().find_map(|quote| quoted(quote, here));
        let (length, token) = match next {
            '<' => break,
            '>' => (1, Some(Token::Operator)),
            '/' if here.starts_with("/>") => (2, Some(Token::Operator)),
            '=' => (1, Some(Token::Operator)),
            '"' | '\'' => string().map_or((1, None), |length| (length, Some(Token::Text))),
            next if next.is_whitespace() => (next.len_utf8(), None),
            next => {
                let length =
                    prefix(here, |char| !char.is_whitespace() && !matches!(char, '=' | '>' | '"' | '\'' | '<'));
                let length = if here[..length].ends_with('/') { length - 1 } else { length };
                (length.max(next.len_utf8()), Some(if is_value { Token::Text } else { Token::Function }))
            }
        };
        if let Some(token) = token {
            found.add(start + position, start + position + length, token);
        }
        position += length;
        if next == '>' || here.starts_with("/>") {
            break;
        }
        is_value = next == '=' || is_value && next.is_whitespace();
    }
    position
}

/// A page in which `<?php ?>` is code.
pub(super) fn php(language: &Language, code: &str, start: usize, found: &mut Found) {
    let mut position = 0;
    while let Some(open) = code[position..].find("<?") {
        page(&code[position..position + open], start + position, found);
        position += open;
        let sign = 2 + prefix(&code[position + 2..], |char| char.is_ascii_alphabetic() || char == '=');
        found.start = start;
        found.add(position, position + sign, Token::Keyword);
        position += sign;
        let length = code[position..].find("?>").unwrap_or(code.len() - position);
        found.start = start + position;
        Reader::new(language, &code[position..position + length]).read(found);
        position += length;
        if position < code.len() {
            found.start = start;
            found.add(position, position + 2, Token::Keyword);
            position += 2;
        }
    }
    page(&code[position..], start + position, found);
}
