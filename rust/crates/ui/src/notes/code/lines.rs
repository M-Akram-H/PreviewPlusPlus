//! What is done to whole lines.

use super::indent::space_before;
use crate::notes::{
    editing::Change,
    offsets::{line_end, line_start},
};
use highlight::languages::Language;
use std::{cell::RefCell, ops::Range};

thread_local! {
    /// The line that was copied without being selected.
    static COPIED: RefCell<String> = const { RefCell::new(String::new()) };
}

/// The lines that a selection touches. One that ends at the start of a line does not touch that.
fn lines_of(text: &str, selection: &Range<usize>) -> Range<usize> {
    let ends_line = !selection.is_empty() && text[..selection.end].ends_with('\n');
    let last = if ends_line { selection.end - 1 } else { selection.end };
    line_start(text, selection.start)..line_end(text, last.max(selection.start))
}

/// Ctrl+/: makes the lines a comment, or code again. `None` where a language has no comments.
pub fn toggle_comment(text: &str, selection: Range<usize>, language: &Language) -> Option<Change> {
    let range = lines_of(text, &selection);
    let lines: Vec<&str> = text[range.clone()].split('\n').collect();
    let changed = match language.line_comments.first() {
        Some(sign) => with_signs(&lines, sign.trim_end()),
        None => {
            let (open, close) = language.block_comments.first()?;
            wrapped(&text[range.clone()], open, close)
        }
    };
    let selection = if selection.is_empty() {
        // The cursor stays at the same letter.
        let from_end = range.end - selection.start;
        let cursor = (range.start + changed.len()).saturating_sub(from_end).max(range.start);
        cursor..cursor
    } else {
        range.start..range.start + changed.len()
    };
    Some(Change { range, text: changed, selection })
}

fn with_signs(lines: &[&str], sign: &str) -> String {
    let written = || lines.iter().filter(|line| !line.trim().is_empty());
    let is_comment = written().count() > 0 && written().all(|line| line.trim_start().starts_with(sign));
    // All signs stand below each other.
    let column = written().map(|line| space_before(line).len()).min().unwrap_or(0);
    let changed = lines.iter().map(|line| {
        if line.trim().is_empty() && lines.len() > 1 {
            return (*line).to_owned();
        }
        if !is_comment {
            return format!("{}{sign} {}", &line[..column], &line[column..]);
        }
        let (before, rest) = line.split_at(space_before(line).len());
        let rest = rest.strip_prefix(sign).unwrap_or(rest);
        format!("{before}{}", rest.strip_prefix(' ').unwrap_or(rest))
    });
    changed.collect::<Vec<_>>().join("\n")
}

fn wrapped(lines: &str, open: &str, close: &str) -> String {
    let (before, inner) = lines.split_at(space_before(lines).len());
    let code = inner.trim_end();
    let inside = code.strip_prefix(open).and_then(|code| code.strip_suffix(close));
    let inside =
        inside.map(|code| code.strip_prefix(' ').unwrap_or(code)).map(|code| code.strip_suffix(' ').unwrap_or(code));
    match inside {
        Some(code) => format!("{before}{code}{}", &inner[inner.trim_end().len()..]),
        None => format!("{before}{open} {code} {close}{}", &inner[code.len()..]),
    }
}

/// Ctrl+D: the lines once more, or what is selected within a line.
pub fn duplicate(text: &str, selection: Range<usize>) -> Change {
    let is_part = !selection.is_empty() && !text[selection.clone()].contains('\n');
    if is_part {
        let copy = &text[selection.clone()];
        return Change {
            range: selection.end..selection.end,
            text: copy.to_owned(),
            selection: selection.end..selection.end + copy.len(),
        };
    }
    let range = lines_of(text, &selection);
    let copy = format!("\n{}", &text[range.clone()]);
    let by = copy.len();
    Change { range: range.end..range.end, text: copy, selection: selection.start + by..selection.end + by }
}

/// Alt+↑ and Alt+↓: the lines change places with the one above or below.
pub fn carry(text: &str, selection: Range<usize>, is_down: bool) -> Option<Change> {
    let lines = lines_of(text, &selection);
    let moved = &text[lines.clone()];
    if is_down {
        let next = lines.end + 1..line_end(text, (lines.end < text.len()).then_some(lines.end + 1)?);
        let by = next.len() + 1;
        Some(Change {
            range: lines.start..next.end,
            text: format!("{}\n{moved}", &text[next.clone()]),
            selection: selection.start + by..(selection.end + by).min(text.len()),
        })
    } else {
        let above = line_start(text, lines.start.checked_sub(1)?)..lines.start - 1;
        let by = above.len() + 1;
        Some(Change {
            range: above.start..lines.end,
            text: format!("{moved}\n{}", &text[above.clone()]),
            selection: selection.start - by..selection.end - by,
        })
    }
}

