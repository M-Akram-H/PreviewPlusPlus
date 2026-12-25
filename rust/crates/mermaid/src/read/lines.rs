//! What a diagram says, without its comments and settings.

use std::ops::Range;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line<'a> {
    /// Without the space around it.
    pub text: &'a str,
    pub range: Range<usize>,
    /// How much space there is in front of it.
    pub indent: usize,
}

impl<'a> Line<'a> {
    /// Its first word, and where the rest starts.
    pub fn word(&self) -> (&'a str, usize) {
        let length = self.text.find(char::is_whitespace).unwrap_or(self.text.len());
        (&self.text[..length], self.range.start + length)
    }

    /// What follows its first word.
    pub fn rest(&self) -> Range<usize> {
        self.word().1..self.range.end
    }
}

pub fn of(source: &str) -> Vec<Line<'_>> {
    let mut lines = Vec::new();
    let mut start = 0;
    // What a longer comment or setting ends with.
    let mut until: Option<&str> = None;
    for whole in source.split('\n') {
        let text = whole.trim();
        let from = start + whole.len() - whole.trim_start().len();
        let line = Line { text, range: from..from + text.len(), indent: from - start };
        start += whole.len() + 1;
        if let Some(end) = until {
            if text.ends_with(end) {
                until = None;
            }
            continue;
        }
        if text.is_empty() {
            continue;
        }
        // `---` before the first line starts settings.
        if text == "---" && source[..line.range.start].trim().is_empty() {
            until = Some("---");
        } else if text.starts_with("%%{") {
            until = (!text.ends_with("}%%")).then_some("}%%");
        } else if text.starts_with("accDescr") && text.ends_with('{') {
            until = Some("}");
        } else if !text.starts_with("%%") && !is_for_readers(text) {
            lines.push(line);
        }
    }
    lines
}

/// Descriptions for people who have diagrams read to them.
fn is_for_readers(text: &str) -> bool {
    ["accTitle", "accDescr"].iter().any(|word| text.strip_prefix(word).is_some_and(|rest| rest.trim().starts_with(':')))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comments_and_settings_are_left_out() {
        let source = "---\ntitle: a\n---\n%% b\n%%{init: {}}%%\n  pie  \n\naccTitle: c\naccDescr {\n d\n}\n  \"e\" : 1";
        let found: Vec<_> = of(source).into_iter().map(|line| (line.text, line.indent)).collect();
        assert_eq!(found, [("pie", 2), ("\"e\" : 1", 2)]);
        let line = &of("a\n  title The end")[1];
        assert_eq!((line.word(), &"a\n  title The end"[line.rest()]), (("title", 9), " The end"));
    }
}
