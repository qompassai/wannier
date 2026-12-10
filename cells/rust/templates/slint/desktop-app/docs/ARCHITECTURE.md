# Architecture — rendered desktop-app project

```mermaid
flowchart TD
    subgraph surface["Surface (ui/app-window.slint)"]
        AW[AppWindow<br/>greeting: in string<br/>counter: in-out int<br/>callback increment]
    end
    subgraph core["Rust core (src/lib.rs)"]
        CA[create_app<br/>construct + wire callbacks]
        NC[next_counter<br/>the counter's only transition]
    end
    MAIN[src/main.rs<br/>thin shell: create + run] --> CA
    CA -->|on_increment| AW
    AW -->|increment intent| NC
    NC -->|set_counter| AW
    BUILD[build.rs<br/>slint-build compiles the .slint] -.->|include_modules!| CA
    TEST[tests/smoke.rs<br/>testing backend, headless] -.->|asserts property + activation| CA
```

## Notes

- **Ownership:** the surface owns view state only; the counter's
  transition (`next_counter`, saturating) is document logic and
  lives in the core. The surface reports intent (`increment`), it
  never computes the next value.
- **Data flow:** host → surface through `in` properties; surface →
  host through callbacks; read-back through property getters in
  tests and host code.
- **Build flow:** `build.rs` runs `slint-build` over
  `ui/app-window.slint`; the generated `AppWindow` type is what
  `src/lib.rs` constructs. A markup error is a compile error.
- **Test flow:** `tests/smoke.rs` installs the testing backend
  (simulated windowing, no pixels), constructs the real window
  type, and activates the real button through its accessible
  action.
