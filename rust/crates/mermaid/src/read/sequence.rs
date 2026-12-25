//! Who says what to whom, one after the other.

use super::{Reader, lines::Line, scan::Scan, trimmed};
use advice::Problem;
use std::{collections::HashMap, ops::Range};

/// The arrows, and those that start alike with the longest first.
const ARROWS: [&str; 10] = ["<<-->>", "<<->>", "-->>", "->>", "-->", "->", "--x", "-x", "--)", "-)"];
/// What ends with `end`.
const FRAMES: [&str; 8] = ["loop", "alt", "opt", "par", "par_over", "critical", "break", "rect"];
/// What divides a frame, and which ones.
const PARTS: [(&str, &[&str]); 3] = [("else", &["alt"]), ("and", &["par", "par_over"]), ("option", &["critical"])];
/// How other languages call them.
const OTHER_FRAMES: [(&str, &str); 5] =
    [("if", "alt"), ("while", "loop"), ("for", "loop"), ("repeat", "loop"), ("elseif", "else")];
/// Not judged.
const OTHERS: [&str; 9] =
    ["autonumber", "title", "title:", "links", "link", "properties", "details", "destroy", "sequenceDiagram"];
const SIDES: [&str; 3] = ["left of", "right of", "over"];

impl Reader<'_> {
    pub(super) fn sequence(&mut self) {
        let mut frames: Vec<(&str, Range<usize>)> = Vec::new();
        // How often each one was activated.
        let mut active: HashMap<String, usize> = HashMap::new();
        for line in self.body() {
            let (word, after) = line.word();
            let lower = word.to_lowercase();
            let word_range = line.range.start..after;
            match lower.as_str() {
                "participant" | "actor" | "create" => self.participant(&line, &lower),
                "box" => frames.push(("box", word_range)),
                known if FRAMES.contains(&known) => {
                    let known = FRAMES.into_iter().find(|frame| *frame == known).unwrap_or_default();
                    frames.push((known, word_range));
                    if known != "rect" {
                        self.place(line.rest());
                    }
                }
                "else" | "and" | "option" => self.part(&line, &lower, frames.last().map(|(frame, _)| *frame)),
                "end" if line.text.len() == 3 => {
                    if frames.pop().is_none() {
                        let message = "There is nothing open that this “end” could close.";
                        self.nothing_to_close(&line, message);
                    }
                }
                "note" => self.remark(&line),
                "activate" | "deactivate" => {
                    let who = trimmed(self.source, line.rest());
                    self.name(who.clone());
                    let name = self.source[who].to_owned();
                    self.turn(&line, name, lower == "activate", &mut active);
                }
                known if OTHER_FRAMES.iter().any(|(other, _)| *other == known) && first_arrow(line.text).is_none() => {
                    let right = OTHER_FRAMES.iter().find(|(other, _)| *other == known).map_or("", |(_, right)| *right);
                    if right != "else" {
                        frames.push((right, word_range.clone()));
                    }
                    self.write_instead(word_range, format!("“{word}” is called “{right}” here."), right);
                }
                known if OTHERS.iter().any(|other| other.eq_ignore_ascii_case(known)) => {}
                _ if self.starts_astray(&line, is_keyword) => {}
                _ => self.message(&line, &mut active),
            }
        }
        if let Some((frame, range)) = frames.pop() {
            self.never_closed(range, &format!("This “{frame}”"), "end");
        }
    }

    /// `participant A as Alice`
    fn participant(&mut self, line: &Line, word: &str) {
        let mut rest = trimmed(self.source, line.rest());
        if word == "create" {
            for kind in ["participant ", "actor "] {
                if self.source[rest.clone()].starts_with(kind) {
                    rest.start += kind.len();
                }
            }
        }
        if rest.is_empty() {
            return self
                .say(Problem::error(line.range.clone(), format!("Who is this {word}? Write a name behind it.")));
        }
        match self.source[rest.clone()].find(" as ") {
            Some(length) => {
                self.name(rest.start..rest.start + length);
                self.place(rest.start + length + 4..rest.end);
            }
            None if self.source[rest.clone()].contains("@{") => {}
            None => {
                self.name(rest.clone());
                self.place(rest);
            }
        }
    }

    fn part(&mut self, line: &Line, word: &str, frame: Option<&str>) {
        let Some((_, frames)) = PARTS.into_iter().find(|(part, _)| *part == word) else { return };
        if frame.is_some_and(|frame| frames.contains(&frame)) {
            return self.place(line.rest());
        }
        let message = match frame {
            Some(frame) => format!("“{word}” belongs into “{}”, but this is in “{frame}”.", frames[0]),
            None => format!("“{word}” belongs into “{}”, and none is open here.", frames[0]),
        };
        self.say(Problem::error(line.range.start..line.range.start + word.len(), message));
    }

    /// `Note right of Alice: Words`
    fn remark(&mut self, line: &Line) {
        let rest = trimmed(self.source, line.rest());
        let text = &self.source[rest.clone()];
        let lower = text.to_lowercase();
        let Some(side) = SIDES.into_iter().find(|side| lower.starts_with(side)) else {
            let message = "A note stands “over”, “left of” or “right of” somebody, as in “Note over Alice: Hello”.";
            let problem = Problem::error(line.range.clone(), message);
            let short = ["left ", "right "].into_iter().find(|side| lower.starts_with(side));
            return self.say(match short {
                Some(side) => problem.fix("Add of", rest.start + side.len()..rest.start + side.len(), "of "),
                None => problem,
            });
        };
        let who = rest.start + side.len();
        let Some(colon) = self.source[who..rest.end].find(':').map(|length| who + length) else {
            let message = "Between who the note is about and what it says, there is a “:”.";
            // After the name, if there is only one word for it.
            let name = trimmed(self.source, who..rest.end);
            let end = name.start + self.source[name.clone()].find(' ').unwrap_or(name.len());
            return self.say(Problem::error(line.range.clone(), message).fix("Add :", end..end, ":"));
        };
        for name in self.split(who..colon, ',') {
            self.name(name);
        }
        self.said(colon + 1..rest.end);
    }

    /// What somebody says. A semicolon would end it.
    fn said(&mut self, range: Range<usize>) {
        self.place(range.clone());
        let text = &self.source[range.clone()];
        // `#59;` is how signs are written that mean something else.
        let is_end = |at: &usize| {
            let before = &text[..*at];
            let is_code = before.rfind('#').is_some_and(|sign| before[sign + 1..].chars().all(char::is_alphanumeric));
            !is_code && !text[at + 1..].trim().is_empty() && first_arrow(&text[at + 1..]).is_none()
        };
        if let Some(at) = text.match_indices(';').map(|(at, _)| at).find(is_end) {
            let at = range.start + at;
            let message = "A “;” ends the line here. As a sign among words it is written “#59;”.";
            self.say(Problem::error(at..at + 1, message).fix("Write #59;", at..at + 1, "#59;"));
        }
    }

    /// The pieces between a sign.
    pub(super) fn split(&self, range: Range<usize>, sign: char) -> Vec<Range<usize>> {
        let mut start = range.start;
        let pieces = self.source[range].split(sign);
        pieces
            .map(|piece| {
                let whole = start..start + piece.len();
                start = whole.end + sign.len_utf8();
                whole
            })
            .collect()
    }

    /// `Alice->>+Bob: Hello`
    fn message(&mut self, line: &Line, active: &mut HashMap<String, usize>) {
        let Some((at, arrow)) = first_arrow(line.text) else { return self.no_message(line) };
        let start = line.range.start + at;
        let from = trimmed(self.source, line.range.start..start);
        let mut scan = Scan::new(self.source, start + arrow.len()..line.range.end);
        let turn = scan.eat_any(&["+", "-"]);
        let who = scan.at..scan.find_in_line(":").unwrap_or(line.range.end);
        let to = trimmed(self.source, who.clone());
        if from.is_empty() || to.is_empty() {
            let message = if from.is_empty() {
                "Who says this? Write a name in front of the arrow."
            } else {
                "To whom? Write a name behind the arrow."
            };
            return self.say(Problem::error(start..start + arrow.len(), message));
        }
        self.name(from.clone());
        if who.end == line.range.end {
            // `Alice->>Bob Hello`
            let end = to.start + self.source[to.clone()].find(' ').unwrap_or(to.len());
            self.name(to.start..end);
            let message = "Between the name and what is said, there is a “:”.";
            let text = if end == to.end { ": Hello" } else { ":" };
            return self.say(Problem::error(line.range.clone(), message).fix("Add :", end..end, text));
        }
        self.name(to.clone());
        self.said(who.end + 1..line.range.end);
        match turn {
            Some("+") => self.turn(line, self.source[to].to_owned(), true, active),
            // With a minus, it is whoever speaks that is done.
            Some(_) => self.turn(line, self.source[from].to_owned(), false, active),
            None => {}
        }
    }

    fn turn(&mut self, line: &Line, name: String, is_start: bool, active: &mut HashMap<String, usize>) {
        let times = active.entry(name.clone()).or_default();
        if is_start {
            *times += 1;
        } else if *times == 0 {
            let message = format!("“{name}” is not active here. Before “deactivate” or “-” comes “activate” or “+”.");
            self.say(Problem::error(line.range.clone(), message));
        } else {
            *times -= 1;
        }
    }

    fn no_message(&mut self, line: &Line) {
        for (wrong, right) in
            [("=>>", "->>"), ("=>", "->>"), ("\u{2192}", "->>"), ("\u{2014}>", "->>"), ("\u{2013}>", "->>")]
        {
            if let Some(at) = line.text.find(wrong) {
                let range = line.range.start + at..line.range.start + at + wrong.len();
                let message = format!("An arrow is written “{right}” here, or “-->>” for an answer.");
                return self.say(Problem::error(range.clone(), message).fix(format!("Write {right}"), range, right));
            }
        }
        if let Some(colon) = line.text.find(':').filter(|_| !line.text.contains('-')) {
            let names: Vec<&str> = line.text[..colon].split_whitespace().collect();
            if let [from, to] = names[..] {
                let at = line.range.start + from.len();
                let message = format!("There is no arrow between “{from}” and “{to}”.");
                self.say(Problem::error(line.range.start..line.range.start + colon, message).fix(
                    "Add ->>",
                    at..at,
                    "->>",
                ));
            }
        }
    }
}

fn is_keyword(word: &str) -> bool {
    FRAMES.contains(&word)
        || PARTS.iter().any(|(part, _)| *part == word)
        || ["end", "box", "participant", "actor", "activate", "deactivate", "Note", "note"].contains(&word)
}

/// Names can contain dashes, so only what is a whole arrow counts.
fn first_arrow(text: &str) -> Option<(usize, &'static str)> {
    let end = text.find(':').unwrap_or(text.len());
    let before = &text[..end];
    let places = before.char_indices().map(|(at, _)| at);
    places
        .filter_map(|at| Some((at, *ARROWS.iter().find(|arrow| before[at..].starts_with(**arrow))?)))
        // `mix-x` is a name.
        .find(|(at, arrow)| {
            !matches!(*arrow, "-x" | "--x")
                || !before[at + arrow.len()..].starts_with(char::is_alphanumeric)
                || !before[at + arrow.len()..].contains('-')
        })
}
