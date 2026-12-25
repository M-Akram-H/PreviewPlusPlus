//! One entry of the library.
//!
//! ```text
//! @ flowchart TD
//!
//! # Steps
//! * next step; box; process; then
//!   {here:A[Start]} --> {new:B}[Next step]
//! ```
//!
//! After `*` come its name and other words to find it by. The lines below it, moved to the right by two spaces,
//! are what it inserts. The line after `@` starts a diagram that has only this in it. Without that line, each
//! entry is a whole diagram.
//!
//! Names in braces are chosen when it is inserted:
//!
//! * `{here:A[Start]}` is the thing at the cursor. In a new diagram it is `A[Start]`.
//! * `{other:Bob}` is another thing that is there already, or else `Bob`.
//! * `{new:B}` is a new thing, called `B` unless something else is. Mentioned again, it is the same.

use crate::{Kind, generate::fill};

#[derive(Debug, PartialEq, Eq)]
pub struct Item {
    name: &'static str,
    /// What it can be found by, its name first, in small letters.
    words: Vec<String>,
    template: String,
    /// Empty for a whole diagram.
    header: &'static str,
    kind: Kind,
}

impl Item {
    pub(super) fn read(names: &'static str, text: &'static str, header: &'static str) -> Self {
        let mut words = names.split(';').map(str::trim).filter(|word| !word.is_empty());
        let name = words.next().unwrap_or_default();
        let words = std::iter::once(name).chain(words).map(str::to_lowercase).collect();
        let lines = text.lines().map(|line| line.strip_prefix("  ").unwrap_or(line).trim_end());
        let template = lines.collect::<Vec<_>>().join("\n").trim_end().to_owned();
        let first = if header.is_empty() { template.as_str() } else { header };
        let word = first.split_whitespace().next().unwrap_or_default();
        Self { name, words, kind: Kind::of(word).unwrap_or(Kind::Other), template, header }
    }

    pub fn name(&self) -> &'static str {
        self.name
    }

    /// The name as a title.
    pub fn label(&self) -> String {
        let mut chars = self.name.chars();
        chars.next().map_or(String::new(), |first| first.to_uppercase().chain(chars).collect())
    }

    pub(super) fn words(&self) -> &[String] {
        &self.words
    }

    pub fn template(&self) -> &str {
        &self.template
    }

    /// The line that a diagram with only this in it begins with.
    pub fn header(&self) -> &'static str {
        self.header
    }

    pub fn is_whole(&self) -> bool {
        self.header.is_empty()
    }

    pub fn kind(&self) -> Kind {
        self.kind
    }

    /// A diagram with nothing else in it, for its picture.
    pub fn example(&self) -> String {
        if self.is_whole() {
            return self.template.clone();
        }
        let part = fill(&self.template, "", 0);
        let lines: Vec<String> = part.lines().map(|line| format!("    {line}")).collect();
        format!("{}\n{}", self.header, lines.join("\n"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_an_entry() {
        let item = Item::read("next step; box", "  {here:A[Start]} --> {new:B}[Next]\n", "flowchart TD");
        assert_eq!((item.name(), item.label().as_str(), item.kind()), ("next step", "Next step", Kind::Flowchart));
        assert_eq!(item.example(), "flowchart TD\n    A[Start] --> B[Next]");
        let whole = Item::read("cake", "  pie\n    \"a\" : 1\n\n", "");
        assert_eq!((whole.example().as_str(), whole.is_whole()), ("pie\n  \"a\" : 1", true));
    }
}
