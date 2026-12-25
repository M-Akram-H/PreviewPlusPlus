//! The diagrams and building blocks one can choose from.
//!
//! They are kept as text in `data/library`, one file for each kind of diagram, so that anyone can add some without
//! knowing Rust. `item` explains how they are written, `search` finds things.

mod item;
mod search;

pub use item::Item;
pub use search::search;

use std::sync::LazyLock;

pub struct Group {
    pub name: &'static str,
    pub sections: Vec<Section>,
}

pub struct Section {
    pub title: &'static str,
    pub items: Vec<Item>,
}

static GROUPS: LazyLock<Vec<Group>> = LazyLock::new(|| {
    [
        ("Start", include_str!("../../data/library/start.txt")),
        ("Flowchart", include_str!("../../data/library/flowchart.txt")),
        ("Sequence", include_str!("../../data/library/sequence.txt")),
        ("Mind map", include_str!("../../data/library/mindmap.txt")),
        ("Plan", include_str!("../../data/library/gantt.txt")),
        ("Charts", include_str!("../../data/library/charts.txt")),
        ("States", include_str!("../../data/library/state.txt")),
        ("Classes", include_str!("../../data/library/class.txt")),
        ("Database", include_str!("../../data/library/entities.txt")),
        ("Git", include_str!("../../data/library/git.txt")),
        ("More", include_str!("../../data/library/more.txt")),
    ]
    .into_iter()
    .map(|(name, text)| Group::read(name, text))
    .collect()
});

pub fn groups() -> &'static [Group] {
    &GROUPS
}

/// Everything in the groups, in order.
pub fn items() -> impl Iterator<Item = &'static Item> {
    GROUPS.iter().flat_map(|group| &group.sections).flat_map(|section| &section.items)
}

impl Group {
    fn read(name: &'static str, text: &'static str) -> Self {
        let mut sections: Vec<Section> = Vec::new();
        // What a diagram begins with that has only building blocks from here.
        let mut header = "";
        let mut lines = text.split_inclusive('\n').scan(0, |at, line| {
            let start = *at;
            *at += line.len();
            Some((start, line))
        });
        let mut waiting = lines.next();
        while let Some((_, line)) = waiting {
            waiting = lines.next();
            let line = line.trim_end();
            if let Some(title) = line.strip_prefix("# ") {
                sections.push(Section { title, items: Vec::new() });
            } else if let Some(first) = line.strip_prefix("@ ") {
                header = first;
            } else if let Some(names) = line.strip_prefix("* ") {
                let from = waiting.map_or(text.len(), |(start, _)| start);
                while waiting.is_some_and(|(_, line)| line.starts_with("  ")) {
                    waiting = lines.next();
                }
                let to = waiting.map_or(text.len(), |(start, _)| start);
                if let Some(section) = sections.last_mut() {
                    section.items.push(Item::read(names, &text[from..to], header));
                }
            }
        }
        Self { name, sections }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read;

    #[test]
    fn everything_in_the_library_is_correct() {
        for item in items() {
            let source = item.example();
            let reading = read(&source);
            assert!(reading.kind.is_some() && reading.problems.is_empty(), "{source}\n{:?}", reading.problems);
            assert_eq!(reading.kind, Some(item.kind()), "{source}");
        }
        assert!(items().count() > 70);
    }

    #[test]
    fn names_are_there_and_not_repeated() {
        let mut seen = Vec::new();
        for item in items() {
            assert!(!item.name().is_empty() && !item.template().is_empty());
            assert!(!seen.contains(&item.name()), "{} is there twice", item.name());
            seen.push(item.name());
        }
    }
}
