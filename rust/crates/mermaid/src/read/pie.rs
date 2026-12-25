//! A cake and its pieces.

use super::{Reader, lines::Line, number, trimmed};
use advice::Problem;

impl Reader<'_> {
    pub(super) fn pie(&mut self) {
        if let Some(first) = self.lines.first().cloned() {
            self.title(first.rest());
        }
        for line in self.body() {
            match line.word().0 {
                "showData" => {}
                "title" | "title:" => self.title_line(&line),
                _ => self.piece(&line),
            }
        }
    }

    /// `pie showData title Pets`
    fn title(&mut self, range: std::ops::Range<usize>) {
        if let Some(at) = self.source[range.clone()].find("title ") {
            self.place(range.start + at + 6..range.end);
        }
    }

    /// `"Dogs" : 386`
    fn piece(&mut self, line: &Line) {
        let (text, start) = (line.text, line.range.start);
        let colon = text.rfind(':');
        let label = trimmed(self.source, start..start + colon.unwrap_or(text.len()));
        let words = &self.source[label.clone()];
        let is_quoted = words.len() > 1
            && (words.starts_with('"') && words.ends_with('"') || words.starts_with('\'') && words.ends_with('\''));
        let Some(colon) = colon else {
            // `"Dogs" 386`
            let (end, value) = text.rsplit_once(' ').unwrap_or((text, ""));
            let at = start + end.trim_end().len();
            let message = "A piece has a name in quotes, a “:” and a number, as in “\"Dogs\" : 3”.";
            let problem = Problem::error(line.range.clone(), message);
            let is_name = end.trim_end().starts_with('"') && end.trim_end().ends_with('"') && end.trim_end().len() > 1;
            let problem = match number(value) {
                Some(_) if is_name => problem.fix("Add :", at..at, " :"),
                None if text.len() > 1 && text.starts_with('"') && text.ends_with('"') => {
                    problem.fix("Add a number", line.range.end..line.range.end, " : 1")
                }
                _ => problem,
            };
            return self.say(problem);
        };
        if is_quoted {
            self.place(label.start + 1..label.end - 1);
        } else {
            self.place(label.clone());
            let quoted = format!("\"{}\"", words.trim_matches('"').replace('"', "'"));
            let problem = Problem::error(label.clone(), "The name of a piece needs quotes around it.");
            self.say(problem.fix("Add quotes", label, quoted));
        }
        let value = trimmed(self.source, start + colon + 1..line.range.end);
        let digits = &self.source[value.clone()];
        self.place(value.clone());
        let range = if value.is_empty() { start + colon..start + colon + 1 } else { value.clone() };
        match number(digits) {
            Some(known) if known < 0.0 => {
                self.say(Problem::error(range.clone(), "A piece cannot be smaller than nothing.").fix(
                    "Remove the minus",
                    range,
                    &digits[1..],
                ));
            }
            Some(_) => {}
            None if digits.is_empty() => {
                self.say(Problem::error(range.clone(), "How large is this piece? Write a number.").fix(
                    "Add a number",
                    range.end..range.end,
                    " 1",
                ));
            }
            None => self.not_a_number(range),
        }
    }

    /// For something that has to be one. Says how to write it, if that is clear.
    pub(super) fn not_a_number(&mut self, range: std::ops::Range<usize>) {
        let text = &self.source[range.clone()];
        let plain = text.trim_matches(['%', '€', '$', ' ', ',', ';', '"']).replace(',', ".");
        let problem = Problem::error(
            range.clone(),
            format!("“{text}” is not a number as Mermaid writes them, such as 12 or 0.5."),
        );
        self.say(if number(&plain).is_some() { problem.fix(format!("Write {plain}"), range, plain) } else { problem });
    }
}
