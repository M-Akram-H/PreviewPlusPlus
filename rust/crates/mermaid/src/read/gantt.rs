//! Tasks and when they are done.

use super::{Reader, lines::Line, trimmed};
use advice::Problem;
use std::ops::Range;

/// Lines that are no tasks.
const SETTINGS: [&str; 16] = [
    "title",
    "dateFormat",
    "axisFormat",
    "tickInterval",
    "excludes",
    "includes",
    "todayMarker",
    "weekday",
    "weekend",
    "section",
    "topAxis",
    "inclusiveEndDates",
    "click",
    "gantt",
    "displayMode",
    "displayMode:",
];
const TAGS: [&str; 5] = ["done", "active", "crit", "milestone", "vert"];

impl Reader<'_> {
    pub(super) fn gantt(&mut self) {
        let lines = self.body();
        let format = lines.iter().find(|line| line.word().0 == "dateFormat");
        // Only this one is so common that its dates are worth a look.
        let is_usual = format.is_none_or(|line| self.source[trimmed(self.source, line.rest())] == *"YYYY-MM-DD");
        let ids: Vec<String> = lines.iter().filter_map(|line| self.id_of(line)).collect();
        for line in lines {
            match line.word().0 {
                "title" | "section" => self.place(line.rest()),
                known if SETTINGS.contains(&known) => {}
                _ => self.task(&line, &ids, is_usual),
            }
        }
    }

    /// What a task says about itself, behind its name.
    fn facts(&self, line: &Line) -> Option<Vec<Range<usize>>> {
        let colon = line.range.start + line.text.find(':')?;
        let pieces = self.split(colon + 1..line.range.end, ',').into_iter().map(|piece| trimmed(self.source, piece));
        Some(pieces.collect())
    }

    /// `Write : crit, w1, 2024-01-01, 3d`
    fn id_of(&self, line: &Line) -> Option<String> {
        if SETTINGS.contains(&line.word().0) {
            return None;
        }
        let facts = self.facts(line)?;
        let left: Vec<_> = facts.into_iter().filter(|fact| !TAGS.contains(&&self.source[fact.clone()])).collect();
        (left.len() == 3).then(|| self.source[left[0].clone()].to_owned())
    }

    fn task(&mut self, line: &Line, ids: &[String], is_usual: bool) {
        let Some(facts) = self.facts(line) else {
            let end = line.range.end;
            let message =
                "Behind each task comes a “:”, when it starts and how long it takes, as in “Write : 2024-01-31, 3d”.";
            let first = first_fact(line.text).map(|at| line.range.start + at);
            let problem = Problem::error(line.range.clone(), message);
            return self.say(match first {
                Some(at) => problem.fix("Add :", at..at, ": "),
                None => problem.fix("Add : 1d", end..end, " : 1d"),
            });
        };
        let colon = line.range.start + line.text.find(':').unwrap_or_default();
        self.place(line.range.start..colon);
        for fact in facts {
            let text = &self.source[fact.clone()];
            if text.is_empty() || TAGS.contains(&text) {
                continue;
            }
            self.place(fact.clone());
            if let Some(after) = text.strip_prefix("after ").or_else(|| text.strip_prefix("until ")) {
                for id in after.split_whitespace().filter(|id| !ids.iter().any(|known| known == id)) {
                    let at = fact.start + text.find(id).unwrap_or_default();
                    let message = format!(
                        "There is no task with the short name “{id}”. It stands in front of the date: “Write : {id}, 2024-01-31, 3d”."
                    );
                    let problem = Problem::hint(at..at + id.len(), message);
                    let near = advice::closest(id, ids.iter().map(String::as_str));
                    self.say(match near {
                        Some(near) => problem.fix(format!("Write {near}"), at..at + id.len(), near),
                        None => problem,
                    });
                }
            } else if is_usual && let Some(problem) = wrong_date(text) {
                self.say(Problem::hint(fact, problem));
            }
        }
    }
}

/// Where a date or a length starts that has no colon in front of it.
fn first_fact(text: &str) -> Option<usize> {
    let mut at = 0;
    for word in text.split(' ') {
        let bare = word.trim_end_matches(',');
        let is_date = bare.len() == 10 && bare.chars().all(|c| c.is_ascii_digit() || c == '-');
        let is_length = bare.len() > 1
            && bare.ends_with(['d', 'w', 'h', 'm'])
            && bare[..bare.len() - 1].chars().all(|c| c.is_ascii_digit());
        if at > 0 && (is_date || is_length || TAGS.contains(&bare) && word.ends_with(',') || bare == "after") {
            return Some(at);
        }
        at += word.len() + 1;
    }
    None
}

/// What is wrong with something that looks like a date.
fn wrong_date(text: &str) -> Option<String> {
    let parts: Vec<&str> = text.split(['-', '.', '/']).collect();
    let [first, second, third] = parts[..] else { return None };
    if !parts.iter().all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_digit())) {
        return None;
    }
    if first.len() != 4 || !text.contains('-') {
        return Some(format!("Dates are written year-month-day, such as 2024-01-31. “{text}” is not."));
    }
    let (year, month, day): (u32, u32, u32) = (first.parse().ok()?, second.parse().ok()?, third.parse().ok()?);
    let days = match month {
        2 if year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400)) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => return Some(format!("There is no month {month}. Dates are written year-month-day.")),
    };
    (day == 0 || day > days).then(|| format!("Month {month} has no day {day}."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_the_calendar() {
        assert_eq!(wrong_date("2024-02-29"), None);
        assert!(wrong_date("2023-02-29").is_some() && wrong_date("2024-13-01").is_some());
        assert!(wrong_date("31.01.2024").is_some() && wrong_date("3d").is_none() && wrong_date("w-1").is_none());
        assert_eq!(first_fact("Write it 2024-01-01, 3d"), Some(9));
    }
}
