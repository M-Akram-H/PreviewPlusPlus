//! Programs, scripts, settings: everything where spaces, brackets and colours matter.
//!
//! * `indent` moves lines to the right and back, `signs` knows which brackets and quotes belong together.
//! * `lines` does something to whole lines, such as making them a comment.
//! * `pill` says where the cursor is.
//!
//! What a language looks like is known to the crate `highlight`.

mod indent;
mod lines;
mod pill;
mod signs;

pub use indent::{Indent, new_line, shift, step_back};
pub use lines::{carry, copied_line, duplicate, home, line_to_copy, toggle_comment, with_break};
pub use pill::CodePill;
pub use signs::{Read, typed, unpaired};

use super::document::NoteDocument;
use highlight::{
    Span,
    code::spans_in,
    languages::{Language, of_text},
};
use leptos::prelude::*;
use model::file::file_name;
use std::sync::Arc;

/// What is known about the code in an editor. Nothing of it is found out before someone asks.
#[derive(Clone, Copy)]
pub struct Code {
    pub language: Memo<&'static Language>,
    pub indent: Memo<Indent>,
    pub spans: Memo<Arc<Vec<Span>>>,
    /// Whether someone is choosing a line to go to.
    pub asks_line: RwSignal<bool>,
}

impl Code {
    pub fn new(document: NoteDocument) -> Self {
        let language =
            Memo::new(move |_| document.path.with(|path| document.text.with(|text| of_text(file_name(path), text))));
        let indent = Memo::new(move |_| document.text.with(|text| Indent::of(text, language.get())));
        let spans = Memo::new(move |_| Arc::new(document.text.with(|text| spans_in(language.get(), text))));
        Self { language, indent, spans, asks_line: RwSignal::new(false) }
    }
}

#[cfg(test)]
mod tests {
    use crate::notes::editing::Change;
    use highlight::languages::{Language, of_file};
    use std::ops::Range;

    pub fn language(ending: &str) -> &'static Language {
        of_file(&format!("a.{ending}")).unwrap()
    }

    /// The cursor is at the `|`, or else what is between `[` and `]` is selected.
    pub fn after(text: &str, act: impl Fn(&str, Range<usize>) -> Change) -> String {
        let (text, selection) = match text.find('|') {
            Some(cursor) => (text.replacen('|', "", 1), cursor..cursor),
            None => {
                let (start, end) = (text.find('[').unwrap(), text.rfind(']').unwrap());
                (format!("{}{}{}", &text[..start], &text[start + 1..end], &text[end + 1..]), start..end - 1)
            }
        };
        let change = act(&text, selection);
        let mut text = change.apply(&text);
        if change.selection.is_empty() {
            text.insert(change.selection.start, '|');
        } else {
            text.insert(change.selection.end, ']');
            text.insert(change.selection.start, '[');
        }
        text
    }
}
