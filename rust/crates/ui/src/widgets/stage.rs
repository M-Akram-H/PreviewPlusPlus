//! Keeps pages and pictures steady while they become larger or smaller.
//!
//! The web view of Linux scrolls by itself, before the content is painted again. An area that gets larger content and
//! a new scroll position at once is empty until then, and so is everything that moves to a layer of its own. On a slow
//! computer, that takes half a second. What is painted again in the same place, on the other hand, stays until the new
//! picture is ready.
//!
//! That is why nothing scrolls while the size changes: the content is shifted instead. After a rest, the area scrolls
//! to where the reader is, and the shift goes. Meanwhile a still copy of what the reader sees lies on top.

use crate::browser::{Painted, before_it_shows};
use leptos::{ev, html, prelude::*};
use wasm_bindgen::JsCast;
use web_sys::{HtmlElement, HtmlImageElement, HtmlTextAreaElement};

/// How long the size has to rest before the area scrolls, in milliseconds.
const REST: u64 = 400;
/// How long to wait to be sure that what was painted can be seen.
const PAINTING: u64 = 250;

type Pair = (f64, f64);

#[derive(Clone, Copy)]
pub struct Stage {
    area: NodeRef<html::Div>,
    sheet: NodeRef<html::Div>,
    /// Holds the copy.
    cover: NodeRef<html::Div>,
    /// The size of the area.
    view: Signal<Pair>,
    /// The size of what is in it. It must not depend on how large the view is where the content is smaller.
    size: Signal<Pair>,
    /// How far the area can be scrolled. It never becomes smaller while the content is shifted.
    room: RwSignal<Pair>,
    /// How far the content is from where it belongs.
    shift: RwSignal<Option<Pair>>,
    is_covered: RwSignal<bool>,
    /// Where the area was scrolled to when it was asked the last time.
    known: StoredValue<Pair>,
    rest: Painted,
    painting: Painted,
}

impl Stage {
    pub fn new(area: NodeRef<html::Div>, view: Signal<Pair>, size: Signal<Pair>) -> Self {
        Self {
            area,
            sheet: NodeRef::new(),
            cover: NodeRef::new(),
            view,
            size,
            room: RwSignal::new((0.0, 0.0)),
            shift: RwSignal::new(None),
            is_covered: RwSignal::new(false),
            known: StoredValue::new((0.0, 0.0)),
            rest: Painted::new(REST),
            painting: Painted::new(PAINTING),
        }
    }

    /// Where the view is in the content, from the left and from the top.
    pub fn place(self) -> Pair {
        let (scroll, shift) = (self.scroll(), self.shift.get_untracked().unwrap_or_default());
        (scroll.0 - shift.0, scroll.1 - shift.1)
    }

    /// How far the area can be scrolled at the moment.
    pub fn room(self) -> Pair {
        self.room.get()
    }

    /// To be called whenever the content has a new size, with the place to show.
    pub fn resized(self, place: Pair) {
        if self.view.get_untracked() == (0.0, 0.0) {
            // Not on the screen yet.
            return;
        }
        if self.room.get_untracked() == (0.0, 0.0) {
            // There was nothing before, so nothing can flicker.
            self.room.set(self.size.get_untracked());
            before_it_shows(move || self.scroll_to(self.within(place)));
        } else {
            self.show(place);
        }
    }

    /// Shows another place of the content.
    pub fn go_to(self, place: Pair) {
        if self.shift.with_untracked(Option::is_some) { self.show(place) } else { self.scroll_to(place) }
    }

    /// To be called when the area was scrolled. Says whether that shows another place.
    pub fn scrolled(self) -> bool {
        // A hidden tab reports position zero, which is not where the reader left off.
        if self.is_hidden() {
            return false;
        }
        let (now, before) = (self.scroll(), self.known.get_value());
        self.known.set_value(now);
        let (is_shifted, is_covered) = (self.shift.with_untracked(Option::is_some), self.is_covered.get_untracked());
        if now == before {
            return !is_shifted && !is_covered;
        }
        self.uncover();
        if is_shifted {
            self.rest.run(move || self.settle());
        }
        true
    }

    /// To be called when somebody touches the content. They want to see what happens, and not a copy from before.
    fn touched(self) {
        if self.shift.try_with_untracked(Option::is_some) == Some(true) {
            self.uncover();
            self.rest.run(move || self.settle());
        }
    }

    fn show(self, place: Pair) {
        let (scroll, place) = (self.scroll(), self.within(place));
        self.known.set_value(scroll);
        self.shift.set(Some((scroll.0 - place.0, scroll.1 - place.1)));
        self.uncover();
        self.rest.run(move || self.settle());
    }

    /// Puts the content back to where it belongs, without anybody noticing.
    fn settle(self) {
        // Nothing scrolls in a hidden tab. The content can wait there until somebody comes.
        let Some(shift) = self.shift.get_untracked().filter(|_| !self.is_hidden()) else { return };
        if shift == (0.0, 0.0) {
            // It is there already.
            self.shift.set(None);
            self.room.set(self.size.get_untracked());
        } else if self.put_cover().is_some() {
            // An area that could not be scrolled before has to get ready for that first, or the copy goes along.
            // Smaller only comes at the end: if the area shrinks while it scrolls, the copy is gone for a moment.
            let size = self.size.get_untracked();
            self.room.update(|room| *room = (room.0.max(size.0), room.1.max(size.1)));
            self.painting.run(move || self.scroll_below());
        }
    }

