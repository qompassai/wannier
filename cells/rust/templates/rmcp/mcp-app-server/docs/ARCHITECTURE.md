# Architecture — the rendered project

```mermaid
flowchart LR
    Client["MCP client / host"] -->|stdio lines| Guard["src/guard.rs<br/>era guard"]
    Guard -->|resources/list forwarded| SDK["rmcp SDK service"]
    Guard -->|resources/read shape-validated| SDK
    Guard -->|tools/call shape-validated| SDK
    Guard -->|unknown method -32601| Client
    SDK --> Server["src/server.rs<br/>AppServer handler"]
    Server -->|dashboard_data| Core["src/lib.rs<br/>load_data (re-read per call)"]
    Server -->|resources/read| App["src/app.rs<br/>render_dashboard"]
    App --> Core
    Core --> File[("data document<br/>--data file or embedded sample")]
    App -->|ui:// HTML, CSP: no external origins| Client
```

## Notes

- **Guard first.** Every inbound line is classified by
  `src/guard.rs` before the SDK sees it. The Apps-relevant part
  of the pattern: `resources/list` is on the forward list and
  `resources/read` is shape-validated like `tools/call` (a
  missing or non-string `uri` is refused at the guard with the
  baseline `-32602`). Before the gunsmith pilot's enabling fix,
  the guard answered both methods `-32601` and no resource could
  ever reach the SDK.
- **One data path.** The tool and the App render from the same
  core function over the same document, re-read at call/read
  time. There is no Apps-only data path and no cache to go stale.
- **Degradation is structural.** `dashboard_data` never inspects
  the negotiated extensions; its text bytes cannot differ
  between an Apps session and a plain session.
- **The page is one file.** All CSS/JS is inline; the resource
  `_meta.ui.csp` allows no external origins and `permissions` is
  empty. The SEP-1865 postMessage bridge (`ui/initialize`, then
  a host `tools/call` refresh) is an enhancement path layered
  over the embedded snapshot — if no host answers, the snapshot
  stands.
