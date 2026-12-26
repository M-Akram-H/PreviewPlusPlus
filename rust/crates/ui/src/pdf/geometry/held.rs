//! What stays in its place on the screen while the pages become larger or smaller.

use super::layout::{Anchor, Layout};

/// A spot on a page, or beside it, and where it is in the view.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Held {
    page: usize,
    /// In widths and heights of the page, from its upper left corner.
    spot: (f64, f64),
    at: (f64, f64),
}

impl Held {
    /// What is at a place in the view, which is scrolled by `scroll`.
    pub fn new(layout: &Layout, scroll: (f64, f64), at: (f64, f64)) -> Option<Self> {
        let (x, y) = (scroll.0 + at.0, scroll.1 + at.1);
        let page = layout.placed(layout.nearest(x, y)?.0)?;
        let spot = ((x - page.x) / page.width.max(1.0), (y - page.y) / page.height.max(1.0));
        Some(Self { page: page.index, spot, at })
    }

    /// How far to scroll the pages in their new size, so that the spot is where it was.
    pub fn scroll(&self, layout: &Layout) -> Option<(f64, f64)> {
        let page = layout.placed(self.page)?;
        Some((page.x + self.spot.0 * page.width - self.at.0, page.y + self.spot.1 * page.height - self.at.1))
    }
}

/// How far to scroll pages that have a new size, so that the reader stays where they were: at the spot they are
/// zooming at, or else at the words at the top. A scroll bar that comes or goes changes the view as well.
pub fn staying(layout: &Layout, held: Option<Held>, anchor: Anchor, middle: f64, width: f64) -> (f64, f64) {
    let same_words = || (middle * layout.width - width / 2.0, layout.offset(anchor));
    held.and_then(|held| held.scroll(layout)).unwrap_or_else(same_words)
}

/// What is in the middle of a view, as a share of the width of all pages.
pub fn middle(layout: &Layout, left: f64, width: f64) -> f64 {
    if layout.width <= width { 0.5 } else { (left + width / 2.0) / layout.width }
}

#[cfg(test)]
mod tests {
    use super::{super::layout::BELOW_PILLS, *};
    use model::{
        pdf::PageSize,
        session::{PdfLayout, Zoom},
    };

    fn layout(scale: f64) -> Layout {
        let page = PageSize { width: 600.0, height: 800.0 };
        Layout::new(&[page; 5], PdfLayout::Continuous, Zoom::Scale(scale), (1200.0, 900.0), BELOW_PILLS, 0)
    }

    #[test]
    fn the_spot_under_the_pointer_stays_there() {
        let (before, after) = (layout(2.0), layout(3.0));
        let (scroll, pointer) = ((8.0, 2_000.0), (900.0, 700.0));
        let spot = before.hit(scroll.0 + pointer.0, scroll.1 + pointer.1).unwrap();
        let held = Held::new(&before, scroll, pointer).unwrap();
        let (left, top) = held.scroll(&after).unwrap();
        let there = after.hit(left + pointer.0, top + pointer.1).unwrap();
        assert_eq!(spot.0, there.0);
        assert!((spot.1.x - there.1.x).abs() < 1e-6 && (spot.1.y - there.1.y).abs() < 1e-6);
        assert!(left > scroll.0, "the right side of the page was meant, so the view moves there");
    }

    #[test]
    fn pages_in_view_are_not_taken_away_while_zooming_in_a_long_document() {
        let view = (1600.0, 960.0);
        let layout = |scale| {
            let page = PageSize { width: 595.0, height: 842.0 };
            Layout::new(&[page; 289], PdfLayout::Continuous, Zoom::Scale(scale), view, BELOW_PILLS, 0)
        };
        for (scale, next) in [(0.8, 1.0), (1.0, 0.8), (3.0, 3.6), (7.3, 6.0)] {
            let (before, after) = (layout(scale), layout(next));
            let scroll = (0.0, before.top_of(200) + 100.0);
            let held = Held::new(&before, scroll, (800.0, 480.0));
            let (_, top) = staying(&after, held, before.anchor(scroll.1), 0.5, view.0);
            assert!(after.visible(top, view.1).contains(&200));
            assert!(!after.visible(scroll.1, view.1).contains(&200), "the old position is somewhere else entirely");
            // The same without the pointer, as when the window changes.
            let (_, top) = staying(&after, None, before.anchor(scroll.1), 0.5, view.0);
            assert!(after.visible(top, view.1).contains(&200));
        }
    }

    #[test]
    fn the_view_does_not_move_sideways_when_a_scroll_bar_comes() {
        let (layout, left) = (layout(4.0), 350.0);
        let place = |width| staying(&layout, None, layout.anchor(500.0), middle(&layout, left, 1_200.0), width);
        assert!((place(1_200.0).0 - left).abs() < 1e-6 && (place(1_200.0).1 - 500.0).abs() < 1e-6);
        assert!((place(1_100.0).0 - left - 50.0).abs() < 1e-6, "a smaller window shows the same middle");
        assert_eq!(middle(&layout, 0.0, 9_000.0), 0.5, "narrow pages are in the middle");
    }

    #[test]
    fn nothing_moves_when_nothing_changes() {
        let layout = layout(2.0);
        // The last one is above the first page.
        for (scroll, pointer) in [((8.0, 2_000.0), (900.0, 700.0)), ((0.0, 0.0), (3.0, 5.0))] {
            let (left, top) = Held::new(&layout, scroll, pointer).unwrap().scroll(&layout).unwrap();
            assert!((left - scroll.0).abs() < 1e-6 && (top - scroll.1).abs() < 1e-6);
        }
        assert_eq!(Held::new(&Layout::default(), (0.0, 0.0), (1.0, 1.0)), None);
    }
}
