//! The place in a PDF that a link leads to, at the width of the text and scrolled to the right line.
//!
//! Swift: PDFLinkPeekView.swift, InteractivePDFView+LinkPeek.swift

use crate::{
    browser,
    pdf::Viewer,
    state::{App, OpenDocument, use_app},
};
use leptos::{html, prelude::*};
use model::pdf::on_dark_page;
use uuid::Uuid;
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, HtmlElement, HtmlImageElement};

/// The size of the card.
const WIDTH: f64 = 420.0;
const MOST_HEIGHT: f64 = 330.0;
const LEAST_HEIGHT: f64 = 120.0;
/// Room above the target, so that a line or a figure does not touch the edge.
const ABOVE: f64 = 24.0;
/// The margins of the page are cut to make its text larger, up to this much.
const MOST_LARGER: f64 = 1.5;
/// Empty space that stays on both sides of the text, in points.
const MARGIN: f64 = 12.0;
/// How much the paper in a scan may change its colour.
const TOLERANCE: u8 = 24;
/// How long the page has to stay where it is after scrolling, in milliseconds.
const REST: f64 = 150.0;

#[derive(Clone, PartialEq)]
pub struct LinkedPlace {
    /// The pane with the PDF.
    pane: Uuid,
    label: String,
    /// Where the picture of the page is.
    address: String,
    is_dark: bool,
    /// The size of the page, and how far down the place is, in points.
    size: (f64, f64),
    top: f64,
}

impl LinkedPlace {
    /// Only while reading. An open editor or a pressed button has the pointer, and with a tool in hand there
    /// are no links.
    pub fn of(app: App, link: &HtmlElement) -> Option<Self> {
        let viewer = app.shown_documents().into_iter().find_map(|document| match document {
            OpenDocument::Pdf(viewer) if viewer.container.get_untracked()?.contains(Some(link)) => Some(viewer),
            _ => None,
        })?;
        let is_writing = viewer.editing.with_untracked(Option::is_some)
            || viewer.cropping.with_untracked(Option::is_some)
            || viewer.gesture.with_value(Option::is_some);
        if is_writing || js_sys::Date::now() - viewer.scrolled_at.get_value() < REST {
            return None;
        }
        let number = |name: &str| link.get_attribute(name)?.parse::<f64>().ok();
        let page = number("data-page")? as usize;
        untrack(|| {
            let size = viewer.document.page_size(page).filter(|(width, height)| *width > 0.0 && *height > 0.0)?;
            let scale = WIDTH * MOST_LARGER * browser::pixel_ratio() / size.0;
            let is_dark = viewer.has_dark_pages();
            Some(Self {
                pane: viewer.pane,
                label: viewer.document.page_label(page).unwrap_or_else(|| (page + 1).to_string()),
                address: viewer.document.page_address(page, scale, is_dark, &[])?,
                is_dark,
                size,
                top: number("data-top")?,
            })
        })
    }

    /// A slide is wider than it is tall and would leave an empty strip below it.
    pub fn card_height(&self) -> f64 {
        (WIDTH * self.size.1 / self.size.0).clamp(LEAST_HEIGHT, MOST_HEIGHT)
    }

    fn paper(&self) -> u8 {
        let paper = if self.is_dark { on_dark_page([1.0; 3])[0] } else { 1.0 };
        (paper * 255.0).round() as u8
    }
}

#[component]
pub fn LinkedPage(place: LinkedPlace, close: Callback<()>) -> impl IntoView {
    if let Some(OpenDocument::Pdf(viewer)) = untrack(|| use_app().document(place.pane)) {
        close_when_moved(viewer, close);
    }
    let scroller = NodeRef::<html::Div>::new();
    let paper = place.paper();
    let (label, address) = (format!("Preview of page {}", place.label), place.address.clone());
    let loaded = move |event: web_sys::Event| {
        let (Some(scroller), picture) = (scroller.get_untracked(), event_target::<HtmlImageElement>(&event)) else {
            return;
        };
        let (width, _) = place.size;
        let (start, length) =
            pixels(&picture).map_or((0.0, width), |(pixels, columns)| used_width(&pixels, columns, paper, width));
        let scale = WIDTH / length;
        let style = web_sys::HtmlElement::style(&picture);
        let _ = style.set_property("width", &format!("{}px", width * scale));
        let _ = style.set_property("margin-left", &format!("{}px", -start * scale));
        // The picture takes its place at once, so that there is something to scroll.
        let _ = scroller.class_list().add_1("loaded");
        scroller.set_scroll_top((place.top * scale - ABOVE).max(0.0).round() as i32);
    };
    view! {
        <div
            class="hover-linked"
            role="img"
            aria-label=label
            style:background=format!("rgb({paper} {paper} {paper})")
            node_ref=scroller
        >
            <span class="spinner"></span>
            <img alt="" src=address on:load=loaded />
        </div>
    }
}

