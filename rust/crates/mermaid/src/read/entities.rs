//! Tables of a database, and how they belong together.

use super::{Reader, class::outside_quotes, lines::Line, trimmed, unquoted};
use advice::Problem;
use std::ops::Range;

const LEFT: [&str; 4] = ["|o", "||", "}o", "}|"];
const RIGHT: [&str; 4] = ["o|", "||", "o{", "|{"];
/// Among several words, Mermaid takes these for something else.
const NUMBERS: [&str; 4] = ["one", "many", "to", "1"];

impl Reader<'_> {
    pub(super) fn entities(&mut self) {
        let mut open: Option<Range<usize>> = None;
        for line in self.body() {
            if open.is_some() {
                if line.text.ends_with('}') {
                    open = None;
                } else {
                    self.column(&line);
                }
                continue;
            }
            match line.word().0 {
                "direction" => self.direction(line.rest()),
                "title" | "style" | "classDef" | "class" => {}
                _ if outside_quotes(line.text, &["--", ".."]).is_some() => self.between(&line),
                _ => {
                    let end = line.text.find(['{', '[', ':']).unwrap_or(line.text.len());
                    let name = unquoted(self.source, line.range.start..line.range.start + end);
                    if !self.source[name.clone()].contains(' ') {
                        self.name(name.clone());
                        self.place(name);
                    }
                    if line.text.ends_with('{') {
                        open = Some(line.range.clone());
                    }
                }
            }
        }
        if let Some(range) = open {
            self.never_closed(range, "This table", "}");
        }
    }

    /// `string title`
    fn column(&mut self, line: &Line) {
        if line.text.chars().all(|c| c.is_alphanumeric() || c == '_') {
            let message = "Each line in a table has a type and a name, as in “string title”.";
            let at = line.range.start;
            self.say(Problem::error(line.range.clone(), message).fix("Add a type", at..at, "string "));
        } else {
            self.place(line.range.clone());
        }
    }

    /// `CUSTOMER ||--o{ ORDER : places`
    fn between(&mut self, line: &Line) {
        let (text, start) = (line.text, line.range.start);
        let Some(at) = outside_quotes(text, &["--", ".."]) else { return };
        // Everything around the line up to the next space or name.
        let is_sign = |c: char| c.is_ascii_punctuation() && !matches!(c, '"' | '_' | '-') || matches!(c, '0' | '1');
        let left = &text[..at];
        let mut from = left.trim_end_matches(is_sign).len();
        // The `o` of `|o` and `}o` is no name.
        if left[..from].ends_with(['|', '}']) || left.ends_with("|o") || left.ends_with("}o") {
            from = left.len() - 2;
        }
        let right = &text[at + 2..];
        let mut to = at + 2 + right.len() - right.trim_start_matches(is_sign).len();
        if right.starts_with("o|") || right.starts_with("o{") {
            to = at + 4;
            to += text[to..].len() - text[to..].trim_start_matches(is_sign).len();
        }
        let colon = outside_quotes(&text[to..], &[":"]).map(|length| to + length);
        let colon = colon.filter(|at| !text[*at..].starts_with(":::"));
        let (first, second) = (trimmed(text, 0..from), trimmed(text, to..colon.unwrap_or(text.len())));
        if first.is_empty() || second.is_empty() {
            let message = "This belongs between two tables. One is missing.";
            return self.say(Problem::error(start + from..start + to, message));
        }
        if !LEFT.contains(&&text[from..at]) || !RIGHT.contains(&&text[at + 2..to]) {
            let message = "A line between tables says how many there are on each side: || for one, |o for one or none, }| for \
                           some, }o for any number.";
            let range = start + from..start + to;
            return self.say(Problem::error(range.clone(), message).fix("One to many", range, "||--o{"));
        }
        let shifted = |range: Range<usize>| start + range.start..start + range.end;
        for name in [first, second.clone()] {
            let name = unquoted(self.source, shifted(name));
            let text = &self.source[name.clone()];
            let bare = name.start..name.start + text.find(['[', ':']).unwrap_or(text.len());
            if !self.out.names.iter().any(|known| known.text == self.source[bare.clone()]) {
                self.place(bare.clone());
            }
            self.name(bare);
        }
        let words = colon.map(|colon| trimmed(text, colon + 1..text.len()));
        let end = line.range.end;
        match words {
            Some(words) if words.is_empty() => self.no_words(line, end..end, " has"),
            Some(words) => {
                let said = &text[words.clone()];
                if !said.starts_with('"') && said.split(' ').any(|word| NUMBERS.contains(&word)) {
                    let quoted = format!("\"{said}\"");
                    let message = "Words such as “one”, “many” and “to” need quotes around them here.";
                    self.say(Problem::error(shifted(words.clone()), message).fix(
                        "Add quotes",
                        shifted(words.clone()),
                        quoted,
                    ));
                }
                self.place(unquoted(self.source, shifted(words)));
            }
            None => {
                // `CUSTOMER ||--o{ ORDER places`
                match text[second.clone()].rfind(' ').filter(|_| !text[second.clone()].contains('"')) {
                    Some(space) => {
                        let at = start + second.start + text[second.start..second.start + space].trim_end().len();
                        self.no_words(line, at..at, " :");
                    }
                    None => self.no_words(line, end..end, " : has"),
                }
            }
        }
    }

    fn no_words(&mut self, line: &Line, at: Range<usize>, missing: &str) {
        let message = "At the end of the line, there is a “:” and what connects the two, such as “has”.";
        self.say(Problem::error(line.range.clone(), message).fix(format!("Add {}", missing.trim()), at, missing));
    }
}
