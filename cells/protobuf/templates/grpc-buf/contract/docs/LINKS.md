# Links — gRPC + Buf (Protobuf contract toolchain)

Official sources first. Currency evidence checked against primary
sources on **2026-12-09**.

## Official

### Buf
- Documentation: https://buf.build/docs/
- CLI reference: https://buf.build/docs/cli/buf/
- Configuration (buf.yaml / buf.gen.yaml v2): https://buf.build/docs/configuration/v2/buf-yaml/
- Lint rules: https://buf.build/docs/lint/rules/
- Breaking rules: https://buf.build/docs/breaking/rules/
- Repository: https://github.com/bufbuild/buf
- Changelog / releases: https://github.com/bufbuild/buf/releases

### gRPC
- Documentation: https://grpc.io/docs/
- Go quickstart: https://grpc.io/docs/languages/go/quickstart/
- Reference / API (grpc-go): https://pkg.go.dev/google.golang.org/grpc
- Repository: https://github.com/grpc/grpc-go (core: https://github.com/grpc/grpc)
- Changelog / releases: https://github.com/grpc/grpc-go/releases
- Community / support: https://grpc.io/community/

### Protocol Buffers (substrate)
- Documentation: https://protobuf.com/docs (also https://protobuf.dev/)
- Language guide (proto3): https://protobuf.dev/programming-guides/proto3/
- Repository: https://github.com/protocolbuffers/protobuf
- Changelog / releases: https://github.com/protocolbuffers/protobuf/releases
- Go runtime / plugins: https://pkg.go.dev/google.golang.org/protobuf

## Currency evidence (2026-12-09)

- **Buf:** latest release **v1.76.0**, 2026-12-03 — the buf
  repository's CHANGELOG and the release record agree (checked
  2026-12-09). The `buf` binary on the estate's build host reports
  `1.76.0`. Monthly release cadence (v1.75.0 2026-10-21, v1.74.0
  2026-10-14). Death flags: none. Governance: Buf Technologies,
  Inc. (bufbuild organisation).
- **gRPC-Go:** latest stable release **v1.85.1** — the Go module
  proxy's version list for `google.golang.org/grpc` (queried
  2026-12-09) tops out at v1.85.1 above v1.85.0 (2026-10-27); only
  `-dev` pre-releases sit above it. Death flags: none. Governance:
  the gRPC project, a CNCF graduated project originated by Google.
- **protobuf-go (runtime + protoc-gen-go):** latest stable
  **v1.36.12** — module proxy version list for
  `google.golang.org/protobuf` (queried 2026-12-09); v1.37.0-rc.1
  is a pre-release and is not pinned.
- **protoc-gen-go-grpc:** latest stable **v1.6.2** — module proxy
  version list for `google.golang.org/grpc/cmd/protoc-gen-go-grpc`
  (queried 2026-12-09).
- **Protocol Buffers / protoc:** latest stable **v36.2**,
  2026-09-17 — release record in the protobuf repository; the
  build host's `protoc --version` reports `libprotoc 36.2`, and
  Buf v1.76.0's built-in Well-Known Types track this line.
  v37.0 exists only as release candidates (through v37.0-rc3,
  2026-11-12) and is not pinned. Death flags: none. Governance:
  Google (protocolbuffers organisation).

## Estate sources

- The exemplar contract surface: the rose protocol programme's
  `rose.core.v1` package (gRPC-primary per Owner ruling) — this
  cell codifies its shape; it does not copy rose's protos.
- Frameworks-research set (2026-11-29): `protobuf/README.md`,
  `buf.md`, `grpc.md`, `protobuf.md` — all three CURRENT at that
  pass; this file refreshes their evidence to the landing date.
