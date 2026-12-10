# Links — Go (plain standard library)

Official sources first. Currency evidence checked against primary
sources on **2026-12-09**. This cell's "framework" is the Go
standard library itself, so the links are the language's own.

## Official

- Documentation: https://go.dev/doc/
- `net/http` package reference: https://pkg.go.dev/net/http
- `log/slog` package reference: https://pkg.go.dev/log/slog
- Language / downloads: https://go.dev/dl/
- Repository: https://github.com/golang/go
- Changelog / release history: https://go.dev/doc/devel/release
- Community / support: https://go.dev/community (mailing lists,
  forum, Slack)

## Currency evidence (2026-12-09)

- Latest release: **go1.27.5**, released **2026-12-08** — the
  go.dev release history and the toolchain installed on primo
  (`go version` → `go1.27.5-X:nodwarf5 linux/amd64` (primo's build of the 1.27.5 release), verified firsthand
  2026-12-09) agree. Passes the 12-month release-recency check;
  1.27 is a supported line (the two newest lines receive fixes).
- Default-branch activity: the Go repository is continuously
  active (daily commits toward go1.28) — passes the 6-month
  activity check.
- Death flags: none — no deprecation or EOL notice for the 1.27
  line (checked 2026-12-09).
- Governance: the Go team at Google with an open contributor
  process — https://go.dev/doc/contribute

## Estate exemplars (codification sources)

- rose server (`qompassai/rose`, Go module on go 1.27) and beacon —
  the shipping estate services this cell codifies; see
  `cells/go/template/frameworks/none/README.md`.
- Estate lint shape: the folded Go base cell's golangci starter
  (`cells/go/template/template/.opencode/skills/go-template/assets/golangci-starter.yml`)
  — govet, gofmt, ineffassign, staticcheck, unused; this cell's
  `.golangci.yml` carries that set plus errcheck and gosec.
