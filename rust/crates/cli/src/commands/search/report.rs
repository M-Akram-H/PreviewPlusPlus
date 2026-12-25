//! What `ppp search` prints. Everything it left out is counted here, because a script may never look at the errors.

use find::Pattern;
use model::document::DocumentKind;
use serde::Serialize;

/// How many letters are shown before and after a match.
const BEFORE: usize = 60;
const AFTER: usize = 80;

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub matches: Vec<Match>,
    /// There are more matches than fit.
    pub truncated: bool,
    pub unreadable: Vec<Unreadable>,
    #[serde(rename = "needsOCR")]
    pub needs_ocr: NeedsOcr,
    #[serde(skip)]
    limit: usize,
}

#[derive(Debug, Serialize)]
pub struct Match {
    pub path: String,
    pub kind: DocumentKind,
    #[serde(flatten)]
    pub place: Place,
    pub snippet: String,
}

/// Counted from one, as in `ppp annotations` and in links to a `#page=`, `#chapter=` or `#line=`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Place {
    Page(usize),
    Chapter(usize),
    Line(usize),
    /// Somewhere in a picture.
    #[serde(untagged)]
    Unknown {},
}

#[derive(Debug, Serialize)]
pub struct Unreadable {
    pub path: String,
    pub reason: String,
}

#[derive(Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NeedsOcr {
    pub images: usize,
    /// Pages without text of their own: scans, and blank ones.
    pub pdf_pages: usize,
}

/// The file that is being read.
pub struct Source<'a> {
    pub path: &'a str,
    pub kind: DocumentKind,
}

impl Report {
    pub fn new(limit: usize) -> Self {
        Self { limit, ..Self::default() }
    }

    /// Adds what is found in a text. `place` is told how many lines there are before the match.
    pub fn add(&mut self, pattern: &Pattern, text: &str, source: &Source, place: impl Fn(usize) -> Place) {
        let (mut lines, mut counted) = (0, 0);
        for range in pattern.ranges(text, self.limit - self.matches.len() + 1) {
            if self.matches.len() == self.limit {
                self.truncated = true;
                return;
            }
            lines += text[counted..range.start].matches('\n').count();
            counted = range.start;
            let before = text[..range.start].char_indices().nth_back(BEFORE - 1).map_or(0, |(start, _)| start);
            let after = text[range.end..].char_indices().nth(AFTER).map_or(text.len(), |(end, _)| range.end + end);
            let snippet = text[before..after].split_whitespace().collect::<Vec<_>>().join(" ");
            let (path, kind) = (source.path.to_owned(), source.kind);
            self.matches.push(Match { path, kind, place: place(lines), snippet });
        }
    }

    pub fn is_unreadable(&mut self, path: &str, reason: impl ToString) {
        self.unreadable.push(Unreadable { path: path.to_owned(), reason: reason.to_string() });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use model::search::FindOptions;
    use serde_json::json;

    #[test]
    fn a_match_is_shown_with_the_words_around_it() {
        let pattern = Pattern::new("owl", FindOptions::default()).unwrap().unwrap();
        let mut report = Report::new(2);
        let source = Source { path: "/a.md", kind: DocumentKind::Markdown };
        let text = format!("{}\r\n\r\n  An owl\n{}", "ü".repeat(200), "é".repeat(200));
        report.add(&pattern, &text, &source, |line| Place::Line(line + 1));
        assert_eq!(report.matches[0].place, Place::Line(3));
        let expected = format!("{} An owl {}", "ü".repeat(BEFORE - 9), "é".repeat(AFTER - 1));
        assert_eq!(report.matches[0].snippet, expected);

        report.add(&pattern, "owl", &source, |_| Place::Unknown {});
        assert!(!report.truncated);
        report.add(&pattern, "no birds", &source, |_| Place::Page(1));
        assert!(!report.truncated);
        report.add(&pattern, "owl", &source, |_| Place::Page(1));
        assert!(report.truncated);
        report.matches.remove(0);
        assert_eq!(
            serde_json::to_value(&report).unwrap(),
            json!({
                "matches": [{ "path": "/a.md", "kind": "markdown", "snippet": "owl" }],
                "truncated": true,
                "unreadable": [],
                "needsOCR": { "images": 0, "pdfPages": 0 },
            })
        );
    }
}
