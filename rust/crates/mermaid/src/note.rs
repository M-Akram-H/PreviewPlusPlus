//! Finds the diagrams of a note.

use std::ops::Range;

/// A block of code that says it is Mermaid.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagram {
    /// With its fences, but without the line break behind them.
    pub range: Range<usize>,
    /// What stands between the fences, with its last line break.
    pub content: Range<usize>,
    /// Whether there is a fence at its end. Otherwise everything that follows belongs to it.
    pub is_closed: bool,
}

/// All of them, in the order of the text.
pub fn diagrams(note: &str) -> Vec<Diagram> {
    let mut found = Vec::new();
    // The fence of the block that is open, where it starts, and whether it is a diagram.
    let mut open: Option<(&str, Range<usize>, bool)> = None;
    let mut start = 0;
    for line in note.split_inclusive('\n') {
        let range = start..start + line.trim_end_matches(['\n', '\r']).len();
        start += line.len();
        let text = line.trim();
        let sign = if text.starts_with('~') { '~' } else { '`' };
        let fence = &text[..text.len() - text.trim_start_matches(sign).len()];
        match &open {
            // In front of a fence there are at most three spaces, unless it belongs to a list.
            None if fence.len() >= 3 => {
                let info = text[fence.len()..].trim();
                let is_diagram = info.split([' ', '{']).next() == Some("mermaid");
                // `` `a` `` on one line is no block.
                if !info.contains('`') {
                    open = Some((fence, range.start..start, is_diagram));
                }
            }
            // At least as many of the same signs, and nothing behind them.
            Some((opening, block, is_diagram)) if fence.starts_with(opening) && text.len() == fence.len() => {
                if *is_diagram {
                    let content = block.end..range.start;
                    found.push(Diagram { range: block.start..range.end, content, is_closed: true });
                }
                open = None;
            }
            _ => {}
        }
    }
    if let Some((_, block, true)) = open {
        let content = block.end.min(note.len())..note.len();
        found.push(Diagram { range: block.start..note.len(), content, is_closed: false });
    }
    found
}

/// The one whose words the cursor is among. On the fences it is in none.
pub fn diagram_at(note: &str, cursor: usize) -> Option<Diagram> {
    // Most notes have none, and this is asked with every key.
    if !note.contains("mermaid") {
        return None;
    }
    diagrams(note).into_iter().find(|diagram| {
        let Range { start, end } = diagram.content;
        start <= cursor && (cursor < end || cursor == end && !diagram.is_closed)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn contents(note: &str) -> Vec<&str> {
        diagrams(note).into_iter().map(|diagram| &note[diagram.content]).collect()
    }

    #[test]
    fn finds_only_blocks_that_say_so() {
        let note = "a\n```mermaid\npie\n```\n```js\n```\n~~~ mermaid\ngantt\n~~~\n`mermaid`\n";
        assert_eq!(contents(note), ["pie\n", "gantt\n"]);
        assert_eq!(contents("````\n```mermaid\npie\n```\n````"), [""; 0], "an example within another block");
        assert_eq!(contents("```mermaid\npie"), ["pie"]);
        assert_eq!(contents("```mermaid"), [""]);
        assert_eq!(contents("- a\n  ```mermaid\n  pie\n  ```"), ["  pie\n"]);
    }

    #[test]
    fn the_cursor_is_in_a_diagram_or_not() {
        let note = "a\n```mermaid\npie\n```\nb";
        let is_in = |cursor| diagram_at(note, cursor).is_some();
        assert!(!is_in(5) && is_in(13) && is_in(16) && !is_in(17) && !is_in(21));
        assert_eq!(diagram_at(note, 13).unwrap().range, 2..20);
    }
}
