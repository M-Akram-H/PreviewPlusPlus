//! How the paths of files are written.
//!
//! The app puts a `/` between their parts on every system, as links and web addresses do. Windows
//! understands that as well: `C:/Users/me/Note.md`.

use std::{
    io,
    path::{Path, PathBuf},
};

/// Where something that exists really is, with every symlink resolved.
pub fn real_path(path: impl AsRef<Path>) -> io::Result<PathBuf> {
    path.as_ref().canonicalize().map(usual)
}

/// A path the way the app writes it.
pub fn path_text(path: impl AsRef<Path>) -> String {
    let text = path.as_ref().to_string_lossy();
    if cfg!(windows) { text.replace('\\', "/") } else { text.into_owned() }
}

/// Windows answers with `\\?\C:\Users`, which only some programs understand.
fn usual(path: PathBuf) -> PathBuf {
    if cfg!(windows) { path.to_str().and_then(without_prefix).map_or(path, PathBuf::from) } else { path }
}

fn without_prefix(path: &str) -> Option<String> {
    let rest = path.strip_prefix(r"\\?\")?;
    if let Some(share) = rest.strip_prefix(r"UNC\") {
        return Some(format!(r"\\{share}"));
    }
    (rest.as_bytes().get(1) == Some(&b':')).then(|| rest.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_paths_lose_their_prefix() {
        assert_eq!(without_prefix(r"\\?\C:\Users\me").as_deref(), Some(r"C:\Users\me"));
        assert_eq!(without_prefix(r"\\?\UNC\server\share\a.md").as_deref(), Some(r"\\server\share\a.md"));
        // A disk without a letter has no other name.
        assert_eq!(without_prefix(r"\\?\Volume{1}\a.md"), None);
        assert_eq!(without_prefix(r"C:\Users\me"), None);
    }

    #[test]
    fn a_path_is_written_with_slashes() {
        let folder = tempfile::tempdir().unwrap();
        std::fs::create_dir(folder.path().join("a")).unwrap();
        let text = path_text(real_path(folder.path().join("a").join("..").join("a")).unwrap());
        assert!(text.ends_with("/a") && !text.contains('\\') && !text.contains(".."), "{text}");
        assert!(model::file::is_absolute(&text), "{text}");
    }

    #[cfg(unix)]
    #[test]
    fn elsewhere_a_backslash_is_a_letter_like_any_other() {
        assert_eq!(path_text(r"/home/a\b.md"), r"/home/a\b.md");
    }
}
