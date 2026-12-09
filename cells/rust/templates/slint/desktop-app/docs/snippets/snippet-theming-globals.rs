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
