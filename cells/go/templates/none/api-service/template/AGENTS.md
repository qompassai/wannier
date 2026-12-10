# AGENTS.md

Agent configuration for this project (rendered from the wannier
`api-service` plain-Go cell).

- **Stack:** Go 1.27.5, standard library only. `go.mod` requires no
  third-party module; adding one is a deliberate act that must be
  justified in the commit that adds it — the estate shape for API
  services (rose server, beacon) is plain `net/http`.
- **Layout:** everything lives in `package main` under
  `cmd/server/` — `main.go` (lifecycle + graceful shutdown),
  `config.go` (environment config, explicit defaults),
  `handlers.go` (routes + JSON contract), `store.go` (bounded
  in-memory store), `middleware.go` (slog request logging).
- **Gates before claiming done:** `gofmt -l .` empty,
  `go vet ./...`, `staticcheck ./...`, `golangci-lint run`,
  `go test ./...` — all green. Tests split validation
  (`handlers_test.go`) / adversarial (`adversarial_test.go`); keep
  that split when adding tests.
- **Style:** Tiger Style Go — named bounds for every limit (no magic
  numbers in handlers), errors wrapped or sentinel-compared, fail
  closed on malformed input, one writer for JSON responses
  (`writeJSON`). No global mutable state beyond the `Store`.
- **Dev environment:** `flake.nix` (Go 1.27.5 + staticcheck +
  golangci-lint) or any Go 1.27.5 toolchain.
