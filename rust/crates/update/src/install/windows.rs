//! The installer for Windows. It puts the app into the user's own folder, so the system asks nobody
//! for permission.

use crate::{File, Release, Result, UpdateError};
use model::app::APP_ID;
use std::{
    env,
    path::{Path, PathBuf},
    process::Command,
};

/// Only the installer brings it along, see `packaging/windows/installer.nsi`.
const UNINSTALLER: &str = "uninstall.exe";
/// Makes it ask nothing and show nothing.
const QUIETLY: &str = "/S";

#[derive(Clone, Debug)]
pub struct Windows {
    /// The app's folder for files that it can do without.
    pub cache: PathBuf,
    pub program: PathBuf,
}

impl Windows {
    /// `None` if the running app was not installed.
    pub(super) fn here(cache: PathBuf) -> Option<Self> {
        Self::detect(env::current_exe().ok()?, cache)
    }

    fn detect(program: PathBuf, cache: PathBuf) -> Option<Self> {
        program.with_file_name(UNINSTALLER).exists().then_some(Self { cache, program })
    }
}

/// The installer for this processor.
pub(super) fn package(release: &Release) -> Option<&File> {
    let name = format!("{APP_ID}-{}-{}-setup.exe", release.version, env::consts::ARCH);
    release.files.iter().find(|file| file.name == name)
}

/// The running app keeps its files, because the installer only moves them out of the way.
pub(super) fn install(package: &Path) -> Result<()> {
    let status = Command::new(package).arg(QUIETLY).status()?;
    if status.success() { Ok(()) } else { Err(UpdateError::Refused(format!("The installer ended with {status}."))) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Install, Version};

    fn release(names: &[&str]) -> Release {
        let file = |name: &&str| File { name: (*name).into(), url: String::new(), size: 1, sha256: Some("00".into()) };
        Release { version: Version(0, 4, 0), files: names.iter().map(file).collect() }
    }

    #[test]
    fn only_the_installed_app_updates_itself() {
        let folder = tempfile::tempdir().unwrap();
        let program = folder.path().join("previewplusplus.exe");
        assert!(Windows::detect(program.clone(), "cache".into()).is_none(), "built here");
        std::fs::write(folder.path().join(UNINSTALLER), "").unwrap();
        assert_eq!(Windows::detect(program.clone(), "cache".into()).unwrap().program, program);
    }

    #[test]
    fn the_installer_for_this_processor_is_chosen() {
        let install = Install::Windows(Windows { cache: "cache".into(), program: "app.exe".into() });
        let ours = format!("previewplusplus-0.4.0-{}-setup.exe", env::consts::ARCH);
        let mut good = release(&["previewplusplus-0.4.0-1.fc45.x86_64.rpm", "SHA256SUMS", &ours]);
        assert_eq!(install.package(&good).unwrap().name, ours);
        assert_eq!(install.why_by_hand(&good), None);
        assert_eq!(install.newest(vec![release(&["previewplusplus-0.4.0-s390x-setup.exe"])]), None);
        assert_eq!(install.newest(vec![good.clone()]), Some(good.clone()));
        good.files[2].sha256 = None;
        assert!(install.why_by_hand(&good).unwrap().contains("checksum"));
    }

    #[cfg(windows)]
    #[test]
    fn the_installer_runs_quietly_and_the_result_is_checked() {
        let folder = tempfile::tempdir().unwrap();
        let script = |name: &str, text: &str| {
            let path = folder.path().join(name);
            std::fs::write(&path, format!("@echo off\r\n{text}\r\n")).unwrap();
            path
        };
        let program = script("program.cmd", "echo previewplusplus 0.4.0");
        let install = Install::Windows(Windows { cache: folder.path().into(), program });
        let setup = script("setup.cmd", "if not \"%1\"==\"/S\" exit 3");
        install.install(&setup, Version(0, 4, 0)).unwrap();
        assert!(matches!(install.install(&setup, Version(0, 5, 0)), Err(UpdateError::StillOld)));
        let broken = script("broken.cmd", "exit 2");
        let refused = install.install(&broken, Version(0, 4, 0)).unwrap_err().to_string();
        assert!(refused.contains('2'), "{refused}");
    }
}
