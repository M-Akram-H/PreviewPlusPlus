//! Turns a choice from the library into Mermaid that fits the place where it goes.
//!
//! In a diagram of the same kind, a building block becomes a part of it. Everywhere else it starts a new
//! diagram. What a template says about names is explained in `library/item.rs`.

use crate::{Kind, Name, Reading, diagram_at, library::Item, read};
use advice::Insertion;
use std::ops::Range;

/// Puts an item where the cursor is. If `is_query`, the `range` is what was typed to find it, and goes away.
/// Otherwise it is what is selected, and stays.
pub fn insert(note: &str, range: Range<usize>, is_query: bool, item: &Item) -> Insertion {
    let range = if is_query { range } else { range.end..range.end };
    let mut rest = note.to_owned();
    rest.replace_range(range.clone(), "");
    let at = range.start;
    let place = place(&rest, at, item);
    let inside = &rest[place.diagram.clone()];
    let text = fill(item.template(), inside, at.saturating_sub(place.diagram.start));
    let indented = indented(&text, &place.indent);
    let whole = format!("{}{indented}{}", place.before, place.after);

    // The first words of it are selected, so that they can be written right away.
    let mut changed = rest.clone();
    changed.replace_range(place.range.clone(), &whole);
    let start = place.range.start + place.before.len();
    let selection = first_words(&changed, start..start + indented.len());
    // What was typed to find it lies next to or inside of what is replaced.
    let replaced = place.range.start.min(at)..place.range.end.max(at);
    let whole = format!("{}{whole}{}", &rest[replaced.start..place.range.start], &rest[place.range.end..replaced.end]);
    Insertion { range: replaced.start..replaced.end + range.len(), text: whole, selection }
}

/// Where something goes.
struct Place {
    /// What it replaces.
    range: Range<usize>,
    before: String,
    after: String,
    indent: String,
    /// The diagram it becomes a part of. Empty if there is none.
    diagram: Range<usize>,
}

fn place(note: &str, at: usize, item: &Item) -> Place {
    let Some(diagram) = diagram_at(note, at) else { return new_block(note, at, item) };
    let content = diagram.content.clone();
    let source = &note[content.clone()];
    if source.trim().is_empty() {
        let before = if item.is_whole() { String::new() } else { format!("{}\n", item.header()) };
        let indent = if item.is_whole() { "" } else { "    " };
        let after = if source.ends_with('\n') || diagram.is_closed { "\n" } else { "" };
        return Place { range: content.clone(), before, after: after.into(), indent: indent.into(), diagram: 0..0 };
    }
    let reading = read(source);
    if item.is_whole() || reading.kind != Some(item.kind()) {
        return new_block(note, diagram.range.end, item);
    }
    let line = line_for(source, at - content.start, item.kind());
    let text = &source[line.clone()];
    let start = content.start + line.start;
    if text.trim().is_empty() {
        let indent = indent_after(&source[..line.start], item.kind());
        return Place {
            range: start..start + line.len(),
            before: String::new(),
            after: String::new(),
            indent,
            diagram: content,
        };
    }
    let indent = indent_after(&source[..line.end], item.kind());
    let end = start + text.trim_end().len();
    Place { range: end..start + line.len(), before: "\n".into(), after: String::new(), indent, diagram: content }
}

/// A block of its own. Words around it get some distance.
fn new_block(note: &str, at: usize, item: &Item) -> Place {
    let line = line_at(note, at);
    let is_among_words = !note[line.start..at].trim().is_empty();
    let start = if is_among_words { at } else { line.start };
    let has_words_behind = !note[at..line.end].trim().is_empty();
    let header = if item.is_whole() { String::new() } else { format!("{}\n", item.header()) };
    Place {
        range: start..if has_words_behind { at } else { line.end },
        before: format!("{}```mermaid\n{header}", if is_among_words { "\n\n" } else { "" }),
        // Behind it, there is always a line to go on with.
        after: format!(
            "\n```{}",
            if has_words_behind {
                "\n\n"
            } else if line.end == note.len() {
                "\n"
            } else {
                ""
            }
        ),
        indent: if item.is_whole() { String::new() } else { "    ".into() },
        diagram: 0..0,
    }
}

