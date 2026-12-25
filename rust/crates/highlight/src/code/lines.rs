//! Where it matters that something is at the start of a line.

use super::{Found, Reader, follows, is_word, prefix};
use crate::{Token, languages::Kind};

pub(super) fn diff(code: &str, found: &mut Found) {
    let mut start = 0;
    for line in code.split('\n') {
        let token = match line {
            line if line.starts_with("+++") || line.starts_with("---") => Some(Token::Keyword),
            line if line.starts_with("diff ") || line.starts_with("index ") => Some(Token::Comment),
            line if line.starts_with("@@") => Some(Token::Function),
            line if line.starts_with(['+', '>']) => Some(Token::Text),
            line if line.starts_with(['-', '<']) => Some(Token::Property),
            _ => None,
        };
        if let Some(token) = token {
            found.add(start, start + line.len(), token);
        }
        start += line.len() + 1;
    }
}

impl Reader<'_> {
    /// `None` where nothing special stands at the start of a line.
    pub(super) fn start_of_line(&self) -> Option<(usize, Option<Token>)> {
        let before = self.line_before();
        // Items of a list can have names as well.
        if !before.chars().all(|char| char.is_whitespace() || char == '-' && self.language.label == "YAML") {
            return None;
        }
        let rest = self.rest();
        let line = &rest[..prefix(rest, |char| char != '\n')];
        if line.starts_with("- ") {
            return None;
        }
        match self.language.kind {
            Kind::Assembly => {
                let length = prefix(line, |char| is_word(char) || char == '.');
                let token = if follows(&line[length..], ":") { Token::Function } else { Token::Keyword };
                (length > 0).then_some((length, Some(token)))
            }
            Kind::Batch => {
                let length = line.strip_prefix(':').map(|name| 1 + prefix(name, is_word))?;
                Some((length, Some(Token::Function)))
            }
            // What a rule of a Makefile runs is behind a tab.
            _ if self.language.label == "Makefile" && before.starts_with('\t') => None,
            _ => setting(line, before.is_empty()).map(|(length, token)| (length, Some(token))),
        }
    }
}

/// `[section]`, or the name in front of `:` or `=`.
fn setting(line: &str, is_first: bool) -> Option<(usize, Token)> {
    let line = line.trim_end();
    if is_first && line.starts_with('[') && line.ends_with(']') && !line.contains([',', '{']) {
        return Some((line.len(), Token::Type));
    }
    let is_end = |(index, char): (usize, char)| match char {
        '=' => true,
        ':' => line[index + 1..].chars().next().is_none_or(|next| next.is_whitespace() || matches!(next, '=' | ':')),
        _ => false,
    };
    let end = line.char_indices().find(|&place| is_end(place))?.0;
    let name = line[..end].trim_end_matches([' ', '\t', '?', '+', ':']);
    let is_name = !name.is_empty() && !name.contains(['"', '\'', '{', '(', '#', ',', '<']);
    is_name.then_some((name.len(), Token::Property))
}
