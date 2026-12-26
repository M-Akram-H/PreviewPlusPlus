//! Whether the graphics card draws the windows.
//!
//! The browser engines use it by themselves, and draw with the processor if there is none. What WebKit cannot
//! deal with is a card whose driver is broken: the page ends, and an empty window stays behind. So the page
//! comes back without the card, which gets its next chance with the next version of the app. The engine of
//! Windows does all of this by itself.

use std::{
    fs,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

/// Contains the version of the app that had to do without.
const FILE: &str = "graphics.txt";
const VERSION: &str = env!("CARGO_PKG_VERSION");
/// Whatever ends a page later than this after it was opened, it is not the driver.
#[cfg_attr(windows, allow(dead_code))]
pub const TRIAL: Duration = Duration::from_secs(20);

#[derive(Clone)]
pub struct Graphics {
    file: PathBuf,
    uses_card: Arc<AtomicBool>,
}

impl Graphics {
    pub fn new(data: &Path) -> Self {
        let file = data.join(FILE);
        let has_failed = fs::read_to_string(&file).is_ok_and(|version| version.trim() == VERSION);
        Self { file, uses_card: Arc::new(AtomicBool::new(!has_failed)) }
    }

    /// The settings say so. That is asked again at the next start.
    pub fn do_without(&self) {
        self.uses_card.store(false, Ordering::Relaxed);
    }

    pub fn uses_card(&self) -> bool {
        self.uses_card.load(Ordering::Relaxed)
    }

    /// Whether the processor has to draw everything, so that the app should not ask too much of it.
    pub fn is_slow(&self) -> bool {
        !self.uses_card() || !has_card()
    }

    /// The windows do without the card from now on, also after the next start.
    #[cfg_attr(windows, allow(dead_code))]
    pub fn give_up(&self) {
        if self.uses_card.swap(false, Ordering::Relaxed) {
            tracing::warn!("The graphics card does not work with this app, so the processor draws the windows.");
            let _ = fs::write(&self.file, VERSION);
        }
    }
}

/// Whether there is a card that programs can draw with. Virtual computers often have none.
#[cfg(target_os = "linux")]
fn has_card() -> bool {
    let is_card = |entry: fs::DirEntry| entry.file_name().to_string_lossy().starts_with("renderD");
    let is_known = fs::read_dir("/dev/dri").is_ok_and(|cards| cards.flatten().any(is_card));
    // NVIDIA's own driver, and Linux inside Windows.
    is_known || ["/dev/nvidiactl", "/dev/dxg"].iter().any(|device| Path::new(device).exists())
}

/// Windows always has a driver, even if only a slow one, and does not tell which.
#[cfg(windows)]
fn has_card() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_broken_driver_is_remembered_until_the_next_version() {
        let data = tempfile::tempdir().unwrap();
        let start = || Graphics::new(data.path());
        assert!(start().uses_card());

        let graphics = start();
        let other_window = graphics.clone();
        graphics.give_up();
        assert!(!other_window.uses_card());
        assert!(!start().uses_card());

        fs::write(data.path().join(FILE), "0.1.0").unwrap();
        assert!(start().uses_card(), "another version of the app may get along with it");
    }

    #[test]
    fn the_settings_count_until_the_next_start() {
        let data = tempfile::tempdir().unwrap();
        let graphics = Graphics::new(data.path());
        graphics.do_without();
        assert!(!graphics.uses_card() && graphics.is_slow());
        assert!(Graphics::new(data.path()).uses_card());
    }
}
