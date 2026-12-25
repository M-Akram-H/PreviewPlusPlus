//! Classes and how they belong together.

use super::{Reader, lines::Line, trimmed, unquoted};
use advice::Problem;
use std::ops::Range;

const ENDS_LEFT: [&str; 6] = ["<|", "()", "<", "*", "o", ">"];
const ENDS_RIGHT: [&str; 6] = ["|>", "()", ">", "*", "o", "<"];
/// Not judged.
const OTHERS: [&str; 12] = [
    "note",
    "click",
    "link",
    "callback",
    "style",
    "cssClass",
    "classDef",
    "title",
    "title:",
    "href",
    "class-diagram",
    "%%",
];

impl Reader<'_> {
    pub(super) fn classes(&mut self) {
        // What is open: a class or a namespace.
        let mut open: Vec<(Range<usize>, bool)> = Vec::new();
        for line in self.body() {
            let is_in_class = open.last().is_some_and(|(_, is_class)| *is_class);
            if line.text == "}" {
                if open.pop().is_none() {
                    self.nothing_to_close(&line, "There is no open class that this “}” could close.");
                }
                continue;
            }
            if is_in_class {
                if line.text.ends_with('}') && !line.text.contains('{') {
                    self.place(line.range.start..line.range.end - 1);
                    open.pop();
                } else {
                    self.place(line.range.clone());
                }
                continue;
            }
            let (word, _) = line.word();
            match word {
                "class" => {
                    let is_open = line.text.ends_with('{');
                    self.class_name(&line);
                    if is_open {
                        open.push((line.range.clone(), true));
                    }
                }
                "namespace" => {
                    if line.text.ends_with('{') {
                        open.push((line.range.clone(), false));
                    }
                }
                "direction" => self.direction(line.rest()),
                known if OTHERS.contains(&known) => {}
                _ if self.starts_astray(&line, |word| ["class", "namespace", "direction"].contains(&word)) => {}
                _ => self.relation(&line),
            }
        }
        if let Some((range, is_class)) = open.pop() {
            self.never_closed(range, if is_class { "This class" } else { "This namespace" }, "}");
        }
    }

    /// `class Animal["A label"] {`
    fn class_name(&mut self, line: &Line) {
        let rest = trimmed(self.source, line.rest());
        let text = &self.source[rest.clone()];
        let length =
            text.find(|c: char| c.is_whitespace() || matches!(c, '[' | '{' | ':' | '~' | '<')).unwrap_or(text.len());
        let name = rest.start..rest.start + length;
        if name.is_empty() {
            return self
                .say(Problem::error(line.range.clone(), "What is this class called? Write a name behind “class”."));
        }
        let is_new = !self.out.names.iter().any(|known| known.text == self.source[name.clone()]);
        self.name(name.clone());
        let label = text[length..].strip_prefix("[\"").and_then(|label| label.find("\"]"));
        match label {
            Some(end) => self.place(name.end + 2..name.end + 2 + end),
            None if is_new => self.place(name),
            None => {}
        }
    }

    /// `Animal <|-- Duck : is a` or `Animal : +run()`
    fn relation(&mut self, line: &Line) {
        let text = line.text;
        let start = line.range.start;
        // Two dashes or dots, outside of quotes.
        let Some(at) = outside_quotes(text, &["--", ".."]) else {
            if let Some(at) = outside_quotes(text, &["->", "=>", "\u{2192}"]) {
                let length = text[at..]
                    .chars()
                    .next()
                    .map_or(0, char::len_utf8)
                    .max(if text[at..].starts_with(['-', '=']) { 2 } else { 0 });
                let range = start + at..start + at + length;
                let message =
                    "An arrow between classes is written “-->”. “<|--” means that one is a kind of the other.";
                return self.say(Problem::error(range.clone(), message).fix("Write -->", range, "-->"));
            }
            if let Some(colon) = text.find(':').filter(|colon| !text[..*colon].trim().contains(' ')) {
                self.name(start..start + colon);
                self.place(start + colon + 1..line.range.end);
            }
            return;
        };
        let (mut from, mut to) = (at, at + 2);
        if let Some(end) = ENDS_LEFT.iter().find(|end| text[..from].ends_with(**end)) {
            // `Zoo-- Animal`: the letter belongs to the name, unless there is space in front of it.
            let is_letter = *end == "o" && text[..from - 1].ends_with(char::is_alphanumeric);
            from -= if is_letter { 0 } else { end.len() };
        }
        if let Some(end) = ENDS_RIGHT.iter().find(|end| text[to..].starts_with(**end)) {
            let is_letter = *end == "o" && text[to + 1..].starts_with(char::is_alphanumeric);
            to += if is_letter { 0 } else { end.len() };
        }
        let left = without_count(text, 0..from);
        let colon = outside_quotes(&text[to..], &[":"])
            .filter(|at| !text[to + at..].starts_with(":::"))
            .map(|length| to + length);
        let right = without_count(text, to..colon.unwrap_or(text.len()));
        if left.is_empty() || right.is_empty() {
            let message = if right.is_empty() {
                "This leads nowhere. Write the other class."
            } else {
                "Which class does this come from? Write it in front."
            };
            return self.say(Problem::error(start + from..start + to, message));
        }
        self.name(start + left.start..start + left.end);
        self.name(start + right.start..start + right.end);
        if let Some(colon) = colon {
            self.place(start + colon + 1..line.range.end);
        }
    }
}

/// Without a number in quotes, such as `Customer "1"`.
fn without_count(text: &str, range: Range<usize>) -> Range<usize> {
    let range = trimmed(text, range);
    let part = &text[range.clone()];
    let left = if let Some(rest) = part.strip_prefix('"') {
        rest.find('"').map_or(range.clone(), |end| range.start + end + 2..range.end)
    } else {
        range.start..range.start + part.find('"').unwrap_or(part.len())
    };
    unquoted(text, left)
}

/// Where the first of `signs` is.
pub fn outside_quotes(text: &str, signs: &[&str]) -> Option<usize> {
    let mut is_quoted = false;
    for (at, sign) in text.char_indices() {
        if sign == '"' {
            is_quoted = !is_quoted;
        }
        if !is_quoted && signs.iter().any(|sign| text[at..].starts_with(sign)) {
            return Some(at);
        }
    }
    None
}
