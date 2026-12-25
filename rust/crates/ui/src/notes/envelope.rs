//! What a file has around and between its lines, of which the editor sees nothing: a mark in front
//! that says how it is written, and the two signs with which Windows ends a line. Both are kept.

use std::ops::Range;

const MARK: char = '\u{feff}';

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Envelope {
    has_mark: bool,
    /// Whether every line ends with `\r\n`. A file that cannot decide keeps its signs in the text.
    pub has_returns: bool,
}

impl Envelope {
    /// Takes the text out of a file.
    pub fn open(file: String) -> (String, Self) {
        let has_mark = file.starts_with(MARK);
        let text = if has_mark { file[MARK.len_utf8()..].to_owned() } else { file };
        let lines = text.matches('\n').count();
        let has_returns = lines > 0 && text.matches("\r\n").count() == lines;
        let text = if has_returns { text.replace("\r\n", "\n") } else { text };
        (text, Self { has_mark, has_returns })
    }

    /// The file for a text.
    pub fn close(self, text: String) -> String {
        let text = if self.has_returns { text.replace('\n', "\r\n") } else { text };
        if self.has_mark { format!("{MARK}{text}") } else { text }
    }

    /// Where a place in the file is in the text.
    pub fn place_in(self, text: &str, place: Range<usize>) -> Range<usize> {
        let place_of = |place: usize| {
            let place = if self.has_mark { place.saturating_sub(MARK.len_utf8()) } else { place };
            if !self.has_returns {
                return place;
            }
            // Every line before it is one letter longer in the file.
            let breaks = text.match_indices('\n').enumerate();
            let before = breaks.take_while(|(count, (index, _))| index + count + 1 < place).count();
            place - before
        };
        place_of(place.start)..place_of(place.end)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_keeps_its_signs() {
        for (file, text) in
            [("a\r\nb\r\n", "a\nb\n"), ("\u{feff}a\nb", "a\nb"), ("a\r\nb\n", "a\r\nb\n"), ("a\rb", "a\rb"), ("", "")]
        {
            let (read, envelope) = Envelope::open(file.to_owned());
            assert_eq!(read, text);
            assert_eq!(envelope.close(read), file);
        }
        let (_, envelope) = Envelope::open("\u{feff}a\r\n".to_owned());
        assert_eq!(envelope.close("a\nb\n".to_owned()), "\u{feff}a\r\nb\r\n");
    }

    #[test]
    fn places_lie_elsewhere_in_the_file() {
        let file = "\u{feff}ab\r\ncd\r\n\r\nef";
        let (text, envelope) = Envelope::open(file.to_owned());
        for word in ["ab", "cd", "ef"] {
            let place = file.find(word).unwrap();
            let found = envelope.place_in(&text, place..place + 2);
            assert_eq!(&text[found], word);
        }
    }
}
