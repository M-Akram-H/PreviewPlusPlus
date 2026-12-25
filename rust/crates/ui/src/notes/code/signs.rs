//! Brackets and quotes, which come in twos.

use super::indent::space_before;
use crate::notes::{editing::Change, offsets::line_start};
use highlight::{
    Mark, Span, Token,
    languages::{Kind, Language},
};
use std::ops::Range;

const BRACKETS: [(char, char); 3] = [('(', ')'), ('[', ']'), ('{', '}')];

/// The text and what is known about it.
#[derive(Clone, Copy)]
pub struct Read<'a> {
    pub text: &'a str,
    pub spans: &'a [Span],
    pub language: &'a Language,
}

impl Read<'_> {
    /// What the letter at `position` belongs to.
    fn token_at(&self, position: usize) -> Option<Token> {
        let index = self.spans.partition_point(|(range, _)| range.end <= position);
        self.spans.get(index).filter(|(range, _)| range.contains(&position)).map(|(_, token)| *token)
    }

    /// Whether `position` is within words that are no code.
    fn is_inside_words(&self, position: usize) -> bool {
        let index = self.spans.partition_point(|(range, _)| range.end <= position);
        let is_inside = |(range, token): &Span| match token {
            Token::Text => range.start < position,
            Token::Comment => range.start < position,
            _ => false,
        };
        // A comment goes on at its end.
        let is_behind_comment = || {
            let before = index.checked_sub(1).and_then(|before| self.spans.get(before));
            before.is_some_and(|(range, token)| {
                *token == Token::Comment && range.end == position && self.is_line_comment(range)
            })
        };
        self.spans.get(index).is_some_and(is_inside) || is_behind_comment()
    }

    fn is_line_comment(&self, range: &Range<usize>) -> bool {
        let comment = &self.text[range.clone()];
        !self.language.block_comments.iter().any(|(open, close)| comment.starts_with(open) && comment.ends_with(close))
    }

    /// The brackets that count, with their places.
    fn brackets(&self, range: Range<usize>) -> impl DoubleEndedIterator<Item = (usize, char)> {
        let is_bracket = |char: char| BRACKETS.iter().any(|&(open, close)| char == open || char == close);
        let found = self.text[range.clone()].char_indices().filter(move |(_, char)| is_bracket(*char));
        found
            .map(move |(index, char)| (range.start + index, char))
            .filter(|(index, _)| !matches!(self.token_at(*index), Some(Token::Text | Token::Comment)))
    }

    /// The bracket that belongs to the one at `position`.
    fn partner(&self, position: usize) -> Option<usize> {
        let sign = self.text[position..].chars().next()?;
        if matches!(self.token_at(position), Some(Token::Text | Token::Comment)) {
            return None;
        }
        let mut depth = 0_usize;
        let mut is_partner = |char: char, (deeper, back): (char, char)| {
            depth = if char == deeper {
                depth + 1
            } else if char == back {
                depth - 1
            } else {
                depth
            };
            depth == 0
        };
        if let Some(&pair) = BRACKETS.iter().find(|(open, _)| *open == sign) {
            return self
                .brackets(position..self.text.len())
                .find(|(_, char)| is_partner(*char, pair))
                .map(|(at, _)| at);
        }
        let &(open, close) = BRACKETS.iter().find(|(_, close)| *close == sign)?;
        self.brackets(0..position + 1).rev().find(|(_, char)| is_partner(*char, (close, open))).map(|(at, _)| at)
    }

    /// The bracket next to the cursor and the one that belongs to it.
    pub fn marks(&self, cursor: usize) -> Vec<Mark> {
        let beside = [cursor.checked_sub(1).filter(|at| self.text.is_char_boundary(*at)), Some(cursor)];
        let pair = beside.into_iter().flatten().find_map(|at| {
            let is_bracket = self.text.get(at..)?.starts_with(['(', ')', '[', ']', '{', '}']);
            Some((at, is_bracket.then(|| self.partner(at)).flatten()?))
        });
        pair.map(|(a, b)| vec![(a..a + 1, "bracket"), (b..b + 1, "bracket")]).unwrap_or_default()
    }

    fn is_quote(&self, sign: &str) -> bool {
        self.language.quotes.iter().any(|quote| quote.open == sign)
    }
}

