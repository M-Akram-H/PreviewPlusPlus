//! Notices when one thing seems to have two names. Mermaid draws two things then, which is hard to see.

use super::Name;
use advice::Problem;

/// Adds a hint for each name that is most likely another one with a slip in it.
pub fn look_for_twins(names: &[Name], problems: &mut Vec<Problem>) {
    let mut known: Vec<(&str, usize)> = Vec::new();
    for name in names {
        match known.iter_mut().find(|(text, _)| *text == name.text) {
            Some((_, times)) => *times += 1,
            None => known.push((&name.text, 1)),
        }
    }
    for name in names.iter().filter(|name| name.text.chars().count() >= 3) {
        let times_of = |text: &str| known.iter().find(|(known, _)| *known == text).map_or(0, |(_, times)| *times);
        if times_of(&name.text) > 1 {
            continue;
        }
        let first = |text: &str| names.iter().position(|name| name.text == text);
        let twin = known.iter().find(|(other, times)| {
            // Of two that are used once, the later one is the slip.
            let is_older = *times > 1 || first(other) < first(&name.text);
            is_older && is_slip(&name.text, other)
        });
        if let Some((twin, _)) = twin {
            let message = format!("“{}” is drawn as something else than “{twin}”. Did you mean the same?", name.text);
            let range = name.range.clone();
            problems.push(Problem::hint(range.clone(), message).fix(format!("Write {twin}"), range, *twin));
        }
    }
}

/// Only what nobody writes on purpose: another case, or two letters that have changed places. `Step1` and
/// `Step2` are two names.
fn is_slip(name: &str, other: &str) -> bool {
    if name == other {
        return false;
    }
    if name.to_lowercase() == other.to_lowercase() {
        return true;
    }
    let (a, b): (Vec<char>, Vec<char>) = (name.chars().collect(), other.chars().collect());
    let differ: Vec<usize> = (0..a.len().min(b.len())).filter(|index| a[*index] != b[*index]).collect();
    let is_letter = |c: char| c.is_alphabetic();
    a.len() == b.len()
        && matches!(differ[..], [i, j] if i + 1 == j && a[i] == b[j] && a[j] == b[i] && is_letter(a[i]) && is_letter(a[j]))
        && a.len() >= 4
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_slips_count() {
        assert!(is_slip("start", "Start") && is_slip("Strat", "Start"));
        assert!(!is_slip("Step1", "Step2") && !is_slip("Start", "Start") && !is_slip("AB", "BA"));
    }
}
