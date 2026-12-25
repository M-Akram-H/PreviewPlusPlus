//! The boxes of a flowchart: a name, and words in one of many brackets.

use super::Lost;
use crate::read::{Reader, scan::Scan};
use advice::Problem;
use std::ops::Range;

/// How each box starts and ends. Those that start alike come with the longest first.
const SHAPES: [(&str, &[&str]); 14] = [
    ("(((", &[")))"]),
    ("((", &["))"]),
    ("([", &["])"]),
    ("(-", &["-)"]),
    ("(", &[")"]),
    ("[[", &["]]"]),
    ("[(", &[")]"]),
    ("[/", &["/]", "\\]"]),
    ("[\\", &["\\]", "/]"]),
    ("[|", &["]"]),
    ("[", &["]"]),
    ("{{", &["}}"]),
    ("{", &["}"]),
    (">", &["]"]),
];

/// These end the words in a box, unless there are quotes around them.
const SPECIAL: [char; 8] = ['[', ']', '(', ')', '{', '}', '|', '"'];

impl Reader<'_> {
    /// `A`, `A[Words]` or `A & B`. Returns where the last name is.
    pub(super) fn boxes(&mut self, scan: &mut Scan) -> Result<Range<usize>, Lost> {
        loop {
            let name = self.one_box(scan)?;
            let mut ahead = *scan;
            ahead.skip_spaces();
            if !ahead.eat("&") {
                return Ok(name);
            }
            ahead.eat_while(char::is_whitespace);
            *scan = ahead;
        }
    }

    fn one_box(&mut self, scan: &mut Scan) -> Result<Range<usize>, Lost> {
        let start = scan.at;
        let range = eat_name(scan);
        let name = self.source[range.clone()].to_owned();
        if range.is_empty() {
            if self.has_only_words(*scan) {
                let new = crate::generate::new_name("A", self.source, &self.out.names);
                let message = format!("A box needs a short name in front of its words, as in {new}[Words].");
                self.say(Problem::error(start..start + 1, message).fix(format!("Name it {new}"), start..start, new));
            } else {
                let sign = scan.eat_while(|c| c.is_ascii_punctuation() && !matches!(c, '-' | '=' | '%'));
                scan.skip_spaces();
                if (1..=2).contains(&sign.len()) && scan.next().is_some_and(char::is_alphanumeric) {
                    self.does_not_belong(sign);
                }
            }
            return Err(Lost);
        }
        if name == "end" {
            let message = "“end” closes a group, so a box cannot have that name. With a capital letter it can.";
            self.say(Problem::error(range.clone(), message).fix("Write End", range, "End"));
            return Err(Lost);
        }
        self.name(range.clone());
        // `A@{ shape: … }`
        if scan.eat("@{") {
            scan.eat_while(|c| c != '}');
            scan.eat("}");
        } else if let Some((opening, closings)) = SHAPES.into_iter().find(|(opening, _)| scan.starts_with(opening)) {
            self.words(scan, &name, opening, closings)?;
        } else if !self.out.names.iter().any(|known| known.text == name && known.range != range) {
            self.place(range.clone());
        }
        if scan.eat(":::") {
            scan.eat_while(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | ','));
        }
        Ok(range)
    }

    /// `[Words]` without a name.
    fn has_only_words(&self, scan: Scan) -> bool {
        let closing = match scan.next() {
            Some('[') => ']',
            Some('(') => ')',
            Some('{') => '}',
            _ => return false,
        };
        let line = scan.rest().split('\n').next().unwrap_or_default();
        // Nothing else opens before it is closed.
        line.find(closing)
            .is_some_and(|end| !line[1..end].trim_start_matches(['[', '(', '{']).contains(['[', '(', '{']))
    }

    fn words(&mut self, scan: &mut Scan, name: &str, opening: &str, closings: &[&str]) -> Result<(), Lost> {
        let start = scan.at;
        scan.at += opening.len();
        let words = scan.at;
        let mut inside = *scan;
        inside.eat_while(char::is_whitespace);
        if inside.eat("\"") {
            let from = inside.at;
            inside.eat_while(|c| c != '"');
            if inside.is_done() {
                let line_end = self.source[from..].find('\n').map_or(self.source.len(), |length| from + length);
                let end = closings
                    .iter()
                    .find_map(|closing| self.source[from..line_end].rfind(closing))
                    .map(|length| from + length);
                if let Some(end) = end {
                    let message = "The quotes in this box are not closed.";
                    self.say(Problem::error(from - 1..end, message).fix("Add \"", end..end, "\""));
                }
                return Err(Lost);
            }
            self.place(from..inside.at);
            inside.eat("\"");
            inside.eat_while(char::is_whitespace);
            *scan = inside;
            if scan.eat_any(closings).is_some() {
                return Ok(());
            }
            if scan.is_at_line_end() || scan.starts_with("-") || scan.starts_with("=") {
                self.not_closed(start, scan.at, name, opening, closings[0]);
            } else if let Some(end) = self.last_quote(from, closings) {
                // `["He said "no""]`
                let message = "Quotes within quotes end them. Inside, they are written #quot;";
                let text = self.source[from..end].replace('"', "#quot;");
                self.say(Problem::error(from..end, message).fix("Write #quot;", from..end, text));
            }
            return Err(Lost);
        }
        // In slanted boxes, the slash at the end is a letter as well.
        let is_end = |scan: &Scan| closings.iter().any(|closing| scan.starts_with(closing));
        while !scan.is_done() && !is_end(scan) && !scan.next().is_some_and(|c| SPECIAL.contains(&c)) {
            scan.at += scan.next().map_or(1, char::len_utf8);
        }
        let end = scan.at;
        if is_end(scan) {
            if self.source[words..end].trim().is_empty() {
                scan.eat_any(closings);
                let message = format!("The box “{name}” has no words in it. Write some, or leave the brackets out.");
                self.say(Problem::error(start..scan.at, message).fix("Leave them out", start..scan.at, ""));
                return Ok(());
            }
            self.place(words..end);
            scan.eat_any(closings);
            return Ok(());
        }
        self.wrong_end(scan, name, opening, closings, words);
        Err(Lost)
    }

    /// The quote in front of a closing bracket, on this line.
    fn last_quote(&self, from: usize, closings: &[&str]) -> Option<usize> {
        let line = self.source[from..].split('\n').next().unwrap_or_default();
        closings.iter().filter_map(|closing| line.find(&format!("\"{closing}"))).max().map(|length| from + length)
    }

    /// Something other than the right bracket ends the words that start at `words`.
    fn wrong_end(&mut self, scan: &Scan, name: &str, opening: &str, closings: &[&str], words: usize) {
        let start = words - opening.len();
        let stop = scan.at;
        let line_end = self.source[words..].find('\n').map_or(self.source.len(), |length| words + length);
        // Up to the next arrow, everything can only be meant as words of this box.
        let arrow = ["-->", "---", "==>", "-.->", " -- ", " --o", " --x", "&"]
            .iter()
            .filter_map(|arrow| self.source[words..line_end].find(arrow))
            .min();
        let limit = arrow.map_or(line_end, |length| words + length);
        let whole = &self.source[words..limit];
        let closing = closings.iter().filter_map(|closing| Some((whole.rfind(closing)?, *closing))).max();
        if let Some((length, closing)) = closing.filter(|(length, _)| words + length >= stop) {
            let text = &self.source[words..words + length];
            let behind = whole[length + closing.len()..].trim();
            if behind.is_empty() || behind.starts_with([';', ':']) {
                let quoted = format!("\"{}\"", text.trim().replace('"', "#quot;"));
                let message = "Brackets, quotes and | in the words of a box need quotes around all of them.";
                self.say(Problem::error(words..words + length, message).fix(
                    "Add quotes",
                    words..words + length,
                    quoted,
                ));
            }
            return;
        }
        if stop > limit {
            // The first bracket only comes behind an arrow or in the next line, so this box never had its end.
            let end = words + self.source[words..limit].trim_end().len();
            if end == words {
                return self.does_not_belong(start..words);
            }
            return self.not_closed(start, end, name, opening, closings[0]);
        }
        let rest = &self.source[stop..limit];
        let other = rest.trim_end();
        let is_other_closing = !other.is_empty() && other.chars().all(|c| matches!(c, ']' | ')' | '}'));
        if is_other_closing {
            let message = format!("The box “{name}” starts with “{opening}”, so it has to end with “{}”.", closings[0]);
            let range = stop..stop + other.len();
            self.say(Problem::error(range.clone(), message).fix(format!("Write {}", closings[0]), range, closings[0]));
        } else if rest.trim().is_empty() && self.source[words..limit].trim().is_empty() {
            self.does_not_belong(start..words);
        } else if rest.trim().is_empty() {
            self.not_closed(start, words + self.source[words..limit].trim_end().len(), name, opening, closings[0]);
        }
    }

    fn not_closed(&mut self, start: usize, end: usize, name: &str, opening: &str, closing: &str) {
        let message = format!("The box “{name}” is not closed. After “{opening}”, a “{closing}” is missing.");
        self.say(Problem::error(start..end, message).fix(format!("Add {closing}"), end..end, closing));
    }
}

/// Names can contain dashes, but no arrows.
fn eat_name(scan: &mut Scan) -> Range<usize> {
    let start = scan.at;
    while let Some(next) = scan.next() {
        let rest = &scan.rest()[next.len_utf8()..];
        let is_part = match next {
            '-' => !rest.starts_with(['-', '>', '.']) && scan.at > start,
            '=' => !rest.starts_with(['=', '>']),
            '.' | '_' | '#' | '!' | '$' | '%' | '*' | '+' | '?' | '/' | '\\' | '`' | '\'' => true,
            '\u{2192}' | '\u{2190}' | '\u{2194}' | '\u{27F6}' | '\u{21D2}' | '\u{2013}' | '\u{2014}' => false,
            _ => next.is_alphanumeric() || !next.is_ascii() && !next.is_whitespace(),
        };
        if !is_part {
            break;
        }
        scan.at += next.len_utf8();
    }
    start..scan.at
}
