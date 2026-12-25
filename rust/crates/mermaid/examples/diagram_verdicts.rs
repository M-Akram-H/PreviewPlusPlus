//! Writes thousands of diagrams with the checker's verdicts, to compare them with Mermaid.
//!
//! `cargo run -p mermaid --example diagram_verdicts > crates/mermaid/data/verdicts.json`, then see `data/compare.html`.
//! Each entry is `[Mermaid, first error or null, what the fix makes of it or null, the line with the slip or null]`.

use mermaid::{library::items, read};

/// Correct ones, of which broken ones are made.
const DIAGRAMS: &str = include_str!("diagrams.txt");
/// What somebody can type by mistake.
const SIGNS: [&str; 22] =
    ["[", "]", "(", ")", "{", "}", "|", "\"", "-", ">", "<", ":", ";", ",", ".", "=", "end", " ", "\n", "x", "1", "%"];

fn main() {
    // Every so many of the broken ones, for a quicker look.
    let every: usize = std::env::args().nth(1).and_then(|number| number.parse().ok()).unwrap_or(1);
    let correct: Vec<String> = DIAGRAMS
        .split("===\n")
        .map(|diagram| diagram.trim_end().to_owned())
        .chain(items().map(|item| item.example()))
        .collect();
    let mut entries: Vec<String> = correct.iter().map(|diagram| verdict(diagram, None)).collect();
    let broken = correct.iter().flat_map(|diagram| broken(diagram));
    entries.extend(
        broken
            .enumerate()
            .filter(|(index, _)| index % every == 0)
            .map(|(_, (diagram, line))| verdict(&diagram, Some(line))),
    );
    println!("[{}]", entries.join(",\n"));
}

/// Everything that one slip of the finger can make of a diagram, and what became of the line it is in.
fn broken(diagram: &str) -> Vec<(String, String)> {
    let mut made = Vec::new();
    let mut before = '\n';
    for (at, letter) in diagram.char_indices() {
        let (start, rest) = diagram.split_at(at);
        // One letter more or less in the middle of a word says nothing new.
        if !(letter.is_alphanumeric() && before.is_alphanumeric()) {
            let line = |after: &str| {
                let before = start.rsplit('\n').next().unwrap_or_default();
                format!("{before}{}", after.split('\n').next().unwrap_or_default())
            };
            let without = &rest[letter.len_utf8()..];
            made.push((format!("{start}{without}"), line(without)));
            made.extend(SIGNS.iter().map(|sign| (format!("{start}{sign}{rest}"), line(&format!("{sign}{rest}")))));
        }
        before = letter;
    }
    // Whole lines can be missing or in the wrong place.
    let lines: Vec<&str> = diagram.lines().collect();
    for index in 0..lines.len() {
        let mut fewer = lines.clone();
        let line = fewer.remove(index);
        made.push((fewer.join("\n"), format!("(without) {line}")));
        fewer.push(line);
        made.push((fewer.join("\n"), format!("(at the end) {line}")));
    }
    made
}

fn verdict(diagram: &str, line: Option<String>) -> String {
    let reading = read(diagram);
    let error = reading.errors().next();
    let fixed = error.and_then(|problem| problem.fix.as_ref()).map(|fix| {
        let mut fixed = diagram.to_owned();
        fixed.replace_range(fix.range.clone(), &fix.text);
        fixed
    });
    let or_null = |text: Option<String>| text.map_or("null".to_owned(), |text| json(&text));
    format!(
        "[{},{},{},{}]",
        json(diagram),
        or_null(error.map(|error| error.message.clone())),
        or_null(fixed),
        or_null(line)
    )
}

fn json(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if c < ' ' => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out + "\""
}
