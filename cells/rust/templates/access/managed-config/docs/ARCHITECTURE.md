# Architecture — managed-config

```mermaid
flowchart LR
  Client["MCP client"] -->|stdio JSON-RPC| Guard["era guard / dispatch (src/main.rs)"]
  Guard --> Core["pure core (src/lib.rs)"]
  Core --> Shape["Managed config (EMA lab shape) shape"]
  Core --> Plain["plain tool-call shape (always retained)"]
  Shape -.->|comparison harness| Cmp["tests/comparison.rs"]
  Plain -.->|comparison harness| Cmp
```

Notes: the core (`template/src/lib.rs`) owns the domain
behaviour and both shapes; `template/src/main.rs` owns only the
stdio line protocol. The comparison harness drives the core
directly so the two shapes are measured on identical code paths
below the wire.
