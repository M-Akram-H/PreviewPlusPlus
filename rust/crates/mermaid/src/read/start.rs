//! The first line, which says what kind of diagram it is.

use super::{Reader, scan::Scan};
use crate::Kind;
use advice::{Problem, closest};

const DIRECTIONS: [&str; 5] = ["TB", "TD", "BT", "LR", "RL"];
/// Signs that mean the same.
const SIGNS: [&str; 4] = [">", "<", "^", "v"];

/// What people write who do not know the names.
const OTHER_WORDS: [(&str, &str); 14] = [
    ("sequence", "sequenceDiagram"),
    ("class", "classDiagram"),
    ("state", "stateDiagram-v2"),
    ("er", "erDiagram"),
    ("flow", "flowchart TD"),
    ("diagram", "flowchart TD"),
    ("chart", "xychart-beta"),
    ("piechart", "pie"),
    ("bar", "xychart-beta"),
    ("git", "gitGraph"),
    ("mind", "mindmap"),
    ("quadrant", "quadrantChart"),
    ("barchart", "xychart-beta"),
    ("userjourney", "journey"),
];

impl Reader<'_> {
    /// Says so if there is none, and only then.
    pub(super) fn start(&mut self) -> Option<Kind> {
        let Some(line) = self.lines.first().cloned() else {
            self.say(
                Problem::gap(0..0, "An empty diagram. Choose one from the library, or write “/” and a word.").fix(
                    "Start a flowchart",
                    0..0,
                    "flowchart TD\n    A[Start] --> B[End]\n",
                ),
            );
            return None;
        };
        let length =
            line.text.find(|c: char| c.is_whitespace() || matches!(c, ';' | ':' | '{')).unwrap_or(line.text.len());
        let (word, range) = (&line.text[..length], line.range.start..line.range.start + length);
        if let Some(kind) = Kind::of(word) {
            if kind == Kind::Flowchart {
                self.direction(range.end..line.range.end);
            }
            return Some(kind);
        }
        let meant = OTHER_WORDS.iter().find(|(other, _)| other.eq_ignore_ascii_case(word)).map(|(_, known)| *known);
        let problem = match meant.or_else(|| closest(word, Kind::words())) {
            Some(known) => {
                let name = known.split(' ').next().unwrap_or(known);
                let message = format!("There is no diagram called “{word}”. Did you mean “{name}”?");
                Problem::error(range.clone(), message).fix(format!("Write {name}"), range, known)
            }
            // An arrow says enough.
            None if line.text.contains("--") => {
                let start = line.range.start - line.indent;
                Problem::error(range, "The first line has to say what this is, such as “flowchart TD”.").fix(
                    "Add flowchart TD",
                    start..start,
                    "flowchart TD\n",
                )
            }
            None => Problem::error(
                range,
                format!(
                    "The first line has to say what this is, such as “flowchart TD” or “pie”. “{word}” is no diagram."
                ),
            ),
        };
        self.say(problem);
        None
    }

    /// The way a flowchart goes, as in `flowchart LR`.
    pub(super) fn direction(&mut self, range: std::ops::Range<usize>) {
        let mut scan = Scan::new(self.source, range);
        scan.skip_spaces();
        let word = scan.eat_while(|c| !c.is_whitespace() && c != ';');
        let text = &self.source[word.clone()];
        if text.is_empty() || DIRECTIONS.contains(&text) || SIGNS.contains(&text) {
            return;
        }
        let upper = text.to_uppercase();
        let (known, meaning) = match upper.as_str() {
            "LR" | "RIGHT" | "HORIZONTAL" | "LT" => ("LR", "from left to right"),
            "RL" | "LEFT" => ("RL", "from right to left"),
            "BT" | "UP" => ("BT", "upwards"),
            "TD" | "TB" | "DOWN" | "TOP" | "VERTICAL" | "DT" => ("TD", "downwards"),
            _ => {
                let message =
                    "This should be the way the diagram goes: TD for down, LR for right, BT for up or RL for left.";
                return self.say(Problem::error(word.clone(), message).fix("Go down", word, "TD"));
            }
        };
        let message = format!("“{text}” is no direction. {known} goes {meaning}.");
        self.say(Problem::error(word.clone(), message).fix(format!("Write {known}"), word, known));
    }
}
