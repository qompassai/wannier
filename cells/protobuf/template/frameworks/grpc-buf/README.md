# gRPC + Buf — Protobuf

- **Verdict:** CURRENT (2026-12-09)
- **What it is:** The estate's Protobuf contract toolchain, in two
  parts. **gRPC** is the CNCF RPC framework over HTTP/2 + Protocol
  Buffers — services are defined in `.proto` and generated per
  language; this entry documents the Go implementation (grpc-go),
  the estate's gRPC-primary language. **Buf** is the schema
  toolchain around the same `.proto` files: compiler, linter,
  breaking-change detector, formatter, and code generation
  (`buf build/lint/breaking/format/generate`). Under both sits
  **protoc** / the Protocol Buffers substrate (protocolbuffers/protobuf).
- **Use-case fit:** The right tool wherever the estate defines or
  consumes a service contract: the rose protocol programme's
  `rose.core.v1` surface is the exemplar (gRPC-primary by Owner
  ruling), and Buf is how such a contract is linted, evolved, and
  generated without breaking consumers. Not a fit for
  browser-direct calls without gRPC-Web/Connect, or for a plain
  REST audience.
- **Wannier cell:** `cells/protobuf/templates/grpc-buf/contract`
  in qompassai/wannier — a versioned `*.core.v1`-style contract
  package with Buf lint/breaking/generation, pinned Go code
  generation, a bufconn-tested implementation, and a rule-format
  docs pack covering contract evolution.
- **Why one combined entry:** the cell's framework slug is the
  single toolchain `grpc-buf` — the runtime and the schema tool
  are adopted, pinned, and gated together, and CELL-SHAPE §5.4
  keys the entry to the cell's framework. The 2026-11-29 research
  set keeps separate per-tool files (`buf.md`, `grpc.md`,
  `protobuf.md`); this entry refreshes and consolidates their
  evidence rather than duplicating it.
- **STACK-FIT:** no cell in STACK-FIT (the rose gRPC-primary
  ruling is recorded in the rose programme records, not as a
  STACK-FIT cell).

## Maintenance evidence (checked 2026-12-09)

- **Buf:** latest release v1.76.0, 2026-12-03 (v1.75.0 2026-10-21,
  v1.74.0 2026-10-14 — monthly cadence) —
  https://github.com/bufbuild/buf/releases — passes the 12-month
  release-recency and 6-month activity checks.
- **gRPC-Go:** latest stable release v1.85.1 (v1.85.0 2026-10-27) —
  Go module proxy version list for `google.golang.org/grpc`,
  queried 2026-12-09; only `-dev` pre-releases sit above it —
  passes both checks.
- **Protocol Buffers:** latest stable protoc v36.2, 2026-09-17;
  v37.0 exists only as release candidates (through v37.0-rc3,
  2026-11-12) — https://github.com/protocolbuffers/protobuf/releases
  — passes both checks. Go runtime `google.golang.org/protobuf`
  latest stable v1.36.12; `protoc-gen-go-grpc` latest stable
  v1.6.2 (module proxy, 2026-12-09).
- Death flags: none found for any of the three — no archived
  repository, deprecation, or EOL notice (checked 2026-12-09).
- Governance: Buf — Buf Technologies, Inc. (bufbuild
  organisation); gRPC — the gRPC project, a CNCF graduated
  project originated by Google; Protocol Buffers — Google
  (protocolbuffers organisation).

## Links

- Buf documentation: https://buf.build/docs/
- Buf repository: https://github.com/bufbuild/buf
- gRPC documentation: https://grpc.io/docs/
- gRPC-Go reference: https://pkg.go.dev/google.golang.org/grpc
- gRPC-Go repository: https://github.com/grpc/grpc-go
- Protocol Buffers documentation: https://protobuf.com/docs
- Protocol Buffers repository: https://github.com/protocolbuffers/protobuf
- Community / support: https://grpc.io/community/ ·
  https://github.com/bufbuild/buf/issues
