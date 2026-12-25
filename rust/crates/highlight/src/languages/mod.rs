//! What sets programming languages apart, as far as colouring and indenting are concerned.
//!
//! Swift: LanguageProfile in CodeSyntaxHighlighter.swift, which knows fewer of them.

mod braces;
mod others;
mod scripts;
mod web;

#[derive(Debug)]
pub struct Language {
    /// What people call it.
    pub label: &'static str,
    /// Its names in Markdown, the endings of its files, and files that are always named like this.
    pub names: &'static [&'static str],
    pub kind: Kind,
    /// What starts a comment that goes on until the end of the line.
    pub line_comments: &'static [&'static str],
    pub block_comments: &'static [(&'static str, &'static str)],
    /// The first one that fits counts.
    pub quotes: &'static [Quote],
    /// Separated by spaces, like the following.
    pub keywords: &'static str,
    pub types: &'static str,
    pub literals: &'static str,
    /// Signs in front of the names of variables.
    pub variables: &'static str,
    /// Signs that names can have inside.
    pub word_signs: &'static str,
    /// Whether `IF` is `if`.
    pub ignores_case: bool,
    /// `'a'` is a letter, and `'a` something else.
    pub has_single_letters: bool,
    /// `a'` is no quote.
    pub has_transposes: bool,
    /// A regular expression can stand between slashes.
    pub has_patterns: bool,
    /// Whether comments only start at the start of a word.
    pub needs_gap: bool,
    /// The line after one that ends like this is indented, as it always is after a bracket.
    pub opens: &'static [&'static str],
    /// The same for one that starts like this.
    pub starts: &'static [&'static str],
    /// How many spaces an indentation has where a file does not show it.
    pub indent: usize,
    pub uses_tabs: bool,
}

impl PartialEq for Language {
    fn eq(&self, other: &Self) -> bool {
        self.label == other.label
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Code,
    /// Its names are strings.
    Json,
    /// `name: value` and `name = value`
    Settings,
    /// `<name>`
    Markup,
    /// Code inside of `<?php ?>`, in a page
    Php,
    /// `name { property: value; }`
    Styles,
    /// `\name`
    Commands,
    /// The first word of a line says what it does.
    Assembly,
    Batch,
    Diff,
    /// Nothing has a colour.
    Plain,
}

#[derive(Clone, Copy, Debug)]
pub struct Quote {
    pub open: &'static str,
    pub close: &'static str,
    /// Whether a backslash takes the meaning away from the next letter.
    pub escapes: bool,
    pub spans_lines: bool,
}

const DOUBLE: Quote = Quote { open: "\"", close: "\"", escapes: true, spans_lines: false };
const SINGLE: Quote = Quote { open: "'", close: "'", escapes: true, spans_lines: false };
const BACKTICK: Quote = Quote { open: "`", close: "`", escapes: true, spans_lines: false };
const TEMPLATE: Quote = Quote { spans_lines: true, ..BACKTICK };
const RAW_BACKTICKS: Quote = Quote { escapes: false, ..TEMPLATE };
const TEXT: Quote = Quote { spans_lines: true, ..DOUBLE };
const RAW_TEXT: Quote = Quote { spans_lines: true, ..SINGLE };
const TRIPLE_DOUBLE: Quote = Quote { open: "\"\"\"", close: "\"\"\"", escapes: true, spans_lines: true };
const TRIPLE_SINGLE: Quote = Quote { open: "'''", close: "'''", escapes: true, spans_lines: true };

const C_LIKE: Language = Language {
    label: "",
    names: &[],
    kind: Kind::Code,
    line_comments: &["//"],
    block_comments: &[("/*", "*/")],
    quotes: &[DOUBLE, SINGLE],
    keywords: "",
    types: "",
    literals: "",
    variables: "",
    word_signs: "",
    ignores_case: false,
    has_single_letters: false,
    has_transposes: false,
    has_patterns: false,
    needs_gap: false,
    opens: &[],
    starts: &[],
    indent: 4,
    uses_tabs: false,
};

const HASH: Language = Language { line_comments: &["#"], block_comments: &[], ..C_LIKE };

const TAGS: Language =
    Language { kind: Kind::Markup, line_comments: &[], block_comments: &[("<!--", "-->")], ..C_LIKE };

const PLAIN: Language = Language { kind: Kind::Plain, line_comments: &[], block_comments: &[], quotes: &[], ..C_LIKE };

const FAMILIES: [&[Language]; 4] = [braces::LANGUAGES, scripts::LANGUAGES, web::LANGUAGES, others::LANGUAGES];

/// Most languages have much in common.
const OTHER: Language = Language {
    label: "Code",
    line_comments: &["//", "#"],
    quotes: &[TRIPLE_DOUBLE, TRIPLE_SINGLE, DOUBLE, SINGLE, BACKTICK],
    keywords: "as async await break case catch class const continue def default do else enum export extends finally fn for from func function if impl import in interface let match new not or private public return self static struct super switch this throw try type use var void where while with yield",
    types: "String Int Float Double Bool Array Map Set Object",
    literals: "true false True False nil null None undefined",
    ..C_LIKE
};

pub fn all() -> impl Iterator<Item = &'static Language> {
    FAMILIES.into_iter().flatten()
}

/// The language with this name, or what most languages have in common.
pub fn find(name: &str) -> &'static Language {
    known(name).unwrap_or(&OTHER)
}

