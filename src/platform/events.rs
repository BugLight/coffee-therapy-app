use std::sync::OnceLock;

use dioxus::core::Task;
use dioxus::prelude::*;
use tokio::sync::broadcast::error::{RecvError, SendError};
use tokio::sync::broadcast::*;

#[derive(Clone, Debug)]
pub enum PlatformEvent {
    Back,
}

pub struct PlatformEventListener {
    tx: Sender<PlatformEvent>,
}

static INSTANCE: OnceLock<PlatformEventListener> = OnceLock::new();

impl PlatformEventListener {
    pub fn get() -> &'static Self {
        INSTANCE.get_or_init(|| {
            let (tx, _) = channel::<PlatformEvent>(32);
            PlatformEventListener { tx }
        })
    }

    pub fn on_event<F>(&self, mut cb: F) -> Task
    where
        F: FnMut(PlatformEvent) + 'static,
    {
        let mut rx = self.tx.subscribe();

        spawn(async move {
            loop {
                match rx.recv().await {
                    Ok(event) => cb(event),
                    Err(RecvError::Lagged(n)) => {
                        warn!("Can't keep up, {} events lost", n);
                        continue;
                    }
                    Err(RecvError::Closed) => break,
                }
            }
        })
    }

    fn send_event(&self, event: PlatformEvent) {
        if self.tx.send(event).is_err() {
            debug!("Skipping event because no one listens")
        }
    }
}

#[cfg(target_os = "android")]
mod android {
    use super::*;

    #[no_mangle]
    pub extern "C" fn Java_dev_dioxus_main_MainActivity_onBack(
        _env: jni::JNIEnv,
        _class: jni::objects::JClass,
    ) {
        PlatformEventListener::get().send_event(PlatformEvent::Back);
    }
}
