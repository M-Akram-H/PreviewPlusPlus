//! Ideas around one in the middle. The space in front of a line says what it belongs to.

use super::Reader;
use advice::Problem;

/// Around the words of an idea.
const SHAPES: [(&str, &str); 6] = [("((", "))"), ("))", "(("), ("{{", "}}"), ("[", "]"), (")", "("), ("(", ")")];

impl Reader<'_> {
    pub(super) fn mindmap(&mut self) {
        let lines = self.body();
        let Some(root) = lines.first() else { return };
        for line in &lines {
            if line.text.starts_with("::icon") || line.text.starts_with(":::") {
                continue;
            }
            self.idea(line.range.clone());
        }
        let level = root.indent;
        for line in lines.iter().skip(1).filter(|line| line.indent <= level && !line.text.starts_with(':')) {
            let start = line.range.start - line.indent;
            let message = "Only one idea can be in the middle. Move this one to the right, below what it belongs to.";
            let problem = Problem::error(line.range.clone(), message);
            self.say(problem.fix("Move it", start..line.range.start, " ".repeat(level + 2)));
        }
    }

    /// `id((Words))`, or only words
    fn idea(&mut self, range: std::ops::Range<usize>) {
        let text = &self.source[range.clone()];
        let shape = SHAPES.iter().find_map(|(opening, closing)| {
            let at = text.find(opening)?;
            let is_name = text[..at].chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '-'));
            is_name.then_some((at, *opening, *closing))
        });
        match shape {
            Some((at, opening, closing))
                if text.ends_with(closing) && text.len() >= at + opening.len() + closing.len() =>
            {
                self.place(super::unquoted(self.source, range.start + at + opening.len()..range.end - closing.len()));
            }
            Some((at, opening, closing))
                if matches!(opening, "[" | "((" | "{{")
                    && !text[at..].contains(closing.chars().next().unwrap_or(' ')) =>
            {
                let message = format!("These words are not closed. After “{opening}”, a “{closing}” is missing.");
                self.say(Problem::error(range.clone(), message).fix(
                    format!("Add {closing}"),
                    range.end..range.end,
                    closing,
                ));
            }
            Some(_) => {}
            None => self.place(range),
        }
    }
}
