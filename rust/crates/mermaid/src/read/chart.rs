//! Bars and lines.

use super::{Reader, lines::Line, number, trimmed, unquoted};
use advice::Problem;
use std::ops::Range;

impl Reader<'_> {
    pub(super) fn chart(&mut self) {
        // How many bars there is room for, if they have names.
        let mut names: Option<usize> = None;
        for line in self.body() {
            match line.word().0 {
                "title" | "title:" => self.title_line(&line),
                "x-axis" => {
                    names = self.list(&line, false).map(|list| list.len());
                    self.axis(&line);
                }
                "y-axis" => self.axis(&line),
                "bar" | "line" => {
                    let Some(values) = self.list(&line, true) else {
                        if !line.text.contains('[') && !self.goes_on(&line) {
                            self.no_list(&line);
                        }
                        continue;
                    };
                    if let Some(names) = names.filter(|names| *names != values.len()) {
                        let count = values.len();
                        let message = format!("There are {names} names on the axis below, but {count} numbers here.");
                        self.say(Problem::hint(line.range.clone(), message));
                    }
                }
                _ => {}
            }
        }
    }

    /// `x-axis "Months" 0 --> 10`
    fn axis(&mut self, line: &Line) {
        let rest = trimmed(self.source, line.rest());
        let text = &self.source[rest.clone()];
        if let Some(end) = text.strip_prefix('"').and_then(|text| text.find('"')) {
            self.place(rest.start + 1..rest.start + 1 + end);
        }
        if let Some(at) = text.find("-->") {
            let before = text[..at].trim_end();
            let from = before.rfind(' ').map_or(0, |space| space + 1);
            self.place(rest.start + from..rest.start + before.len());
            self.place(rest.start + at + 3..rest.end);
        }
    }

    /// `bar 3, 5, 2`
    fn no_list(&mut self, line: &Line) {
        let rest = trimmed(self.source, line.rest());
        let values = self.source[rest.clone()].trim_matches([']', '(', ')', '{', '}']);
        let problem = Problem::error(line.range.clone(), "The numbers are in square brackets, as in “bar [3, 5, 2]”.");
        let end = line.range.end;
        self.say(if values.is_empty() {
            problem.fix("Add numbers", end..end, " [3, 5, 2]")
        } else {
            problem.fix("Add brackets", rest, format!("[{values}]"))
        });
    }

    /// Whether the next line has the end of a list.
    fn goes_on(&self, line: &Line) -> bool {
        let next = self.lines.iter().find(|next| next.range.start > line.range.end);
        next.is_some_and(|next| next.text.starts_with('[') || next.text.contains(']') && !next.text.contains('['))
    }

    /// What is in square brackets on a line.
    fn list(&mut self, line: &Line, has_numbers: bool) -> Option<Vec<Range<usize>>> {
        let open = line.range.start + line.text.find('[')? + 1;
        let Some(end) = self.source[open..line.range.end].rfind(']').map(|length| open + length) else {
            let end = line.range.end;
            if !self.goes_on(line) && !line.text.contains("-->") {
                let problem = Problem::error(open - 1..end, "This list is not closed. A “]” is missing.");
                self.say(problem.fix("Add ]", end..end, "]"));
            }
            return None;
        };
        let pieces: Vec<_> = self.split(open..end, ',').into_iter().map(|piece| trimmed(self.source, piece)).collect();
        for piece in &pieces {
            self.place(unquoted(self.source, piece.clone()));
            let text = &self.source[piece.clone()];
            // `"label": 3` is allowed as well.
            if has_numbers && !text.is_empty() && !text.contains(['"', ':', ' ']) && number(text).is_none() {
                self.not_a_number(piece.clone());
            }
            if text.is_empty() {
                self.say(Problem::error(open - 1..end + 1, "Something is missing between the commas of this list."));
            }
        }
        Some(pieces)
    }
}
