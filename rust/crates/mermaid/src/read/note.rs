//! All diagrams of a note.

use super::{lines, read};
use crate::diagrams;
use advice::{Problem, Severity};
use std::ops::Range;

/// What Mermaid itself says about a diagram. It is always right, but hard to understand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Fine,
    /// It gave up at this line, which it counts from 1 and without comments. It does not always say where.
    Wrong(Option<usize>),
}

/// What is wrong with the diagrams of a note, in the order of the text. `verdict` is what Mermaid says about one,
/// as far as that is known already.
pub fn check_note(note: &str, verdict: impl Fn(&str) -> Option<Verdict>) -> Vec<Problem> {
    if !note.contains("mermaid") {
        return Vec::new();
    }
    // Without its end, a diagram is still being written, and everything after it looks wrong.
    let whole = diagrams(note).into_iter().filter(|diagram| diagram.is_closed);
    whole
        .flat_map(|diagram| {
            let source = &note[diagram.content.clone()];
            let problems = agreed(source, read(source).problems, verdict(source));
            problems.into_iter().map(move |problem| problem.shifted(diagram.content.start))
        })
        .collect()
}

/// What this crate has found, unless Mermaid knows better.
fn agreed(source: &str, mut problems: Vec<Problem>, verdict: Option<Verdict>) -> Vec<Problem> {
    let is_error = |problem: &Problem| problem.severity == Severity::Error;
    match verdict {
        Some(Verdict::Fine) => problems.retain(|problem| !is_error(problem)),
        Some(Verdict::Wrong(line)) if !problems.iter().any(|problem| problem.severity != Severity::Hint) => {
            let message = if line.is_some() {
                "Mermaid does not understand this line. Something in it is wrong, or the line before it is not finished."
            } else {
                "Mermaid cannot draw this diagram. Something in it may be about a thing that is not there."
            };
            let range = line_of(source, line);
            let at = problems.partition_point(|problem| problem.range.start <= range.start);
            problems.insert(at, Problem::error(range, message));
        }
        _ => {}
    }
    problems
}

/// Where a line is that Mermaid has counted. If something is missing at the end, it is behind the last one.
fn line_of(source: &str, number: Option<usize>) -> Range<usize> {
    let first = lines::of(source).first().map_or(0, |line| line.range.start);
    let mut start = 0;
    let mut counted = Vec::new();
    for line in source.split('\n') {
        let from = start + line.len() - line.trim_start().len();
        let range = from..start + line.trim_end().len().max(from - start);
        start += line.len() + 1;
        // Mermaid takes out comments and settings before it counts.
        let is_comment = line.trim_start().starts_with("%%") && !line.trim_start().starts_with("%%{");
        if range.start >= first && !is_comment {
            counted.push(range);
        }
    }
    let wanted = number.unwrap_or(1).saturating_sub(1).min(counted.len().saturating_sub(1));
    let before = counted.iter().take(wanted + 1).rev().find(|range| !range.is_empty());
    before.or(counted.iter().find(|range| !range.is_empty())).cloned().unwrap_or(0..source.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOTE: &str = "Words\n```mermaid\nflowchart LT\nA --> B\n```\n";

    #[test]
    fn problems_are_where_they_are_in_the_note() {
        let problems = check_note(NOTE, |_| None);
        let [problem] = &problems[..] else { panic!("{problems:?}") };
        assert_eq!(&NOTE[problem.range.clone()], "LT");
        assert_eq!(&NOTE[problem.fix.as_ref().unwrap().range.clone()], "LT");
        assert_eq!(check_note("```mermaid\nflowchart LT\n", |_| None), []);
    }

    #[test]
    fn mermaid_has_the_last_word() {
        assert_eq!(check_note(NOTE, |_| Some(Verdict::Fine)), []);
        assert_eq!(check_note(NOTE, |_| Some(Verdict::Wrong(Some(2)))).len(), 1, "it is explained already");

        let strange = "```mermaid\n%% a comment\nflowchart LR\nA --> B\n%% another\nstyle A nothing\n```";
        let problems = check_note(strange, |_| Some(Verdict::Wrong(Some(3))));
        assert_eq!(&strange[problems[0].range.clone()], "style A nothing");
        let problems = check_note(strange, |_| Some(Verdict::Wrong(Some(9))));
        assert_eq!(&strange[problems[0].range.clone()], "style A nothing", "it notices only at the end");
    }
}