/// What happens when a sign is typed that means more than itself.
pub fn typed(read: Read<'_>, selection: Range<usize>, sign: &str) -> Option<Change> {
    if read.language.kind == Kind::Plain {
        return None;
    }
    let (text, cursor) = (read.text, selection.start);
    let closing = BRACKETS.iter().find(|(open, _)| sign.starts_with(*open)).map(|(_, close)| close.to_string());
    let is_quote = read.is_quote(sign);
    let partner = closing.clone().or_else(|| is_quote.then(|| sign.to_owned()));
    if !selection.is_empty() {
        // The selection goes in between.
        let (inner, partner) = (&text[selection.clone()], partner?);
        let start = cursor + sign.len();
        let text = format!("{sign}{inner}{partner}");
        return Some(Change { range: selection.clone(), text, selection: start..start + inner.len() });
    }
    let is_words = read.is_inside_words(cursor);
    let stepped =
        || Change { range: cursor..cursor, text: String::new(), selection: cursor + sign.len()..cursor + sign.len() };
    if let Some(open) = BRACKETS.iter().find(|(_, close)| sign.starts_with(*close)).map(|(open, _)| *open) {
        if is_words {
            return None;
        }
        if text[cursor..].starts_with(sign) && !is_missing(read, open, sign) {
            return Some(stepped());
        }
        return beneath(read, cursor, sign);
    }
    let next = text[cursor..].chars().next();
    let has_room = next.is_none_or(|next| next.is_whitespace() || ")]};,:.>".contains(next));
    if is_quote {
        if next.is_some_and(|next| sign.starts_with(next)) && is_words {
            return Some(stepped());
        }
        let before = &text[line_start(text, cursor)..cursor];
        let is_fitting = match read.language.kind {
            Kind::Markup => before.ends_with('='),
            _ => {
                !before.ends_with(|char: char| char.is_alphanumeric() || char == '_' || sign.starts_with(char))
                    || has_prefix(read, before)
            }
        };
        return (has_room && is_fitting && !is_words).then(|| pair(cursor, sign, sign));
    }
    closing.filter(|_| has_room && !is_words).map(|closing| pair(cursor, sign, &closing))
}

fn pair(cursor: usize, open: &str, close: &str) -> Change {
    let inside = cursor + open.len();
    Change { range: cursor..cursor, text: format!("{open}{close}"), selection: inside..inside }
}

/// `f"…"` in Python, and its likes.
fn has_prefix(read: Read<'_>, before: &str) -> bool {
    let word = &before[before.trim_end_matches(char::is_alphanumeric).len()..];
    read.language.label == "Python"
        && matches!(word.to_ascii_lowercase().as_str(), "f" | "r" | "b" | "u" | "fr" | "rf" | "br" | "rb")
}

/// Whether more brackets are opened than closed, so that another one is needed.
fn is_missing(read: Read<'_>, open: char, close: &str) -> bool {
    let count = |wanted: char| read.brackets(0..read.text.len()).filter(|(_, char)| *char == wanted).count();
    close.chars().next().is_some_and(|close| count(open) > count(close))
}

/// The first sign in a line goes under the line that it closes.
fn beneath(read: Read<'_>, cursor: usize, sign: &str) -> Option<Change> {
    let start = line_start(read.text, cursor);
    let before = &read.text[start..cursor];
    if before.is_empty() || !before.trim().is_empty() {
        return None;
    }
    let &(open, _) = BRACKETS.iter().find(|(_, close)| sign.starts_with(*close))?;
    let mut depth = 1_usize;
    let opened = read.brackets(0..start).rev().find(|(_, char)| {
        depth = if *char == open {
            depth - 1
        } else if sign.starts_with(*char) {
            depth + 1
        } else {
            depth
        };
        depth == 0
    });
    let line = &read.text[line_start(read.text, opened?.0)..];
    Some(Change::insert(start..cursor, &format!("{}{sign}", space_before(line))))
}

