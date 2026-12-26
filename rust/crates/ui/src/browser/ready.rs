//! Pictures that can be drawn at once, so that none of them flashes or leaves a hole while it is on its way.

use super::pictures::load;
use leptos::{prelude::*, task::spawn_local};
use std::collections::HashMap;
use web_sys::HtmlImageElement;

/// Follows an address as soon as its picture has arrived completely. Until then, the one before stays.
pub fn once_ready(wanted: Memo<Option<String>>) -> Signal<Option<String>> {
    let shown = RwSignal::new(None);
    // Browsers may forget what nobody uses.
    let kept = StoredValue::new_local(None);
    Effect::new(move || {
        let Some(address) = wanted.get() else { return };
        spawn_local(async move {
            let picture = load(&address).await;
            // Something else may be wanted by now.
            if wanted.try_get_untracked().flatten().as_ref() == Some(&address) {
                kept.try_set_value(picture);
                shown.try_set(Some(address));
            }
        });
    });
    shown.into()
}

/// Pictures that will probably be needed soon, by their address. `None` while they are on their way.
#[derive(Clone, Copy)]
pub struct AtHand(StoredValue<HashMap<String, Option<HtmlImageElement>>, LocalStorage>);

impl AtHand {
    pub fn new() -> Self {
        Self(StoredValue::new_local(HashMap::new()))
    }

    /// Fetches what is missing, and lets go of the rest.
    pub fn keep(self, addresses: Vec<String>) {
        self.0.update_value(|known| known.retain(|address, _| addresses.contains(address)));
        for address in addresses {
            if self.0.with_value(|known| known.contains_key(&address)) {
                continue;
            }
            self.0.update_value(|known| drop(known.insert(address.clone(), None)));
            spawn_local(async move {
                let picture = load(&address).await;
                self.0.try_update_value(|known| known.get_mut(&address).map(|place| *place = picture));
            });
        }
    }
}
