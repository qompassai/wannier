# Architecture — the rendered project

The rendered project is a contract surface, not an application: the
`.proto` is the product, Buf is its compiler/linter/breaking gate,
and the Go code exists to prove the generated stubs compile and
behave. One service, one implementation, one smoke binary.

```mermaid
flowchart TD
    PROTO[proto/example/core/v1/contract.proto<br/>the contract of record] --> BUF[Buf 1.76.0<br/>lint STANDARD · build · breaking FILE]
    BUF --> GEN[scripts/gen.sh<br/>pinned local plugins → gen/go]
    GEN --> STUBS[gen/go/example/core/v1<br/>messages + CoreService stubs<br/>generated, never committed]
    STUBS --> IMPL[internal/core/server.go<br/>CoreService implementation<br/>boundary validation, named bounds]
    STUBS --> SMOKE[cmd/contractcheck/main.go<br/>bufconn smoke binary]
    IMPL --> SMOKE
    IMPL --> TESTS[internal/core/server_test.go<br/>validation + adversarial, bufconn]
    STUBS --> TESTS
    CONSUMERS[External consumers<br/>any language, generated from the same .proto] -.-> PROTO
```

```mermaid
sequenceDiagram
    participant Dev as Contract change
    participant CI as CI (rendered project)
    Dev->>CI: push / pull request
    CI->>CI: buf lint (STANDARD)
    CI->>CI: buf build
    alt pull request
        CI->>CI: buf breaking --against base branch (FILE)
        Note over CI: red breaking = evolve additively<br/>or ship a new version package<br/>(rules contract-evolve-001/003)
    end
    CI->>CI: scripts/gen.sh (pinned local plugins)
    CI->>CI: go vet ./... + go test ./...
    CI->>CI: go run ./cmd/contractcheck → PASS
```

## Notes

- **Ownership:** the `.proto` owns the wire contract; `gen/` is a
  pure function of the `.proto` plus the `go.mod` plugin pins and is
  regenerated, never edited (rule contract-tool-001). The server
  implementation owns validation bounds as named constants in
  `internal/core/server.go`; the contract documents the same bounds
  in field comments — the two are kept in agreement by the tests.
- **Diagram-to-payload map:** `PROTO` → `template/proto/example/core/v1/contract.proto.jinja`;
  `BUF` → `template/buf.yaml` + `template/buf.gen.yaml`; `GEN` →
  `template/scripts/gen.sh`; `IMPL` → `template/internal/core/server.go`;
  `TESTS` → `template/internal/core/server_test.go`; `SMOKE` →
  `template/cmd/contractcheck/main.go`.
- **Transport in tests:** bufconn (in-memory) — the full gRPC stack
  with no port and no network, so the smoke and tests are hermetic.
  A real deployment binds the same generated registration to a
  network listener; nothing in the contract changes.
- **Evolution flow:** the sequence diagram's breaking branch is the
  project's central discipline. The decision tree in the cell
  README routes a proposed change to additive-in-place, reserve,
  or a new version package before code is written.
