//! From one word of a diagram to the next, with the Tab key.

use crate::{Diagram, diagram_at, read};
use std::ops::Range;

/// The words after what is selected, or the end of the diagram behind the last ones. `None` if Tab should do what
/// it does everywhere: move a line to the right.
pub fn next_place(note: &str, selection: &Range<usize>) -> Option<Range<usize>> {
    let (diagram, places) = around(note, selection)?;
    let next = places.into_iter().find(|place| place.start > selection.end.max(selection.start));
    // On the next line, so that the diagram is drawn. It is not as long as the cursor touches its source.
    let end = diagram.range.end + usize::from(note[diagram.range.end..].starts_with('\n'));
    Some(next.unwrap_or(end..end))
}

/// The way back.
pub fn previous_place(note: &str, selection: &Range<usize>) -> Option<Range<usize>> {
    let (_, places) = around(note, selection)?;
    places
        .into_iter()
        .rev()
        .find(|place| place.end < selection.start || place.end == selection.start && !place.is_empty())
}

fn around(note: &str, selection: &Range<usize>) -> Option<(Diagram, Vec<Range<usize>>)> {
    if note[selection.clone()].contains('\n') {
        return None;
    }
    let diagram = diagram_at(note, selection.start).filter(|diagram| diagram.is_closed)?;
    // At the start of a line, the space in front of it is meant. In a mindmap it has a meaning.
    let line = note[..selection.start].rsplit('\n').next().unwrap_or_default();
    if selection.is_empty() && line.trim().is_empty() {
        return None;
    }
    let start = diagram.content.start;
    let places = read(&note[diagram.content.clone()]).places;
    Some((diagram, places.into_iter().map(|place| place.start + start..place.end + start).collect()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOTE: &str = "```mermaid\nflowchart TD\n    A[Start] -->|yes| B[The end]\n```\n";

    #[test]
    fn tab_goes_from_word_to_word_and_out() {
        let mut selection = NOTE.find("Start").map(|at| at..at + 5).unwrap();
        let mut seen = Vec::new();
        while let Some(next) = next_place(NOTE, &selection) {
            seen.push(&NOTE[next.clone()]);
            selection = next;
        }
        assert_eq!(seen, ["yes", "The end", ""]);
        assert_eq!(selection.end, NOTE.len(), "on the line behind the diagram");
    }

    #[test]
    fn shift_tab_goes_back() {
        let end = NOTE.find("The end").unwrap();
        let before = previous_place(NOTE, &(end..end + 7)).unwrap();
        assert_eq!(&NOTE[before.clone()], "yes");
        assert_eq!(&NOTE[previous_place(NOTE, &before).unwrap()], "Start");
    }

    #[test]
    fn at_the_start_of_a_line_tab_moves_it() {
        let line = NOTE.find("    A").unwrap();
        assert_eq!(next_place(NOTE, &(line + 4..line + 4)), None);
        assert_eq!(next_place("words", &(2..2)), None);
    }
}
