use super::*;
use advice::Severity;

const DIAGRAMS: &str = include_str!("../../examples/diagrams.txt");
/// What people write, and what a click on the button makes of it.
const MISTAKES: &str = include_str!("../../examples/mistakes.txt");

fn words(source: &str) -> Vec<&str> {
    read(source).places.into_iter().map(|place| &source[place]).collect()
}

#[test]
fn correct_diagrams_are_left_alone() {
    for source in DIAGRAMS.split("===\n") {
        let reading = read(source);
        assert!(reading.kind.is_some() && reading.problems.is_empty(), "{source}\n{:?}", reading.problems);
    }
}

#[test]
fn mistakes_are_explained_and_corrected() {
    let mut failed = Vec::new();
    for entry in MISTAKES.split("===\n") {
        let (wrong, right) = entry.split_once("=>\n").unwrap();
        let (wrong, right) = (wrong.trim_end(), right.trim_end());
        let reading = read(wrong);
        let Some(problem) = reading.errors().next() else {
            failed.push(format!("{wrong}\n  nothing was found"));
            continue;
        };
        let mut fixed = wrong.to_owned();
        if let Some(fix) = &problem.fix {
            fixed.replace_range(fix.range.clone(), &fix.text);
        }
        let left = read(&fixed).errors().next().cloned();
        if fixed.trim_end() != right || left.is_some() {
            failed.push(format!("{wrong}\n  {}\n{fixed}\n  {left:?}", problem.message));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n\n"));
}

/// Whatever is typed, nothing may stop the editor.
#[test]
fn no_text_is_too_strange() {
    let signs = ["[", "]", "(", "{", "}", "|", "\"", "-", ">", ":", ";", ",", "end", "\n", "é", "→"];
    for source in DIAGRAMS.split("===\n") {
        for (at, letter) in source.char_indices() {
            read(&source[..at]);
            read(&format!("{}{}", &source[..at], &source[at + letter.len_utf8()..]));
            for sign in signs {
                read(&format!("{}{sign}{}", &source[..at], &source[at..]));
            }
        }
    }
}

#[test]
fn every_range_is_part_of_the_text() {
    for source in DIAGRAMS.split("===\n").chain(MISTAKES.split("===\n")) {
        let reading = read(source);
        let fixes = reading.problems.iter().filter_map(|problem| problem.fix.as_ref().map(|fix| &fix.range));
        for range in reading.places.iter().chain(reading.problems.iter().map(|problem| &problem.range)).chain(fixes) {
            assert!(source.get(range.clone()).is_some(), "{range:?} in\n{source}");
        }
    }
}

#[test]
fn places_are_the_words_one_writes() {
    assert_eq!(words("flowchart TD\n  A[Start] -->|yes| B{\"Is it?\"}\n  B --> C"), ["Start", "yes", "Is it?", "C"]);
    assert_eq!(
        words("sequenceDiagram\n  Ann->>Ben: Hello\n  loop Often\n  Ben-->>Ann: Hi\n  end"),
        ["Hello", "Often", "Hi"]
    );
    assert_eq!(words("pie title Pets\n  \"Dogs\" : 3"), ["Pets", "Dogs", "3"]);
    assert_eq!(words("mindmap\n  root((Middle))\n    One"), ["Middle", "One"]);
    assert_eq!(words("gantt\n  section A\n  Read :r1, 2026-01-05, 3d"), ["A", "Read", "r1", "2026-01-05", "3d"]);
}

#[test]
fn two_ways_to_write_a_name_are_a_hint() {
    let problems = read("flowchart TD\n  Start --> Middle\n  start --> End").problems;
    let [problem] = &problems[..] else { panic!("{problems:?}") };
    assert_eq!((problem.severity, problem.fix.as_ref().unwrap().text.as_str()), (Severity::Hint, "Start"));
}

#[test]
fn an_empty_diagram_offers_a_start() {
    let problems = read(" \n").problems;
    assert_eq!(problems[0].severity, Severity::Gap);
    assert!(read(&problems[0].fix.as_ref().unwrap().text).problems.is_empty());
}
