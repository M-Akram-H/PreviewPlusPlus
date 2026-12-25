//! Reads a diagram and says what is wrong with it.
//!
//! * `lines` puts comments and settings aside, `start` reads the first line, which says what it is.
//! * There is one file for each kind of diagram that can be checked.
//! * `scan` goes through a line, `names` notices two ways to write one name.
//!
//! What is not understood is not judged. Mermaid can do more than anybody needs, and a helper that is wrong is
//! worse than one that is silent. `data/compare.html` finds out how often that happens.

mod chart;
mod class;
mod entities;
mod flowchart;
mod gantt;
mod git;
mod journey;
mod lines;
mod mindmap;
mod names;
mod note;
mod pie;
mod quadrant;
mod scan;
mod sequence;
mod start;
mod state;
mod timeline;

pub use note::{Verdict, check_note};

use crate::Kind;
use advice::{Problem, Severity};
use lines::Line;
use std::ops::Range;

/// Something that a diagram is about: a step, a person, a table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Name {
    pub text: String,
    /// Where it is mentioned.
    pub range: Range<usize>,
}

/// What a diagram consists of, as far as the editor needs to know.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reading {
    pub kind: Option<Kind>,
    /// In the order of the text.
    pub problems: Vec<Problem>,
    /// The words that one writes, without the signs around them. In the order of the text, and none inside
    /// another.
    pub places: Vec<Range<usize>>,
    /// Every mention, in the order of the text.
    pub names: Vec<Name>,
}

impl Reading {
    pub fn errors(&self) -> impl Iterator<Item = &Problem> {
        self.problems.iter().filter(|problem| problem.severity == Severity::Error)
    }
}

/// Reads Mermaid without the fences around it.
pub fn read(source: &str) -> Reading {
    let mut reader = Reader { source, lines: lines::of(source), is_certain: true, out: Reading::default() };
    let Some(kind) = reader.start() else { return reader.out };
    reader.out.kind = Some(kind);
    match kind {
        Kind::Flowchart => reader.flowchart(),
        Kind::Sequence => reader.sequence(),
        Kind::Class => reader.classes(),
        Kind::State => reader.states(),
        Kind::Entities => reader.entities(),
        Kind::Gantt => reader.gantt(),
        Kind::Pie => reader.pie(),
        Kind::Mindmap => reader.mindmap(),
        Kind::Timeline => reader.timeline(),
        Kind::Git => reader.git(),
        Kind::Journey => reader.journey(),
        Kind::Quadrant => reader.quadrant(),
        Kind::Chart => reader.chart(),
        Kind::Other => {}
    }
    let mut out = reader.out;
    if matches!(kind, Kind::Flowchart | Kind::Sequence | Kind::Class | Kind::State | Kind::Entities) {
        names::look_for_twins(&out.names, &mut out.problems);
    }
    out.problems.sort_by_key(|problem| (problem.range.start, problem.severity, problem.range.end));
    out.problems.dedup();
    out.places.sort_by_key(|place| (place.start, place.end));
    out.places.dedup_by(|next, before| next.start < before.end);
    out
}

struct Reader<'a> {
    source: &'a str,
    /// Those that say something.
    lines: Vec<Line<'a>>,
    /// Off once a line was found that may have opened or closed something.
    is_certain: bool,
    out: Reading,
}

impl<'a> Reader<'a> {
    /// The lines after the first one.
    fn body(&self) -> Vec<Line<'a>> {
        self.lines.get(1..).unwrap_or_default().to_vec()
    }

    fn say(&mut self, problem: Problem) {
        self.out.problems.push(problem);
    }

    fn place(&mut self, range: Range<usize>) {
        let range = trimmed(self.source, range);
        if !range.is_empty() {
            self.out.places.push(range);
        }
    }

    fn name(&mut self, range: Range<usize>) {
        let range = trimmed(self.source, range);
        if !range.is_empty() {
            self.out.names.push(Name { text: self.source[range.clone()].to_owned(), range });
        }
    }

    /// What follows `title`. A colon is not needed, and some diagrams show it or do not know it.
    fn title_line(&mut self, line: &Line) {
        if line.word().0 == "title:" {
            let colon = line.range.start + 5;
            let message = "There is no “:” behind “title”.";
            self.say(Problem::error(colon..colon + 1, message).fix("Remove it", colon..colon + 1, ""));
        }
        self.place(unquoted(self.source, line.rest()));
    }

    /// For something that has to be closed by a line of its own, and never is.
    fn never_closed(&mut self, opening: Range<usize>, what: &str, closing: &str) {
        if !self.is_certain {
            return;
        }
        let end = self.source.trim_end().len();
        let indent = self.lines.iter().find(|line| line.range.contains(&opening.start)).map_or(0, |line| line.indent);
        let text = format!("\n{}{closing}", " ".repeat(indent));
        self.say(
            Problem::error(
                opening,
                format!("{what} never ends. It needs a line with “{closing}” after what belongs to it."),
            )
            .fix(format!("Add {closing}"), end..end, text),
        );
    }

    /// For signs that nobody meant to write, or that got there from the line before.
    fn does_not_belong(&mut self, range: Range<usize>) {
        let message = format!("“{}” does not belong here.", &self.source[range.clone()]);
        self.say(Problem::error(range.clone(), message).fix("Remove it", range, ""));
    }

    /// Notices a sign in front of a line that would make sense without it, and says so.
    fn starts_astray(&mut self, line: &Line, is_known: impl Fn(&str) -> bool) -> bool {
        let rest = line.text.trim_start_matches(|c: char| c.is_ascii_punctuation());
        let sign = line.text.len() - rest.len();
        let word = rest.trim_start().split(|c: char| !c.is_alphanumeric() && c != '-').next().unwrap_or_default();
        let is_astray = sign > 0 && sign <= 2 && is_known(word);
        if is_astray {
            self.does_not_belong(line.range.start..line.range.start + sign);
            self.is_certain = false;
        }
        is_astray
    }

    /// For something that has to be `right`, whatever is there now.
    fn write_instead(&mut self, range: Range<usize>, message: impl Into<String>, right: &str) {
        self.say(Problem::error(range.clone(), message).fix(format!("Write {right}"), range, right));
    }

    /// For a closing line that nothing was opened for.
    fn nothing_to_close(&mut self, line: &Line, message: &str) {
        if !self.is_certain {
            return;
        }
        let start = self.source[..line.range.start].rfind('\n').unwrap_or(0);
        self.say(Problem::error(line.range.clone(), message).fix("Remove it", start..line.range.end, ""));
    }
}

/// Without the space around it.
fn trimmed(source: &str, range: Range<usize>) -> Range<usize> {
    let text = &source[range.clone()];
    let start = range.start + text.len() - text.trim_start().len();
    start..start + text.trim().len()
}

/// Without the quotes around it, if there are any.
fn unquoted(source: &str, range: Range<usize>) -> Range<usize> {
    let range = trimmed(source, range);
    let text = &source[range.clone()];
    if text.len() >= 2 && text.starts_with('"') && text.ends_with('"') { range.start + 1..range.end - 1 } else { range }
}

/// The number that a whole text is.
fn number(text: &str) -> Option<f64> {
    let is_plain = text.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | '-' | '+'));
    text.parse().ok().filter(|_| is_plain)
}

#[cfg(test)]
mod tests;