fn line_at(text: &str, at: usize) -> Range<usize> {
    let start = text[..at].rfind('\n').map_or(0, |end| end + 1);
    start..text[at..].find('\n').map_or(text.len(), |length| at + length)
}

/// The line after which something goes. It never goes into the middle of a class or a table.
fn line_for(source: &str, at: usize, kind: Kind) -> Range<usize> {
    let line = line_at(source, at);
    if !matches!(kind, Kind::Class | Kind::Entities) {
        return line;
    }
    let before = &source[..line.end];
    let is_inside = before.matches('{').count() > before.matches('}').count()
        && before
            .lines()
            .rev()
            .find(|line| line.trim_end().ends_with('{') || line.trim() == "}")
            .is_some_and(|line| line.trim() != "}");
    let end = source[line.end..].lines().position(|line| line.trim() == "}");
    match end.filter(|_| is_inside) {
        Some(_) => line_at(source, line.end + source[line.end..].find('}').unwrap_or_default()),
        None => line,
    }
}

/// The space in front of a line that follows `before`.
fn indent_after(before: &str, kind: Kind) -> String {
    let lines: Vec<&str> = before.lines().filter(|line| !line.trim().is_empty()).collect();
    let Some(last) = lines.last() else { return String::new() };
    let own = &last[..last.len() - last.trim_start().len()];
    let is_first = lines.len() == 1;
    let opens = last.trim_end().ends_with('{')
        || [
            "loop", "alt", "else", "opt", "par", "and", "critical", "option", "break", "rect", "subgraph", "box",
            "section",
        ]
        .contains(&last.split_whitespace().next().unwrap_or_default());
    match kind {
        // Everything belongs to the idea in the middle.
        Kind::Mindmap if is_first || lines.len() == 2 => format!("{own}  "),
        Kind::Mindmap => own.to_owned(),
        _ if is_first || opens => format!("{own}    "),
        _ => own.to_owned(),
    }
}

/// The space in front of a new line in a diagram. `None` outside of diagrams.
pub fn indent_of_next(note: &str, cursor: usize) -> Option<String> {
    let diagram = diagram_at(note, cursor)?;
    let before = &note[diagram.content.start..cursor];
    let line = before.rsplit('\n').next().unwrap_or_default();
    if line.trim().is_empty() {
        return Some(line.to_owned());
    }
    let kind = read(&note[diagram.content.clone()]).kind.unwrap_or(Kind::Other);
    Some(indent_after(before, kind))
}

fn indented(text: &str, indent: &str) -> String {
    text.lines().map(|line| format!("{indent}{line}")).collect::<Vec<_>>().join("\n")
}

/// The words in `range` that are written first, or its end.
fn first_words(note: &str, range: Range<usize>) -> Range<usize> {
    let place = diagram_at(note, range.start).and_then(|diagram| {
        let start = diagram.content.start;
        let places = read(&note[diagram.content]).places.into_iter();
        places
            .map(|place| place.start + start..place.end + start)
            .find(|place| place.start >= range.start && place.end <= range.end)
    });
    place.unwrap_or(range.end..range.end)
}

/// Gives a template the names that fit into `diagram`, in which the cursor is `at` a place.
pub fn fill(template: &str, diagram: &str, at: usize) -> String {
    let Reading { names, .. } = read(diagram);
    // The thing at the cursor, or the last one before it.
    let here = names.iter().rev().find(|name| name.range.start <= at).or(names.last()).map(|name| name.text.clone());
    let other = names.iter().rev().map(|name| &name.text).find(|name| Some(*name) != here.as_ref()).cloned();
    let mut known = names;
    let mut given: Vec<(String, String)> = Vec::new();
    let mut text = String::new();
    let mut rest = template;
    while let Some((before, mark, base, after)) = next_mark(rest) {
        text.push_str(before);
        rest = after;
        let found = match mark {
            "here" => here.clone(),
            "other" => other.clone(),
            _ => None,
        };
        if let Some(found) = found {
            text.push_str(&found);
            continue;
        }
        // Something new. It is described the first time, as in `A[Start]`.
        let length = base.find(|c: char| !c.is_alphanumeric() && !matches!(c, '_' | '-' | '*')).unwrap_or(base.len());
        let (base, description) = base.split_at(length);
        if let Some((_, name)) = given.iter().find(|(known, _)| known == base) {
            text.push_str(name);
            continue;
        }
        let name = new_name(base, diagram, &known);
        known.push(Name { text: name.clone(), range: 0..0 });
        text.push_str(&name);
        text.push_str(description);
        given.push((base.to_owned(), name));
    }
    text + rest
}

