//! "Updates"

use super::form::{Caption, Section, Toggle};
use crate::state::use_app;
use leptos::prelude::*;

#[component]
pub fn Updates() -> impl IntoView {
    let app = use_app();
    let found = move || {
        app.update.with(|update| update.as_ref().map(|update| format!("Update found: version {}.", update.version)))
    };
    // Where an installer has put the app, there is nothing to choose.
    let in_menu = move || app.capabilities.with(|capabilities| capabilities.in_menu);
    view! {
        <Show when=move || in_menu().is_some()>
            <Section title="Installation">
                <label class="form-row">
                    <span>"Show Preview++ in the app menu"</span>
                    <input
                        type="checkbox"
                        class="switch"
                        role="switch"
                        prop:checked=move || in_menu() == Some(true)
                        on:change=move |event| app.put_in_menu(event_target_checked(&event))
                    />
                </label>
                <Caption text="Also adds it to “Open With” in your file manager, and the command ppp to the terminal." />
            </Section>
        </Show>
        <Section title="Automatic Updates">
            <Toggle label="Automatically check for updates" get=|s| s.check_for_updates set=|s, on| s.check_for_updates = on />
            <Caption text="Asks GitHub once a day for the newest version. Nothing is installed without asking you, and nothing about you is sent." />
            {move || found().map(|text| view! { <Caption text /> })}
        </Section>
        <div class="form-buttons">
            <button type="button" on:click=move |_| app.check_for_updates()>"Check Now"</button>
        </div>
    }
}
