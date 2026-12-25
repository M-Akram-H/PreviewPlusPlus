//! Commits and branches.

use super::{Reader, lines::Line, trimmed, unquoted};
use advice::{Problem, closest};
use std::ops::Range;

const COMMANDS: [&str; 6] = ["commit", "branch", "checkout", "switch", "merge", "cherry-pick"];
/// How the first branch is called.
const FIRST: &str = "main";

impl Reader<'_> {
    pub(super) fn git(&mut self) {
        // Settings can give the first branch another name.
        let has_settings = self.source.contains("%%{") || self.source.trim_start().starts_with("---");
        let mut branches = vec![FIRST.to_owned()];
        let mut current = FIRST.to_owned();
        for line in self.body() {
            self.words_of(&line);
            let name = self.branch_of(&line);
            let text = self.source[name.clone()].to_owned();
            let word = line.word().0;
            match word {
                "branch" if text.is_empty() => {
                    self.say(Problem::error(line.range.clone(), "What is this branch called? Write a name behind it."));
                }
                "branch" => {
                    if branches.contains(&text) {
                        let message =
                            format!("There already is a branch “{text}”. To go back to it, write “checkout {text}”.");
                        let range = line.range.start..line.range.start + word.len();
                        self.say(Problem::error(line.range.clone(), message).fix("Write checkout", range, "checkout"));
                    } else {
                        branches.push(text.clone());
                    }
                    self.name(name.clone());
                    self.place(name);
                    current = text;
                }
                "checkout" | "switch" | "merge" => {
                    self.name(name.clone());
                    self.place(name.clone());
                    if !branches.contains(&text) && !has_settings {
                        self.no_branch(&line, word, name, &text, &branches);
                        // One mistake is enough.
                        return;
                    }
                    if word != "merge" {
                        current = text;
                    } else if text == current && !has_settings {
                        let message = format!("This is on “{text}” already. Go to another branch before merging it.");
                        return self.say(Problem::error(line.range.clone(), message));
                    }
                }
                "git" => {
                    let range = line.range.start..line.range.start + 4.min(line.text.len());
                    self.say(Problem::error(range.clone(), "Here, it is only “commit”, without “git”.").fix(
                        "Remove git",
                        range,
                        "",
                    ));
                    return;
                }
                "commit" => self.commit(&line),
                known if self.starts_astray(&line, |word| COMMANDS.contains(&word)) || COMMANDS.contains(&known) => {}
                _ => {
                    if let Some(known) = closest(word, COMMANDS) {
                        let range = line.range.start..line.range.start + word.len();
                        self.write_instead(
                            range,
                            format!("“{word}” is nothing Mermaid knows here. Did you mean “{known}”?"),
                            known,
                        );
                    }
                }
            }
            if !self.is_certain {
                return;
            }
        }
    }

    /// `commit -m "Words"`, as on the command line.
    fn commit(&mut self, line: &Line) {
        let rest = trimmed(self.source, line.rest());
        let text = &self.source[rest.clone()];
        if let Some(words) = text.strip_prefix("-m") {
            let words = words.trim();
            let quoted =
                if words.starts_with('"') { words.to_owned() } else { format!("\"{}\"", words.trim_matches('\'')) };
            let message = "What a commit says comes behind “id:”.";
            self.say(Problem::error(rest.clone(), message).fix("Write id:", rest, format!("id: {quoted}")));
        }
    }

    /// The name behind the first word.
    fn branch_of(&self, line: &Line) -> Range<usize> {
        let rest = trimmed(self.source, line.rest());
        let text = &self.source[rest.clone()];
        let end = match text.strip_prefix('"') {
            Some(inside) => inside.find('"').map_or(text.len(), |end| end + 2),
            None => text.find(char::is_whitespace).unwrap_or(text.len()),
        };
        unquoted(self.source, rest.start..rest.start + end)
    }

    fn no_branch(&mut self, line: &Line, word: &str, name: Range<usize>, text: &str, branches: &[String]) {
        if text.is_empty() {
            return self
                .say(Problem::error(line.range.clone(), format!("Which branch? Write its name behind “{word}”.")));
        }
        let message = format!("There is no branch “{text}” yet.");
        let problem = Problem::error(name.clone(), message);
        self.say(match closest(text, branches.iter().map(String::as_str)) {
            Some(known) => problem.fix(format!("Write {known}"), name, known),
            None if word != "merge" => {
                let range = line.range.start..line.range.start + word.len();
                problem.fix("Make this branch", range, "branch")
            }
            None => problem,
        });
    }

    /// `commit id: "Start" tag: "v1"`
    fn words_of(&mut self, line: &Line) {
        let mut from = 0;
        while let Some(start) = line.text[from..].find('"').map(|length| from + length + 1) {
            let Some(end) = line.text[start..].find('"').map(|length| start + length) else {
                let end = line.range.end;
                self.say(Problem::error(line.range.start + start - 1..end, "These quotes are not closed.").fix(
                    "Add \"",
                    end..end,
                    "\"",
                ));
                return;
            };
            self.place(line.range.start + start..line.range.start + end);
            from = end + 1;
        }
    }
}
