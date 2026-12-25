//! How far lines are moved to the right, and with what.

use crate::notes::{
    editing::Change,
    offsets::{line_end, line_start},
};
use highlight::{
    Token,
    code::spans_in,
    languages::{Kind, Language},
};
use std::ops::Range;

/// A tab is as wide as this many letters (`tab-size` in 60-editor.css).
const TAB_WIDTH: usize = 4;
/// So many lines say how a file is indented.
const MAX_LINES: usize = 2000;

/// One step of indentation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Indent {
    Tabs,
    Spaces(usize),
}

impl Indent {
    /// What the file already uses, or else what is usual in its language.
    pub fn of(text: &str, language: &Language) -> Self {
        let (mut tabs, mut spaces) = (0, 0);
        // How often a line is so much further to the right than the one before.
        let mut steps = [0_usize; 9];
        let mut before = 0;
        for line in text.lines().take(MAX_LINES).filter(|line| !line.trim().is_empty()) {
            if line.starts_with('\t') {
                tabs += 1;
                continue;
            }
            let width = line.len() - line.trim_start_matches(' ').len();
            // One space is the edge of a comment such as this: `/*\n * a`
            spaces += usize::from(width > 1);
            let step = width.abs_diff(before);
            if (2..steps.len()).contains(&step) {
                steps[step] += 1;
            }
            before = width;
        }
        if tabs > spaces || tabs == spaces && language.uses_tabs {
            return Self::Tabs;
        }
        let most = (2..steps.len()).rev().max_by_key(|step| steps[*step]).filter(|step| steps[*step] > 0);
        Self::Spaces(most.unwrap_or(language.indent))
    }

    pub fn text(self) -> String {
        match self {
            Self::Tabs => "\t".to_owned(),
            Self::Spaces(count) => " ".repeat(count),
        }
    }

    /// "Spaces: 4"
    pub fn label(self) -> String {
        match self {
            Self::Tabs => "Tabs".to_owned(),
            Self::Spaces(count) => format!("Spaces: {count}"),
        }
    }

    /// `line` without one step.
    fn without(self, line: &str) -> &str {
        let most = if let Self::Spaces(count) = self { count } else { TAB_WIDTH };
        let spaces = line.len() - line.trim_start_matches(' ').len();
        line.strip_prefix('\t').unwrap_or(&line[spaces.min(most)..])
    }
}

pub fn space_before(line: &str) -> &str {
    &line[..line.len() - line.trim_start_matches([' ', '\t']).len()]
}

/// How far to the right the end of `line` is.
fn width(line: &str) -> usize {
    line.chars().fold(0, |width, char| if char == '\t' { (width / TAB_WIDTH + 1) * TAB_WIDTH } else { width + 1 })
}

/// Tab and Shift+Tab: whole lines move, and without a selection the cursor goes to the next step.
pub fn shift(text: &str, selection: Range<usize>, indent: Indent, is_back: bool) -> Change {
    let start = line_start(text, selection.start);
    if selection.is_empty() && !is_back {
        let added = match indent {
            Indent::Tabs => "\t".to_owned(),
            Indent::Spaces(count) => " ".repeat(count - width(&text[start..selection.start]) % count),
        };
        return Change::insert(selection, &added);
    }
    // A selection that ends at the start of a line does not touch it.
    let last =
        if selection.len() > 1 && text[..selection.end].ends_with('\n') { selection.end - 1 } else { selection.end };
    let range = start..line_end(text, last);
    let lines = text[range.clone()].split('\n').map(|line| match (is_back, line.trim().is_empty()) {
        (true, _) => indent.without(line).to_owned(),
        // Nothing would be behind it.
        (false, true) => line.to_owned(),
        (false, false) => format!("{}{line}", indent.text()),
    });
    let lines: Vec<String> = lines.collect();
    let first = lines[0].len();
    let shifted = lines.join("\n");
    let length = shifted.len();
    let selection = if selection.is_empty() {
        let moved = (selection.start + first).saturating_sub(line_end(text, start) - start).max(start);
        moved..moved
    } else {
        // What was selected stays selected, so that it can move once more.
        start..start + length + (selection.end - last)
    };
    Change { range, text: shifted, selection }
}

