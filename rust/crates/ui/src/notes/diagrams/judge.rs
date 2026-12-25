//! What Mermaid itself says about the diagrams of a note.

use crate::{browser::Debounce, notes::document::NoteDocument};
use leptos::{prelude::*, task::spawn_local};
use mermaid::{Verdict, diagrams};
use model::document::DocumentKind;
use std::collections::HashMap;
use wasm_bindgen::prelude::*;

/// Nothing is judged in the middle of a word.
const PAUSE: u64 = 300;
/// So many are kept, also some that are gone from the text and may come back with undo.
const MAX_KEPT: usize = 300;

#[wasm_bindgen(module = "/js/typeset.js")]
extern "C" {
    /// `null` if Mermaid understands it. Otherwise the line at which it gave up, or 0 if it does not say.
    #[wasm_bindgen(js_name = judgeDiagram, catch)]
    async fn judge_diagram(source: &str) -> Result<JsValue, JsValue>;
}

#[derive(Clone, Copy)]
pub struct Judge {
    /// By the source of a diagram.
    verdicts: RwSignal<HashMap<String, Verdict>>,
}

impl Judge {
    pub fn new(document: NoteDocument) -> Self {
        let judge = Self { verdicts: RwSignal::default() };
        let settings = document.app.settings;
        let pause = Debounce::new(PAUSE);
        Effect::new(move || {
            let is_wanted =
                document.kind == DocumentKind::Markdown && settings.with(|settings| settings.notes.check_diagrams);
            let new = document.text.with(|text| if is_wanted { judge.unknown_in(text) } else { Vec::new() });
            pause.cancel();
            if !new.is_empty() {
                pause.run(move || new.into_iter().for_each(|source| judge.ask(source)));
            }
        });
        judge
    }

    fn unknown_in(self, text: &str) -> Vec<String> {
        if !text.contains("mermaid") {
            return Vec::new();
        }
        let whole = diagrams(text).into_iter().filter(|diagram| diagram.is_closed);
        let sources = whole.map(|diagram| &text[diagram.content]).filter(|source| !source.trim().is_empty());
        self.verdicts
            .with_untracked(|known| sources.filter(|source| !known.contains_key(*source)).map(str::to_owned).collect())
    }

    fn ask(self, source: String) {
        spawn_local(async move {
            // Without an answer there is no verdict.
            let Ok(answer) = judge_diagram(&source).await else { return };
            let verdict = match answer.as_f64() {
                Some(line) => Verdict::Wrong(Some(line as usize).filter(|line| *line > 0)),
                None => Verdict::Fine,
            };
            // The note may be closed by now.
            self.verdicts.try_update(|known| {
                if known.len() >= MAX_KEPT {
                    known.clear();
                }
                known.insert(source, verdict);
            });
        });
    }

    pub fn verdict(self, source: &str) -> Option<Verdict> {
        self.verdicts.with(|known| known.get(source).copied())
    }
}
