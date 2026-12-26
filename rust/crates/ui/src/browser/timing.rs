use leptos::{
    leptos_dom::helpers::TimeoutHandle,
    prelude::*,
    task::{spawn_local, tick},
};
use std::time::Duration;

/// Runs an action once things have been quiet for a while.
#[derive(Clone, Copy)]
pub struct Debounce {
    delay: Duration,
    waiting: StoredValue<Option<TimeoutHandle>>,
}

impl Debounce {
    pub fn new(milliseconds: u64) -> Self {
        let debounce = Self { delay: Duration::from_millis(milliseconds), waiting: StoredValue::new(None) };
        on_cleanup(move || debounce.cancel());
        debounce
    }

    pub fn run(self, action: impl FnOnce() + 'static) {
        self.run_after(self.delay, action);
    }

    /// The same with a pause of its own.
    pub fn run_after(self, delay: Duration, action: impl FnOnce() + 'static) {
        self.cancel();
        let waiting = self.waiting;
        let act = move || {
            waiting.try_set_value(None);
            action();
        };
        self.waiting.try_set_value(set_timeout_with_handle(act, delay).ok());
    }

    pub fn is_waiting(self) -> bool {
        self.waiting.try_with_value(Option::is_some).unwrap_or(false)
    }

    pub fn cancel(self) {
        if let Some(Some(handle)) = self.waiting.try_update_value(Option::take) {
            handle.clear();
        }
    }
}

/// Runs an action when the browser has painted what there is now and a while has passed since then. On a slow computer
/// the time alone says nothing: a single picture may take longer.
#[derive(Clone, Copy)]
pub struct Painted {
    pause: Debounce,
    /// Counts what was asked for, so that only the last action runs.
    turn: StoredValue<u32>,
}

impl Painted {
    pub fn new(milliseconds: u64) -> Self {
        Self { pause: Debounce::new(milliseconds), turn: StoredValue::new(0) }
    }

    pub fn run(self, action: impl FnOnce() + 'static) {
        self.cancel();
        let turn = self.turn.try_get_value();
        after_frames(3, move || {
            if turn.is_some() && self.turn.try_get_value() == turn {
                self.pause.run(action);
            }
        });
    }

    pub fn cancel(self) {
        self.turn.try_update_value(|turn| *turn = turn.wrapping_add(1));
        self.pause.cancel();
    }
}

/// Nothing happens in a hidden window until it shows again.
fn after_frames(count: u32, action: impl FnOnce() + 'static) {
    fn next(count: u32, action: Box<dyn FnOnce()>) {
        if count == 0 { action() } else { request_animation_frame(move || next(count - 1, action)) }
    }
    next(count, Box::new(action));
}

/// Follows a number, but only once it has been quiet for a while. It is zero until there is something to follow.
pub fn settled(value: Memo<f64>, milliseconds: u64) -> Signal<f64> {
    let settled = RwSignal::new(0.0);
    let pause = Debounce::new(milliseconds);
    Effect::new(move || {
        let (now, before) = (value.get(), settled.get_untracked());
        if now == before {
            pause.cancel();
        } else if before == 0.0 {
            // The first one counts at once, when all that has a say in it had it.
            before_it_shows(move || {
                settled.try_set(value.try_get_untracked().unwrap_or_default());
            });
        } else {
            pause.run(move || settled.set(now));
        }
    });
    settled.into()
}

/// Runs when everything that has changed just now is on the page, and before anybody sees it. An animation frame
/// would be too late: WebKit often shows what is there before it.
pub fn before_it_shows(action: impl FnOnce() + 'static) {
    spawn_local(async move {
        tick().await;
        action();
    });
}

/// Calls `save` when the page is about to close, until the component is gone. If it returns
/// true, the browser asks whether to leave, which gives the saving time to finish.
pub fn on_leave(save: impl Fn() -> bool + 'static) {
    let handle = window_event_listener(leptos::ev::beforeunload, move |event| {
        if save() {
            event.prevent_default();
        }
    });
    on_cleanup(move || handle.remove());
}

/// Calls `listener` for every key pressed in the window, until the component is gone.
pub fn on_window_key(listener: impl Fn(web_sys::KeyboardEvent) + 'static) {
    let handle = window_event_listener(leptos::ev::keydown, listener);
    on_cleanup(move || handle.remove());
}