/// Without a selection, copying takes the line with the cursor, up to the start of the next one.
pub fn line_to_copy(text: &str, cursor: usize) -> Range<usize> {
    let range = line_start(text, cursor)..(line_end(text, cursor) + 1).min(text.len());
    COPIED.set(with_break(&text[range.clone()]));
    range
}

/// Such a line goes above the one with the cursor, and does not break it.
pub fn copied_line(text: &str, selection: &Range<usize>, copied: &str) -> Option<Change> {
    let is_line = COPIED.with_borrow(|line| !line.is_empty() && line == copied);
    let start = line_start(text, selection.start);
    (is_line && selection.is_empty()).then(|| Change {
        range: start..start,
        text: copied.to_owned(),
        selection: selection.start + copied.len()..selection.start + copied.len(),
    })
}

pub fn with_break(line: &str) -> String {
    if line.ends_with('\n') { line.to_owned() } else { format!("{line}\n") }
}

/// Home: to the first word of the line, and from there to its start.
pub fn home(text: &str, cursor: usize) -> usize {
    let start = line_start(text, cursor);
    let word = start + space_before(&text[start..line_end(text, cursor)]).len();
    if cursor == word { start } else { word }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::notes::code::tests::{after, language};

    #[test]
    fn lines_become_comments_and_code_again() {
        let toggle =
            |name: &str, text: &str| after(text, |text, range| toggle_comment(text, range, language(name)).unwrap());
        assert_eq!(toggle("py", "    a|b"), "    # a|b");
        assert_eq!(toggle("py", "    # a|b"), "    a|b");
        assert_eq!(toggle("js", "[  a\n\n    b]"), "[  // a\n\n  //   b]");
        assert_eq!(toggle("js", "[  // a\n\n  //   b]"), "[  a\n\n    b]");
        assert_eq!(toggle("js", "[// a\nb]"), "[// // a\n// b]", "one of them is code");
        assert_eq!(toggle("css", "  a: b;|"), "  /* a: b; */|");
        assert_eq!(toggle("html", "[<!-- <p>\n</p> -->]"), "[<p>\n</p>]");
        assert!(toggle_comment("a", 0..0, language("diff")).is_none());
    }

    #[test]
    fn lines_come_twice() {
        assert_eq!(after("a|b\nc", duplicate), "ab\na|b\nc");
        assert_eq!(after("a[b]c", duplicate), "ab[b]c");
        assert_eq!(after("[a\nb]\nc", duplicate), "a\nb\n[a\nb]\nc");
    }

    #[test]
    fn lines_change_places() {
        let down = |text: &str| after(text, |text, range| carry(text, range, true).unwrap());
        let up = |text: &str| after(text, |text, range| carry(text, range, false).unwrap());
        assert_eq!(down("a|\nbc\nd"), "bc\na|\nd");
        assert_eq!(up("bc\na|\nd"), "a|\nbc\nd");
        assert_eq!(up("a\n[b\nc]"), "[b\nc]\na");
        assert_eq!(down("a|\n"), "\na|");
        assert_eq!(carry("a\nb", 0..0, false), None);
        assert_eq!(carry("a\nb", 2..2, true), None);
    }

    #[test]
    fn a_line_is_copied_as_a_whole() {
        let copied = |text: &str, cursor| with_break(&text[line_to_copy(text, cursor)]);
        assert_eq!(copied("ab\ncd\n", 4), "cd\n");
        assert_eq!(after("ab\nx|y", |text, range| copied_line(text, &range, "cd\n").unwrap()), "ab\ncd\nx|y");
        assert!(copied_line("ab", &(0..1), "cd\n").is_none(), "it takes the place of a selection");
        assert_eq!(copied("ab\ncd", 4), "cd\n");
        assert!(copied_line("ab", &(0..0), "other").is_none());
    }

    #[test]
    fn home_is_the_first_word() {
        assert_eq!([6, 4, 0].map(|cursor| home("    abc", cursor)), [4, 0, 4]);
    }
}
