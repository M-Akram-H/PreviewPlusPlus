//! Giving files another name.

use std::{fs, io, path::Path, thread, time::Duration};

/// Together about a second.
const WAITS: [u64; 6] = [10, 30, 60, 120, 250, 500];

/// Like `fs::rename`, with some patience. On Windows, virus scanners and the search index hold on to a file
/// for a moment after it was written, and nobody can rename it then.
pub fn move_file(from: &Path, to: &Path) -> io::Result<()> {
    for wait in WAITS {
        match fs::rename(from, to) {
            Err(error) if is_held(&error) => thread::sleep(Duration::from_millis(wait)),
            result => return result,
        }
    }
    fs::rename(from, to)
}

/// "Access is denied" and "used by another process", as Windows numbers them.
fn is_held(error: &io::Error) -> bool {
    cfg!(windows) && matches!(error.raw_os_error(), Some(5 | 32))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_the_place_of_another_file() {
        let folder = tempfile::tempdir().unwrap();
        let (new, old) = (folder.path().join("new"), folder.path().join("old"));
        fs::write(&new, "new").unwrap();
        fs::write(&old, "old").unwrap();
        move_file(&new, &old).unwrap();
        assert_eq!((fs::read_to_string(&old).unwrap().as_str(), new.exists()), ("new", false));
        assert_eq!(move_file(&new, &old).unwrap_err().kind(), io::ErrorKind::NotFound);
    }

    #[cfg(windows)]
    #[test]
    fn waits_for_whoever_holds_the_file() {
        use std::os::windows::fs::OpenOptionsExt;
        let folder = tempfile::tempdir().unwrap();
        let (new, old) = (folder.path().join("new"), folder.path().join("old"));
        fs::write(&new, "new").unwrap();
        // Nobody else may do anything with it.
        let held = fs::File::options().read(true).share_mode(0).open(&new).unwrap();
        let scanner = thread::spawn(move || {
            thread::sleep(Duration::from_millis(150));
            drop(held);
        });
        move_file(&new, &old).unwrap();
        scanner.join().unwrap();
        assert!(old.exists());
    }
}
