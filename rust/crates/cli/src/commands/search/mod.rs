//! Finds words in every document of a folder (Swift: DocumentCommands+Search.swift).

mod report;

use super::{ocr, read};
use crate::failure::Unsupported;
use anyhow::anyhow;
use epub::EpubFile;
use find::Pattern;
use library::{Folder, LibraryError, path_text};
use model::{
    document::DocumentKind,
    file::{FileEntry, FileNode},
    search::FindOptions,
};
use pdf::PdfFile;
use report::{Place, Report, Source};
use std::{collections::HashMap, fs, path::Path, sync::Arc};

/// Few enough for an agent to read the whole answer.
const MOST_MATCHES: usize = 100;

pub fn run(text: &str, place: &Path, reads_scans: bool) -> anyhow::Result<()> {
    if reads_scans && !::ocr::is_available() {
        return Err(::ocr::OcrError::NotInstalled.into());
    }
    let report = search(text, place, reads_scans)?;
    for file in &report.unreadable {
        eprintln!("Could not search {}: {}", file.path, file.reason);
    }
    super::print(&serde_json::to_value(report)?)
}

/// Searches one file, or the files that `ppp list` shows for a folder.
fn search(text: &str, place: &Path, reads_scans: bool) -> anyhow::Result<Report> {
    let mut report = Report::new(MOST_MATCHES);
    let (folder, files) = if place.is_dir() {
        let folder = Folder::open(place)?;
        let tree = library::read_tree(&folder, &HashMap::new())?;
        report_closed_folders(&folder, &tree, &mut report);
        let files = tree.iter().flat_map(FileNode::files).map(|file| file.path.clone()).collect();
        (folder, files)
    } else {
        let (folder, name) = super::locate(place)?;
        if DocumentKind::opens_as(&name).is_none() {
            return Err(Unsupported("That kind of file cannot be searched.").into());
        }
        (folder, vec![name])
    };

    let pattern = pattern(text)?;
    for name in files {
        if report.truncated {
            break;
        }
        if let Err(error) = search_file(&pattern, &folder, &name, reads_scans, &mut report) {
            report.is_unreadable(&path_text(folder.root().join(name)), format!("{error:#}"));
        }
    }
    Ok(report)
}

/// PDFs and books break lines anywhere, so there may be any space between two words.
fn pattern(text: &str) -> anyhow::Result<Pattern> {
    let words: Vec<String> = text.split_whitespace().map(regex::escape).collect();
    let options = FindOptions { regex: true, ..FindOptions::default() };
    Pattern::new(&words.join(r"\s+"), options).ok().flatten().ok_or_else(|| anyhow!("That is too long to search for."))
}

/// The tree shows a folder that nobody may look into as an empty one.
fn report_closed_folders(folder: &Folder, nodes: &[FileNode], report: &mut Report) {
    for node in nodes {
        let FileEntry::Folder { children } = &node.entry else { continue };
        let path = folder.root().join(&node.path);
        if !children.is_empty() {
            report_closed_folders(folder, children, report);
        } else if let Err(error) = fs::read_dir(&path) {
            report.is_unreadable(&path_text(path), LibraryError::from(error));
        }
    }
}

fn search_file(
    pattern: &Pattern,
    folder: &Folder,
    name: &str,
    reads_scans: bool,
    report: &mut Report,
) -> anyhow::Result<()> {
    let Some(kind) = DocumentKind::opens_as(name) else { return Ok(()) };
    let path = path_text(folder.root().join(name));
    let source = Source { path: &path, kind };
    match kind {
        DocumentKind::Markdown | DocumentKind::Text | DocumentKind::Json | DocumentKind::Rtf | DocumentKind::Code => {
            report.add(pattern, &library::read_words(folder, name)?, &source, |line| Place::Line(line + 1));
        }
        DocumentKind::Pdf => {
            let file = PdfFile::open(Arc::new(library::read_bytes(folder, name)?))?;
            for page in 0..file.page_count() {
                let mut text = read::page_text(&file, page)?;
                if text.trim().is_empty() {
                    if reads_scans {
                        text = ocr::page(&file, page)?;
                    } else {
                        report.needs_ocr.pdf_pages += 1;
                    }
                }
                report.add(pattern, &text, &source, |_| Place::Page(page + 1));
                if report.truncated {
                    break;
                }
            }
        }
        DocumentKind::Epub => {
            let mut book = EpubFile::open(&folder.existing(name)?)?;
            for chapter in 0..book.book.chapters.len() {
                match book.chapter_text(chapter) {
                    Ok(text) => report.add(pattern, &text, &source, |_| Place::Chapter(chapter + 1)),
                    // The rest of the book can still be searched.
                    Err(error) => report.is_unreadable(&path, format!("Chapter {}: {error}", chapter + 1)),
                }
                if report.truncated {
                    break;
                }
            }
        }
        DocumentKind::Image if reads_scans => {
            let text = ocr::picture(name, library::read_bytes(folder, name)?)?;
            report.add(pattern, &text, &source, |_| Place::Unknown {});
        }
        DocumentKind::Image => report.needs_ocr.images += 1,
        DocumentKind::Graph => {}
    }
    Ok(())
}
