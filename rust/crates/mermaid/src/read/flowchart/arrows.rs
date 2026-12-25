//! The arrows between boxes, and the words on them.

use super::Lost;
use crate::read::{Reader, scan::Scan, unquoted};
use advice::Problem;
use std::ops::Range;

pub struct Arrow {
    pub range: Range<usize>,
}

/// Arrows as other programs and languages write them, and what is meant.
const MISTAKES: [(&str, &str); 12] = [
    ("<->", "<-->"),
    ("->>", "-->"),
    ("->", "-->"),
    ("=>", "==>"),
    ("\u{2014}>", "-->"),
    ("\u{2013}>", "-->"),
    ("\u{2014}", "-->"),
    ("\u{2192}", "-->"),
    ("\u{27F6}", "-->"),
    ("\u{21D2}", "==>"),
    ("\u{2190}", "-->"),
    ("\u{2194}", "<-->"),
];

/// What an arrow can be made of: its sign, and how it may end.
const LINES: [(char, &str); 2] = [('-', "--"), ('=', "==")];

impl Reader<'_> {
    /// `None` if there is none.
    pub(super) fn arrow(&mut self, scan: &mut Scan) -> Result<Option<Arrow>, Lost> {
        let start = scan.at;
        // `A e1@--> B`: the arrow has a name.
        let mut named = *scan;
        named.eat_while(|c| c.is_alphanumeric() || c == '_');
        if named.at > start && named.eat("@") && ["-", "=", "<", "x", "o"].iter().any(|sign| named.starts_with(sign)) {
            *scan = named;
        }
        let from = scan.at;
        for (wrong, right) in MISTAKES {
            if scan.eat(wrong) {
                let range = from..scan.at;
                let message = format!("An arrow is written “{right}” in a flowchart.");
                self.say(Problem::error(range.clone(), message).fix(format!("Write {right}"), range, right));
                // As if it was right, because what follows may have problems of its own.
                self.words_on_arrow(scan)?;
                return Ok(Some(Arrow { range: from..scan.at }));
            }
        }
        if scan.eat("~~~") {
            scan.eat_while(|c| c == '~');
            return Ok(Some(Arrow { range: from..scan.at }));
        }
        let rest = scan.rest();
        let has_head =
            rest.starts_with(['<', 'x', 'o']) && ["--", "==", "-."].iter().any(|line| rest[1..].starts_with(line));
        if has_head {
            scan.at += 1;
        }
        if scan.starts_with("-.") {
            self.dotted(scan)?;
        } else if let Some((sign, _)) = LINES.into_iter().find(|(_, line)| scan.starts_with(line)) {
            self.line(scan, sign)?;
        } else {
            scan.at = start;
            return Ok(None);
        }
        let arrow = Arrow { range: from..scan.at };
        self.words_on_arrow(scan)?;
        Ok(Some(arrow))
    }

    /// `-->`, `---`, `-- words -->` and the same with `=`.
    fn line(&mut self, scan: &mut Scan, sign: char) -> Result<(), Lost> {
        let start = scan.at;
        let count = scan.eat_while(|c| c == sign).len();
        if eat_head(scan) || count >= 3 {
            return Ok(());
        }
        // Words follow, up to a second line.
        let line: String = [sign, sign].iter().collect();
        let words = scan.at;
        if let Some(end) = scan.find_in_line(&line).filter(|end| !self.source[words..*end].trim().is_empty()) {
            self.place(unquoted(self.source, words..end));
            scan.at = end;
            let count = scan.eat_while(|c| c == sign).len();
            if eat_head(scan) || count >= 3 {
                return Ok(());
            }
        }
        // `-- words ->`
        scan.at = words;
        let whole = format!("{line}>");
        let short = format!("{sign}>");
        if let Some(end) = scan.find_in_line(&short) {
            let range = end..end + short.len();
            let message = format!("The words on an arrow end with “{whole}”.");
            self.say(Problem::error(range.clone(), message).fix(format!("Write {whole}"), range, whole));
            return Err(Lost);
        }
        // `--(>`: a sign got into it.
        let rest = &self.source[words..];
        let astray = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_punctuation() && c != '>').len();
        let end = if astray <= 2 && rest[astray..].starts_with('>') { words + astray + 1 } else { words };
        self.write_instead(start..end, format!("This arrow is not finished. It is written “{whole}”."), &whole);
        Err(Lost)
    }

    /// `-.->`, `-.-` and `-. words .->`
    fn dotted(&mut self, scan: &mut Scan) -> Result<(), Lost> {
        let start = scan.at;
        scan.at += 1;
        scan.eat_while(|c| c == '.');
        if scan.eat("-") {
            eat_head(scan);
            return Ok(());
        }
        let words = scan.at;
        if let Some(end) = scan.find_in_line(".-") {
            self.place(unquoted(self.source, words..end));
            scan.at = end + 2;
            eat_head(scan);
            return Ok(());
        }
        let message = "This arrow is not finished. A dotted one is written “-.->”.";
        self.say(Problem::error(start..words, message).fix("Write -.->", start..words, "-.->"));
        Err(Lost)
    }

    /// `-->|yes|`
    fn words_on_arrow(&mut self, scan: &mut Scan) -> Result<(), Lost> {
        let mut ahead = *scan;
        ahead.skip_spaces();
        if !ahead.eat("|") {
            return Ok(());
        }
        let start = ahead.at;
        let Some(end) = ahead.find_in_line("|") else {
            let words = ahead.eat_while(|c| c.is_alphanumeric() || c == '_' || c == ' ');
            // `|yes B`: only its first word is certain to belong to the arrow.
            let first =
                self.source[words.clone()].trim_start().find(' ').map_or(words.end, |length| words.start + length);
            // Without another word behind it, the first one is where the arrow leads, and has no "|".
            let behind = self.source[first..].split('\n').next().unwrap_or_default().trim_start();
            if first <= start || behind.is_empty() || behind.starts_with(['[', '(', '{']) {
                self.does_not_belong(start - 1..start);
                return Err(Lost);
            }
            let message = "The words on this arrow are not closed. A second “|” is missing.";
            self.say(Problem::error(start - 1..first, message).fix("Add |", first..first, "|"));
            return Err(Lost);
        };
        let words = &self.source[start..end];
        let is_quoted = words.trim().len() > 1 && words.trim().starts_with('"') && words.trim().ends_with('"');
        if !is_quoted && words.contains(['[', ']', '(', ')', '{', '}', '"']) {
            let message = "Brackets and quotes in the words on an arrow need quotes around them.";
            let quoted = format!("\"{}\"", words.trim().replace('"', "#quot;"));
            self.say(Problem::error(start..end, message).fix("Add quotes", start..end, quoted));
        }
        if words.trim().is_empty() {
            let message = "There are no words between the two “|”. Leave both out, or write something.";
            self.say(Problem::error(start - 1..end + 1, message).fix("Remove them", start - 1..end + 1, ""));
        }
        self.place(unquoted(self.source, start..end));
        scan.at = end + 1;
        Ok(())
    }
}

/// The point of an arrow, a cross or a circle.
fn eat_head(scan: &mut Scan) -> bool {
    scan.eat_any(&[">", "x", "o"]).is_some()
}
