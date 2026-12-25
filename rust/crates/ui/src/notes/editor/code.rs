//! What keys do in code, where they do more than in other text.

use super::{Editor, history::History};
use crate::notes::{
    code::{self, Indent, Read},
    editing::Change,
};
use highlight::Mark;
use leptos::{ev, prelude::*};
use model::document::DocumentKind;
use std::ops::Range;

impl Editor {
    /// Whether brackets and indentation matter here.
    pub(super) fn is_code(self) -> bool {
        matches!(self.document.kind, DocumentKind::Code | DocumentKind::Json)
    }

    fn read_code<T>(self, act: impl FnOnce(Read<'_>, Range<usize>, Indent) -> T) -> T {
        let selection = self.selection();
        let language = self.code.language.get_untracked();
        let (spans, indent) = (self.code.spans.get_untracked(), self.code.indent.get_untracked());
        self.document.text.with_untracked(|text| act(Read { text, spans: &spans, language }, selection, indent))
    }

    /// Whether the key was handled here.
    pub(super) fn code_key(self, event: &ev::KeyboardEvent) -> bool {
        let held = (event.ctrl_key() || event.meta_key(), event.alt_key(), event.shift_key());
        let change = match (event.key().as_str(), held) {
            // Some keyboards need Shift for the slash, and have `#` where others have `/`.
            ("/" | "#", (true, false, _)) => {
                self.read_code(|read, selection, _| code::toggle_comment(read.text, selection, read.language))
            }
            ("d" | "D", (true, false, false)) => {
                self.read_code(|read, selection, _| Some(code::duplicate(read.text, selection)))
            }
            (arrow @ ("ArrowUp" | "ArrowDown"), (false, true, false)) => {
                self.read_code(|read, selection, _| code::carry(read.text, selection, arrow == "ArrowDown"))
            }
            // While something is searched, this goes to the next match.
            ("g", (true, false, false)) if !self.find.is_open.get_untracked() => {
                self.code.asks_line.set(true);
                None
            }
            ("Home", (false, false, is_selecting)) => {
                self.go_home(is_selecting);
                None
            }
            _ => return false,
        };
        if let Some(change) = change {
            self.change(change, false);
        }
        true
    }

    fn go_home(self, is_selecting: bool) {
        let focus = self.selected.get_value().focus;
        let focus = self.document.text.with_untracked(|text| code::home(text, focus));
        self.selected.update_value(|selected| {
            selected.focus = focus;
            if !is_selecting {
                selected.anchor = focus;
            }
        });
        self.history.update_untracked(History::pause);
        self.moved();
        self.draw();
        self.reveal();
    }

    pub(super) fn code_tab(self, is_back: bool) {
        self.apply(self.read_code(|read, selection, indent| code::shift(read.text, selection, indent, is_back)));
    }

    pub(super) fn code_line(self) {
        let change =
            self.read_code(|read, selection, indent| code::new_line(read.text, selection, read.language, indent));
        self.change(change, false);
    }

    /// Signs that bring others with them. `None` for what is only written.
    pub(super) fn code_input(self, text: &str) -> Option<Change> {
        self.read_code(|read, selection, _| code::typed(read, selection, text))
    }

    /// Backspace, where it takes away more than one letter.
    pub(super) fn code_back(self) -> Option<Change> {
        self.read_code(|read, selection, indent| {
            code::unpaired(read, selection.start).or_else(|| code::step_back(read.text, selection.start, indent))
        })
    }

    /// What is copied while nothing is selected.
    pub(super) fn line_to_copy(self) -> Option<Range<usize>> {
        let selection = self.selection();
        let is_wanted = self.is_code() && selection.is_empty();
        is_wanted.then(|| self.document.text.with_untracked(|text| code::line_to_copy(text, selection.start)))
    }

    pub(super) fn pasted_line(self, copied: &str) -> Option<Change> {
        self.document.text.with_untracked(|text| code::copied_line(text, &self.selection(), copied))
    }

    /// The bracket at the cursor and its partner.
    pub(super) fn bracket_marks(self) -> Vec<Mark> {
        if self.has_focus() && self.selection().is_empty() {
            self.read_code(|read, selection, _| read.marks(selection.start))
        } else {
            Vec::new()
        }
    }
}
