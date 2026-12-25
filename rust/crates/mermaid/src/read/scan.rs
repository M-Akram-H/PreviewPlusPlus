//! Goes through a text from left to right.

use std::ops::Range;

#[derive(Clone, Copy, Debug)]
pub struct Scan<'a> {
    source: &'a str,
    pub at: usize,
    end: usize,
}

impl<'a> Scan<'a> {
    pub fn new(source: &'a str, range: Range<usize>) -> Self {
        Self { source, at: range.start, end: range.end }
    }

    pub fn rest(&self) -> &'a str {
        &self.source[self.at..self.end]
    }

    pub fn is_done(&self) -> bool {
        self.at >= self.end
    }

    pub fn next(&self) -> Option<char> {
        self.rest().chars().next()
    }

    pub fn starts_with(&self, text: &str) -> bool {
        self.rest().starts_with(text)
    }

    pub fn eat(&mut self, text: &str) -> bool {
        let is_there = self.starts_with(text);
        if is_there {
            self.at += text.len();
        }
        is_there
    }

    /// The first of `texts` that is next, so the longer ones have to come first.
    pub fn eat_any<'b>(&mut self, texts: &[&'b str]) -> Option<&'b str> {
        texts.iter().copied().find(|text| self.eat(text))
    }

    /// Goes on for as long as the letters are wanted.
    pub fn eat_while(&mut self, is_wanted: impl Fn(char) -> bool) -> Range<usize> {
        let start = self.at;
        let rest = self.rest();
        self.at += rest.find(|c| !is_wanted(c)).unwrap_or(rest.len());
        start..self.at
    }

    /// Spaces and tabs, but no line breaks.
    pub fn skip_spaces(&mut self) {
        self.eat_while(|c| c == ' ' || c == '\t');
    }

    pub fn skip_line(&mut self) {
        self.eat_while(|c| c != '\n');
    }

    /// Where `text` comes next, before the end of the line.
    pub fn find_in_line(&self, text: &str) -> Option<usize> {
        let line = self.rest().split('\n').next().unwrap_or_default();
        line.find(text).map(|position| self.at + position)
    }

    /// Whether nothing follows on this line.
    pub fn is_at_line_end(&self) -> bool {
        self.rest().trim_start_matches([' ', '\t', '\r']).starts_with('\n') || self.rest().trim().is_empty()
    }
}
