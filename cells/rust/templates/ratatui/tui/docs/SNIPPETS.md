# Rules — Rust × ratatui tui

Each rule is a small, individually-referenced, severity-tagged entry
(docs-pack rule format, TEMPLATE-STANDARD §6). Every rule carries its
snippet as a file under `snippets/`; the code below is reproduced
verbatim from that file. Gate: every snippet compiles against the
cell pins (ratatui `=0.30.2`, crossterm `=0.29.0`) as an example
target in a scratch crate sharing the payload dependency pins
(`cargo check --examples`).

## RTUI-LOOP-1 — The terminal is restored on every exit path, by construction

- **Severity:** critical
- **Snippet:** `snippets/snippet-event-loop.rs`

Raw mode and the alternate screen are a loan from the operator shell. Enter them before the loop, and put the undo in a drop guard so every exit — quit key, error return, unwind — restores the terminal. A TUI that strands a shell in raw mode has failed at the one job that outlives the process.

```rust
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
```

## RTUI-STATE-1 — State lives in the library; the terminal lives in main

- **Severity:** major
- **Snippet:** `snippets/snippet-stateful-list.rs`

Widgets are rebuilt every frame; they cannot own anything. Selection, progress, and every other fact live in an app state struct in the library, mutated only through key/tick handlers, so the whole behaviour is testable without a terminal. `main.rs` owns the terminal device and nothing else.

```rust
//! Snippet: a stateful list with clamped navigation.
//!
//! Selection lives in a `ListState` owned by the app state, not in
//! the widget: the widget is rebuilt every frame, the state is
//! what persists. Navigation clamps at both ends — no wraparound —
//! so repeated keys park the selection on the first/last row
//! instead of silently landing it somewhere unexpected.
//! Compile-checked against ratatui = "=0.30.2" and
//! crossterm = "=0.29.0" as an example target (assertions run in
//! `main`).

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{
    backend::TestBackend,
    style::{Modifier, Style},
    widgets::{Block, Borders, List, ListItem, ListState},
    Terminal,
};

/// Navigation state for a fixed-length list.
struct Nav {
    state: ListState,
    len: usize,
}

impl Nav {
    fn new(len: usize) -> Self {
        let mut state = ListState::default();
        if len > 0 {
            state.select(Some(0));
        }
        Self { state, len }
    }

    fn selected(&self) -> Option<usize> {
        self.state.selected()
    }

    fn handle(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('j') | KeyCode::Down => {
                if self.len > 0 {
                    let next = self
                        .selected()
                        .map_or(0, |i| (i + 1).min(self.len - 1));
                    self.state.select(Some(next));
                }
            }
            KeyCode::Char('k') | KeyCode::Up => {
                let previous = self.selected().map_or(0, |i| i.saturating_sub(1));
                if self.len > 0 {
                    self.state.select(Some(previous));
                }
            }
            _ => {}
        }
    }
}

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

fn main() {
    let mut nav = Nav::new(3);
    nav.handle(key(KeyCode::Char('j')));
    nav.handle(key(KeyCode::Char('j')));
    nav.handle(key(KeyCode::Char('j'))); // clamps on the last row
    assert_eq!(nav.selected(), Some(2));

    let items: Vec<ListItem> = ["alpha", "beta", "gamma"]
        .iter()
        .map(|label| ListItem::new(*label))
        .collect();
    let backend = TestBackend::new(30, 8);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|frame| {
            let list = List::new(items.clone())
                .block(Block::default().borders(Borders::ALL))
                .highlight_style(Style::default().add_modifier(Modifier::BOLD))
                .highlight_symbol("> ");
            frame.render_stateful_widget(list, frame.area(), &mut nav.state);
        })
        .unwrap();

    let buffer = terminal.backend().buffer();
    let area = buffer.area;
    let mut text = String::new();
    for y in 0..area.height {
        for x in 0..area.width {
            text.push_str(buffer[(x, y)].symbol());
        }
        text.push('\n');
    }
    assert!(text.contains("> gamma"), "highlight missing:\n{text}");
    println!("list verdict: ok");
}
```

## RTUI-TEST-1 — Render verdicts come from buffers, not eyeballs

- **Severity:** major
- **Snippet:** `snippets/snippet-testbackend-render.rs`

A TUI screen is a buffer, and a buffer can be asserted on. Render into `TestBackend`, read the symbols back, and gate on the text — including adversarial geometry (1x1, 10x3) where layouts must saturate instead of panicking. State plainly that the verdict is headless: it proves the render path, not a physical terminal.

```rust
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
```

## RTUI-LAYOUT-1 — Constraints say what is fixed, what is fluid, what shares

- **Severity:** minor
- **Snippet:** `snippets/snippet-layout-split.rs`

`Length` is for bands whose size is a property of their content, `Min(0)` for the region that takes the remainder, `Percentage` for columns sharing a region. A layout written in those terms degrades predictably at small sizes; one written in absolutes breaks there.

```rust
//! Snippet: the layout split — fixed header and footer bands, a
//! fluid body, and percentage columns inside the body.
//!
//! Constraints are the whole layout language: `Length` for bands
//! whose size is a property of the content (a bordered header, a
//! one-line footer), `Min(0)` for the region that takes whatever
//! is left, `Percentage` for columns that share the body. The
//! snippet renders the split to a `TestBackend` and prints the
//! grid so the geometry is visible without a terminal.
//! Compile-checked against ratatui = "=0.30.2" as an example
//! target.

use ratatui::{
    backend::TestBackend,
    layout::{Constraint, Direction, Layout},
    widgets::{Block, Borders},
    Terminal,
};

fn labelled(title: &str) -> Block<'_> {
    Block::default().borders(Borders::ALL).title(title)
}

fn main() {
    let backend = TestBackend::new(60, 20);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|frame| {
            let rows = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(3),
                    Constraint::Min(0),
                    Constraint::Length(1),
                ])
                .split(frame.area());
            frame.render_widget(labelled(" header "), rows[0]);

            let columns = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
                .split(rows[1]);
            frame.render_widget(labelled(" main "), columns[0]);
            frame.render_widget(labelled(" side "), columns[1]);

            frame.render_widget(Block::default().title(" footer "), rows[2]);
        })
        .unwrap();

    let buffer = terminal.backend().buffer();
    let area = buffer.area;
    for y in 0..area.height {
        let mut row = String::new();
        for x in 0..area.width {
            row.push_str(buffer[(x, y)].symbol());
        }
        println!("{row}");
    }
}
```
