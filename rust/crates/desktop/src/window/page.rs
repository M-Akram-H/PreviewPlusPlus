//! The page inside a window, drawn by the system's own browser engine.

use serde::Serialize;
use std::path::PathBuf;
use tao::window::Window;
use wry::{NewWindowResponse, WebContext, WebView, WebViewBuilder};

/// A page that stays within `origin`.
pub fn builder<'a>(context: &'a mut WebContext, origin: &str, address: &str) -> WebViewBuilder<'a> {
    let origin = format!("{origin}/");
    let builder = WebViewBuilder::new_with_web_context(context);
    #[cfg(windows)]
    let builder = {
        use wry::WebViewBuilderExtWindows;
        // F5 and Ctrl+P mean something to the app, not to the browser engine. It must not offer what was
        // typed before either.
        builder.with_browser_accelerator_keys(false).with_general_autofill_enabled(false)
    };
    builder
        .with_url(address)
        .with_clipboard(true)
        .with_devtools(cfg!(debug_assertions))
        // The window shows the app and nothing else, whatever a document links to.
        .with_navigation_handler(move |address| address.starts_with(&origin) || address == "about:blank")
        .with_new_window_req_handler(|address, _| {
            open_in_browser(&address);
            NewWindowResponse::Deny
        })
}

/// Fills the window with the page.
pub fn put(builder: WebViewBuilder<'_>, window: &Window) -> anyhow::Result<WebView> {
    #[cfg(target_os = "linux")]
    {
        use tao::platform::unix::WindowExtUnix;
        use wry::WebViewBuilderExtUnix;
        let container = window.default_vbox().ok_or_else(|| anyhow::anyhow!("The window has no room for the page"))?;
        Ok(builder.build_gtk(container)?)
    }
    #[cfg(windows)]
    {
        use anyhow::Context;
        builder
            .build(window)
            .context("The app needs “Microsoft Edge WebView2 Runtime”, which Microsoft offers for free")
    }
}

/// The colour of a window whose page is not there yet.
#[cfg(windows)]
pub fn colour_before(window: &Window) -> (u8, u8, u8, u8) {
    if window.theme() == tao::window::Theme::Dark { (30, 30, 30, 255) } else { (246, 246, 246, 255) }
}

/// Asks as a browser does when a tab is being closed. Only a clear no keeps the window.
pub fn ask_to_leave(page: &WebView, answer: impl Fn(bool) + Send + 'static) {
    let question = "window.dispatchEvent(new Event('beforeunload', { cancelable: true }))";
    let _ = page.evaluate_script_with_callback(question, move |said| answer(said.trim() != "false"));
}

/// Tells the page some news, in an event with this name.
pub fn tell(page: &WebView, name: &str, news: &impl Serialize) {
    let news = serde_json::to_string(news).unwrap_or_default();
    // The page reads the text once more, hence the text of a text.
    let detail = serde_json::to_string(&news).unwrap_or_default();
    let _ = page.evaluate_script(&format!("window.dispatchEvent(new CustomEvent('{name}', {{ detail: {detail} }}))"));
}

/// Hears which files are dragged over the page. The page itself only learns their names.
#[cfg(target_os = "linux")]
pub fn watch_drags(page: &WebView, carried: impl Fn(Vec<PathBuf>) + 'static) {
    use gtk::prelude::*;
    use wry::WebViewExtUnix;
    page.webview().connect_drag_data_received(move |_, _, _, _, data, _, _| {
        let uris = data.uris();
        let paths: Vec<PathBuf> =
            uris.iter().filter_map(|uri| Some(gtk::glib::filename_from_uri(uri).ok()?.0)).collect();
        if !paths.is_empty() {
            carried(paths);
        }
    });
}

