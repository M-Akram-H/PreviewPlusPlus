//! States, and what leads from one to the next.

use super::{Reader, class::outside_quotes, lines::Line, trimmed, unquoted};
use advice::Problem;
use std::ops::Range;

const ARROW: &str = "What leads from one state to the next is written “-->”.";
const MISTAKES: [&str; 6] = ["->>", "->", "==>", "=>", "\u{2192}", "\u{2014}>"];
const WORDS: [&str; 6] = ["state", "note", "direction", "classDef", "class", "end"];

impl Reader<'_> {
    pub(super) fn states(&mut self) {
        let mut open: Vec<Range<usize>> = Vec::new();
        let mut is_in_note = false;
        for line in self.body() {
            if is_in_note {
                is_in_note = line.text != "end note";
                if is_in_note {
                    self.place(line.range.clone());
                }
                continue;
            }
            if line.text == "}" {
                if open.pop().is_none() {
                    self.nothing_to_close(&line, "There is no open state that this “}” could close.");
                }
                continue;
            }
            match line.word().0 {
                "state" => {
                    self.state(&line);
                    if line.text.ends_with('{') {
                        open.push(line.range.clone());
                    }
                }
                "note" => {
                    is_in_note = !line.text.contains(':');
                    if let Some(colon) = line.text.find(':') {
                        self.place(line.range.start + colon + 1..line.range.end);
                    }
                }
                "direction" => self.direction(line.rest()),
                "classDef" | "class" | "style" | "click" | "scale" | "hide" | "title" | "--" => {}
                _ if self.starts_astray(&line, |word| WORDS.contains(&word)) => {}
                _ => self.transition(&line),
            }
        }
        if let Some(range) = open.pop() {
            self.never_closed(range, "This state", "}");
        }
    }

    /// `state "What it is" as name`, `state name {` or `state name <<choice>>`
    fn state(&mut self, line: &Line) {
        let rest = trimmed(self.source, line.rest());
        let text = &self.source[rest.clone()];
        if let Some(at) = text.find(" as ") {
            self.place(unquoted(self.source, rest.start..rest.start + at));
            let name = text[at + 4..].trim_end_matches('{').trim_end();
            self.name(rest.start + at + 4..rest.start + at + 4 + name.len());
        } else {
            let length = text.find([' ', '{', '<', ':']).unwrap_or(text.len());
            self.name(rest.start..rest.start + length);
            if !text.contains("<<") && !text.starts_with('"') {
                self.place(rest.start..rest.start + length);
            }
        }
    }

    /// `Still --> Moving : push`, or `Still : It does not move`
    fn transition(&mut self, line: &Line) {
        let (text, start) = (line.text, line.range.start);
        let colon = |from: usize| {
            let at = outside_quotes(&text[from..], &[":"]).map(|length| from + length);
            at.filter(|at| !text[*at..].starts_with(":::"))
        };
        let before = &text[..colon(0).unwrap_or(text.len())];
        if let Some(at) = before.find("--->") {
            let end = at + before[at..].find('>').unwrap_or_default() + 1;
            return self.write_instead(start + at..start + end, ARROW, "-->");
        }
        let Some(at) = before.find("-->") else {
            if let Some((at, wrong)) = MISTAKES.iter().filter_map(|wrong| Some((before.find(wrong)?, *wrong))).min() {
                return self.write_instead(start + at..start + at + wrong.len(), ARROW, "-->");
            }
            if let Some(colon) = colon(0) {
                self.name(start..start + colon);
                self.place(start + colon + 1..line.range.end);
            }
            return;
        };
        let colon = colon(at + 3);
        let (from, to) = (trimmed(text, 0..at), trimmed(text, at + 3..colon.unwrap_or(text.len())));
        if from.is_empty() || to.is_empty() {
            let (message, position, missing) = if to.is_empty() {
                ("This leads nowhere. Write the next state, or [*] for the end.", start + at + 3, " [*]")
            } else {
                ("From where? Write a state in front, or [*] for the start.", start, "[*] ")
            };
            let problem = Problem::error(start + at..start + at + 3, message);
            return self.say(problem.fix("Write [*]", position..position, missing));
        }
        for part in [from, to] {
            let name = &text[part.clone()];
            let name = &name[..name.find(":::").unwrap_or(name.len())];
            if !name.starts_with("[*]") {
                let range = start + part.start..start + part.start + name.len();
                if !self.out.names.iter().any(|known| known.text == name) {
                    self.place(range.clone());
                }
                self.name(range);
            }
        }
        if let Some(colon) = colon {
            self.place(start + colon + 1..line.range.end);
        }
    }
}
