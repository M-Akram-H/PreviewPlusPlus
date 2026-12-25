//! "Python  Ln 3, Col 14  Spaces: 4"

use crate::notes::{editor::Editor, offsets::line_start, vim::ModeName};
use leptos::{ev, html, prelude::*};

#[component]
pub fn CodePill(editor: Editor) -> impl IntoView {
    let document = editor.document;
    let code = editor.code;
    let place = Memo::new(move |_| {
        // Follows the cursor, because the selection itself tells nobody that it changed.
        document.cursor.track();
        editor.matches.track();
        editor.find.current.track();
        let selection = editor.selection();
        document.text.with(|text| {
            let end = text.floor_char_boundary(document.cursor.get_untracked().unwrap_or(selection.end));
            let line = text[..end].matches('\n').count() + 1;
            let column = text[line_start(text, end)..end].chars().count() + 1;
            let selected = text.get(selection).map_or(0, |part| part.chars().count());
            (line, column, selected)
        })
    });
    let is_plain = Memo::new(move |_| code.language.get().kind == highlight::languages::Kind::Plain);
    view! {
        <div class="pill status-pill end">
            <ModeName editor />
            <span>{move || code.language.get().label}</span>
            <Show when=move || code.asks_line.get() fallback=move || view! {
                <button type="button" class="page" title="Go to a line (Ctrl+G)" on:click=move |_| code.asks_line.set(true)>
                    {move || {
                        let (line, column, _) = place.get();
                        format!("Ln {line}, Col {column}")
                    }}
                </button>
            }>
                <LineField editor />
            </Show>
            {move || Some(place.get().2).filter(|count| *count > 0).map(|count| view! { <span>{format!("{count} selected")}</span> })}
            <Show when=move || !is_plain.get()>
                <span title="How lines are indented in this file">{move || code.indent.get().label()}</span>
            </Show>
            <Show when=move || document.envelope.get().has_returns>
                <span title="Lines end as they do on Windows, and stay like that">"CRLF"</span>
            </Show>
        </div>
    }
}

/// Takes the number of a line. Leaving it goes nowhere.
#[component]
fn LineField(editor: Editor) -> impl IntoView {
    let field = NodeRef::<html::Input>::new();
    Effect::new(move || {
        if let Some(field) = field.get() {
            let _ = field.focus();
        }
    });
    let is_asking = editor.code.asks_line;
    let on_key = move |event: ev::KeyboardEvent| {
        event.stop_propagation();
        let is_done = event.key() == "Enter";
        if !is_done && event.key() != "Escape" {
            return;
        }
        event.prevent_default();
        let wanted = event_target_value(&event).trim().parse::<usize>().ok().filter(|_| is_done);
        is_asking.set(false);
        editor.focus();
        if let Some(line) = wanted {
            let last = editor.document.text.with_untracked(|text| text.matches('\n').count());
            editor.go_to_line(line.saturating_sub(1).min(last));
        }
    };
    view! {
        <input
            type="text"
            inputmode="numeric"
            class="line-field"
            aria-label="Go to line"
            placeholder="Line"
            node_ref=field
            on:keydown=on_key
            on:blur=move |_| is_asking.set(false)
        />
    }
}
