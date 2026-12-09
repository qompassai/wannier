# Snippets — Rust × Slint desktop-app

Each snippet is a file under `snippets/` and is reproduced
verbatim below. Gate: every snippet compiles against the
cell's pinned Slint (`=1.19.1`) — see each file's header
for the exact check command and target.

## Callbacks and properties

The hello surface's own mechanics: host-to-surface data through an `in` property, intent back through a callback, the transition in Rust.

```rust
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
```

## Models: feeding a list to the surface

The next thing every project does: render core-owned list data through a model instead of copying it into markup.

```rust
//! Snippet: list data through a model.
//!
//! Lists render from a model the core owns (`VecModel` here; swap in
//! any `slint::Model` implementation for database- or file-backed
//! data). The surface never copies the list into markup state.
//! Compile-checked against slint = "=1.19.1" as an example target.

use std::rc::Rc;

use slint::{Model, VecModel};

slint::slint! {
    import { ListView } from "std-widgets.slint";
    export component Demo inherits Window {
        in property <[string]> names;
        ListView {
            for name in root.names: Text { text: name; }
        }
    }
}

fn main() -> Result<(), slint::PlatformError> {
    let ui = Demo::new()?;

    let names = Rc::new(VecModel::from(vec![
        slint::SharedString::from("alpha"),
        slint::SharedString::from("beta"),
    ]));
    // Mutating the model updates the surface; no re-binding needed.
    names.push(slint::SharedString::from("gamma"));
    assert_eq!(names.row_count(), 3);

    ui.set_names(slint::ModelRc::from(names));
    Ok(())
}
```

## invoke_from_event_loop: worker-thread updates

Background work hands results to the UI thread as data through a weak handle; components never cross threads.

```rust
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
```

## Theming through a global

App-wide settings (the palette) live in a `global`; components bind to it. Document state never does.

```rust
//! Snippet: theming through a global.
//!
//! Globals are for app-wide settings only — here, the theme palette.
//! Document state never lives in a global. Components read the
//! palette through bindings; flipping `dark` in Rust re-evaluates
//! every bound colour.
//! Compile-checked against slint = "=1.19.1" as an example target.

slint::slint! {
    export global Theme {
        in-out property <bool> dark: false;
        out property <color> background: root.dark ? #1a1a1a : #fafafa;
        out property <color> foreground: root.dark ? #f0f0f0 : #1a1a1a;
    }

    export component Demo inherits Window {
        background: Theme.background;
        callback toggle-theme();
        Text {
            color: Theme.foreground;
            text: Theme.dark ? "dark" : "light";
        }
    }
}

fn main() -> Result<(), slint::PlatformError> {
    let ui = Demo::new()?;
    let theme = ui.global::<Theme>();
    assert!(!theme.get_dark());
    theme.set_dark(true);
    assert!(theme.get_dark());
    Ok(())
}
```