/// Enter: the next line starts below this one, or a step further to the right.
pub fn new_line(text: &str, selection: Range<usize>, language: &Language, indent: Indent) -> Change {
    let start = line_start(text, selection.start);
    let line = &text[start..selection.start];
    let behind = &text[selection.end..line_end(text, selection.end)];
    let mut before = space_before(line).to_owned();
    if line.len() == before.len() {
        // A line without words keeps nothing of its indentation.
        let start = if behind.trim().is_empty() { start } else { selection.start };
        return Change::insert(start..selection.end, &format!("\n{before}"));
    }
    let line = line.trim_start_matches([' ', '\t']);
    let mut from = selection.start;
    let mut moved = String::new();
    if closes(&text[..start], line, &before) {
        // `else:` belongs under its `if`.
        before = indent.without(&before).to_owned();
        (from, moved) = (start, format!("{before}{line}"));
    }
    let code = without_comment(language, line);
    let end = selection.end + (behind.len() - behind.trim_start_matches([' ', '\t']).len());
    let behind = behind.trim_start_matches([' ', '\t']);
    let deeper = format!("{before}{}", indent.text());
    if !opens(language, code) {
        let after = if language.label == "Python" && leaves(code) { indent.without(&before) } else { &before };
        return Change::insert(from..end, &format!("{moved}\n{after}"));
    }
    let new = format!("{moved}\n{deeper}");
    let cursor = from + new.len();
    let is_between = behind.starts_with(['}', ')', ']']) || language.kind == Kind::Markup && behind.starts_with("</");
    // What closes the bracket gets a line of its own.
    let new = if is_between { format!("{new}\n{before}") } else { new };
    Change { range: from..end, text: new, selection: cursor..cursor }
}

fn without_comment<'a>(language: &Language, line: &'a str) -> &'a str {
    match spans_in(language, line).last() {
        Some((range, Token::Comment)) if range.end == line.len() => line[..range.start].trim_end(),
        _ => line.trim_end(),
    }
}

/// Whether the line after this one is further to the right.
fn opens(language: &Language, line: &str) -> bool {
    match language.kind {
        Kind::Plain | Kind::Diff => return false,
        Kind::Markup => return opens_tag(line),
        _ => {}
    }
    let is_word = |char: char| char.is_alphanumeric() || char == '_';
    let ends =
        |end: &&str| line.strip_suffix(end).is_some_and(|rest| !end.starts_with(is_word) || !rest.ends_with(is_word));
    let begins = |start: &&str| {
        let rest =
            line.get(..start.len()).filter(|begin| begin.eq_ignore_ascii_case(start)).map(|_| &line[start.len()..]);
        rest.is_some_and(|rest| !rest.starts_with(is_word) && !rest.contains(" end") && !rest.contains(" then "))
    };
    line.ends_with(['{', '(', '[']) || language.opens.iter().any(ends) || language.starts.iter().any(begins)
}

/// `<ul>`, but not `<br>` or `<li>a</li>`
fn opens_tag(line: &str) -> bool {
    const EMPTY: [&str; 14] =
        ["area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source", "track", "wbr"];
    let Some(tag) = line.rfind('<').map(|start| &line[start + 1..]).filter(|tag| tag.ends_with('>')) else {
        return line.ends_with(['{', '(', '[']);
    };
    let name = tag.split(|char: char| char.is_whitespace() || char == '>').next().unwrap_or_default();
    name.starts_with(|char: char| char.is_ascii_alphabetic())
        && !tag.ends_with("/>")
        && !EMPTY.contains(&name.to_ascii_lowercase().as_str())
}

/// Nothing after it is ever reached.
fn leaves(line: &str) -> bool {
    let word = line.split(|char: char| !char.is_alphanumeric()).next().unwrap_or_default();
    matches!(word, "return" | "pass" | "break" | "continue" | "raise")
}

/// What goes on with a block, or ends it.
const MIDDLES: [&str; 11] =
    ["else", "elif", "elsif", "elseif", "except", "catch", "rescue", "ensure", "finally", "when", "until"];
const ENDS: [&str; 11] =
    ["end", "fi", "done", "esac", "endif", "endfor", "endwhile", "endfunction", "next", "wend", "loop"];
const BEGINNINGS: [&str; 8] = ["if", "for", "while", "try", "case", "unless", "with", "do"];

/// Whether `line` ends the lines above it, but was written as if it were one of them.
fn closes(above: &str, line: &str, before: &str) -> bool {
    let first = |line: &str| {
        let line = line.trim_start().to_ascii_lowercase();
        line.split(|char: char| !char.is_alphanumeric() && char != '_').next().unwrap_or_default().to_owned()
    };
    let word = first(line);
    let (is_middle, is_end) = (MIDDLES.contains(&word.as_str()), ENDS.contains(&word.as_str()));
    // `end = 5` and `next()` mean something else.
    let rest = line[word.len()..].trim_start();
    if before.is_empty() || !is_middle && !is_end || rest.starts_with(['=', '(', '.', '[']) && is_end {
        return false;
    }
    let Some(last) = above.lines().rev().find(|line| !line.trim().is_empty()) else { return false };
    let word = first(last);
    let is_beside = space_before(last) == before;
    is_beside && !(is_middle && (MIDDLES.contains(&word.as_str()) || BEGINNINGS.contains(&word.as_str())))
}

