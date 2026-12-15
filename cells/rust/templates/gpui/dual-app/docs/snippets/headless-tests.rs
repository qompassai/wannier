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
