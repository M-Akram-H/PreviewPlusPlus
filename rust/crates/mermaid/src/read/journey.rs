//! What somebody goes through, and how they feel about it.

use super::{Reader, lines::Line, number, trimmed};
use advice::Problem;

impl Reader<'_> {
    pub(super) fn journey(&mut self) {
        for line in self.body() {
            match line.word().0 {
                "title" | "section" => self.place(line.rest()),
                _ => self.step(&line),
            }
        }
    }

    /// `Make tea: 5: Me, Cat`
    fn step(&mut self, line: &Line) {
        let pieces = self.split(line.range.clone(), ':');
        self.place(pieces[0].clone());
        let Some(score) = pieces.get(1).map(|piece| trimmed(self.source, piece.clone())) else {
            let message = "Behind each step comes how it feels, from 1 to 5, and who does it, as in “Make tea: 5: Me”.";
            let end = line.range.end;
            return self.say(Problem::error(line.range.clone(), message).fix("Add : 3: Me", end..end, ": 3: Me"));
        };
        self.place(score.clone());
        match number(&self.source[score.clone()]) {
            Some(known) if !(1.0..=5.0).contains(&known) => {
                let near = if known < 1.0 { "1" } else { "5" };
                let message = "How it feels goes from 1, very bad, to 5, very good.";
                self.say(Problem::hint(score.clone(), message).fix(format!("Write {near}"), score, near));
            }
            Some(_) => {}
            None if score.is_empty() => {
                self.say(Problem::hint(
                    line.range.clone(),
                    "How does this feel? Write a number from 1 to 5 behind the “:”.",
                ));
            }
            None => {
                let message =
                    format!("“{}” should be a number from 1, very bad, to 5, very good.", &self.source[score.clone()]);
                self.say(Problem::hint(score, message));
            }
        }
        for who in pieces.get(2).map(|piece| self.split(piece.clone(), ',')).unwrap_or_default() {
            self.place(who);
        }
    }
}
