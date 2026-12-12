# Architecture — the rendered project

```mermaid
flowchart LR
    Client["MCP client / host"] -->|streamable HTTP| Http["src/http.rs<br/>Salvo face: hoops + router"]
    Http -->|tower-compat| SDK["rmcp SDK service<br/>StreamableHttpService"]
    Http -->|card route| Card[(".well-known/agent-card.json<br/>read at startup")]
    SDK --> Server["src/server.rs<br/>AppServer handler"]
    Server -->|dashboard_data| Core["src/lib.rs<br/>load_data (re-read per call)"]
    Server -->|resources/read| App["src/app.rs<br/>render_dashboard"]
    App --> Core
    Core --> File[("data document<br/>--data file or embedded sample")]
    App -->|ui:// HTML, CSP: no external origins| Client
```

## Notes

- **Salvo face first.** Every request crosses `src/http.rs`
  before the SDK sees it: CORS (deny by default), the bearer
  gate when armed, and the request-body bound run as hoops,
  then the request reaches rmcp's `StreamableHttpService`
  through Salvo's tower-compat adapter. Era discipline is
  the SDK's: `server/discover` opens sessions, legacy
  `initialize` is refused, and the era request headers are
  enforced by the transport — there is no stdio guard on
  this face (the stdio cell's guard pattern is its own;
  its lesson — a front door that does not forward the
  resource methods starves the Apps surface — is why the
  HTTP proof exercises resources/list and resources/read
  over the wire, not by assumption).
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
