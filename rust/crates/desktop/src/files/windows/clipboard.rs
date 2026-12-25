//! Files on the clipboard, which Explorer can paste, and the other way round.

use super::native;
use clipboard_win::{Clipboard, SysResult, options::NoClear, raw};
use std::{path::PathBuf, sync::mpsc::Sender};

/// Only one program at a time may use it.
const ATTEMPTS: usize = 10;

pub fn copy(paths: &[PathBuf]) {
    if let Err(error) = try_copy(paths) {
        tracing::warn!("The files did not get on the clipboard: {error}");
    }
}

fn try_copy(paths: &[PathBuf]) -> SysResult<()> {
    let names: Vec<String> = paths.iter().map(|path| native(path).to_string_lossy().into_owned()).collect();
    let _open = Clipboard::new_attempts(ATTEMPTS)?;
    raw::empty()?;
    raw::set_file_list_with(&names, NoClear)?;
    // For programs that only know text.
    raw::set_string_with(&names.join("\r\n"), NoClear)
}

pub fn ask_for_copied(answer: Sender<Vec<PathBuf>>) {
    let mut paths = Vec::new();
    if let Ok(_open) = Clipboard::new_attempts(ATTEMPTS) {
        // Fails when there is something else on it, and then there are no files.
        let _ = raw::get_file_list_path(&mut paths);
    }
    // Nobody waits any longer if it took too long.
    let _ = answer.send(paths);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copied_files_can_be_pasted() {
        copy(&["C:/Users/me/Übung 1.pdf".into(), "C:/a.md".into()]);
        let (answer, copied) = std::sync::mpsc::channel();
        ask_for_copied(answer);
        let expected: [PathBuf; 2] = [r"C:\Users\me\Übung 1.pdf".into(), r"C:\a.md".into()];
        assert_eq!(copied.recv().unwrap(), expected);
    }
}
