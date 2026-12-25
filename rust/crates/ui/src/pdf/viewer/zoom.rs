//! How large the pages are.

use super::{Viewer, start_of_pages};
use crate::pdf::geometry::{
    held::Held,
    layout::{Layout, NATURAL_SCALE},
};
use leptos::prelude::*;
use model::session::Zoom;

impl Viewer {
    /// A document that has just been opened gets the zoom from the settings.
    pub(super) fn choose_zoom(self) {
        Effect::new(move || {
            let (page, is_new) = self.view.with(|view| (view.page, view.zoom.is_none()));
            let size = self.document.info.with(|info| info.as_ref().and_then(|info| info.pages.get(page).copied()));
            if let (true, Some(size)) = (is_new, size) {
                let zoom = self.app.settings.with_untracked(|settings| {
                    let views = &settings.views;
                    if size.width > size.height { views.landscape_zoom } else { views.portrait_zoom }
                });
                self.set_zoom(zoom.zoom());
            }
        });
    }

    pub fn zoom_factor(self) -> f64 {
        self.layout.with(|layout| layout.scale) / NATURAL_SCALE
    }

    /// Changes the zoom by a share of the page's own size, but never past a zoom that fits. What is `at` a
    /// place in the view stays there, or else what is in the middle.
    pub fn zoom_by(self, by: f64, at: Option<(f64, f64)>) {
        let held = self.hold(at);
        let current = untrack(|| self.zoom_factor());
        let (layout, page) = self.view.with_untracked(|view| (view.pdf_layout, view.page));
        let fits = self.document.info.with_untracked(|info| {
            let pages = info.as_ref().map(|info| info.pages.as_slice()).unwrap_or_default();
            [Zoom::FitWidth, Zoom::FitPage].map(|zoom| {
                (
                    zoom,
                    Layout::new(pages, layout, zoom, self.size.get_untracked(), start_of_pages(self.app), page).scale
                        / NATURAL_SCALE,
                )
            })
        });
        self.set_zoom(Zoom::step(current, by, &fits));
        if untrack(|| self.zoom_factor()) != current {
            self.held.set_value(held);
        }
    }

    fn hold(self, at: Option<(f64, f64)>) -> Option<Held> {
        // A wheel may turn several times before the pages have moved. The first time counts.
        self.held.get_value().or_else(|| {
            let container = self.container.get_untracked()?;
            let scroll = (f64::from(container.scroll_left()), f64::from(container.scroll_top()));
            let (width, height) = self.size.get_untracked();
            let at = at.unwrap_or((width / 2.0, height / 2.0));
            self.layout.with_untracked(|layout| Held::new(layout, scroll, at))
        })
    }

    pub fn set_zoom(self, zoom: Zoom) {
        self.app.update_view(self.pane, |view| view.zoom = Some(zoom));
    }
}