/// `{new:B}` and the like: what is before it, which one it is, what it says, and what follows.
fn next_mark(text: &str) -> Option<(&str, &str, &str, &str)> {
    let found = ["here", "other", "new"].iter().filter_map(|mark| Some((text.find(&format!("{{{mark}:"))?, *mark)));
    let (start, mark) = found.min()?;
    let inside = start + mark.len() + 2;
    let end = inside + text[inside..].find('}')?;
    Some((&text[..start], mark, &text[inside..end], &text[end + 1..]))
}

/// A name that nothing in the diagram has, close to `base`.
pub fn new_name(base: &str, diagram: &str, names: &[Name]) -> String {
    let is_free = |name: &str| !names.iter().any(|known| known.text == name);
    if is_free(base) {
        return base.to_owned();
    }
    if let [letter @ b'A'..=b'Z'] = base.as_bytes() {
        // Words can look like a letter to somebody who reads the source.
        let is_unused = |name: &str| is_free(name) && !diagram.contains(&format!(" {name}["));
        if let Some(next) = (*letter..=b'Z')
            .chain(b'A'..*letter)
            .map(|letter| char::from(letter).to_string())
            .find(|name| is_unused(name))
        {
            return next;
        }
    }
    (2..).map(|number| format!("{base}{number}")).find(|name| is_free(name)).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::search;

    /// `|` marks the cursor before, and what is selected afterwards.
    fn after(note: &str, name: &str) -> String {
        let at = note.find('|').unwrap();
        let note = note.replacen('|', "", 1);
        let item =
            search(name, None).into_iter().find(|item| item.name() == name).unwrap_or_else(|| panic!("no {name}"));
        let Insertion { range, text, selection } = insert(&note, at..at, false, item);
        let mut changed = format!("{}{text}{}", &note[..range.start], &note[range.end..]);
        changed.insert(selection.end, '|');
        changed.insert(selection.start, '|');
        changed
    }

    #[test]
    fn a_step_among_words_becomes_a_diagram() {
        assert_eq!(
            after("Words|", "next step"),
            "Words\n\n```mermaid\nflowchart TD\n    A[|Start|] --> B[Next step]\n```\n"
        );
        assert_eq!(
            after("a\n|\nb", "next step"),
            "a\n```mermaid\nflowchart TD\n    A[|Start|] --> B[Next step]\n```\nb"
        );
        assert_eq!(
            after("```mermaid\n|\n```", "next step"),
            "```mermaid\nflowchart TD\n    A[|Start|] --> B[Next step]\n```"
        );
    }

    #[test]
    fn a_step_in_a_flowchart_follows_the_one_at_the_cursor() {
        let note = "```mermaid\nflowchart TD\n    A[One] --> B[Two]|\n    A --> C\n```";
        assert_eq!(
            after(note, "next step"),
            "```mermaid\nflowchart TD\n    A[One] --> B[Two]\n    B --> D[|Next step|]\n    A --> C\n```"
        );
    }

    #[test]
    fn what_does_not_fit_becomes_a_diagram_of_its_own() {
        let note = "```mermaid\npie\n  \"a\" : 1|\n```\n";
        let changed = after(note, "next step");
        assert!(changed.starts_with("```mermaid\npie\n  \"a\" : 1\n```\n\n```mermaid\nflowchart TD\n"), "{changed}");
    }

    #[test]
    fn people_go_on_talking() {
        let note = "```mermaid\nsequenceDiagram\n    Ann->>Ben: Hi|\n```";
        let changed = after(note, "message");
        assert!(changed.contains("    Ann->>Ben: Hi\n    Ben->>Ann: |Hello|\n```"), "{changed}");
    }

    #[test]
    fn names_are_new() {
        let names = read("flowchart TD\nA --> B").names;
        assert_eq!(new_name("B", "", &names), "C");
        assert_eq!(new_name("Bob", "", &[Name { text: "Bob".into(), range: 0..0 }]), "Bob2");
    }
}
