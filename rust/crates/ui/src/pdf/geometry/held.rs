//! What stays in its place on the screen while the pages become larger or smaller.

use super::layout::Layout;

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