fn known(name: &str) -> Option<&'static Language> {
    let name = name.trim().to_ascii_lowercase();
    all().find(|language| language.names.contains(&name.as_str()))
}

/// The language that files with this name are written in.
pub fn of_file(name: &str) -> Option<&'static Language> {
    let name = name.rsplit(['/', '\\']).next()?;
    let is_well_known = |language: &&Language| {
        let name = name.trim_start_matches('.').to_ascii_lowercase();
        // `make` and `python` are names, but not of files.
        WHOLE_NAMES.contains(&name.as_str()) && language.names.contains(&name.as_str())
    };
    if let Some(language) = all().find(is_well_known) {
        return Some(language);
    }
    // `Dockerfile.dev`
    let (stem, ending) = name.rsplit_once('.')?;
    if matches!(stem, "Dockerfile" | "Makefile") { known(stem) } else { known(ending) }
}

/// Files that say with their whole name what they are, in small letters and without a dot in front.
const WHOLE_NAMES: [&str; 34] = [
    "bash_profile",
    "bashrc",
    "brewfile",
    "clang-format",
    "clang-tidy",
    "cmakelists.txt",
    "codeowners",
    "containerfile",
    "dockerfile",
    "dockerignore",
    "editorconfig",
    "env",
    "envrc",
    "gemfile",
    "gitattributes",
    "gitconfig",
    "gitignore",
    "gitmodules",
    "gnumakefile",
    "jenkinsfile",
    "justfile",
    "makefile",
    "meson.build",
    "npmrc",
    "pkgbuild",
    "podfile",
    "procfile",
    "profile",
    "rakefile",
    "sconstruct",
    "vagrantfile",
    "vimrc",
    "zprofile",
    "zshrc",
];

/// The same, looking into the file where its name leaves something open.
pub fn of_text(name: &str, text: &str) -> &'static Language {
    let ending = name.rsplit_once('.').map(|(_, ending)| ending.to_ascii_lowercase());
    let has = |signs: &[&str]| signs.iter().any(|sign| text.contains(sign));
    match ending.as_deref() {
        Some("m") if !has(&["#import", "#include", "@interface", "@implementation", "@import"]) => find("matlab"),
        Some("h") if has(&["@interface", "@protocol"]) => find("objc"),
        Some("h") if has(&["class ", "namespace ", "template<", "template <", "std::"]) => find("cpp"),
        Some("pl") if text.trim_start().starts_with(":-") || has(&["\n:-"]) => find("prolog"),
        Some("cls") if has(&["VERSION 1.0 CLASS", "Attribute VB_"]) => find("vba"),
        _ => of_file(name).or_else(|| of_program(text)).unwrap_or_else(|| find("plain")),
    }
}

/// `#!/usr/bin/env python3`
fn of_program(text: &str) -> Option<&'static Language> {
    let line = text.lines().next()?.strip_prefix("#!")?;
    let mut words = line.split_whitespace().map(|word| word.rsplit('/').next().unwrap_or(word));
    let program = words.find(|word| *word != "env" && !word.starts_with('-') && !word.contains('='))?;
    let name = program.trim_end_matches(|char: char| char.is_ascii_digit() || char == '.');
    match name {
        "node" | "deno" | "bun" => Some(find("js")),
        "Rscript" => Some(find("r")),
        "dash" => Some(find("sh")),
        name => known(name),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn languages_have_several_names() {
        assert!(std::ptr::eq(find("PY"), find(" python ")));
        assert!(find("rs").keywords.contains("fn"));
        assert!(find("klingon").names.is_empty() && !find("").keywords.is_empty());
    }

    #[test]
    fn no_name_means_two_languages() {
        let mut names = HashMap::new();
        for language in all() {
            for name in language.names {
                assert_eq!(names.insert(*name, language.label), None, "{name} is also {}", language.label);
                assert_eq!(*name, name.to_ascii_lowercase());
            }
        }
        for name in WHOLE_NAMES {
            assert!(names.contains_key(name), "{name}");
        }
    }

    #[test]
    fn files_have_a_language() {
        let label = |name: &str| of_file(name).map(|language| language.label);
        assert_eq!(label("src/main.py"), Some("Python"));
        assert_eq!(label("C:\\work\\Program.CS"), Some("C#"));
        assert_eq!(label("a/Makefile"), Some("Makefile"));
        assert_eq!(label("Dockerfile.dev"), Some("Dockerfile"));
        assert_eq!(label("CMakeLists.txt"), Some("CMake"));
        assert_eq!(label(".bashrc"), Some("Shell"));
        assert_eq!(label("python"), None, "not everything without an ending");
        assert_eq!(label("a.py/notes"), None);
        assert_eq!(label("a.klingon"), None);
    }

    #[test]
    fn the_text_settles_what_the_name_leaves_open() {
        let label = |name: &str, text: &str| of_text(name, text).label;
        assert_eq!(label("a.m", "x = [1 2 3]';"), "MATLAB");
        assert_eq!(label("a.m", "#import <Foundation/Foundation.h>"), "Objective-C");
        assert_eq!(label("a.h", "class A;"), "C++");
        assert_eq!(label("a.h", "int a;"), "C");
        assert_eq!(label("run", "#!/usr/bin/env python3\n"), "Python");
        assert_eq!(label("run", "#!/bin/sh -e\n"), "Shell");
        assert_eq!(label("run", "#!/usr/bin/env -S node --no-warnings\n"), "JavaScript");
        assert_eq!(label("README", "Hello"), "Plain Text");
    }
}
