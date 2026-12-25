//! The app's place in the menu of the system. Only an AppImage has to ask for it.

use super::App;
use crate::api;
use leptos::{prelude::*, task::spawn_local};

impl App {
    pub fn put_in_menu(self, is_wanted: bool) {
        spawn_local(async move {
            let shown = match api::put_in_menu(is_wanted).await {
                Ok(()) => is_wanted,
                Err(error) => {
                    self.report(error);
                    !is_wanted
                }
            };
            self.capabilities.update(|capabilities| capabilities.in_menu = Some(shown));
            if shown && is_wanted {
                self.tell("Preview++ is in the app menu now, and in “Open With”.");
            }
        });
    }
}
