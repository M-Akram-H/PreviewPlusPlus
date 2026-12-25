//! Colours code well enough to read, without a grammar per language.
//!
//! Swift: tokenize in CodeSyntaxHighlighter.swift

mod lines;
mod markup;
mod numbers;
mod styles;

use crate::{
    Span, Token,
    languages::{self, Kind, Language, Quote},
};
use std::collections::HashMap;

/// Longer code stays as it is.
const MAX_LENGTH: usize = 400_000;

/// `language` is a name such as "python" or "py".
pub fn spans(language: &str, code: &str) -> Vec<Span> {
    spans_in(languages::find(language), code)
}

pub fn spans_in(language: &Language, code: &str) -> Vec<Span> {
    let mut found = Found::default();
    if code.len() <= MAX_LENGTH {
        read(language, code, 0, &mut found);
    }
    found.spans
}

/// Reads code that begins at `start` in a longer text.
fn read(language: &Language, code: &str, start: usize, found: &mut Found) {
    found.start = start;
    match language.kind {
        Kind::Plain => {}
        Kind::Diff => lines::diff(code, found),
        Kind::Markup => markup::page(code, start, found),
        Kind::Php if code.contains("<?") => markup::php(language, code, start, found),
        Kind::Styles => styles::read(language, code, found),
        _ => Reader::new(language, code).read(found),
    }
}

#[derive(Default)]
struct Found {
    spans: Vec<Span>,
    /// Where the code that is being read begins.
    start: usize,
}

impl Found {
    fn add(&mut self, from: usize, to: usize, token: Token) {
        let (from, to) = (from + self.start, to + self.start);
        match self.spans.last_mut() {
            // `=>` is one sign.
            Some((last, before)) if last.end == from && *before == token => last.end = to,
            _ => self.spans.push((from..to, token)),
        }
    }
}

struct Reader<'a> {
    language: &'a Language,
    code: &'a str,
    /// All the words that the language knows.
    words: HashMap<&'a str, Token>,
    position: usize,
    /// The word in front of the current one, in the same line.
    last: &'a str,
}

/// What follows one of these gets its name here.
const NAMES_FUNCTION: [&str; 10] = ["def", "fn", "func", "function", "fun", "sub", "proc", "defun", "defn", "macro"];
const NAMES_TYPE: [&str; 10] =
    ["class", "struct", "enum", "interface", "trait", "protocol", "union", "record", "object", "extends"];

impl<'a> Reader<'a> {
    fn new(language: &'a Language, code: &'a str) -> Self {
        let mut words = HashMap::new();
        for (list, token) in
            [(language.types, Token::Type), (language.keywords, Token::Keyword), (language.literals, Token::Number)]
        {
            words.extend(list.split(' ').map(|word| (word, token)));
        }
        Self { language, code, words, position: 0, last: "" }
    }

    fn read(mut self, found: &mut Found) {
        while let Some(next) = self.code[self.position..].chars().next() {
            let from = self.position;
            let (length, token) = self.part(next);
            self.position += length;
            if let Some(token) = token {
                found.add(from, self.position, token);
            }
            if next == '\n' {
                self.last = "";
            }
        }
    }

