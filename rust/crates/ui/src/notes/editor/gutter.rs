//! The numbers of the lines.
//!
//! Lines of a program do not break, so all of them are equally high, and one column can hold every number. It stays
//! where it is when long lines are scrolled sideways. If every line kept a number of its own in place, the web view of
//! Linux would need a fifth of a second for each step of scrolling through a few thousand lines.
//!
//! In notes and other text a line can be as high as a formula. There, each line has its number.

use super::Editor;
use highlight::languages::Kind;
use leptos::{html, prelude::*};
use live::Row;
use model::{document::DocumentKind, settings::LineNumbers};
use wasm_bindgen::prelude::*;

#[wasm_bindgen(module = "/js/editor.js")]
extern "C" {
    #[wasm_bindgen(js_name = setNumbers)]
    fn set_numbers(editor: &web_sys::HtmlElement, numbers: &[u32]);
    #[wasm_bindgen(js_name = setColumn)]
    fn set_column(column: &web_sys::HtmlElement, numbers: &[u32]);
    #[wasm_bindgen(js_name = setCurrent)]
    fn set_current(column: &web_sys::HtmlElement, row: i32, number: u32);
}

/// The column beside a program.
#[derive(Clone, Copy)]
pub(super) struct Gutter {
    pub column: NodeRef<html::Div>,
    /// What the column shows.
    written: StoredValue<Vec<u32>>,
}

impl Gutter {
    pub fn new() -> Self {
        Self { column: NodeRef::new(), written: StoredValue::default() }
    }
}

impl Editor {
    /// Whether the lines of this text run on instead of breaking.
    pub fn has_long_lines(self) -> bool {
        self.document.kind == DocumentKind::Code && self.code.language.get().kind != Kind::Plain
    }

    pub(super) fn number_lines(self, host: &web_sys::HtmlElement) {
        let kind = self.settings(|settings| settings.line_numbers);
        if kind == LineNumbers::Off && self.document.kind != DocumentKind::Code {
            return;
        }
        let focus = self.selected.get_value().focus;
        let cursor = self.document.cursor.get_untracked().filter(|_| kind == LineNumbers::Hybrid);
        let cursor = cursor.map(|cursor| self.vim_block().unwrap_or(cursor));
        let (numbers, row) = self.shown.with_value(|shown| {
            // "Hybrid" counts from the line with the cursor.
            (numbers(&shown.rows, cursor.map(|cursor| shown.rows[shown.row_at(cursor)].line)), shown.row_at(focus))
        });
        let column = self.gutter.column.get_untracked().filter(|_| untrack(|| self.has_long_lines()));
        let Some(column) = column else { return set_numbers(host, &numbers) };
        let current = numbers.get(row).copied().filter(|_| self.has_focus());
        if self.gutter.written.with_value(|written| *written != numbers) {
            set_column(&column, &numbers);
            self.gutter.written.set_value(numbers);
        }
        set_current(&column, current.map_or(-1, |_| row as i32), current.unwrap_or_default());
    }
}

/// The number of every row, or how far it is from the `current` line.
fn numbers(rows: &[Row], current: Option<usize>) -> Vec<u32> {
    let number = |row: &Row| match current {
        Some(current) if current != row.line => row.line.abs_diff(current) as u32,
        _ => row.line as u32 + 1,
    };
    rows.iter().map(number).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_are_counted_from_the_top_or_from_the_cursor() {
        let rows = live::plain("a\nb\nc\nd", &[], &[]).rows;
        assert_eq!(numbers(&rows, None), [1, 2, 3, 4]);
        assert_eq!(numbers(&rows, Some(2)), [2, 1, 3, 1]);
    }
}
