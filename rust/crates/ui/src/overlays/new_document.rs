//! "New Document": a note, a PDF or any other file that is text (Swift: NewDocumentPanel in Sheets.swift).

use crate::{
    state::use_app,
    widgets::{Dialog, Glyph, Icon},
};
use leptos::{ev, html, prelude::*};
use model::{
    document::DocumentKind,
    file::{FileOperation, file_name},
    pdf::PageStyle,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum New {
    Note,
    Pdf,
    /// Its name says what it is.
    Code,
}

impl New {
    fn next(self) -> Self {
        match self {
            Self::Note => Self::Pdf,
            Self::Pdf => Self::Code,
            Self::Code => Self::Note,
        }
    }

    fn example(self) -> &'static str {
        match self {
            Self::Note => "Note name (e.g., Lecture 5)",
            Self::Pdf => "PDF name (e.g., Scratchpad)",
            Self::Code => "File name with its ending (e.g., main.py)",
        }
    }

    fn untitled(self) -> &'static str {
        if self == Self::Code { "Untitled.txt" } else { "Untitled" }
    }
}

/// "Create Python File", as soon as the name says so.
fn language_label(name: &str) -> String {
    match highlight::languages::of_file(name.trim()) {
        Some(language) => format!("Create {} File", language.label),
        None => "Create File".to_owned(),
    }
}

#[component]
pub fn NewDocument(
    /// The absolute path of a folder, and a name.
    pdf_in: Option<(String, String)>,
) -> impl IntoView {
    let app = use_app();
    let kind = RwSignal::new(if pdf_in.is_some() { New::Pdf } else { New::Note });
    let is_pdf = move || kind.get() == New::Pdf;
    let (elsewhere, given) = pdf_in.unzip();
    let style = RwSignal::new(PageStyle::Ruled);
    let name = RwSignal::new(given.unwrap_or_default());
    let field = NodeRef::<html::Input>::new();
    let home = || untrack(|| app.home()).filter(|home| home.has_folder()).map(|home| home.root);
    let folder = elsewhere.clone().or_else(home).map(|folder| file_name(&folder).to_owned());
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        app.close_overlay();
        let name = name.with_untracked(|name| name.trim().to_owned());
        let name = if name.is_empty() { kind.get_untracked().untitled().to_owned() } else { name };
        let parent = elsewhere.clone().unwrap_or_else(|| app.note_folder());
        let operation = match kind.get_untracked() {
            New::Note => FileOperation::CreateNote { parent, name },
            New::Pdf => FileOperation::CreatePdf { parent, name, style: style.get_untracked() },
            New::Code if DocumentKind::is_whole_name(&name) => FileOperation::CreateFile { parent, name },
            New::Code => FileOperation::CreateFile { parent, name: format!("{name}.txt") },
        };
        if elsewhere.is_some() { app.create_in_folder(operation) } else { app.create_document(operation) }
    };
    let choose = move |new: New| {
        kind.set(new);
        if let Some(field) = field.get_untracked() {
            let _ = field.focus();
        }
    };
    // Tab switches to the next one. It has nothing else to do in a panel with one field.
    let on_key = move |event: ev::KeyboardEvent| {
        if event.key() == "Tab" && !event.shift_key() {
            event.prevent_default();
            event.stop_propagation();
            choose(kind.get_untracked().next());
        }
    };
    let card = move |new: New, extension: &'static str, title: &'static str, glyph: Glyph| {
        view! {
            <button
                type="button"
                class="type-card"
                class:active=move || kind.get() == new
                aria-pressed=move || (kind.get() == new).to_string()
                on:click=move |_| choose(new)
            >
                <Icon glyph=glyph />
                <strong>{extension}</strong>
                <small>{title}</small>
            </button>
        }
    };
    view! {
        <Dialog label="New Document" class="new-document" close=move |()| app.close_overlay()>
            <form on:submit=submit>
                <header class="dialog-head">
                    <h2>"New Document"</h2>
                    {folder.map(|folder| view! { <span><Icon glyph=Glyph::Folder />{folder}</span> })}
                </header>
                <div class="type-cards">
                    {card(New::Note, ".md", "Markdown Note", Glyph::Document)}
                    {card(New::Pdf, ".pdf", "PDF Document", Glyph::RichDocument)}
                    {card(New::Code, ".py  .js  …", "Code or Text", Glyph::FileCode)}
                </div>
                <Show when=is_pdf>
                    <div class="segmented" role="group" aria-label="Page Style">
                        {PageStyle::ALL.map(|option| view! {
                            <button type="button" class:active=move || style.get() == option on:click=move |_| style.set(option)>
                                {format!("{} Page", option.label())}
                            </button>
                        }).collect_view()}
                    </div>
                    <div class="page-preview" class:ruled=move || style.get() == PageStyle::Ruled class:grid=move || style.get() == PageStyle::Grid></div>
                </Show>
                <input
                    type="text"
                    class="name"
                    aria-label="Name"
                    autocomplete="off"
                    autofocus
                    placeholder=move || kind.get().example()
                    prop:value=name
                    node_ref=field
                    on:input=move |event| name.set(event_target_value(&event))
                    on:keydown=on_key
                />
                <div class="dialog-buttons">
                    <button type="button" on:click=move |_| app.close_overlay()>"Cancel"</button>
                    <button type="submit" class="primary">
                        {move || match kind.get() {
                            New::Note => "Create .md".to_owned(),
                            New::Pdf => "Create .pdf".to_owned(),
                            New::Code => name.with(|name| language_label(name)),
                        }}
                    </button>
                </div>
            </form>
        </Dialog>
    }
}
