//! Finds diagrams and building blocks by what people call them.

use super::{Item, items};
use crate::Kind;

/// The best first. In a diagram, what belongs to its kind comes before everything else.
pub fn search(query: &str, inside: Option<Kind>) -> Vec<&'static Item> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return Vec::new();
    }
    let mut found: Vec<_> = items().filter_map(|item| Some((rank(item, &query, inside)?, item))).collect();
    // Sorting is stable, so the order of the library decides between equals.
    found.sort_by_key(|(rank, _)| *rank);
    found.into_iter().map(|(_, item)| item).collect()
}

fn rank(item: &Item, query: &str, inside: Option<Kind>) -> Option<(bool, bool, u8)> {
    let words = || item.words().iter().map(String::as_str);
    let starts_a_word = |part: &str| words().any(|phrase| phrase.split([' ', '-']).any(|word| word.starts_with(part)));
    let fit = if item.words()[0] == query {
        0
    } else if words().any(|word| word == query) {
        1
    } else if words().any(|word| word.starts_with(query)) {
        2
    } else if query.split_whitespace().all(starts_a_word) {
        3
    } else {
        return None;
    };
    // Among words, a whole diagram is more likely what is wanted. In a diagram, a part of it is.
    let is_foreign = inside.is_some_and(|kind| kind != item.kind());
    let is_unlikely = item.is_whole() == inside.is_some();
    Some((is_foreign, is_unlikely && fit > 1, fit))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn best(query: &str, inside: Option<Kind>) -> &'static str {
        search(query, inside).first().map_or("", |item| item.name())
    }

    #[test]
    fn finds_by_what_people_call_things() {
        for (query, name) in [
            ("flowchart", "flowchart"),
            ("pie", "pie chart"),
            ("cake", "pie chart"),
            ("mind", "mind map"),
            ("schedule", "project plan"),
            ("database", "database tables"),
            ("bar", "bar chart"),
        ] {
            assert_eq!(best(query, None), name, "{query}");
        }
        assert_eq!(best("xyzzy", None), "");
    }

    #[test]
    fn in_a_diagram_its_parts_come_first() {
        assert_eq!(best("if", Some(Kind::Flowchart)), "decision");
        assert_eq!(best("if", Some(Kind::Sequence)), "if and else");
        assert_eq!(best("note", Some(Kind::State)), "note at a state");
    }
}