    fn rest(&self) -> &'a str {
        &self.code[self.position..]
    }

    /// The letter in front of the current place.
    fn before(&self) -> Option<char> {
        self.code[..self.position].chars().next_back()
    }

    /// The current line up to here.
    fn line_before(&self) -> &'a str {
        let before = &self.code[..self.position];
        &before[before.rfind('\n').map_or(0, |index| index + 1)..]
    }

    /// The length of the next part, and what it is. `None` for what stays without a colour.
    fn part(&mut self, next: char) -> (usize, Option<Token>) {
        let (language, rest) = (self.language, self.rest());
        if next.is_whitespace() {
            return (next.len_utf8(), None);
        }
        if let Some(length) = self.comment() {
            return (length, Some(Token::Comment));
        }
        if matches!(language.kind, Kind::Settings | Kind::Assembly | Kind::Batch)
            && let Some(found) = self.start_of_line()
        {
            return found;
        }
        if let Some(length) = self.string() {
            let is_name = matches!(language.kind, Kind::Json | Kind::Settings) && follows(&rest[length..], ":");
            return (length, Some(if is_name { Token::Property } else { Token::Text }));
        }
        if language.has_single_letters && next == '\'' {
            let length = single_letter(rest);
            let token = if length.is_some() { Token::Text } else { Token::Type };
            let length = length.unwrap_or_else(|| 1 + prefix(&rest[1..], is_word));
            return (length, (length > 1).then_some(token));
        }
        if next == '/'
            && language.has_patterns
            && self.expects_value()
            && let Some(length) = pattern(rest)
        {
            return (length, Some(Token::Text));
        }
        if language.kind == Kind::Commands && next == '\\' {
            let length = prefix(&rest[1..], |char| char.is_ascii_alphabetic() || char == '@');
            // `\%` is a letter.
            let length = length.max(rest[1..].chars().next().map_or(0, char::len_utf8));
            return (1 + length, Some(Token::Keyword));
        }
        if let Some(length) = self.variable(next) {
            let is_known = self.known(&rest[..length]);
            return (length, Some(is_known.unwrap_or(Token::Property)));
        }
        if matches!(next, '@' | '#') && !self.before().is_some_and(is_word) {
            let length = prefix(&rest[1..], is_word);
            if length > 0 && !rest[1..].starts_with(|c: char| c.is_ascii_digit()) {
                return (1 + length, Some(if next == '@' { Token::Property } else { Token::Keyword }));
            }
        }
        if next.is_ascii_digit() {
            return numbers::number(rest);
        }
        if is_word(next) {
            let word = &rest[..self.length_of_word()];
            // Names in other scripts have no colour of their own.
            let token = if word.is_ascii() { self.name(word) } else { None };
            self.last = word;
            return (word.len(), token);
        }
        if rest.starts_with("...") || rest.starts_with("..<") {
            return (3, Some(Token::Operator));
        }
        (next.len_utf8(), sign(next))
    }

    fn comment(&self) -> Option<usize> {
        let (language, rest) = (self.language, self.rest());
        if let Some((_, length)) = language
            .block_comments
            .iter()
            .filter_map(|(open, close)| Some((open, rest.strip_prefix(open)?.find(close)? + open.len() + close.len())))
            .next()
        {
            return Some(length);
        }
        // What starts a program is one in every language.
        let is_program = self.position == 0 && rest.starts_with("#!") && !rest.starts_with("#![");
        let is_apart =
            !language.needs_gap || self.before().is_none_or(|before| before.is_whitespace() || before == ';');
        let starts = |sign: &&str| match rest.get(..sign.len()) {
            Some(start) if language.ignores_case => start.eq_ignore_ascii_case(sign),
            start => start == Some(sign),
        };
        let is_comment = is_program || is_apart && language.line_comments.iter().any(starts);
        is_comment.then(|| rest.find('\n').unwrap_or(rest.len()))
    }

    /// Up to the closing quote. Without one, a quote is only a quote.
    fn string(&self) -> Option<usize> {
        let rest = self.rest();
        let is_after_value = |before: char| is_word(before) || matches!(before, ')' | ']' | '}' | '\'' | '.');
        if self.language.has_transposes && rest.starts_with('\'') && self.before().is_some_and(is_after_value) {
            return None;
        }
        self.language.quotes.iter().find_map(|quote| quoted(quote, rest))
    }

    /// `$name`, `${name}` and `$(name)`
    fn variable(&self, next: char) -> Option<usize> {
        if !self.language.variables.contains(next) || next == '%' && self.before().is_some_and(|c| !c.is_whitespace()) {
            return None;
        }
        let rest = &self.rest()[1..];
        for (open, close) in [('{', '}'), ('(', ')')] {
            if let Some(inner) = rest.strip_prefix(open) {
                let length = prefix(inner, |char| is_word(char) || ":-./#%*@!^,?=".contains(char));
                return inner[length..].starts_with(close).then_some(length + 3);
            }
        }
        let mut length = prefix(rest, is_word);
        // `$env:PATH` and `$Module::name`
        if matches!(self.language.label, "PowerShell" | "Perl") {
            let behind = rest[length..].trim_start_matches(':');
            if length > 0 && behind.starts_with(is_word) {
                length = rest.len() - behind.len() + prefix(behind, is_word);
            }
        }
        let is_special = length == 0 && next == '$' && rest.starts_with(['@', '#', '?', '*', '!', '$', '<', '^']);
        (length > 0 || is_special).then_some(1 + length.max(1))
    }

    fn length_of_word(&self) -> usize {
        let rest = self.rest();
        let signs = self.language.word_signs;
        let mut length = 0;
        for (index, char) in rest.char_indices() {
            let end = index + char.len_utf8();
            let goes_on = || rest[end..].chars().next().is_some_and(is_word);
            let is_sign = signs.contains(char) && (!matches!(char, '-' | '.' | '/') || goes_on());
            if !is_word(char) && !is_sign {
                break;
            }
            length = end;
        }
        length
    }

    fn known(&self, word: &str) -> Option<Token> {
        match self.words.get(word) {
            Some(token) => Some(*token),
            None if self.language.ignores_case => self.words.get(word.to_ascii_lowercase().as_str()).copied(),
            None => None,
        }
    }

    fn name(&self, word: &str) -> Option<Token> {
        let rest = &self.rest()[word.len()..];
        let is_member = self.before() == Some('.') && !self.code[..self.position].ends_with("..");
        let is_mixed =
            word.starts_with(|c: char| c.is_ascii_uppercase()) && word.contains(|c: char| c.is_ascii_lowercase());
        let is_macro = self.language.label == "Rust" && rest.starts_with(['!']) && follows(&rest[1..], "([{");
        match self.language.kind {
            Kind::Commands => None,
            // In settings, only the first word is a name.
            Kind::Settings => {
                let is_inner = follows(rest, ":") && self.line_before().trim_end().ends_with(['{', ',']);
                if is_inner { Some(Token::Property) } else { self.known(word) }
            }
            Kind::Json if follows(rest, ":") => Some(Token::Property),
            _ if is_member && word != "await" => {
                Some(if follows(rest, "(") { Token::Function } else { Token::Property })
            }
            _ if NAMES_FUNCTION.contains(&self.last) && self.is_right_behind() => Some(Token::Function),
            _ if NAMES_TYPE.contains(&self.last) && self.is_right_behind() && self.known(word).is_none() => {
                Some(Token::Type)
            }
            _ => self.known(word).or_else(|| match () {
                () if follows(rest, "(") || is_macro => Some(Token::Function),
                // `Get-Item`
                () if self.language.label == "PowerShell" && word.contains('-') => Some(Token::Function),
                () => is_mixed.then_some(Token::Type),
            }),
        }
    }

    /// Whether there is nothing but a space between the last word and here.
    fn is_right_behind(&self) -> bool {
        let before = self.code[..self.position].trim_end_matches([' ', '\t']);
        before.ends_with(self.last)
    }

    /// Whether a value can start here, so that `/` does not divide.
    fn expects_value(&self) -> bool {
        const BEFORE_VALUE: [&str; 14] = [
            "return", "typeof", "case", "in", "of", "delete", "void", "throw", "and", "or", "not", "if", "unless",
            "when",
        ];
        let before = self.code[..self.position].trim_end_matches([' ', '\t']);
        match before.chars().next_back() {
            None => true,
            Some(last) if is_word(last) => BEFORE_VALUE.contains(&self.last),
            Some(last) => "(,=:[!&|?{};+*%~\n".contains(last),
        }
    }
}

