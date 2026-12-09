//! Snippet: Rust <-> Slint callbacks and properties.
//!
//! The surface declares data (`in` property), view state (`in-out`),
//! and intent (a callback). The Rust core owns the transition logic.
//! Compile-checked against slint = "=1.19.1" as an example target.

slint::slint! {
    export component Demo inherits Window {
        in property <string> label: "unset";
        in-out property <int> count: 0;
        callback bump();
        Text { text: root.label + ": " + root.count; }
    }
}

fn main() -> Result<(), slint::PlatformError> {
    let ui = Demo::new()?;

    // Host hands data down through the `in` property.
    ui.set_label(slint::SharedString::from("visits"));

    // The surface reports intent; the core performs the transition.
    let weak = ui.as_weak();
    ui.on_bump(move || {
        let ui = weak.unwrap();
        ui.set_count(ui.get_count().saturating_add(1));
    });

    // The code face can drive the same surface the hand face uses:
    // invoking the callback is exactly what the button does.
    ui.invoke_bump();
    ui.invoke_bump();
    assert_eq!(ui.get_count(), 2);
    Ok(())
}
