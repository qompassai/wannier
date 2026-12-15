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
