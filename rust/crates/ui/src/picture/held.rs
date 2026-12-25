//! Zooming a picture keeps the spot under the pointer in its place on the screen.

use super::PictureDocument;
use leptos::prelude::*;
use web_sys::{DomRect, Element};

/// A spot of the picture, in widths and heights from its upper left corner, and where it is in the window.
#[derive(Clone, Copy)]
pub struct Held {
    spot: (f64, f64),
    at: (f64, f64),
}

impl PictureDocument {
    /// Holds on to what is `at` a place in the window, or else to what is in the middle of the view, until the
    /// picture is drawn in its new size.
    pub(super) fn hold(self, at: Option<(f64, f64)>) {
        // A wheel may turn several times until then. The first time counts.
        if self.held.with_value(Option::is_some) {
            return;
        }
        let Some((area, frame)) = self.area.get_untracked().and_then(|area| Some((bounds(&area), self.frame()?)))
        else {
            return;
        };
        let at = at.unwrap_or((area.left() + area.width() / 2.0, area.top() + area.height() / 2.0));
        let spot = ((at.0 - frame.left()) / frame.width().max(1.0), (at.1 - frame.top()) / frame.height().max(1.0));
        self.held.set_value(Some(Held { spot, at }));
        request_animation_frame(move || self.settle());
    }

    fn settle(self) {
        let held = self.held.try_update_value(Option::take).flatten();
        let area = self.area.try_get_untracked().flatten();
        let (Some(held), Some(area), Some(frame)) = (held, area, self.frame()) else { return };
        let off = (
            frame.left() + held.spot.0 * frame.width() - held.at.0,
            frame.top() + held.spot.1 * frame.height() - held.at.1,
        );
        area.set_scroll_left(area.scroll_left() + off.0.round() as i32);
        area.set_scroll_top(area.scroll_top() + off.1.round() as i32);
    }

    fn frame(self) -> Option<DomRect> {
        let area = self.area.try_get_untracked().flatten()?;
        Some(bounds(&area.query_selector(".picture-frame").ok()??))
    }
}

fn bounds(element: &Element) -> DomRect {
    element.get_bounding_client_rect()
}
