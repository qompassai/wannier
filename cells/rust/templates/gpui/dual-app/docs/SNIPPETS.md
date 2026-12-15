# Snippets — GPUI dual-surface idioms

Idiomatic fragments for the tasks the template's hello-surface
touches, plus the next things every project does next. Each
snippet is a file under `docs/snippets/`; this page carries the
same code in fenced blocks. **Gate (CELL-SHAPE §5.3): every
snippet compiles against the cell's pins** — the landing record
names the scratch-crate check (`cargo check --tests` over a
crate sharing the payload's dependency pins and the rendered
core crate).

## 1. The standalone bootstrap — `snippets/bootstrap.rs`

Build the platform application with
`gpui_platform::application()`, open a window, make its root
view an entity. `gpui::prelude::*` is load-bearing: it brings
`AppContext` (the trait carrying `new`) into scope anonymously.

```rust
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
```

## 2. Factored operations over the core — `snippets/entity-ops.rs`

The dual-surface discipline in one type: operations are plain
methods delegating to the core; both surfaces hold the same
shape, so the parity battery can drive them identically.

```rust
//! Snippet: factored operations over the core store
//! (docs/SNIPPETS.md #2). The shape both surfaces share: plain
//! methods on the surface's app type, each delegating to the
//! framework-free core, errors kept as state for the status
//! line. Presentation (listeners, keys) calls these and only
//! these. Mirrors the template surfaces' app types.

use gpui_dual_app_core::{Item, ItemStore, StoreError};

/// The surface-side app state: the core store plus the two
/// pieces of presentation state (the draft being edited, the
/// last refusal to show).
pub struct StoreOps {
    store: ItemStore,
    draft: String,
    last_error: Option<String>,
    next_id: u32,
}

impl StoreOps {
    /// A store seeded the way the template seeds both surfaces.
    pub fn seeded() -> Self {
        let mut store = ItemStore::new();
        let first = store.insert(1, "alpha");
        assert!(first.is_ok(), "seed insert is valid by construction");
        let second = store.insert(2, "beta");
        assert!(second.is_ok(), "seed insert is valid by construction");
        Self {
            store,
            draft: String::new(),
            last_error: None,
            next_id: 3,
        }
    }

    /// Read access to the core store (list/get/len for views
    /// and tests).
    pub fn store(&self) -> &ItemStore {
        &self.store
    }

    /// The stored names, in insertion order.
    pub fn store_names(&self) -> Vec<String> {
        self.store
            .list()
            .iter()
            .map(|item| item.name().to_string())
            .collect()
    }

    /// Replace the draft text (the input surfaces' edit op).
    pub fn set_draft(&mut self, text: &str) {
        self.draft = text.to_string();
    }

    /// Insert the current draft as a new item.
    pub fn add_draft(&mut self) -> Result<(), StoreError> {
        let name = self.draft.clone();
        match self.store.insert(self.next_id, &name) {
            Ok(_item) => {
                self.next_id += 1;
                self.draft.clear();
                self.last_error = None;
                Ok(())
            }
            Err(error) => {
                self.last_error = Some(error.to_string());
                Err(error)
            }
        }
    }

    /// Remove one item by id, returning it.
    pub fn remove_by_id(&mut self, id: u32) -> Result<Item, StoreError> {
        match self.store.remove(id) {
            Ok(item) => {
                self.last_error = None;
                Ok(item)
            }
            Err(error) => {
                self.last_error = Some(error.to_string());
                Err(error)
            }
        }
    }

    /// The one status line both surfaces present identically.
    pub fn status_text(&self) -> String {
        match &self.last_error {
            Some(error) => format!("error: {error}"),
            None => format!(
                "{} item(s) — draft: {}",
                self.store.len_items(),
                self.draft
            ),
        }
    }
}
```

## 3. The TUI frame draw — `snippets/tui-frame.rs`

One function is the whole TUI presentation; it runs unchanged
against the real terminal and the test backend.

```rust
//! Snippet: the ratatui frame draw (docs/SNIPPETS.md #3). The
//! TUI surface's whole presentation is one function: read the
//! core store, build the widget tree, render it into the frame.
//! The same function runs against a real terminal in `main.rs`
//! and against a `TestBackend` in tests.

use gpui_dual_app_core::ItemStore;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};
use ratatui::widgets::{Block, List, ListItem, Paragraph};

/// Draw the item list over a one-line status bar.
pub fn draw(frame: &mut Frame, store: &ItemStore, status: &str) {
    let [main_area, status_area] =
        Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).areas(frame.area());
    let items: Vec<ListItem> = store
        .list()
        .iter()
        .map(|item| ListItem::new(format!("#{} {}", item.id(), item.name())))
        .collect();
    let list = List::new(items).block(Block::bordered().title("items"));
    frame.render_widget(list, main_area);
    frame.render_widget(Paragraph::new(status.to_string()), status_area);
}
```

## 4. The headless test routes — `snippets/headless-tests.rs`

GPUI behaviour on `TestAppContext`; the TUI draw on a
`TestBackend` buffer. Neither route opens a window or a
terminal; GPUI pixels are the one thing not asserted.

```rust
//! Snippet: the two headless test routes (docs/SNIPPETS.md #4).
//! GPUI behaviour is asserted on a `TestAppContext`; the TUI
//! draw is asserted on a `TestBackend` buffer. Neither route
//! opens a window or a terminal.

#[cfg(test)]
mod tests {
    use crate::bootstrap::HelloView;
    use crate::entity_ops::StoreOps;
    use crate::tui_frame::draw;
    use gpui::{AppContext, TestAppContext};
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    #[gpui::test]
    fn seeded_ops_hold_the_parity_sequence(cx: &mut TestAppContext) {
        let entity = cx.new(|_cx| StoreOps::seeded());
        let names: Vec<String> = entity.read_with(cx, |ops, _cx| {
            ops.store_names()
        });
        assert_eq!(names, vec!["alpha".to_string(), "beta".to_string()]);
        entity.update(cx, |ops, _cx| {
            ops.set_draft("gamma");
            let added = ops.add_draft();
            assert!(added.is_ok());
            let removed = ops.remove_by_id(2);
            assert!(removed.is_ok());
        });
        let status = entity.read_with(cx, |ops, _cx| ops.status_text());
        assert_eq!(status, "2 item(s) — draft: ");
    }

    #[gpui::test]
    fn hello_view_entity_constructs(cx: &mut TestAppContext) {
        let view = cx.new(|_cx| HelloView {
            text: "hello".to_string(),
        });
        let text = view.read_with(cx, |view, _cx| view.text.clone());
        assert_eq!(text, "hello");
    }

    #[test]
    fn tui_draw_shows_the_seeded_rows() {
        let ops = StoreOps::seeded();
        let backend = TestBackend::new(40, 10);
        let mut terminal = Terminal::new(backend).expect("test terminal builds");
        terminal
            .draw(|frame| draw(frame, ops.store(), &ops.status_text()))
            .expect("draw into the test backend succeeds");
        let buffer = terminal.backend().buffer().clone();
        let text: String = buffer.content().iter().map(|cell| cell.symbol()).collect();
        assert!(text.contains("alpha"), "seeded row drawn: {text}");
        assert!(text.contains("beta"), "seeded row drawn: {text}");
    }
}
```
