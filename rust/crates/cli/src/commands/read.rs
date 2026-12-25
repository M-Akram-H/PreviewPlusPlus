use crate::failure::Unsupported;
use epub::EpubFile;
use model::{document::DocumentKind, pdf::TextLine};
use pdf::PdfFile;
use serde_json::json;
use std::{path::Path, sync::Arc};

pub fn run(file: &Path) -> anyhow::Result<()> {
    let (folder, name) = super::locate(file)?;
    let text = match DocumentKind::opens_as(&name) {
        Some(kind) if kind.is_editable_text() => library::read_words(&folder, &name)?,
        Some(DocumentKind::Pdf) => pdf_text(&PdfFile::open(Arc::new(library::read_bytes(&folder, &name)?))?)?,
        Some(DocumentKind::Epub) => {
            let mut book = EpubFile::open(&folder.existing(&name)?)?;
            let chapters: Result<Vec<_>, _> =
                (0..book.book.chapters.len()).map(|index| book.chapter_text(index)).collect();
            chapters?.join("\n\n")
        }
        Some(DocumentKind::Image) => {
            return Err(Unsupported("Pictures have no text of their own. Try `ppp ocr`.").into());
        }
        _ => return Err(Unsupported("That kind of file cannot be read.").into()),
    };
    super::print(&json!({ "path": library::path_text(folder.root().join(name)), "text": text }))
}

fn pdf_text(file: &PdfFile) -> pdf::Result<String> {
    Ok((0..file.page_count()).map(|page| page_text(file, page)).collect::<pdf::Result<Vec<_>>>()?.join("\n\n"))
}

/// The words a page has of its own. A scan has none.
pub fn page_text(file: &PdfFile, page: usize) -> pdf::Result<String> {
    Ok(file.text(page)?.iter().map(TextLine::text).collect::<Vec<_>>().join("\n"))
}
