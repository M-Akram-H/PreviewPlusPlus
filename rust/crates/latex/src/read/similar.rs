//! Guesses what was meant by a command that does not exist.

use crate::{knowledge, library};
use advice::distance;

/// What to write instead, with its backslash.
pub fn command_like(name: &str) -> Option<String> {
    if let Some(known) = knowledge::other_name(name) {
        return Some(known.to_owned());
    }
    // `\integral`: the English word instead of the command.
    if let Some(found) = library::search(name).first().filter(|found| found.item.has_word(name)) {
        return Some(found.item.source());
    }
    // `\alphax`: a letter was typed right behind a symbol.
    let split = (2..name.len()).rev().find(|&length| {
        knowledge::command(&name[..length]).is_some_and(|known| known.parts.is_empty() && name.len() - length <= 2)
    });
    if let Some(length) = split {
        return Some(format!("\\{} {}", &name[..length], &name[length..]));
    }
    let limit = if name.len() <= 4 { 1 } else { 2 };
    let commands = knowledge::commands().map(|command| command.name);
    closest(name, commands, limit).map(|close| format!("\\{close}"))
}

pub fn environment_like(name: &str) -> Option<&'static str> {
    closest(name, knowledge::environments(), 2)
}

/// Of equally close names, the one that is used more often.
fn closest(name: &str, known: impl Iterator<Item = &'static str>, limit: usize) -> Option<&'static str> {
    let near = known.filter(|known| known.len().abs_diff(name.len()) <= limit);
    let measured = near.map(|known| (distance(name, known), library::rarity(known), known));
    measured.filter(|(distance, ..)| *distance <= limit).min().map(|(.., known)| known)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guesses_what_was_meant() {
        for (wrong, right) in [
            ("farc", "\\frac"),
            ("fracc", "\\frac"),
            ("aplha", "\\alpha"),
            ("alphax", "\\alpha x"),
            ("sinx", "\\sin x"),
            ("integral", "\\int"),
            ("infinity", "\\infty"),
            ("Alpha", "A"),
            ("bm", "\\boldsymbol"),
        ] {
            assert_eq!(command_like(wrong).as_deref(), Some(right), "{wrong}");
        }
        assert_eq!(command_like("qwertz"), None);
        assert_eq!(environment_like("pmatirx"), Some("pmatrix"));
    }
}
