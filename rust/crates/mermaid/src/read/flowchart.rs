//! Boxes and arrows.

mod arrows;
mod boxes;

use super::{Reader, scan::Scan, trimmed};
use advice::Problem;
use arrows::Arrow;
use std::ops::Range;

/// Lines that are about looks and clicks. They are not judged.
const ABOUT_LOOKS: [&str; 7] = ["style", "linkStyle", "classDef", "class", "click", "href", "interpolate"];

/// Nothing more is known about the rest of the line.
struct Lost;

impl Reader<'_> {
    pub(super) fn flowchart(&mut self) {
        let Some(first) = self.lines.first().cloned() else { return };
        // Words in a box can go on in the next line, so this goes through the whole text and not line by line.
        let mut scan = Scan::new(self.source, first.range.start..self.source.len());
        scan.eat_while(|c| !matches!(c, '\n' | ';'));
        let mut groups: Vec<Range<usize>> = Vec::new();
        loop {
            scan.eat_while(|c| c.is_whitespace() || c == ';');
            if scan.is_done() {
                break;
            }
            if scan.starts_with("%%") || scan.starts_with("accTitle") || scan.starts_with("accDescr") {
                let is_long = scan.find_in_line("{").is_some() && scan.starts_with("accDescr");
                if is_long && !scan.starts_with("%%") {
                    scan.eat_while(|c| c != '}');
                }
                scan.skip_line();
                continue;
            }
            let start = scan.at;
            let word = scan.eat_while(|c| !c.is_whitespace() && c != ';');
            match &self.source[word.clone()] {
                "end" => {
                    if groups.pop().is_none() && self.is_certain {
                        let line = self.lines.iter().find(|line| line.range.contains(&start)).cloned();
                        if let Some(line) = line.filter(|line| line.text == "end") {
                            self.nothing_to_close(&line, "There is no open “subgraph” that this “end” could close.");
                        }
                    }
                }
                "subgraph" => {
                    self.group(&mut scan);
                    groups.push(word);
                }
                "direction" => {
                    let from = scan.at;
                    scan.skip_line();
                    self.direction(from..scan.at);
                }
                known if ABOUT_LOOKS.contains(&known) && !scan.is_at_line_end() && !self.is_arrow_next(scan) => {
                    scan.skip_line();
                }
                _ => {
                    scan.at = start;
                    if self.chain_astray(&mut scan) || self.chain(&mut scan).is_err() {
                        scan.skip_line();
                    }
                }
            }
        }
        if let Some(group) = groups.pop().filter(|_| self.is_certain) {
            self.never_closed(group, "This group", "end");
        }
    }

    /// `style --> A` is about a box with that name.
    fn is_arrow_next(&self, mut scan: Scan) -> bool {
        scan.skip_spaces();
        ["--", "==", "-.", "&", "<-"].iter().any(|sign| scan.starts_with(sign))
    }

    /// What follows `subgraph`: a title, or a name with a title in brackets.
    fn group(&mut self, scan: &mut Scan) {
        scan.skip_spaces();
        let title = scan.eat_while(|c| !matches!(c, '\n' | ';' | '['));
        if scan.eat("[") {
            let text = scan.eat_while(|c| !matches!(c, '\n' | ']'));
            if !scan.eat("]") {
                let message = "The title of this group is not closed. A “]” is missing.";
                self.say(Problem::error(title.start..text.end, message).fix("Add ]", text.end..text.end, "]"));
            }
            self.name(title);
            self.place(super::unquoted(self.source, text));
        } else {
            self.place(super::unquoted(self.source, title));
        }
        scan.skip_line();
    }

    /// Whether there is a sign in front of a line that nobody meant to write.
    fn chain_astray(&mut self, scan: &mut Scan) -> bool {
        let mut ahead = *scan;
        let sign = ahead.eat_while(|c| {
            matches!(c, '<' | '>' | '(' | ')' | '{' | '}' | '[' | ']' | '|' | '"' | ',' | '.' | ':' | '=')
        });
        let has_space = ahead.next().is_some_and(|c| c == ' ' || c == '\t');
        ahead.skip_spaces();
        let word = ahead.eat_while(|c| c.is_alphanumeric() || c == '_');
        let is_keyword = matches!(
            &self.source[word.clone()],
            "end" | "subgraph" | "style" | "class" | "classDef" | "click" | "direction"
        );
        let is_astray = (1..=2).contains(&sign.len()) && !word.is_empty() && (has_space || is_keyword);
        if is_astray {
            self.does_not_belong(sign.clone());
            // What this line opens or closes is not certain any more.
            self.is_certain = false;
        }
        is_astray
    }

    /// `A[Start] --> B & C -->|yes| D`
    fn chain(&mut self, scan: &mut Scan) -> Result<(), Lost> {
        let mut before = self.boxes(scan)?;
        loop {
            scan.skip_spaces();
            if scan.is_done() || matches!(scan.next(), Some('\n' | '\r' | ';')) {
                return Ok(());
            }
            let Some(arrow) = self.arrow(scan)? else {
                return self.no_arrow(scan, &before);
            };
            scan.skip_spaces();
            if scan.is_at_line_end() && self.is_last_of_chain(*scan) {
                return self.leads_nowhere(&arrow);
            }
            scan.eat_while(char::is_whitespace);
            before = self.boxes(scan)?;
        }
    }

    /// An arrow can lead to the next line, if there is a box and no arrow of its own.
    fn is_last_of_chain(&self, scan: Scan) -> bool {
        let rest = scan.rest().trim_start();
        let word = rest.split([' ', '\n', ';', '[', '(', '{']).next().unwrap_or_default();
        rest.is_empty() || matches!(word, "end" | "subgraph" | "style" | "class" | "classDef" | "click" | "linkStyle")
    }

    fn leads_nowhere(&mut self, arrow: &Arrow) -> Result<(), Lost> {
        let end = arrow.range.end;
        let name = crate::generate::new_name("A", self.source, &self.out.names);
        self.say(Problem::error(arrow.range.clone(), "This arrow leads nowhere. Write what comes next.").fix(
            "Add a box",
            end..end,
            format!(" {name}[Next step]"),
        ));
        Err(Lost)
    }

    /// Something else than an arrow behind a box.
    fn no_arrow(&mut self, scan: &mut Scan, before: &Range<usize>) -> Result<(), Lost> {
        let start = scan.at;
        let name = &self.source[before.clone()];
        let line_end = self.source[start..].find(['\n', ';']).map_or(self.source.len(), |length| start + length);
        // `A --> B: words`, as in other diagrams.
        if scan.starts_with(":") && !scan.starts_with("::") {
            let words = trimmed(self.source, start + 1..line_end);
            let problem = Problem::error(start..words.end, "Words on an arrow stand between two “|” behind it.");
            let line = self.source[..before.start].rfind('\n').map_or(0, |end| end + 1);
            let arrow = self.source[line..before.start].trim_end();
            let problem = if arrow.ends_with(['>', '-']) && !words.is_empty() {
                let text = format!("|{}| {}", &self.source[words.clone()], self.source[before.start..start].trim_end());
                problem.fix("Put them there", line + arrow.len()..words.end, text)
            } else {
                problem
            };
            self.say(problem);
            return Err(Lost);
        }
        let word = scan.eat_while(|c| c.is_alphanumeric() || c == '_');
        if word.is_empty() || self.source[word.clone()] == *"end" || !self.source[..start].ends_with([' ', '\t']) {
            let sign = scan.eat_while(|c| c.is_ascii_punctuation());
            // One sign too many, and everything after it would make sense.
            let is_alone = scan.is_at_line_end() || scan.next().is_some_and(char::is_whitespace);
            if (1..=2).contains(&sign.len())
                && word.is_empty()
                && is_alone
                && !self.source[sign.clone()].contains(['-', '='])
            {
                self.does_not_belong(sign);
            }
            return Err(Lost);
        }
        let next = &self.source[word.clone()];
        let is_known = |text: &str| self.out.names.iter().filter(|known| known.text == text).count() > 0;
        let has_words = before.end < start && self.source[before.end..start].contains(['[', '(', '{']);
        if has_words || is_known(next) || next.chars().count() == 1 {
            let message = format!("There is no arrow between “{name}” and “{next}”.");
            self.say(Problem::error(word, message).fix("Add -->", start..start, "--> "));
            return Err(Lost);
        }
        // `Step one --> Step two`
        let rest = &self.source[start..line_end];
        let limit =
            ["--", "==", "-.", "->", "=>", "&"].iter().filter_map(|sign| rest.find(sign)).min().unwrap_or(rest.len());
        let words = before.start..start + rest[..limit].trim_end().len();
        let text = &self.source[words.clone()];
        let message = "The name of a box has no spaces in it. Words go into brackets behind a name.";
        let problem = Problem::error(words.clone(), message);
        let is_plain =
            text.chars().all(|c| c.is_alphanumeric() || matches!(c, ' ' | ',' | '.' | '?' | '!' | '\'' | '-'));
        self.say(if is_plain {
            let new = format!("{}[{text}]", joined(text));
            problem.fix(format!("Write {new}"), words, new)
        } else {
            problem
        });
        Err(Lost)
    }
}

/// `Step one` becomes `StepOne`.
fn joined(text: &str) -> String {
    let words = text.split(|c: char| !c.is_alphanumeric()).filter(|word| !word.is_empty());
    let capital = |word: &str| {
        let mut chars = word.chars();
        chars.next().map_or(String::new(), |first| first.to_uppercase().chain(chars).collect())
    };
    let name: String = words.map(capital).collect();
    if name == "End" { "TheEnd".to_owned() } else { name }
}
