//! Names for files and folders.

use crate::{LibraryError, Result};
use std::path::{Path, PathBuf};

/// Returns the trimmed name if it works on Linux and Windows alike, so folders can be shared.
pub fn check_name(name: &str) -> Result<&str> {
    let name = name.trim();
    let is_forbidden = |c: char| c.is_control() || r#"/\:*?"<>|"#.contains(c);
    if name.is_empty()
        || name.starts_with('.')
        || name.ends_with('.')
        || name.contains(is_forbidden)
        || name.len() > 240
        || is_device(name)
    {
        return Err(LibraryError::BadName(name.to_owned()));
    }
    Ok(name)
}

/// Windows keeps some names for itself, whatever comes after the first dot.
fn is_device(name: &str) -> bool {
    let name = name.split('.').next().unwrap_or_default().trim_end().to_ascii_uppercase();
    let is_numbered = |kind| name.strip_prefix(kind).is_some_and(|rest: &str| rest.len() == 1 && rest >= "1");
    ["CON", "PRN", "AUX", "NUL"].contains(&name.as_str()) || is_numbered("COM") || is_numbered("LPT")
}

/// `name` in `folder`, or "name 2", "name 3" and so on when it is taken.
pub fn free_path(folder: &Path, name: &str) -> PathBuf {
    let (stem, extension) = split(name);
    first_free(folder, stem, &extension)
}

/// "name copy" in `folder`, or "name copy 2", "name copy 3" and so on when it is taken.
/// The dots in a folder's name mean nothing.
pub fn free_copy(folder: &Path, name: &str, is_folder: bool) -> PathBuf {
    let (stem, extension) = if is_folder { (name, String::new()) } else { split(name) };
    first_free(folder, &format!("{stem} copy"), &extension)
}

fn split(name: &str) -> (&str, String) {
    match name.rsplit_once('.') {
        Some((stem, extension)) if !stem.is_empty() => (stem, format!(".{extension}")),
        _ => (name, String::new()),
    }
}

fn first_free(folder: &Path, stem: &str, extension: &str) -> PathBuf {
    let numbered = (2..).map(|number| folder.join(format!("{stem} {number}{extension}")));
    std::iter::once(folder.join(format!("{stem}{extension}")))
        .chain(numbered)
        .find(|path| path.symlink_metadata().is_err())
        .expect("the numbers do not run out")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_ordinary_names_only() {
        assert_eq!(check_name("  Übung 1.pdf ").unwrap(), "Übung 1.pdf");
        for good in ["Console.md", "com.md", "COM12", "Notes on NUL.md"] {
            assert!(check_name(good).is_ok(), "{good}");
        }
        for bad in ["", "  ", ".hidden", "..", "a/b", r"a\b", "what?", "dot.", "con.md", "Com1"] {
            assert!(check_name(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn numbers_taken_names() {
        let folder = tempfile::tempdir().unwrap();
        std::fs::write(folder.path().join("a.md"), "").unwrap();
        std::fs::write(folder.path().join("a 2.md"), "").unwrap();
        assert_eq!(free_path(folder.path(), "a.md"), folder.path().join("a 3.md"));
        assert_eq!(free_path(folder.path(), "b.md"), folder.path().join("b.md"));
        assert_eq!(free_copy(folder.path(), "a.md", false), folder.path().join("a copy.md"));
        std::fs::write(folder.path().join("a copy.md"), "").unwrap();
        assert_eq!(free_copy(folder.path(), "a.md", false), folder.path().join("a copy 2.md"));
        assert_eq!(free_copy(folder.path(), "Dr. No", true), folder.path().join("Dr. No copy"));
    }
}
