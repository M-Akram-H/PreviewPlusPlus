//! How sharp the pictures of the pages are.
//!
//! While zooming, a picture is stretched, as in every browser. A sharp one takes its place once the zoom settles and
//! the picture has arrived. Pages that come into view have a small picture until then, which was fetched ahead.

use crate::browser::{self, AtHand, Debounce, once_ready, settled};
use leptos::prelude::*;

/// Pixels per point of the small pictures. That is enough to read them, and they are there in no time.
const SMALL: f64 = 1.0;
/// How many pages before and after those on the screen have a small picture ready.
const AROUND: usize = 3;
/// How long the zoom has to rest, in milliseconds.
const REST: u64 = 180;
/// What is on the screen comes first. The pages around it wait this long, in milliseconds.
const LATER: u64 = 300;

/// The size that the pictures are made for, in CSS pixels per point. All pages share it, so that one that comes into
/// view while the zoom changes does not ask for a picture of every size on the way.
pub fn sharpness(scale: Memo<f64>) -> Signal<f64> {
    settled(scale, REST)
}

/// The picture to show of a page: the wanted one as soon as it is there, and before the first of them a small one.
pub fn best(wanted: Memo<Option<String>>, small: impl Fn(f64) -> Option<String> + 'static) -> Memo<Option<String>> {
    let ready = once_ready(wanted);
    let small = StoredValue::new_local(small);
    Memo::new(move |_| ready.get().or_else(|| small.with_value(|small| small(SMALL))))
}

/// Pixels per point for pages of this size. `None` before the size is known.
pub fn pixels_per_point(scale: f64) -> Option<f64> {
    // Steps of a quarter let nearby zoom levels share a picture.
    (scale > 0.0).then(|| (scale * browser::pixel_ratio() * 4.0).ceil() / 4.0)
}

/// Has the small pictures of the pages around these ready. There is no address for a page that does not exist.
pub fn fetch_ahead(shown: Memo<Vec<usize>>, address: impl Fn(usize, f64) -> Option<String> + 'static) {
    let (at_hand, later) = (AtHand::new(), Debounce::new(LATER));
    Effect::new(move || {
        let around = shown.with(|shown| around(shown));
        let addresses = around.into_iter().filter_map(|index| address(index, SMALL)).collect();
        later.run(move || at_hand.keep(addresses));
    });
}

fn around(shown: &[usize]) -> Vec<usize> {
    let (Some(&first), Some(&last)) = (shown.first(), shown.last()) else { return Vec::new() };
    (first.saturating_sub(AROUND)..first).chain(last + 1..=last + AROUND).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_neighbours_of_what_is_shown_are_fetched_ahead() {
        assert_eq!(around(&[12, 13]), [9, 10, 11, 14, 15, 16]);
        assert_eq!(around(&[1]), [0, 2, 3, 4]);
        assert!(around(&[]).is_empty());
    }
}
