//! Snippet: the headless render verdict — draw into ratatui's
//! `TestBackend` and assert on the resulting buffer.
//!
//! This is how a TUI's screen is gated without a terminal: the
//! render is a function of state, the backend is an in-memory
//! buffer, and the assertion reads the buffer's symbols. No
//! eyeballs, no screenshots, no physical display.
//! Compile-checked against ratatui = "=0.30.2" as an example
//! target (it runs its assertions in `main`).

use ratatui::{
    backend::TestBackend,
    widgets::{Block, Borders, Paragraph},
    Terminal,
};

/// The whole buffer as plain text, one line per row.
fn buffer_text(terminal: &Terminal<TestBackend>) -> String {
    let buffer = terminal.backend().buffer();
    let area = buffer.area;
    let mut text = String::new();
    for y in 0..area.height {
        for x in 0..area.width {
            text.push_str(buffer[(x, y)].symbol());
        }
        text.push('\n');
    }
    text
}

fn main() {
    let backend = TestBackend::new(40, 10);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|frame| {
            let widget = Paragraph::new("hello board").block(
                Block::default().borders(Borders::ALL).title(" Demo "),
            );
            frame.render_widget(widget, frame.area());
        })
        .unwrap();

    let text = buffer_text(&terminal);
    assert!(text.contains("hello board"), "body missing:\n{text}");
    assert!(text.contains("Demo"), "title missing:\n{text}");
    println!("render verdict: ok");
}
