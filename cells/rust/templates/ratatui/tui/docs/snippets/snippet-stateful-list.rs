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
