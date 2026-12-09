//! Snippet: updating the UI from a worker thread.
//!
//! Slint components are not `Send`: worker threads never touch the
//! component directly. They hand a closure to the event loop with
//! `slint::invoke_from_event_loop`, capturing only a weak handle.
//! Compile-checked against slint = "=1.19.1" as an example target.

use std::time::Duration;

slint::slint! {
    export component Demo inherits Window {
        in-out property <string> status: "working";
        Text { text: root.status; }
    }
}

fn main() -> Result<(), slint::PlatformError> {
    let ui = Demo::new()?;
    let weak = ui.as_weak();

    std::thread::spawn(move || {
        // Bounded work on the worker; the result crosses to the UI
        // thread as data, never as a component reference.
        std::thread::sleep(Duration::from_millis(10));
        let weak_for_loop = weak.clone();
        slint::invoke_from_event_loop(move || {
            if let Some(ui) = weak_for_loop.upgrade() {
                ui.set_status(slint::SharedString::from("done"));
            }
            slint::quit_event_loop();
        })
        .expect("event loop is running");
    });

    ui.run()
}
