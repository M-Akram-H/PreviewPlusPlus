//! Colours for the source of a diagram: what Mermaid knows, and what one writes oneself.

use crate::read;
use highlight::{Span, Token};

/// Words that mean something at the start of a line.
const KEYWORDS: [&str; 56] = [
    "accDescr",
    "accTitle",
    "activate",
    "actor",
    "alt",
    "and",
    "autonumber",
    "axisFormat",
    "bar",
    "box",
    "branch",
    "break",
    "checkout",
    "class",
    "classDef",
    "click",
    "commit",
    "create",
    "critical",
    "dateFormat",
    "deactivate",
    "destroy",
    "direction",
    "else",
    "end",
    "excludes",
    "line",
    "linkStyle",
    "loop",
    "merge",
    "namespace",
    "note",
    "Note",
    "opt",
    "option",
    "par",
    "participant",
    "quadrant-1",
    "quadrant-2",
    "quadrant-3",
    "quadrant-4",
    "rect",
    "section",
    "showData",
    "state",
    "style",
    "subgraph",
    "switch",
    "tickInterval",
    "title",
    "todayMarker",
    "weekend",
    "x-axis",
    "y-axis",
    "cherry-pick",
    "includes",
];

/// In the order of the text.
pub fn colors(source: &str) -> Vec<Span> {
    let mut spans: Vec<Span> = read(source).places.into_iter().map(|place| (place, Token::Text)).collect();
    let mut start = 0;
    let mut has_begun = false;
    for line in source.split('\n') {
        let from = start + line.len() - line.trim_start().len();
        let text = line.trim();
        start += line.len() + 1;
        let word = text.split(char::is_whitespace).next().unwrap_or_default().trim_end_matches([':', ';']);
        if text.starts_with("%%") {
            spans.push((from..from + text.len(), Token::Comment));
        } else if !text.is_empty() && (!has_begun || KEYWORDS.contains(&word)) {
            has_begun = true;
            // `end[Words]` is a mistake, and `commit` can be the whole line.
            spans.push((from..from + word.len(), Token::Keyword));
        }
    }
    spans.sort_by_key(|(range, _)| (range.start, range.end));
    spans.dedup_by(|next, before| next.0.start < before.0.end);
    spans
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_one_writes_looks_different() {
        let source = "flowchart TD\n  %% note\n  A[Start and end] --> B\n  style A fill:red";
        let found: Vec<_> = colors(source).into_iter().map(|(range, token)| (&source[range], token)).collect();
        assert_eq!(
            found,
            [
                ("flowchart", Token::Keyword),
                ("%% note", Token::Comment),
                ("Start and end", Token::Text),
                ("B", Token::Text),
                ("style", Token::Keyword)
            ]
        );
    }
}
