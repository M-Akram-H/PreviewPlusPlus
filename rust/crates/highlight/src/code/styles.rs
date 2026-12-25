//! CSS and what is written like it.

use super::{Found, Reader, follows, is_word, numbers, prefix, sign};
use crate::{Token, languages::Language};

pub(super) fn read(language: &Language, code: &str, found: &mut Found) {
    let mut reader = Reader::new(language, code);
    let mut depth = 0_usize;
    // Behind the `:` of a property, until the `;`
    let mut is_value = false;
    while let Some(next) = reader.rest().chars().next() {
        let rest = reader.rest();
        let name = || prefix(&rest[1..], |char| is_word(char) || char == '-');
        let (length, token) = if let Some(length) = reader.comment() {
            (length, Some(Token::Comment))
        } else if let Some(length) = reader.string() {
            (length, Some(Token::Text))
        } else if next == '@' || next == '!' {
            (1 + name(), Some(Token::Keyword))
        } else if next == '#' {
            (1 + name(), Some(if is_value { Token::Number } else { Token::Type }))
        } else if next == '$' || rest.starts_with("--") {
            (1 + name(), Some(Token::Property))
        } else if next == '.' && rest[1..].starts_with(|char: char| char.is_ascii_alphabetic()) {
            (1 + name(), Some(Token::Type))
        } else if next.is_ascii_digit() {
            measure(rest)
        } else if is_word(next) || next == '-' && rest[1..].starts_with(|char: char| char.is_ascii_alphabetic()) {
            let length = 1.max(next.len_utf8()) + prefix(&rest[next.len_utf8()..], |char| is_word(char) || char == '-');
            let behind = &rest[length..];
            let token = if !is_value && depth > 0 && follows(behind, ":") && is_property(behind) {
                Some(Token::Property)
            } else if behind.starts_with('(') {
                Some(Token::Function)
            } else if is_value {
                None
            } else {
                Some(Token::Keyword)
            };
            (length, token)
        } else {
            (next.len_utf8(), sign(next))
        };
        match next {
            '{' => (depth, is_value) = (depth + 1, false),
            '}' => (depth, is_value) = (depth.saturating_sub(1), false),
            ';' => is_value = false,
            // Of `a:hover {`, no value follows.
            ':' if is_property(rest) => is_value = true,
            _ => {}
        }
        if let Some(token) = token {
            found.add(reader.position, reader.position + length, token);
        }
        reader.position += length;
    }
}

/// Whether the declaration ends before a block begins.
fn is_property(rest: &str) -> bool {
    !matches!(rest.find(['{', ';', '}']), Some(end) if rest[end..].starts_with('{') && !rest[..end].ends_with('#'))
}

/// `1.5em` and `50%`
fn measure(rest: &str) -> (usize, Option<Token>) {
    let digits = prefix(rest, |char| char.is_ascii_digit() || char == '.');
    let unit = prefix(&rest[digits..], |char| char.is_ascii_alphabetic());
    let sign = usize::from(rest[digits..].starts_with('%'));
    match digits {
        0 => numbers::number(rest),
        _ => (digits + unit + sign, Some(Token::Number)),
    }
}
