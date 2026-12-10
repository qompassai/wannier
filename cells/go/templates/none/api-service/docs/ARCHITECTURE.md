# Architecture — the rendered project

The rendered project is deliberately small: one `package main` under
`cmd/server/`, split by responsibility into five files, standard
library only. There is no framework layer to diagram around — the
`net/http` server *is* the architecture.

```mermaid
flowchart TD
    MAIN[cmd/server/main.go<br/>run: lifecycle owner] --> CFG[config.go<br/>LoadConfig: env + defaults]
    MAIN --> SRV[http.Server<br/>Addr · ReadHeaderTimeout]
    SRV --> ROUTES[handlers.go<br/>ServeMux: method+pattern routes]
    ROUTES --> LOG[middleware.go<br/>withLogging: slog per request]
    ROUTES --> HEALTH[GET /healthz]
    ROUTES --> ITEMS[GET/POST /items · GET /items/id]
    ITEMS --> STORE[store.go<br/>Store: bounded, RWMutex, sequential IDs]
    MAIN --> SIG[signal.NotifyContext<br/>SIGINT/SIGTERM]
    SIG --> SHUT[Server.Shutdown<br/>bounded by ShutdownTimeout]
```

```mermaid
sequenceDiagram
    participant Client
    participant Mux as ServeMux
    participant Handler
    participant Store
    Client->>Mux: POST /items {"name":"x"}
    Mux->>Handler: route matched (method+pattern)
    Handler->>Handler: MaxBytesReader + DisallowUnknownFields decode
    alt malformed / oversized / unknown field
        Handler-->>Client: 400 {"error":"…"}
    else valid
        Handler->>Store: Create(name) — bounds checked
        Store-->>Handler: Item{item-N, x}
        Handler-->>Client: 201 Item (application/json)
    end
```

## Notes

- **Module structure:** `cmd/server/main.go` owns lifecycle only;
  it builds the `http.Server` from `config.go`'s `Config` and hands
  it `handlers.go`'s mux. Diagram nodes map to payload paths
  one-to-one: every node is a file in `template/cmd/server/`.
- **Ownership:** `main` owns the server and the signal context;
  `Server` owns the store reference and logger; `Store` owns the
  item map behind its mutex. No other goroutines exist.
- **Data flow:** request → logging middleware → mux → handler →
  store → `writeJSON` (the single response encoder). Errors travel
  as sentinel values from the store and are mapped to status codes
  in exactly one `switch` per handler.
- **Bounds are named constants** in `config.go` / `store.go`
  (body size, store size, name length, timeouts) — the same numbers
  the README documents and the adversarial tests attack.
