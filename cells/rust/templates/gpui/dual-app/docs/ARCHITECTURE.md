# Architecture — the rendered dual-surface project

The rendered project is a Cargo workspace of three crates: one
framework-free core and two surface crates. Neither surface
depends on the other; the core depends on no framework.

```mermaid
flowchart TD
    subgraph core["gpui-dual-app-core (no framework deps)"]
        STORE["ItemStore<br/>insert / get / list / remove / len_items"]
        ERR["StoreError (typed refusals)"]
        STORE --> ERR
    end
    subgraph gpui_surface["gpui-dual-app-surface-gpui (gpui =0.3.0)"]
        GAPP["GpuiApp entity<br/>set_draft / add_draft / remove_by_id / status_text"]
        GRENDER["Render impl<br/>div tree + click listeners"]
        GMAIN["main.rs<br/>gpui_platform::application()"]
        GAPP --> GRENDER
        GMAIN --> GAPP
    end
    subgraph tui_surface["gpui-dual-app-surface-tui (ratatui =0.30.2)"]
        TAPP["TuiApp<br/>set_draft / add_draft / remove_by_id / status_text"]
        TRENDER["render()<br/>List + status Paragraph"]
        TMAIN["main.rs<br/>ratatui::run event loop"]
        TAPP --> TRENDER
        TMAIN --> TAPP
    end
    GAPP -->|owns| STORE
    TAPP -->|owns| STORE
    PARITY["parity batteries + scripts/check-parity.sh<br/>same scripted sequence, both surfaces"]
    GAPP -.-> PARITY
    TAPP -.-> PARITY
```

Notes, tied to payload paths:

- **Core** (`crates/gpui-dual-app-core/`): the domain — a
  validated, bounded `ItemStore` (capacity 128, names ≤ 64
  bytes, duplicate and unknown-id refusals as typed
  `StoreError`s). Unit tests + an adversarial battery live
  here; the core is where a rendered project states its real
  domain first.
- **GPUI surface** (`crates/gpui-dual-app-surface-gpui/`):
  `GpuiApp` is an entity holding the store, the draft string,
  and the last error. Its factored operations are plain methods
  (unit-testable through `TestAppContext`); the `Render` impl
  only reads state and wires click listeners to those methods.
  `main.rs` is the documented standalone bootstrap.
- **TUI surface** (`crates/gpui-dual-app-surface-tui/`):
  `TuiApp` mirrors the GPUI surface's operation set over the
  same core; `render` draws a `List` + status `Paragraph`;
  `main.rs` owns the crossterm event loop (`ratatui::run`) and
  maps keys onto the factored operations.
- **Parity** (`scripts/parity-ops.txt`,
  `scripts/check-parity.sh`, `tests/parity.rs` in both surface
  crates): the operations of record are exercised by both
  surfaces' parity batteries with the same scripted sequence
  and the same assertions; the checker script fails by name
  (`PARITY-MISSING`) when an operation is absent from either
  surface.
- **Event flow:** user input lands only in each surface's
  entry idiom (GPUI listeners / crossterm keys in `main.rs`),
  is translated immediately into a factored operation, and the
  operation mutates core state; presentation re-reads state
  (GPUI via `notify`-driven re-render, ratatui via the next
  frame's draw). No surface reaches around the core.
