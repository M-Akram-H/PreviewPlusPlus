//! Zooming a picture keeps the spot under the pointer in its place on the screen.

use super::PictureDocument;
use crate::browser::before_it_shows;
use leptos::prelude::*;

type Pair = (f64, f64);

/// A spot of the picture, in widths and heights from its upper left corner, and where it is in the view.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Held {
    spot: Pair,
    at: Pair,
}

impl Held {
    /// What is at a place in the view, which shows this `place` of an area with the picture in its middle.
    fn new(picture: Pair, view: Pair, place: Pair, at: Pair) -> Self {
        let one = |picture: f64, view: f64, place: f64, at: f64| (place + at - edge(picture, view)) / picture.max(1.0);
        Self { spot: (one(picture.0, view.0, place.0, at.0), one(picture.1, view.1, place.1, at.1)), at }
    }

    /// The place to show of the picture in its new size, so that the spot is where it was.
    fn place(self, picture: Pair, view: Pair) -> Pair {
        let one = |picture: f64, view: f64, spot: f64, at: f64| edge(picture, view) + spot * picture - at;
        (one(picture.0, view.0, self.spot.0, self.at.0), one(picture.1, view.1, self.spot.1, self.at.1))
    }
}

/// Where the picture begins. A small one is in the middle.
fn edge(picture: f64, view: f64) -> f64 {
    ((view - picture) / 2.0).max(0.0)
}

impl PictureDocument {
    /// Holds on to what is `at` a place in the view, or else to what is in the middle, while the size changes.
    pub(super) fn hold(self, at: Option<Pair>) {
        let (view, picture) = (self.room.get_untracked(), self.shown.get_untracked());
        let at = at.unwrap_or((view.0 / 2.0, view.1 / 2.0));
        self.held.set_value(Some(Held::new(picture, view, self.stage.place(), at)));
    }

    /// Whatever changes the size of the picture, the same spot of it stays in the view.
    pub(super) fn keep_place(self) {
        Effect::new(move |before: Option<(Pair, Pair)>| {
            let (picture, view) = (self.shown.get(), self.room.get());
            // Held by the zoom, or else by its middle.
            let held = self.held.try_update_value(Option::take).flatten().or_else(|| {
                let (picture, view) = before?;
                Some(Held::new(picture, view, self.stage.place(), (view.0 / 2.0, view.1 / 2.0)))
            });
            let place = held.map_or((0.0, 0.0), |held| held.place(picture, view));
            before_it_shows(move || self.stage.resized(place));
            (picture, view)
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VIEW: Pair = (1_000.0, 800.0);

    #[test]
    fn the_spot_under_the_pointer_stays_there() {
        let (before, after) = ((1_500.0, 1_200.0), (3_000.0, 2_400.0));
        let held = Held::new(before, VIEW, (200.0, 100.0), (700.0, 50.0));
        assert_eq!(held.spot, (0.6, 0.125));
        assert_eq!(held.place(after, VIEW), (1_100.0, 250.0));
        assert_eq!(held.place(before, VIEW), (200.0, 100.0), "nothing moves when nothing changes");
    }

    #[test]
    fn a_small_picture_is_in_the_middle_until_it_fills_the_view() {
        let held = Held::new((500.0, 400.0), VIEW, (0.0, 0.0), (500.0, 400.0));
        assert_eq!(held.spot, (0.5, 0.5));
        assert_eq!(held.place((2_000.0, 1_600.0), VIEW), (500.0, 400.0));
    }
}
