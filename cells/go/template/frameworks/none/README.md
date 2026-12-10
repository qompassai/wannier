# none (plain stdlib) — Go

- **Verdict:** CURRENT (2026-12-09) — "none" is a deliberate estate
  position, not an absence: for Go API services the estate commits
  to the standard library and to no third-party web framework.
- **What it is:** Go's standard library used as the whole stack —
  `net/http` (method-and-pattern ServeMux routing, Go 1.22+),
  `encoding/json`, `log/slog` structured logging, `context`-based
  graceful shutdown. There is no framework to version, vendor, or
  audit beyond the Go toolchain itself.
- **Use-case fit:** The right tool for estate HTTP API services —
  small resource surfaces, JSON in and out, operability via logs
  and a health endpoint — where a hermetic build and a one-toolchain
  supply chain outweigh a middleware ecosystem. Not the right tool
  for contract-first cross-language APIs (use the gRPC + Buf cell),
  for MCP servers (use rmcp, the estate MCP standard), or when a
  named third-party middleware is genuinely required today
  (adopting Chi/Gin/Echo-class frameworks is a deliberate, recorded
  act — the follow-on census row 35 keeps all six at Tier 3,
  build-on-need).
- **Wannier cell:** `cells/go/templates/none/api-service` in
  qompassai/wannier — stdlib-only API service, Go 1.27.5 pin,
  validation + adversarial httptest suites, strict vet /
  staticcheck / golangci-lint gates, gated snippets.
- **Estate exemplars:** rose server and beacon, the shipping Go
  services this shape is codified from (follow-on census row 13,
  Tier 1).

## Maintenance evidence (checked 2026-12-09)

- Latest release: go1.27.5, released 2026-12-08 —
  https://go.dev/doc/devel/release — and the toolchain installed
  on primo agrees (`go version` → `go1.27.5-X:nodwarf5 linux/amd64` (primo's build of the 1.27.5 release),
  verified firsthand 2026-12-09). Passes the 12-month
  release-recency check; the 1.27 line is supported.
- Default-branch activity: the Go repository is continuously
  active toward go1.28 — https://github.com/golang/go/commits —
  passes the 6-month activity check.
- Death flags: none found — no deprecation / EOL notice for the
  1.27 line or for `net/http` / `log/slog` (2026-12-09).
- Governance: the Go team at Google with an open contributor
  process — https://go.dev/doc/contribute

## Links

- Official documentation: https://go.dev/doc/
- Reference / API: https://pkg.go.dev/net/http ·
  https://pkg.go.dev/log/slog
- Repository: https://github.com/golang/go
- Changelog / releases: https://go.dev/doc/devel/release
- Community / support: https://go.dev/community
