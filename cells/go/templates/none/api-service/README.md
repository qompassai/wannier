# api-service — Go × none (plain stdlib) framework template

A wannier cell that renders a minimal-but-real HTTP API service on
the Go standard library alone: `net/http` method-and-pattern
routing, a health endpoint, one JSON resource (items) on a bounded
in-memory store, structured `log/slog` logging, configuration from
the environment with explicit defaults, and graceful shutdown.
**No third-party dependencies** — the rendered `go.mod` requires
nothing; that is the estate shape for Go services (rose server and
beacon ship this way), and it is the point of the cell: the census
records no third-party Go web framework as estate-committed.

- **Taxonomy:** language `go` · framework `none` ·
  use-case `api-service` (PLAN vocabulary: `api-service`).
- **Render address:**
  `wannier copy <wannier-repo>//cells/go/templates/none/api-service <dst> [--ref <ref>] [--data k=v]... [--defaults]`
- **Pins:** Go **1.27.5** (go.dev release 2026-12-08; verified
  firsthand on primo, `go version` → `go1.27.5-X:nodwarf5 linux/amd64` (primo's build of the 1.27.5 release)).
  Tooling: staticcheck 2026.2.2 (0.8.2), golangci-lint v2.15.0 —
  both verified on primo 2026-12-09. Dependencies: none to pin
  (standard library only), stated plainly.

## Decision tree — is plain stdlib the right tool here?

Work the branches in order; each condition is checkable before you
write code.

1. **The service is a contract-first gRPC API** shared across
   languages, with a protobuf schema as the source of truth.
   Check: is there a `.proto` contract another team consumes?
   → **gRPC + Buf** (the estate's rose.core.v1 contract cell), not
   hand-rolled HTTP handlers.
2. **The service is an MCP server.** Check: does it speak the Model
   Context Protocol to agent clients? → **rmcp** (Rust, the estate
   MCP standard) — not a Go HTTP service.
3. **You need a large middleware ecosystem today** — auth schemes,
   metrics exporters, and routers maintained by others — and accept
   a third-party dependency tree for it. Check: name the exact
   middleware you cannot write in an afternoon; if the list is
   empty, you do not need the framework. → **Chi / Gin / Echo**
   class frameworks (none is estate-committed; adopting one is a
   deliberate, recorded act).
4. **You need high-level web-framework machinery** — ORM, admin,
   templating, session stacks. Check: is this an API service at
   all, or a web application? → Re-scope; this cell is for API
   services.
5. **You need an HTTP API service** — a handful of resources, JSON
   in and out, operable with logs and a health endpoint — and you
   value a hermetic build and a supply chain of exactly one
   toolchain. Check: the stdlib covers routing (method+pattern
   ServeMux, Go 1.22+), JSON, structured logging, and graceful
   shutdown natively. → **Plain stdlib — this cell.**

**Recommendation:** for estate Go services, plain stdlib via this
cell is the default (it is what rose server and beacon run).
Escalate to branches 1–3 only when their checkable condition is
actually met.

## Gates (evidence of record, 2026-12-10)

1. Renders via `wannier copy` with `--defaults` and with a named
   `--data` set; both renders build; `wannier verify` on a render
   exits 0.
2. In each render: `go build ./...`, `go test ./...` (validation +
   adversarial suites, httptest-based) — green.
3. Lint at strict settings: `gofmt -l` empty, `go vet ./...`,
   `staticcheck ./...`, `golangci-lint run` — clean.
4. Rendered LICENSE passes the template-standard checksum gate for
   the chosen `license_kind` (byte-identical to the estate
   canonical text modulo the appendix copyright line, holder
   "Qompass AI").
5. Snippet gate: every `docs/snippets/` file compiles against the
   pin — snippets as files in a scratch module sharing the Go
   1.27.5 pin, `go build` + `go vet`.
6. Headless smoke: the rendered binary serves `/healthz` on a local
   port and answers `{"status":"ok"}`; SIGTERM shuts it down
   cleanly (mechanism stated — no external service involved).

## Publish cues

Dry-run only (wannier never publishes):
`goreleaser release --snapshot --clean --skip=publish`.

## Docs pack

- `docs/ARCHITECTURE.md` — module structure and request flow
  (Mermaid).
- `docs/SNIPPETS.md` + `docs/snippets/` — gated code fragments,
  written as severity-tagged rule entries (GO-API-001…005).
- `docs/LINKS.md` — official links with dated currency evidence.
- Framework entry: `cells/go/template/frameworks/none/README.md`.
