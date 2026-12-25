//! Puts diagrams into the note, and moves through them with the keyboard.

use crate::notes::editor::Editor;
use leptos::{ev, prelude::*};
use mermaid::{insert, library::Item, next_place, previous_place};
use std::ops::Range;

impl Editor {
    /// Puts something from the library where the cursor is, or in place of `query`, which was typed to find it.
    pub fn insert_diagram(self, item: &Item, query: Option<Range<usize>>) {
        let is_query = query.is_some();
        let range = query.unwrap_or_else(|| self.selection());
        let insertion = self.document.text.with_untracked(|text| insert(text, range, is_query, item));
        self.apply(insertion.into());
        // The first words are selected, to be written. That is no search.
        self.completion.close();
    }

    /// Tab goes to the next words of a diagram, Shift+Tab to the ones before.
    pub fn diagram_key(self, event: &ev::KeyboardEvent) -> bool {
        let selection = self.selection();
        let place = self.document.text.with_untracked(|text| {
            if event.shift_key() { previous_place(text, &selection) } else { next_place(text, &selection) }
        });
        let is_there = place.is_some();
        if let Some(place) = place {
            self.select(place);
        }
        is_there
    }
}
