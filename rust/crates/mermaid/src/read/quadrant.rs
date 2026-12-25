//! Things in a square, by two of their sides.

use super::{Reader, lines::Line, number, trimmed, unquoted};
use advice::Problem;
use std::ops::Range;

impl Reader<'_> {
    pub(super) fn quadrant(&mut self) {
        for line in self.body() {
            match line.word().0 {
                "title" | "title:" => self.title_line(&line),
                "quadrant-1" | "quadrant-2" | "quadrant-3" | "quadrant-4" => self.place(line.rest()),
                "x-axis" | "y-axis" => {
                    let rest = line.rest();
                    match self.source[rest.clone()].find("-->") {
                        Some(at) => {
                            self.place(unquoted(self.source, rest.start..rest.start + at));
                            self.place(unquoted(self.source, rest.start + at + 3..rest.end));
                        }
                        None => self.place(unquoted(self.source, rest)),
                    }
                }
                "classDef" => {}
                _ => self.point(&line),
            }
        }
    }

    /// `Campaign A: [0.3, 0.6]`
    fn point(&mut self, line: &Line) {
        let (text, start, end) = (line.text, line.range.start, line.range.end);
        let Some(colon) = text.rfind(": [").or_else(|| text.rfind(":[")) else { return self.no_place(line) };
        let name = &text[..colon];
        self.place(unquoted(self.source, start..start + name.find(":::").unwrap_or(colon)));
        let inside = start + colon + text[colon..].find('[').unwrap_or_default() + 1;
        let Some(closing) = self.source[inside..end].find(']').map(|length| inside + length) else {
            let problem = Problem::error(inside - 1..end, "This place is not closed. A “]” is missing.");
            return self.say(problem.fix("Add ]", end..end, "]"));
        };
        let pieces: Vec<_> =
            self.split(inside..closing, ',').into_iter().map(|piece| trimmed(self.source, piece)).collect();
        if pieces.len() != 2 || pieces.iter().any(Range::is_empty) {
            let message = "A place has two numbers: how far to the right, and how far up.";
            return self.say(Problem::error(inside - 1..closing + 1, message));
        }
        for piece in pieces {
            self.place(piece.clone());
            match number(&self.source[piece.clone()]) {
                Some(known) if (0.0..=1.0).contains(&known) => {}
                Some(known) => {
                    // Whoever writes 30 means 30 of 100.
                    let near = if known > 1.0 && known <= 100.0 { known / 100.0 } else { f64::from(known > 0.0) };
                    self.write_instead(piece, "The numbers go from 0 to 1. One half is 0.5.", &near.to_string());
                }
                None => self.not_a_number(piece),
            }
        }
    }

    fn no_place(&mut self, line: &Line) {
        let (text, start, end) = (line.text, line.range.start, line.range.end);
        let message = "Each thing has a place from 0 to 1 to the right and upwards, as in “Tea: [0.3, 0.8]”.";
        let problem = Problem::error(line.range.clone(), message);
        self.say(match (text.find('['), text.rfind(':')) {
            // `Tea [0.3, 0.8]`
            (Some(at), None) => {
                let at = start + text[..at].trim_end().len();
                problem.fix("Add :", at..at, ":")
            }
            // `Tea: 0.3, 0.8`
            (None, Some(colon)) if text[colon + 1..].split(',').count() == 2 => {
                let place = trimmed(self.source, start + colon + 1..end);
                let list = format!("[{}]", self.source[place.clone()].trim_matches(['(', ')']));
                problem.fix("Add brackets", place, list)
            }
            (None, None) => problem.fix("Add a place", end..end, ": [0.5, 0.5]"),
            _ => problem,
        });
    }
}