/// The page moves under the card when it is scrolled or zoomed. A tool or another version of the file
/// ends reading as well.
fn close_when_moved(viewer: Viewer, close: Callback<()>) {
    Effect::new(move |before: Option<()>| {
        viewer.scroll.track();
        viewer.layout.track();
        viewer.tool.track();
        viewer.editing.track();
        viewer.document.info.track();
        if before.is_some() {
            close.run(());
        }
    });
}

/// What is in a picture, row by row, and how many columns it has.
fn pixels(picture: &HtmlImageElement) -> Option<(Vec<u8>, usize)> {
    let (width, height) = (picture.natural_width(), picture.natural_height());
    let canvas: HtmlCanvasElement = document().create_element("canvas").ok()?.dyn_into().ok()?;
    canvas.set_width(width);
    canvas.set_height(height);
    let context: CanvasRenderingContext2d = canvas.get_context("2d").ok()??.dyn_into().ok()?;
    context.draw_image_with_html_image_element(picture, 0.0, 0.0).ok()?;
    let pixels = context.get_image_data(0.0, 0.0, width.into(), height.into()).ok()?.data().0;
    Some((pixels, width as usize))
}

/// Where the page has something on it, as a start and a length in points. Text, figures and scans all count
/// alike.
fn used_width(pixels: &[u8], columns: usize, paper: u8, page_width: f64) -> (f64, f64) {
    let is_used = |pixel: &[u8; 4]| pixel[..3].iter().any(|part| part.abs_diff(paper) > TOLERANCE);
    let (mut first, mut end) = (columns, 0);
    for row in pixels.chunks_exact(columns.max(1) * 4).step_by(2) {
        let row = row.as_chunks::<4>().0;
        first = row[..first].iter().position(is_used).unwrap_or(first);
        end = row[end..].iter().rposition(is_used).map_or(end, |last| end + last + 1);
    }
    if first >= end {
        return (0.0, page_width);
    }
    let points = page_width / columns as f64;
    let start = (first as f64 * points - MARGIN).max(0.0);
    let end = (end as f64 * points + MARGIN).min(page_width);
    let length = (end - start).max(page_width / MOST_LARGER);
    // Narrow content keeps its place in the middle of what is shown.
    (((start + end - length) / 2.0).clamp(0.0, page_width - length), length)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A page of 612 points with one pixel for each, and ink in some of the columns.
    fn page(ink: std::ops::Range<usize>, paper: u8) -> Vec<u8> {
        let color = |x: usize| if ink.contains(&x) { 255 - paper } else { paper - 20 };
        let row = (0..612).flat_map(|x| [color(x), color(x), color(x), 255]).collect::<Vec<_>>();
        row.repeat(4)
    }

    /// Swift: PDFLinkPeekTests.testMarginsAreCutAroundWhatThePageShows
    #[test]
    fn margins_are_cut_around_what_the_page_shows() {
        for paper in [255, 30] {
            let used = |ink| used_width(&page(ink, paper), 612, paper, 612.0);
            // 324 points with its margin, but no more than one and a half times larger.
            assert_eq!(used(150..450), (96.0, 408.0));
            assert_eq!(used(50..550), (38.0, 524.0));
            // Narrow content at the edge shows the edge.
            assert_eq!(used(0..10), (0.0, 408.0));
            for whole in [0..0, 0..612] {
                assert_eq!(used(whole), (0.0, 612.0));
            }
        }
    }
}
