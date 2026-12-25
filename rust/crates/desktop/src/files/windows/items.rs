//! Files as the shell knows them: by lists of ids instead of paths.

use super::native;
use std::{path::Path, thread};
use windows::{
    Win32::{
        System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize, IDataObject},
        UI::Shell::{
            BHID_DataObject, Common::ITEMIDLIST, ILFree, SHCreateShellItemArrayFromIDLists, SHParseDisplayName,
        },
    },
    core::{HSTRING, Result},
};

/// The ids of some files. Each list belongs to us until it is given back.
pub struct Items(Vec<*const ITEMIDLIST>);

impl Items {
    /// Fails if one of them does not exist.
    pub fn find<'a>(paths: impl IntoIterator<Item = &'a Path>) -> Result<Self> {
        let mut items = Self(Vec::new());
        for path in paths {
            let mut found = std::ptr::null_mut();
            // SAFETY: the name lives until the call returns, and `found` takes the list.
            unsafe { SHParseDisplayName(&HSTRING::from(native(path).as_path()), None, &mut found, 0, None)? };
            items.0.push(found);
        }
        Ok(items)
    }

    pub fn ids(&self) -> &[*const ITEMIDLIST] {
        &self.0
    }

    /// All of them in one parcel, as they are dragged and copied.
    pub fn parcel(&self) -> Result<IDataObject> {
        // SAFETY: the lists live as long as `self`, and the parcel keeps copies.
        unsafe { SHCreateShellItemArrayFromIDLists(&self.0)?.BindToHandler(None, &BHID_DataObject) }
    }
}

impl Drop for Items {
    fn drop(&mut self) {
        // SAFETY: each list came from the shell and is given back once.
        self.0.iter().for_each(|ids| unsafe { ILFree(Some(*ids)) });
    }
}

/// Lets `work` talk to the shell. That needs a thread which has not been used in another way, and
/// those of the server may have been.
pub fn with_shell<T: Send>(work: impl FnOnce() -> Result<T> + Send) -> Result<T> {
    let work = || {
        // SAFETY: the two calls belong together, and nothing of the shell outlives `work`.
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()? };
        let result = work();
        unsafe { CoUninitialize() };
        result
    };
    thread::scope(|scope| scope.spawn(work).join().unwrap_or_else(|panic| std::panic::resume_unwind(panic)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_files_that_exist_have_ids() {
        let folder = tempfile::tempdir().unwrap();
        let (file, gone) = (folder.path().join("Übung 1.pdf"), folder.path().join("gone.pdf"));
        std::fs::write(&file, "").unwrap();
        let count = with_shell(|| {
            let items = Items::find([file.as_path(), folder.path()])?;
            items.parcel()?;
            Ok(items.ids().len())
        });
        assert_eq!(count.unwrap(), 2);
        assert!(with_shell(|| Items::find([gone.as_path()]).map(drop)).is_err());
    }
}