fn sign(char: char) -> Option<Token> {
    match char {
        '{' | '}' | '[' | ']' | '(' | ')' | ',' | ';' | '.' => Some(Token::Punctuation),
        '=' | '+' | '-' | '*' | '/' | '<' | '>' | '!' | '&' | '|' | '^' | '~' | '%' | '?' | ':' => {
            Some(Token::Operator)
        }
        _ => None,
    }
}

fn is_word(char: char) -> bool {
    char.is_alphanumeric() || char == '_'
}

fn prefix(text: &str, matches: impl Fn(char) -> bool) -> usize {
    text.find(|c| !matches(c)).unwrap_or(text.len())
}

/// Whether one of `signs` comes next in the same line.
fn follows(rest: &str, signs: &str) -> bool {
    rest.trim_start_matches([' ', '\t']).chars().next().is_some_and(|next| signs.contains(next))
}

/// How long the string at the start of `rest` is.
fn quoted(quote: &Quote, rest: &str) -> Option<usize> {
    let inner = rest.strip_prefix(quote.open)?;
    let mut skipped = false;
    for (index, char) in inner.char_indices() {
        if std::mem::take(&mut skipped) {
            continue;
        }
        if inner[index..].starts_with(quote.close) {
            return Some(quote.open.len() + index + quote.close.len());
        }
        match char {
            '\\' if quote.escapes => skipped = true,
            '\n' if !quote.spans_lines => return None,
            _ => {}
        }
    }
    None
}

