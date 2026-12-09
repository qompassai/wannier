//! Snippet (Android): observing lifecycle/input events.
//!
//! `init_with_event_listener` receives every
//! `android_activity::PollEvent` — lifecycle transitions, input,
//! window focus — before the backend processes it. Use it to pause
//! work on `MainEvent::Destroy` / save state on `MainEvent::Pause`,
//! never to bypass the backend's own handling.
//! Checked with `cargo check --target aarch64-linux-android`
//! against slint = "=1.19.1".

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    use slint::android::android_activity::{MainEvent, PollEvent};

    slint::android::init_with_event_listener(app, |event| match event {
        PollEvent::Main(MainEvent::Pause) => {
            // Persist document state here: Android may reclaim the
            // process after Pause without further notice.
        }
        PollEvent::Main(MainEvent::Resume { .. }) => {
            // Reload anything the system may have invalidated.
        }
        _ => {}
    })
    .expect("android backend initialises");
    // Construct the generated window type here and call .run().
}
