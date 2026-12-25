//! Whether the graphics card draws the windows.
//!
//! The browser engines use it by themselves, and draw with the processor if there is none. What WebKit cannot
//! deal with is a card whose driver is broken: the page ends, and an empty window stays behind. So the page
//! comes back without the card, which gets its next chance with the next version of the app. The engine of
//! Windows does all of this by itself.

use std::{cell::Cell, fs, path::PathBuf, rc::Rc, time::Duration};

/// Contains the version of the app that had to do without.
const FILE: &str = "graphics.txt";
const VERSION: &str = env!("CARGO_PKG_VERSION");
/// Whatever ends a page later than this after it was opened, it is not the driver.
#[cfg_attr(windows, allow(dead_code))]
pub const TRIAL: Duration = Duration::from_secs(20);

#[derive(Clone)]
pub struct Graphics {
    file: PathBuf,
    uses_card: Rc<Cell<bool>>,
}

impl Graphics {
    /// `is_wanted` is what the settings say.
    pub fn new(data: PathBuf, is_wanted: bool) -> Self {
        let file = data.join(FILE);
        let has_failed = fs::read_to_string(&file).is_ok_and(|version| version.trim() == VERSION);
        Self { file, uses_card: Rc::new(Cell::new(is_wanted && !has_failed)) }
    }

    pub fn uses_card(&self) -> bool {
        self.uses_card.get()
    }

    /// The windows do without the card from now on, also after the next start.
    #[cfg_attr(windows, allow(dead_code))]
    pub fn give_up(&self) {
        if self.uses_card.replace(false) {
            tracing::warn!("The graphics card does not work with this app, so the processor draws the windows.");
            let _ = fs::write(&self.file, VERSION);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_broken_driver_is_remembered_until_the_next_version() {
        let data = tempfile::tempdir().unwrap();
        let start = |is_wanted| Graphics::new(data.path().to_owned(), is_wanted);
        assert!(start(true).uses_card());
        assert!(!start(false).uses_card(), "the settings decide");

        let graphics = start(true);
        let other_window = graphics.clone();
        graphics.give_up();
        assert!(!other_window.uses_card());
        assert!(!start(true).uses_card());

        fs::write(data.path().join(FILE), "0.1.0").unwrap();
        assert!(start(true).uses_card(), "another version of the app may get along with it");
    }
}
