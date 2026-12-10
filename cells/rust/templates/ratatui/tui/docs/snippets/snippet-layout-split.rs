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
