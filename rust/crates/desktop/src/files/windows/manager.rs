//! Explorer.

use super::items::{Items, with_shell};
use std::path::{Path, PathBuf};
use windows::{
    Win32::UI::Shell::{ILFindLastID, SHMultiFileProperties, SHOpenFolderAndSelectItems},
    core::Result,
};

/// Opens the folder of the first one and selects all that are in there.
pub fn reveal(paths: &[PathBuf]) {
    let Some(folder) = paths.first().map(|first| first.parent().unwrap_or(first)) else { return };
    if let Err(error) = with_shell(|| select(folder, paths)) {
        tracing::warn!("Explorer cannot point at files: {error}");
        // The folder is the next best thing.
        let _ = opener::open(super::native(folder));
    }
}

fn select(folder: &Path, paths: &[PathBuf]) -> Result<()> {
    let inside = paths.iter().map(PathBuf::as_path).filter(|path| path.parent() == Some(folder));
    let (folder, inside) = (Items::find([folder])?, Items::find(inside)?);
    // SAFETY: the last id of a list is a part of it, and the lists live until the end.
    unsafe {
        let names: Vec<_> = inside.ids().iter().map(|ids| ILFindLastID(*ids).cast_const()).collect();
        SHOpenFolderAndSelectItems(folder.ids()[0], Some(&names), 0)
    }
}

/// Shows "Properties". It belongs to the thread that asks for it, which has to be one with windows.
pub fn show_info(paths: &[PathBuf]) {
    let files = Items::find(paths.iter().map(PathBuf::as_path)).and_then(|items| items.parcel());
    // SAFETY: the parcel keeps itself alive.
    if let Err(error) = files.and_then(|files| unsafe { SHMultiFileProperties(&files, 0) }) {
        tracing::warn!("Explorer cannot tell about files: {error}");
    }
}
