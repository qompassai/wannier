//! Snippet: the standalone GPUI bootstrap — open a window whose
//! root view is an entity (docs/SNIPPETS.md #1). Mirrors the
//! template surface's `main.rs` + a minimal view.

use gpui::prelude::*;
use gpui::{App, Bounds, Context, Render, Window, WindowOptions, div, px, rgb, size};
use gpui_platform::application;

/// A minimal root view: one line of text.
pub struct HelloView {
    /// The line the view renders.
    pub text: String,
}

impl Render for HelloView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .bg(rgb(0x202020))
            .text_color(rgb(0xf0f0f0))
            .child(self.text.clone())
    }
}

/// Open the hello window on the application context.
pub fn open_hello_window(cx: &mut App) {
    let bounds = Bounds::centered(None, size(px(500.0), px(400.0)), cx);
    cx.open_window(
        WindowOptions {
            window_bounds: Some(gpui::WindowBounds::Windowed(bounds)),
            ..Default::default()
        },
        |_window, cx| {
            cx.new(|_cx| HelloView {
                text: "hello from gpui".to_string(),
            })
        },
    )
    .detach_and_log_err(cx);
    cx.activate(true);
}

/// The binary entry point shape: build the platform application
/// and hand it the opener. (In the template this lives in the
/// surface crate's `main.rs`.)
pub fn run() {
    application().run(|cx: &mut App| {
        open_hello_window(cx);
    });
}