    fn scroll_below(self) {
        if self.is_hidden() {
            return self.uncover();
        }
        if !self.is_cover_ready() {
            return self.painting.run(move || self.scroll_below());
        }
        let place = self.within(self.place());
        self.shift.set(Some((0.0, 0.0)));
        before_it_shows(move || {
            self.scroll_to(place);
            self.known.try_set_value(self.scroll());
            self.painting.run(move || {
                self.uncover();
                self.settle();
            });
        });
    }

    fn put_cover(self) -> Option<()> {
        let (sheet, cover) = (self.sheet.get_untracked()?, self.cover.get_untracked()?);
        let copy: HtmlElement = sheet.clone_node_with_deep(true).ok()?.dyn_into().ok()?;
        // A copy of a field is without what was written into it.
        let fields = |of: &HtmlElement| all::<HtmlTextAreaElement>(of, "textarea");
        for (field, copy) in fields(&sheet).iter().zip(fields(&copy)) {
            copy.set_value(&field.value());
        }
        let place = self.place();
        let style = copy.style();
        let _ = style.set_property("left", &format!("{}px", 0.0 - place.0));
        let _ = style.set_property("top", &format!("{}px", 0.0 - place.1));
        cover.replace_children_with_node_1(&copy);
        self.is_covered.set(true);
        Some(())
    }

    fn is_cover_ready(self) -> bool {
        let pictures = self.cover.get_untracked().map(|cover| all::<HtmlImageElement>(&cover, "img"));
        pictures.is_none_or(|pictures| pictures.iter().all(HtmlImageElement::complete))
    }

    fn uncover(self) {
        self.painting.cancel();
        if self.is_covered.try_get_untracked() == Some(true) {
            self.is_covered.set(false);
            if let Some(cover) = self.cover.get_untracked() {
                cover.replace_children_with_node_0();
            }
        }
    }

    fn within(self, place: Pair) -> Pair {
        within(place, self.size.get_untracked(), self.view.get_untracked())
    }

    fn is_hidden(self) -> bool {
        self.area.try_get_untracked().flatten().is_none_or(|area| area.client_height() == 0)
    }

    fn scroll(self) -> Pair {
        let area = self.area.try_get_untracked().flatten();
        area.map_or((0.0, 0.0), |area| (f64::from(area.scroll_left()), f64::from(area.scroll_top())))
    }

    fn scroll_to(self, place: Pair) {
        if let Some(area) = self.area.try_get_untracked().flatten() {
            area.set_scroll_left(place.0.round() as i32);
            area.set_scroll_top(place.1.round() as i32);
        }
    }
}

/// All elements of a kind inside another one.
fn all<T: JsCast>(element: &HtmlElement, selector: &str) -> Vec<T> {
    let Ok(found) = element.query_selector_all(selector) else { return Vec::new() };
    (0..found.length()).filter_map(|index| found.item(index)?.dyn_into().ok()).collect()
}

/// The place that an area can really scroll to: a whole number of pixels, and not past the ends.
fn within(place: Pair, size: Pair, view: Pair) -> Pair {
    let one = |place: f64, size: f64, view: f64| place.round().min((size - view).round()).max(0.0);
    (one(place.0, size.0, view.0), one(place.1, size.1, view.1))
}

/// What is in a scrolling area. The children are placed from the upper left corner of the content.
#[component]
pub fn OnStage(stage: Stage, children: Children) -> impl IntoView {
    let size = |(width, height): Pair| format!("width: {width}px; height: {height}px");
    let sheet = move || {
        let own = size(stage.size.get());
        // Small content has the whole view, which may be smaller than the room at the moment.
        let Some((left, top)) = stage.shift.get() else { return own };
        let (width, height) = stage.view.get();
        format!("{own}; left: {left}px; top: {top}px; min-width: {width}px; min-height: {height}px")
    };
    let is_covered = move || stage.is_covered.get();
    // Whoever drags has the pointer for themselves, so the window has to listen.
    let handles = [
        window_event_listener(ev::pointerdown, move |_| stage.touched()),
        window_event_listener(ev::pointermove, move |event| {
            if event.buttons() != 0 {
                stage.touched()
            }
        }),
        window_event_listener(ev::keydown, move |_| stage.touched()),
    ];
    on_cleanup(move || handles.into_iter().for_each(|handle| handle.remove()));
    view! {
        <div
            class="stage-room"
            class:shifted=move || stage.shift.with(Option::is_some)
            style=move || size(stage.room.get())
        >
            <div class="stage-sheet" node_ref=stage.sheet style=sheet>{children()}</div>
            <div
                class="stage-cover"
                class:up=is_covered
                aria-hidden="true"
                inert=true
                node_ref=stage.cover
                style=move || is_covered().then(|| size(stage.view.get()))
            ></div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_is_one_that_the_area_can_scroll_to() {
        let (size, view) = ((2_000.0, 9_000.5), (1_200.0, 800.0));
        assert_eq!(within((10.4, 300.6), size, view), (10.0, 301.0));
        assert_eq!(within((-30.0, -5.0), size, view), (0.0, 0.0));
        assert_eq!(within((900.0, 9_000.0), size, view), (800.0, 8_201.0));
        assert_eq!(within((40.0, 40.0), (500.0, 300.0), view), (0.0, 0.0), "all of it shows");
    }
}