/// Backspace in front of the first word takes a whole step away.
pub fn step_back(text: &str, cursor: usize, indent: Indent) -> Option<Change> {
    let Indent::Spaces(count) = indent else { return None };
    let line = &text[line_start(text, cursor)..cursor];
    let is_space = !line.is_empty() && line.chars().all(|char| char == ' ');
    let length = (line.len() + count - 1) % count + 1;
    is_space.then(|| Change::insert(cursor - length..cursor, ""))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::notes::code::tests::{after, language};

    #[test]
    fn a_file_says_how_it_is_indented() {
        let of = |text: &str, name: &str| Indent::of(text, language(name));
        assert_eq!(of("", "py"), Indent::Spaces(4));
        assert_eq!(of("", "go"), Indent::Tabs);
        assert_eq!(of("", "yaml"), Indent::Spaces(2));
        assert_eq!(of("def a():\n  b\n  if c:\n    d\ne", "py"), Indent::Spaces(2));
        assert_eq!(of("a {\n\tb\n\tc\n    d\n}", "c"), Indent::Tabs);
        assert_eq!(of("/**\n * a\n * b\n */\nint a() {\n    b;\n}", "c"), Indent::Spaces(4));
        assert_eq!(of("a\n        b\n    c\n        d", "c"), Indent::Spaces(4), "a deep line is the exception");
    }

    #[test]
    fn enter_keeps_the_indentation() {
        let enter = |text: &str, name: &str| {
            after(text, |text, range| new_line(text, range, language(name), Indent::Spaces(4)))
        };
        assert_eq!(enter("    a|", "py"), "    a\n    |");
        assert_eq!(enter("    a| b", "py"), "    a\n    |b");
        assert_eq!(enter("    |", "py"), "\n    |", "no spaces stay behind");
        assert_eq!(enter("  |a", "py"), "  \n  |a");
        assert_eq!(enter("x(|", "text"), "x(\n|");
    }

    #[test]
    fn enter_goes_further_into_a_block() {
        let enter = |text: &str, name: &str| {
            after(text, |text, range| new_line(text, range, language(name), Indent::Spaces(4)))
        };
        assert_eq!(enter("def a():|", "py"), "def a():\n    |");
        assert_eq!(enter("if a:  # why: b|", "py"), "if a:  # why: b\n    |");
        assert_eq!(enter("  f() {|}", "js"), "  f() {\n      |\n  }");
        assert_eq!(enter("if [ a ]; then|", "sh"), "if [ a ]; then\n    |");
        assert_eq!(enter("def grow|", "rb"), "def grow\n    |");
        assert_eq!(enter("undo|", "rb"), "undo\n|", "not every `do`");
        assert_eq!(enter("<ul>|</ul>", "html"), "<ul>\n    |\n</ul>");
        assert_eq!(enter("<li>a</li>|", "html"), "<li>a</li>\n|");
        assert_eq!(enter("<br>|", "html"), "<br>\n|");
    }

    #[test]
    fn enter_comes_back_out_of_a_block() {
        let enter = |text: &str, name: &str| {
            after(text, |text, range| new_line(text, range, language(name), Indent::Spaces(4)))
        };
        assert_eq!(enter("if a:\n    b\n    else:|", "py"), "if a:\n    b\nelse:\n    |");
        assert_eq!(enter("if a:\n    b\nelse:|", "py"), "if a:\n    b\nelse:\n    |");
        assert_eq!(enter("    if a: b\n    else:|", "py"), "    if a: b\n    else:\n        |");
        assert_eq!(enter("def a():\n    return 1|", "py"), "def a():\n    return 1\n|");
        assert_eq!(enter("def a\n    b\n    end|", "rb"), "def a\n    b\nend\n|");
        assert_eq!(enter("def a\n    b\n    end = 1|", "rb"), "def a\n    b\n    end = 1\n    |");
    }

    #[test]
    fn tab_goes_to_the_next_step() {
        let tab = |text: &str, indent| after(text, |text, range| shift(text, range, indent, false));
        assert_eq!(tab("|a", Indent::Spaces(4)), "    |a");
        assert_eq!(tab("ab|", Indent::Spaces(4)), "ab  |");
        assert_eq!(tab("a|", Indent::Tabs), "a\t|");
        assert_eq!(tab("[a\n\n  b]", Indent::Spaces(2)), "[  a\n\n    b]");
        assert_eq!(tab("[a\n]b", Indent::Spaces(2)), "[  a\n]b");
    }

    #[test]
    fn shift_and_tab_go_back() {
        let back = |text: &str, indent| after(text, |text, range| shift(text, range, indent, true));
        assert_eq!(back("      a|", Indent::Spaces(4)), "  a|");
        assert_eq!(back("\ta|\n\tb", Indent::Tabs), "a|\n\tb");
        assert_eq!(back("[    a\n  b\nc]", Indent::Spaces(4)), "[a\nb\nc]");
        assert_eq!(back("  |  a", Indent::Spaces(4)), "|a");
    }

    #[test]
    fn backspace_takes_a_step_away() {
        let back = |text: &str| {
            after(text, |text, range| {
                step_back(text, range.start, Indent::Spaces(4)).unwrap_or(Change::insert(range, ""))
            })
        };
        assert_eq!(back("        |a"), "    |a");
        assert_eq!(back("      |a"), "    |a");
        assert_eq!(back("a  |"), "a  |", "not between words");
    }
}
