//! The right-click menu that belongs to the browser. Its “Back”, “Stop” and “Reload” have no place in an app, but
//! it is also how text is cut, pasted and corrected.

use super::dom::closest;
use leptos::{ev, prelude::*};
use wasm_bindgen::JsCast;

/// Links and pictures that can be copied. Whatever else looks like one belongs to the app.
const CONTENT: &str = ".rendered a[href], .rendered img, .editor img, .picture-sheet img";

/// Shows the menu only where it is good for something, for as long as `is_app` says so.
pub fn hide_useless_menus(is_app: impl Fn() -> bool + 'static) {
    // On the window, so that menus of the app have already had their turn.
    let listener = window_event_listener(ev::contextmenu, move |event| {
        if is_app() && !is_useful(&event) {
            event.prevent_default();
        }
    });
    on_cleanup(move || listener.remove());
}

fn is_useful(event: &web_sys::MouseEvent) -> bool {
    let is_text_field =
        event.target().and_then(|target| target.dyn_into::<web_sys::HtmlElement>().ok()).is_some_and(|element| {
            let kind = element.get_attribute("type").unwrap_or_default();
            element.is_content_editable() || takes_text(&element.tag_name(), &kind)
        });
    let point = (f64::from(event.client_x()), f64::from(event.client_y()));
    is_text_field || closest(event.target(), CONTENT).is_some() || is_in(&selected_areas(), point)
}

/// Fields for ticks, colors and numbers on a scale have nothing to paste into.
fn takes_text(tag: &str, kind: &str) -> bool {
    const OTHERS: [&str; 8] = ["button", "checkbox", "color", "file", "radio", "range", "reset", "submit"];
    tag == "TEXTAREA" || tag == "INPUT" && !OTHERS.contains(&kind.to_ascii_lowercase().as_str())
}

struct Area {
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
}

/// Where the selected text is in the window, line by line.
fn selected_areas() -> Vec<Area> {
    let selection = window().get_selection().ok().flatten().filter(|selection| !selection.is_collapsed());
    let lines = selection.and_then(|selection| selection.get_range_at(0).ok()?.get_client_rects());
    let Some(lines) = lines else { return Vec::new() };
    let line = |index| {
        let line = lines.item(index)?;
        Some(Area { left: line.left(), top: line.top(), right: line.right(), bottom: line.bottom() })
    };
    (0..lines.length()).filter_map(line).collect()
}

/// A selection somewhere else does not count: the menu would be about the place that was clicked.
fn is_in(areas: &[Area], (x, y): (f64, f64)) -> bool {
    areas.iter().any(|area| (area.left..=area.right).contains(&x) && (area.top..=area.bottom).contains(&y))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_fields_for_text_keep_the_menu() {
        for (tag, kind) in
            [("TEXTAREA", ""), ("INPUT", ""), ("INPUT", "text"), ("INPUT", "search"), ("INPUT", "number")]
        {
            assert!(takes_text(tag, kind), "{tag} {kind}");
        }
        for (tag, kind) in [("INPUT", "checkbox"), ("INPUT", "Range"), ("INPUT", "color"), ("BUTTON", ""), ("DIV", "")]
        {
            assert!(!takes_text(tag, kind), "{tag} {kind}");
        }
    }

    #[test]
    fn selected_text_counts_only_under_the_pointer() {
        let line = |top: f64, right: f64| Area { left: 100.0, top, right, bottom: top + 20.0 };
        let areas = [line(50.0, 400.0), line(70.0, 180.0)];
        assert!(is_in(&areas, (390.0, 60.0)) && is_in(&areas, (100.0, 90.0)));
        assert!(!is_in(&areas, (390.0, 80.0)), "the second line is shorter");
        assert!(!is_in(&areas, (50.0, 60.0)) && !is_in(&[], (100.0, 60.0)));
    }
}
