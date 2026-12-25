//! Quotes that remember where they come from (Swift: WorkspaceSessionController+Sources.swift).

use crate::{book::BookMatch, file::file_name, search::Place};

impl Place {
    /// The end of a link that leads there: "page=3". Counted from one, like everything people read.
    pub fn anchor(self) -> String {
        match self {
            Self::Page(n) => format!("page={}", n + 1),
            Self::Chapter(n) => format!("chapter={}", n + 1),
            Self::Line(n) => format!("line={}", n + 1),
        }
    }

    /// Other parameters may stand next to it, as in "page=3&height=500".
    pub fn from_anchor(anchor: &str) -> Option<Self> {
        anchor.split('&').find_map(Self::from_parameter)
    }

    fn from_parameter(parameter: &str) -> Option<Self> {
        let (key, number) = parameter.split_once('=')?;
        let index = number.parse::<usize>().ok()?.checked_sub(1)?;
        match key {
            "page" => Some(Self::Page(index)),
            "chapter" => Some(Self::Chapter(index)),
            "line" => Some(Self::Line(index)),
            _ => None,
        }
    }
}

impl BookMatch {
    /// The end of a link that leads to these words: "chapter=3&match=2&text=once%20upon". The words
    /// come last, so an `&` in them is never read as another parameter.
    pub fn anchor(&self) -> String {
        let nth = if self.nth > 0 { format!("&match={}", self.nth + 1) } else { String::new() };
        format!("{}{nth}&text={}", Place::Chapter(self.chapter).anchor(), encode(&self.words, b"-._~"))
    }

    /// Reads it once it is decoded. Without words, it is only a link to the chapter.
    pub fn from_anchor(anchor: &str) -> Option<Self> {
        let (parameters, words) = anchor.split_once("&text=")?;
        let mut parameters = parameters.split('&');
        let Place::Chapter(chapter) = Place::from_parameter(parameters.next()?)? else { return None };
        let nth =
            parameters.find_map(|parameter| parameter.strip_prefix("match=")?.parse::<usize>().ok()?.checked_sub(1));
        let is_known = !words.trim().is_empty();
        is_known.then(|| Self { chapter, words: words.to_owned(), nth: nth.unwrap_or(0) })
    }
}

/// `text` as a quote in Markdown, with a link back to its source below.
pub fn quote(text: &str, path: &str, place: Option<Place>) -> String {
    quoted(text, &citation(path, place, place.map(Place::anchor)))
}

/// The same for words in a book. The link leads to the passage and not only to its chapter.
pub fn quote_passage(text: &str, path: &str, passage: &BookMatch) -> String {
    quoted(text, &citation(path, Some(Place::Chapter(passage.chapter)), Some(passage.anchor())))
}

fn quoted(text: &str, citation: &str) -> String {
    let text = text.trim();
    if text.is_empty() {
        return citation.to_owned();
    }
    format!("> {}\n\n{citation}", text.lines().collect::<Vec<_>>().join("\n> "))
}

fn citation(path: &str, place: Option<Place>, anchor: Option<String>) -> String {
    let name = file_name(path).replace('[', "(").replace(']', ")");
    let label = match place {
        None => String::new(),
        Some(Place::Page(n)) => format!(" · p. {}", n + 1),
        Some(Place::Chapter(n)) => format!(" · ch. {}", n + 1),
        Some(Place::Line(n)) => format!(" · line {}", n + 1),
    };
    let anchor = anchor.map_or_else(String::new, |anchor| format!("#{anchor}"));
    format!("[{name}{label}](/{}{anchor})", encode(path, b"/-._~"))
}

/// Everything a Markdown link could trip over becomes `%XX`, except for letters, digits and `plain`.
fn encode(text: &str, plain: &[u8]) -> String {
    let mut encoded = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || plain.contains(&byte) {
            encoded.push(byte.into());
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_lead_back_to_their_source() {
        assert_eq!(
            quote("Two\nlines \n", "Week 1/Rings [a].pdf", Some(Place::Page(0))),
            "> Two\n> lines\n\n[Rings (a).pdf · p. 1](/Week%201/Rings%20%5Ba%5D.pdf#page=1)"
        );
        assert_eq!(quote("", "a.md", None), "[a.md](/a.md)");
    }

    #[test]
    fn anchors_go_both_ways() {
        for place in [Place::Page(2), Place::Chapter(0), Place::Line(7)] {
            assert_eq!(Place::from_anchor(&place.anchor()), Some(place));
        }
        assert_eq!(Place::from_anchor("page=0"), None);
        assert_eq!(Place::from_anchor("introduction"), None);
    }

    #[test]
    fn a_quote_from_a_book_leads_to_its_passage() {
        let mut passage = BookMatch { chapter: 1, words: "Another line".into(), nth: 0 };
        assert_eq!(
            quote_passage("Another line\n", "A Book.epub", &passage),
            "> Another line\n\n[A Book.epub · ch. 2](/A%20Book.epub#chapter=2&text=Another%20line)"
        );
        (passage.words, passage.nth) = ("100% (sure) & 他".into(), 2);
        assert_eq!(passage.anchor(), "chapter=2&match=3&text=100%25%20%28sure%29%20%26%20%E4%BB%96");
    }

    #[test]
    fn a_link_to_a_passage_can_say_anything() {
        let read = |anchor| BookMatch::from_anchor(anchor).map(|passage| (passage.chapter, passage.words, passage.nth));
        assert_eq!(read("chapter=3&match=2&text=once upon"), Some((2, "once upon".into(), 1)));
        assert_eq!(read("chapter=3&text=a & b&match=9&text=c"), Some((2, "a & b&match=9&text=c".into(), 0)));
        assert_eq!(read("chapter=3&match=0&text=a"), Some((2, "a".into(), 0)));
        for other in ["chapter=3", "chapter=3&text= ", "chapter=0&text=a", "page=3&text=a", "match=1&chapter=3&text=a"]
        {
            assert_eq!(read(other), None, "{other}");
        }
        // A link without words still opens the chapter.
        assert_eq!(Place::from_anchor("chapter=3&text= "), Some(Place::Chapter(2)));
    }
}