/// Backspace between two signs that belong together takes both away.
pub fn unpaired(read: Read<'_>, cursor: usize) -> Option<Change> {
    let before = read.text[..cursor].chars().next_back()?;
    let after = read.text[cursor..].chars().next()?;
    let is_quote = before == after && read.is_quote(&before.to_string()) && !read.text[..cursor - 1].ends_with(before);
    (BRACKETS.contains(&(before, after)) || is_quote).then(|| Change::insert(cursor - 1..cursor + 1, ""))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::notes::code::tests::{after, language};
    use highlight::code::spans_in;

    fn with(name: &str, text: &str, act: impl Fn(Read<'_>, Range<usize>) -> Option<Change>, sign: &str) -> String {
        after(text, |text, range| {
            let language = language(name);
            let read = Read { text, spans: &spans_in(language, text), language };
            act(read, range.clone()).unwrap_or_else(|| Change::insert(range, sign))
        })
    }

    fn write(name: &str, text: &str, sign: &str) -> String {
        with(name, text, |read, range| typed(read, range, sign), sign)
    }

    #[test]
    fn openings_bring_their_closing() {
        assert_eq!(write("py", "f|", "("), "f(|)");
        assert_eq!(write("py", "f|a", "("), "f(|a", "a word is in the way");
        assert_eq!(write("py", "# f|", "("), "# f(|", "only words");
        assert_eq!(write("py", "a = |", "\""), "a = \"|\"");
        assert_eq!(write("py", "a = f|", "'"), "a = f'|'");
        assert_eq!(write("py", "don|", "'"), "don'|");
        assert_eq!(write("py", "\"\"|", "\""), "\"\"\"|");
        assert_eq!(write("rust", "a: &|", "'"), "a: &'|", "a lifetime");
        assert_eq!(write("html", "<a href=|>", "\""), "<a href=\"|\">");
        assert_eq!(write("html", "He said |", "\""), "He said \"|");
        assert_eq!(write("text", "a |", "("), "a (|");
    }

    #[test]
    fn closings_are_stepped_over() {
        assert_eq!(write("py", "f(|)", ")"), "f()|");
        assert_eq!(write("py", "f(g(|)", ")"), "f(g()|)", "one is missing");
        assert_eq!(write("py", "\"a|\"", "\""), "\"a\"|");
        assert_eq!(write("py", "\"a|\"", ")"), "\"a)|\"");
    }

    #[test]
    fn a_selection_goes_in_between() {
        assert_eq!(write("js", "a [b] c", "("), "a ([b]) c");
        assert_eq!(write("js", "a [b] c", "`"), "a `[b]` c");
        assert_eq!(write("js", "a [b] c", "x"), "a x| c");
    }

    #[test]
    fn a_closing_bracket_goes_under_its_line() {
        assert_eq!(write("c", "  if (a) {\n    b();\n    |", "}"), "  if (a) {\n    b();\n  }|");
        assert_eq!(write("c", "{\n  {\n  }\n  // {\n  |", "}"), "{\n  {\n  }\n  // {\n}|");
        assert_eq!(write("c", "    |", "}"), "    }|", "it closes nothing");
    }

    #[test]
    fn empty_pairs_go_at_once() {
        let back = |text: &str| with("py", text, |read, range| unpaired(read, range.start), "");
        assert_eq!(back("f(|)"), "f|");
        assert_eq!(back("\"|\""), "|");
        assert_eq!(back("\"\"|\""), "\"\"|\"", "three belong together");
        assert_eq!(back("(|]"), "(|]");
    }

    #[test]
    fn brackets_know_their_partner() {
        let marks = |text: &str| {
            let cursor = text.find('|').unwrap();
            let text = text.replace('|', "");
            let language = language("py");
            let read = Read { text: &text, spans: &spans_in(language, &text), language };
            read.marks(cursor).into_iter().map(|(range, _)| range.start).collect::<Vec<_>>()
        };
        assert_eq!(marks("|f(a, (b), ')')"), Vec::<usize>::new());
        assert_eq!(marks("f|(a, (b), ')')"), [1, 13]);
        assert_eq!(marks("f(a, (b), ')')|"), [13, 1]);
        assert_eq!(marks("f(a, (b)|, ')')"), [7, 5]);
        assert_eq!(marks("f(ü(|"), Vec::<usize>::new(), "nothing closes it");
    }
}
