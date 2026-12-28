use dioxus::prelude::*;
use std::time::{Duration, Instant};

use crate::platform::events::*;

#[component]
pub fn GlobalBackHandler() -> Element {
    let navigator = use_navigator();

    use_effect(move || {
        let mut last_back: Option<Instant> = None;
        PlatformEventListener::get().on_event(move |event| {
            if let PlatformEvent::Back = event {
                if navigator.can_go_back() {
                    navigator.go_back();
                    last_back = None;
                    return;
                }

                let now = Instant::now();
                if last_back
                    .map(|t| now.duration_since(t) <= Duration::from_secs(2))
                    .unwrap_or(false)
                {
                    // TODO: Make your alert that user is exiting app here
                    info!("Exiting...");
                } else {
                    // TODO: Make your logic to exit app here
                    last_back = Some(now);
                    info!("Spawning toast...");
                }
            }
        });
    });

    // This component does not render any UI
    rsx! {}
}