/// `'a'`, `'\n'` or `'\u{1F600}'`
fn single_letter(rest: &str) -> Option<usize> {
    let inner = &rest[1..];
    let letter = inner.chars().next()?;
    let length = if letter == '\\' {
        let line = &inner[..prefix(inner, |char| char != '\n')];
        1 + line.get(2..)?.find('\'')? + 1
    } else {
        letter.len_utf8()
    };
    inner[length..].starts_with('\'').then_some(length + 2)
}

/// `/a[/]b/gi`
fn pattern(rest: &str) -> Option<usize> {
    let (mut is_escaped, mut is_in_brackets) = (false, false);
    for (index, char) in rest.char_indices().skip(1) {
        match char {
            '\n' => return None,
            _ if is_escaped => is_escaped = false,
            '\\' => is_escaped = true,
            '[' => is_in_brackets = true,
            ']' => is_in_brackets = false,
            '/' if !is_in_brackets => {
                let flags = prefix(&rest[index + 1..], |char| char.is_ascii_lowercase());
                return Some(index + 1 + flags);
            }
            _ => {}
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use Token::*;

    fn colored(language: &str, code: &str) -> Vec<(String, Token)> {
        spans(language, code).into_iter().map(|(range, token)| (code[range].to_owned(), token)).collect()
    }

    fn check(language: &str, code: &str, expected: &[(&str, Token)]) {
        let expected: Vec<_> = expected.iter().map(|(text, token)| ((*text).to_owned(), *token)).collect();
        assert_eq!(colored(language, code), expected, "{code}");
    }

    #[test]
    fn finds_the_usual_parts() {
        check(
            "rust",
            "let x = 42; // größe\n\"a\\\"b\" /* c */",
            &[
                ("let", Keyword),
                ("=", Operator),
                ("42", Number),
                (";", Punctuation),
                ("// größe", Comment),
                ("\"a\\\"b\"", Text),
                ("/* c */", Comment),
            ],
        );
        check(
            "swift",
            "@State a.b = Foo(1)",
            &[
                ("@State", Property),
                (".", Punctuation),
                ("b", Property),
                ("=", Operator),
                ("Foo", Function),
                ("(", Punctuation),
                ("1", Number),
                (")", Punctuation),
            ],
        );
    }

    #[test]
    fn numbers_come_in_many_forms() {
        check(
            "c",
            "0xFF 1_000 1.5e-3 3px 1.x",
            &[
                ("0xFF", Number),
                ("1_000", Number),
                ("1.5e-3", Number),
                ("1", Number),
                (".", Punctuation),
                ("x", Property),
            ],
        );
    }

    #[test]
    fn data_and_markup_have_names() {
        check(
            "json",
            "{\"a\": \"b\", 1: true}",
            &[
                ("{", Punctuation),
                ("\"a\"", Property),
                (":", Operator),
                ("\"b\"", Text),
                (",", Punctuation),
                ("1", Number),
                (":", Operator),
                ("true", Number),
                ("}", Punctuation),
            ],
        );
        check("yaml", "a: b # c", &[("a", Property), (":", Operator), ("# c", Comment)]);
        check(
            "html",
            "<a href=\"x\">",
            &[("<a", Property), ("href", Function), ("=", Operator), ("\"x\"", Text), (">", Operator)],
        );
    }

    #[test]
    fn unclosed_strings_and_other_scripts_are_harmless() {
        check("py", "'open\nif größe", &[("if", Keyword)]);
        check("klingon", "let x", &[("let", Keyword)]);
        for code in ["", "'", "\\", "\"\\", "@", "#1", "0x", "1.", "1e", "<", "</", "<!--", "/*", "é\u{301}="] {
            for language in languages::all() {
                spans_in(language, code);
            }
        }
    }

    /// The parts of one kind.
    fn all(language: &str, code: &str, token: Token) -> Vec<String> {
        colored(language, code).into_iter().filter(|(_, found)| *found == token).map(|(text, _)| text).collect()
    }

    #[test]
    fn every_language_reads_every_text() {
        let texts = [
            include_str!("mod.rs"),
            include_str!("styles.rs"),
            "<?php echo 'ü'; ?><p class=x>é</p><style>a{b:c}</style><script>let a = /x/;</script",
            "a: ü\n\tb = 'c\n[d]\n:e\n%f% $(g) ${h $i::j \\k 'l' 'm n \"\"\" o",
        ];
        for language in languages::all() {
            for text in texts {
                let mut end = 0;
                for (range, _) in spans_in(language, text) {
                    assert!(end <= range.start && range.start < range.end, "{}: {range:?}", language.label);
                    assert!(text.get(range.clone()).is_some(), "{}: {range:?}", language.label);
                    end = range.end;
                }
            }
        }
    }

    #[test]
    fn quotes_mean_something_else_in_every_language() {
        assert_eq!(all("rust", "fn f<'a>(x: &'a str) -> char { 'ü' }", Text), ["'ü'"]);
        assert_eq!(all("rust", "fn f<'a>(x: &'a u8)", Type), ["'a", "'a", "u8"]);
        assert_eq!(
            all("rust", "r#\"a \"b\" \\\"# '\\'' '\\u{1F600}'", Text),
            ["r#\"a \"b\" \\\"#", "'\\''", "'\\u{1F600}'"]
        );
        assert_eq!(all("python", "\"\"\"a\n'b\"\"\"\nf'{x}'", Text), ["\"\"\"a\n'b\"\"\"", "'{x}'"]);
        assert_eq!(all("js", "`a\n${b}` 'c'", Text), ["`a\n${b}`", "'c'"]);
        assert_eq!(all("sh", "echo 'a\nb\\' don't", Text), ["'a\nb\\'"]);
        assert_eq!(all("matlab", "a' * b' + 'c'", Text), ["'c'"]);
        assert_eq!(all("c", "it's\nint a = 'b';", Text), ["'b'"], "never further than the line");
    }

    #[test]
    fn comments_start_in_many_ways() {
        assert_eq!(all("lua", "-- a\nb --[[ c\nd ]] e", Comment), ["-- a", "--[[ c\nd ]]"]);
        assert_eq!(all("sh", "echo $# a#b # c", Comment), ["# c"]);
        assert_eq!(all("bat", "REM a\necho b\n:: c", Comment), ["REM a", ":: c"]);
        assert_eq!(all("tex", "50\\% a % b", Comment), ["% b"]);
        assert_eq!(all("js", "#!/usr/bin/env node\na", Comment), ["#!/usr/bin/env node"]);
        assert_eq!(all("rust", "#![allow(x)]", Comment), Vec::<String>::new());
        assert_eq!(all("ps1", "<# a\nb #> c # d", Comment), ["<# a\nb #>", "# d"]);
    }

    #[test]
    fn names_are_known_by_what_is_in_front_of_them() {
        assert_eq!(all("rust", "fn new<T>() { println!(\"\") } a != (b)", Function), ["new", "println"]);
        assert_eq!(all("python", "class Tree:\n    def grow(self): self.size = max(1, 2)", Function), ["grow", "max"]);
        assert_eq!(all("python", "class tree: pass", Type), ["tree"]);
        assert_eq!(all("js", "a.default.map(b)", Property), ["default"]);
        assert_eq!(all("ps1", "Get-ChildItem $env:PATH -Recurse", Function), ["Get-ChildItem"]);
        assert_eq!(all("ps1", "$env:PATH", Property), ["$env:PATH"]);
        assert_eq!(all("sh", "echo $HOME ${a[1]} $1", Property), ["$HOME", "$1"]);
    }

    #[test]
    fn case_matters_only_where_it_does() {
        assert_eq!(all("sql", "Select a FROM b", Keyword), ["Select", "FROM"]);
        assert_eq!(all("python", "If a", Keyword), Vec::<String>::new());
    }

    #[test]
    fn patterns_are_no_division() {
        assert_eq!(all("js", "a = /[\"'/]x\\//gi; b / c / d", Text), ["/[\"'/]x\\//gi"]);
        assert_eq!(all("js", "return /a/", Text), ["/a/"]);
    }

    #[test]
    fn pages_have_other_languages_inside() {
        let page = "<p id=a>Don't (be) Afraid &amp; 1</p><style>p { color: red }</style><script>let x = 1</script>";
        assert_eq!(all("html", page, Keyword), ["p", "let"]);
        assert_eq!(all("html", page, Number), ["&amp;", "1"]);
        assert_eq!(all("html", page, Text), ["a"]);
        assert_eq!(all("php", "<p>if</p><?php if ($a) { } ?><b>if</b>", Keyword), ["<?php", "if", "?>"]);
        assert_eq!(all("php", "if ($a)", Property), ["$a"]);
    }

    #[test]
    fn styles_have_properties_and_values() {
        let code = "a:hover, .big { color: #fff; margin: -1.5em 50% }";
        assert_eq!(all("css", code, Property), ["color", "margin"]);
        assert_eq!(all("css", code, Number), ["#fff", "1.5em", "50%"]);
        assert_eq!(all("css", code, Type), [".big"]);
    }

    #[test]
    fn settings_have_names_at_the_start_of_a_line() {
        assert_eq!(all("yaml", "- my-key: http://a.b\n  c: {d: 1}", Property), ["my-key", "c", "d"]);
        assert_eq!(all("ini", "[Desktop Entry]\nName[de]=Über = x", Property), ["Name[de]"]);
        assert_eq!(all("ini", "[Desktop Entry]\na=b", Type), ["[Desktop Entry]"]);
        assert_eq!(all("makefile", "all: a.o\n\tcc -o x=1 $(CC) $@", Property), ["all", "$(CC)", "$@"]);
    }

    #[test]
    fn lines_say_what_they_are() {
        check("diff", "@@ 1\n-a\n+b\n c", &[("@@ 1", Function), ("-a", Property), ("+b", Text)]);
        assert_eq!(all("asm", "main:\n  mov eax, 1 ; a", Keyword), ["mov"]);
        assert_eq!(all("bat", ":start\ngoto start", Function), [":start"]);
        assert_eq!(all("tex", "\\frac{a}{b}", Keyword), ["\\frac"]);
    }

    #[test]
    fn plain_text_stays_plain() {
        check("text", "let x = 'a'", &[]);
    }
}
