# Architecture — rendered tui project

```mermaid
flowchart TD
    TERM[Physical terminal<br/>operator shell] -->|key events| MAIN
    subgraph proc["Application process (src/)"]
        MAIN[main.rs<br/>terminal shell: raw mode, alternate<br/>screen, event poll, restore-on-exit]
        MAIN -->|KeyEvent / tick| APP[lib.rs — App<br/>pure state machine: items, selection,<br/>progress, ticks, should_quit]
        APP -->|state| UI[lib.rs — ui&#40;&#41;<br/>layout + widgets as a<br/>function of state]
        UI -->|draw| MAIN
    end
    MAIN -->|frames| TERM
    TEST[tests/smoke.rs] -->|TestBackend: in-memory buffer| UI
    TEST --> APP
```

## Notes

- **Ownership:** `main.rs` owns the terminal device and nothing
  else — raw mode, the alternate screen, the poll loop, and
  restoration on every exit path. The library owns all behaviour:
  `App` is the state machine, `ui` is the render function. The
  split is what makes the behaviour testable: the library never
  touches a real terminal.
- **Data flow:** crossterm key events flow into
  `App::handle_key`; poll timeouts flow into `App::tick`. After
  each event the loop redraws the whole board through `ui` —
  ratatui diffs buffers internally, so a full redraw per event is
  the cheap, correct shape at this scale. There is no async
  runtime and no event channel: one thread, one loop.
- **Event discipline:** key-release events are ignored (some
  platforms/protocols report them; acting on them doubles
  keystrokes), selection clamps at both ends (no wraparound), and
  progress saturates at 0 / `PROGRESS_MAX`. Unbound keys are
  no-ops.
- **Bounds:** the board is bounded by the named constant
  `MAX_ITEMS` (64), enforced at `App::new` with whole refusal —
  an oversize board is never truncated into a plausible-looking
  smaller one.
- **Test flow:** `tests/smoke.rs` and the library unit tests run
  the real render function against ratatui's `TestBackend` — an
  in-memory buffer whose symbols the tests assert on — at
  standard and adversarial (tiny) sizes. No physical terminal is
  involved in any gate; that is stated in the test file itself.
- **Backend seam:** rendering goes through ratatui's `Backend`
  trait. Production draws to `CrosstermBackend`; tests draw to
  `TestBackend`. Swapping the backend is the only difference
  between the shipped screen and the gated screen.