/// Hears where the files lie that were dropped on the page. The page hands them over, see
/// `ui/src/browser/frame.rs`, because it only knows their names.
#[cfg(windows)]
pub fn watch_drags(page: &WebView, carried: impl Fn(Vec<PathBuf>) + 'static) {
    use webview2_com::{Microsoft::Web::WebView2::Win32::ICoreWebView2WebMessageReceivedEventArgs2, *};
    use windows::core::Interface;
    use wry::WebViewExtWindows;
    let heard = WebMessageReceivedEventHandler::create(Box::new(move |_, message| {
        // Older versions of the browser engine, and messages without files.
        let Some(Ok(message)) = message.map(|message| message.cast::<ICoreWebView2WebMessageReceivedEventArgs2>())
        else {
            return Ok(());
        };
        let paths = paths_in(&message).unwrap_or_default();
        if !paths.is_empty() {
            carried(paths);
        }
        Ok(())
    }));
    // SAFETY: the page keeps the handler for as long as it lives.
    if let Err(error) = unsafe { page.webview().add_WebMessageReceived(&heard, &mut 0) } {
        tracing::warn!("Dropped files will be copied: {error}");
    }
}

#[cfg(windows)]
fn paths_in(
    message: &webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2WebMessageReceivedEventArgs2,
) -> windows::core::Result<Vec<PathBuf>> {
    use webview2_com::{Microsoft::Web::WebView2::Win32::ICoreWebView2File, take_pwstr};
    use windows::core::{Interface, PWSTR};
    // SAFETY: each call writes to a variable of this function, and `take_pwstr` gives the text back.
    unsafe {
        let objects = message.AdditionalObjects()?;
        let mut count = 0;
        objects.Count(&mut count)?;
        let path = |index| {
            let file: ICoreWebView2File = objects.GetValueAtIndex(index)?.cast()?;
            let mut path = PWSTR::null();
            file.Path(&mut path)?;
            Ok(PathBuf::from(library::path_text(take_pwstr(path))))
        };
        (0..count).map(path).collect()
    }
}

/// Hears when the page gets or loses the keyboard. The window itself never has it.
#[cfg(windows)]
pub fn watch_keyboard(page: &WebView, is_behind: impl Fn(bool) + Clone + 'static) {
    use webview2_com::FocusChangedEventHandler;
    use wry::WebViewExtWindows;
    let handler = |is_lost| {
        let is_behind = is_behind.clone();
        FocusChangedEventHandler::create(Box::new(move |_, _| {
            is_behind(is_lost);
            Ok(())
        }))
    };
    let controller = page.controller();
    // SAFETY: the page keeps the handlers for as long as it lives.
    let watched = unsafe {
        controller.add_GotFocus(&handler(false), &mut 0).and_then(|()| controller.add_LostFocus(&handler(true), &mut 0))
    };
    if let Err(error) = watched {
        tracing::warn!("The buttons of the window will not fade: {error}");
    }
}

/// Tells the page that the button of the mouse is up again. The system keeps the pointer to itself while
/// it moves a window, so the page would hold on to the button and overlook the next press.
#[cfg(target_os = "linux")]
pub fn let_go(page: &WebView) {
    use gtk::{gdk, glib::translate::*, prelude::*};
    use wry::WebViewExtUnix;
    let view = page.webview();
    let pointer = view.display().default_seat().and_then(|seat| seat.pointer());
    let (Some(window), Some(pointer)) = (view.window(), pointer) else { return };
    let (_, x, y, _) = window.device_position_double(&pointer);
    let (_, left, top) = window.origin();
    let mut event = gdk::Event::new(gdk::EventType::ButtonRelease);
    event.set_device(Some(&pointer));
    if let Some(release) = event.downcast_mut::<gdk::EventButton>() {
        let release = release.as_mut();
        // The event frees the window it is given.
        release.window = window.to_glib_full();
        release.button = gdk::ffi::GDK_BUTTON_PRIMARY as u32;
        release.state = gdk::ffi::GDK_BUTTON1_MASK;
        (release.x, release.y) = (x, y);
        (release.x_root, release.y_root) = (x + f64::from(left), y + f64::from(top));
    }
    view.event(&event);
}

/// The browser engine of Windows notices by itself.
#[cfg(windows)]
pub fn let_go(_: &WebView) {}

/// Only websites and mail. A document must not be able to start programs through other schemes.
fn open_in_browser(address: &str) {
    if ["https://", "http://", "mailto:"].iter().any(|scheme| address.starts_with(scheme)) {
        let _ = opener::open(address);
    }
}
