//! Snippet: the event loop — poll with a tick timeout, handle
//! keys, draw, and restore the terminal on every exit path.
//!
//! The restore guard is the point: raw mode and the alternate
//! screen are entered before the loop and left in the guard's
//! `Drop`, so an early `?` return — or any other exit that unwinds
//! through this scope — still hands the operator back a sane
//! shell. Compile-checked against ratatui = "=0.30.2" and
//! crossterm = "=0.29.0" as an example target.

use std::{io, time::Duration};

use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, widgets::Paragraph, Terminal};

/// Restores the terminal when dropped. Owns no state: entering the
/// alternate screen happens in `main` before the guard exists, so
/// the guard only ever has to undo, never to decide.
struct TerminalRestore;

impl Drop for TerminalRestore {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = execute!(io::stdout(), LeaveAlternateScreen);
    }
}

fn main() -> io::Result<()> {
    enable_raw_mode()?;
    execute!(io::stdout(), EnterAlternateScreen)?;
    let _restore = TerminalRestore;

    let backend = CrosstermBackend::new(io::stdout());
    let mut terminal = Terminal::new(backend)?;

    let mut ticks: u64 = 0;
    loop {
        terminal.draw(|frame| {
            let text = format!("ticks: {ticks} — press q to quit");
            frame.render_widget(Paragraph::new(text), frame.area());
        })?;
        if event::poll(Duration::from_millis(250))? {
            if let Event::Key(key) = event::read()? {
                if key.code == KeyCode::Char('q') {
                    break;
                }
            }
        } else {
            ticks += 1;
        }
    }

    terminal.show_cursor()?;
    Ok(())
}
