# tui — Rust × ratatui framework template

A wannier cell that renders a minimal-but-real terminal UI on
ratatui: a status board with a state-driven item list, a progress
gauge, and a details pane, drawn by a pure render function over a
state machine that lives in the library — so the whole behaviour,
including the drawn screen, is gated headlessly against ratatui's
`TestBackend`. The estate ships two ratatui TUIs (phlow, bosun);
this cell codifies their shared shape.

- **Taxonomy:** language `rust` · framework `ratatui` ·
  use-case `tui` (PLAN vocabulary: `tui`).
- **Render address:**
  `wannier copy <wannier-repo>//cells/rust/templates/ratatui/tui <dst> [--ref <ref>] [--data k=v]... [--defaults]`
- **Pins (crates.io, re-checked 2026-12-10):** `ratatui` =0.30.2,
  `crossterm` =0.29.0 (the backend pairing ratatui 0.30 is built
  against). Toolchain: `rust-toolchain` from the base Rust cell.

## Decision tree — is ratatui the right tool here?

Work the branches in order; each condition is checkable before you
write code.

1. **The interface is a prompt, not a screen** — one question, one
   line of input, done (a wizard step, a confirmation, a REPL).
   Check: the interaction ends after a single line is read; if it
   needs a second simultaneous region, this branch is false.
   → **A line-editor (rustyline) or plain stdio** — a full-screen
   framework buys nothing and costs the operator their scrollback.
2. **The UI must be a real GUI** — windows, pointer-first
   interaction, rich text, images. Check: the primary user points
   and clicks more than they type; if the tool is operated over
   SSH or in a tmux pane, this branch is false. → **A GUI toolkit**
   (the estate's Slint cells) — do not stretch a terminal UI into
   a window.
3. **The interface is a form-heavy, callback-driven screen stack**
   — dialogs over views over forms, with focus management as the
   dominant problem. Check: name the screens; if there are more
   dialogs than live data regions, the widget-toolkit shape fits
   better. → **cursive** (an ncurses-style Rust toolkit with a
   view/dialog model) — accepting its backend and theming terms.
4. **The team and codebase are Python** and the tool is an
   operator dashboard with no Rust anywhere in its deploy path.
   Check: the deploy target already runs Python; if it would need
   a Python runtime added just for this UI, it does not pay.
   → **Textual** — outside the estate's Rust TUI standard (census
   row 33: build-on-need only).
5. **A live, keyboard-driven, full-screen terminal interface in
   Rust** — data regions that update, state the operator navigates,
   must run anywhere a terminal does. Check: it has to work over
   SSH, in tmux, and in a plain console, with no display server.
   → **ratatui — this cell.**

**Recommendation:** for estate terminal interfaces, ratatui via
this cell is the default — it is the shape both shipping TUIs
(phlow, bosun) already prove. Take branches 1–4 only when their
checkable condition is actually met; in particular, do not pay
full-screen costs for a one-line prompt (branch 1).

## Gates (evidence of record, 2026-12-10)

1. Renders via `wannier copy` with `--defaults` and with a named
   `--data` set; both renders build; `wannier verify` on a render
   exits 0. An MIT `license_kind` render is also gated.
2. In each render: `cargo build`, `cargo test` (library unit
   tests — validation and adversarial — plus the `tests/smoke.rs`
   headless render smoke), `cargo clippy -- -D warnings`,
   `cargo fmt --check` — all green.
3. Snippet gate: every `docs/snippets/` file compiles against the
   pins (`=0.30.2` / `=0.29.0`) as an example target in a scratch
   crate sharing the payload's dependency pins.
4. Rendered LICENSE passes the TEMPLATE-STANDARD checksum gate
   for the chosen `license_kind` (byte-identical to the canonical
   text modulo the appendix copyright line:
   `Copyright 2026 Qompass AI`).
5. Smoke mechanism, stated plainly: the render smoke is headless
   (`TestBackend`, an in-memory buffer). No real terminal was
   driven; behaviour on a physical terminal beyond the buffer
   contract is not claimed.

## Publish cues

Dry-run only (wannier never publishes): `cargo publish --dry-run`.

## Docs pack

- `docs/ARCHITECTURE.md` — project structure and data flow (Mermaid).
- `docs/SNIPPETS.md` + `docs/snippets/` — severity-tagged rule
  entries (TEMPLATE-STANDARD §6 format) with gated snippets.
- `docs/LINKS.md` — official links with dated currency evidence,
  including the pin re-check of record.
- Framework entry: `cells/rust/template/frameworks/ratatui/README.md`.
