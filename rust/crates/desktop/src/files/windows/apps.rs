//! "Open With": the other programs that can open a file.

use super::items::{Items, with_shell};
use model::file::OtherApp;
use std::path::Path;
use windows::{
    Win32::{
        System::Com::CoTaskMemFree,
        UI::Shell::{
            ASSOC_FILTER_RECOMMENDED, ASSOCF_NONE, ASSOCSTR_FRIENDLYAPPNAME, AssocQueryStringW, IAssocHandler,
            SHAssocEnumHandlers,
        },
    },
    core::{HSTRING, PWSTR, Result},
};

/// This app itself, which is no other one.
const OWN_PROGRAM: &str = "previewplusplus.exe";

pub fn apps_for(path: &Path) -> Vec<OtherApp> {
    let Some(kind) = kind(path) else { return Vec::new() };
    let listed = with_shell(|| {
        let usual = usual_app(&kind);
        let app = |handler: &IAssocHandler| {
            let (id, name) = (id(handler)?, name(handler)?);
            Ok(OtherApp { is_default: Some(&name) == usual.as_ref(), id, name })
        };
        Ok(handlers(&kind)?.iter().map(app).filter_map(Result::ok).collect::<Vec<_>>())
    });
    let mut apps = listed.unwrap_or_else(|error| {
        tracing::warn!("Windows does not say what opens {kind} files: {error}");
        Vec::new()
    });
    apps.retain(|app| !app.id.to_lowercase().ends_with(OWN_PROGRAM));
    apps.sort_by_key(|app| (!app.is_default, app.name.to_lowercase()));
    apps.dedup_by(|a, b| a.id == b.id);
    apps
}

pub fn open_with(path: &Path, wanted: &str) {
    let Some(kind) = kind(path) else { return };
    let opened = with_shell(|| {
        let handlers = handlers(&kind)?;
        let Some(app) = handlers.iter().find(|handler| id(handler).is_ok_and(|id| id == wanted)) else {
            tracing::warn!("There is no app {wanted} any more");
            return Ok(());
        };
        // SAFETY: the app gets a parcel that keeps itself alive.
        unsafe { app.Invoke(&Items::find([path])?.parcel()?) }
    });
    if let Err(error) = opened {
        tracing::error!("{wanted} did not open: {error}");
    }
}

/// `.pdf`, by which Windows tells what a file is.
fn kind(path: &Path) -> Option<String> {
    Some(format!(".{}", path.extension()?.to_str()?))
}

fn handlers(kind: &str) -> Result<Vec<IAssocHandler>> {
    // SAFETY: the list writes at most the one it has room for.
    unsafe {
        let list = SHAssocEnumHandlers(&HSTRING::from(kind), ASSOC_FILTER_RECOMMENDED)?;
        Ok(std::iter::from_fn(|| {
            let mut next = [None];
            list.Next(&mut next, None).ok()?;
            let [next] = next;
            next
        })
        .collect())
    }
}

/// Its path, or what Windows calls it if it is from the store.
fn id(app: &IAssocHandler) -> Result<String> {
    // SAFETY: the text is ours, and `owned` gives it back.
    unsafe { app.GetName().map(|text| owned(text)) }
}

fn name(app: &IAssocHandler) -> Result<String> {
    // SAFETY: as above
    unsafe { app.GetUIName().map(|text| owned(text)) }
}

/// # Safety
/// The text must come from the shell and must not be used any more.
unsafe fn owned(text: PWSTR) -> String {
    unsafe {
        let copy = String::from_utf16_lossy(text.as_wide());
        CoTaskMemFree(Some(text.as_ptr().cast()));
        copy
    }
}

/// The name of the app that a double click opens.
fn usual_app(kind: &str) -> Option<String> {
    let mut name = [0; 260];
    let mut length = name.len() as u32;
    let place = Some(PWSTR(name.as_mut_ptr()));
    // SAFETY: `length` says how much room there is.
    let found = unsafe {
        AssocQueryStringW(ASSOCF_NONE, ASSOCSTR_FRIENDLYAPPNAME, &HSTRING::from(kind), None, place, &mut length)
    };
    // It counts the zero at the end.
    found.is_ok().then(|| String::from_utf16_lossy(&name[..(length as usize).saturating_sub(1)]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_are_known_by_their_endings() {
        assert_eq!(kind(Path::new("C:/a/b.tar.PDF")).as_deref(), Some(".PDF"));
        assert_eq!(kind(Path::new("C:/a.b/c")), None);
        assert!(apps_for(Path::new("C:/a/b.no-such-ending")).iter().all(|app| !app.id.is_empty()));
    }
}
