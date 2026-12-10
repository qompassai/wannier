# contract — Protobuf × gRPC + Buf framework template

A wannier cell that renders a versioned Protobuf **contract
surface**: a minimal-but-real `*.core.v1`-style package (one service,
four messages) in the shape of the estate's `rose.core.v1` contract,
managed with Buf (lint, breaking-change detection, generation) and
generating Go stubs — rose's gRPC-primary language — that compile
and are exercised by a bufconn-tested server and smoke binary. The
cell is a contract, not an application: the `.proto` is the product.

- **Taxonomy:** language `protobuf` · framework `grpc-buf` ·
  use-case `contract` (PLAN vocabulary: `api-service`).
- **Render address:**
  `wannier copy <wannier-repo>//cells/protobuf/templates/grpc-buf/contract <dst> [--ref <ref>] [--data k=v]... [--defaults]`
- **Pins (primary sources, checked 2026-12-09):** Buf 1.76.0
  (2026-12-03), protoc 36.2 (2026-09-17), `google.golang.org/grpc`
  v1.85.1, `google.golang.org/protobuf` v1.36.12,
  `protoc-gen-go-grpc` v1.6.2, Go toolchain 1.27 (module floor
  `go 1.24.0`).

## Decision tree — how does this contract change ship?

Work the branches in order against the change you are proposing;
each condition is checkable before you write code. (The normative
form of these branches is `docs/RULES.md`.)

1. **The change is purely additive** — a new field with a fresh
   number, a new rpc, a new message, a new enum value. Check: run
   `buf breaking` against the base branch; green is the definition
   of additive. → **Ship it in this package** (rule
   contract-evolve-001). This is the default route; most changes
   land here.
2. **You are removing or renaming a field.** Check: has the field
   shipped in a release, and has it carried
   `option deprecated = true` for at least one release? If not,
   deprecate first. → **Remove + reserve the number and the name in
   the same change** (rule contract-evolve-002); never reuse either.
3. **The change alters a field's type or meaning, or tightens a
   validation contract incompatibly.** Check: would a consumer
   built against the current package misread bytes written under
   the proposed one? If yes, it is incompatible by definition. →
   **New version package** (`example.core.v2`) served beside v1
   until consumers migrate (rule contract-evolve-003). Do not edit
   v1 into the new shape.
4. **The surface has never been published** — no release tag, no
   Buf module digest, no named consumer. Check: all three, by
   name. → **Fix in place** is permitted this once (rule
   contract-evolve-004); after any of the three exists, branches
   1–3 govern without exception.
5. **The change is documentation, comments, or formatting only.**
   Check: `buf build` output (the descriptor) is unchanged. →
   **Ship it**; run `buf format` and note that no consumer action
   is needed.
6. **The audience cannot use gRPC at all** — browser-direct calls
   or a public REST audience. Check: name the consumer and its
   transport constraint. → **Not this cell**: keep the same
   `.proto` discipline and serve it through Connect / gRPC-Web
   (browser) or a REST/JSON surface; the contract-evolution rules
   above still apply to the shared package.

**Recommendation:** default to branch 1 — additive change in the
existing package, gated by `buf breaking`. Escalate to branch 3
only when the incompatibility check in branch 3 actually fires;
a version package is a multi-release commitment (dual serving,
consumer migration, whole-package deprecation), not a shortcut
around designing the additive form.

## Gates (evidence of record, 2026-12-09)

1. Renders via `wannier copy` with `--defaults` and with a named
   `--data` set; both renders pass `buf lint` + `buf build` +
   generated-code compilation (`scripts/gen.sh`, `go vet ./...`).
2. In each render: `go test ./...` passes (validation + adversarial
   halves) and `go run ./cmd/contractcheck` prints
   `contractcheck: PASS` — a bufconn (in-memory) smoke; no port,
   no network listener, no real deployment claimed.
3. `buf breaking` exercised both ways on a scratch copy: an
   additive change passes (exit 0); a field renumber fails
   (exit non-zero, FILE_FIELD_* finding reported).
4. `wannier verify` on a render exits 0.
5. Snippet gate: every `docs/snippets/` file passes — proto
   snippets via `buf build` + `buf lint` in a scratch module under
   the payload's config; Go snippets compiled inside the render
   after generation (mechanism stated in `docs/SNIPPETS.md`).
6. Rendered LICENSE passes the TEMPLATE-STANDARD checksum gate
   (byte-identical to the estate canonical Apache-2.0 text, whose
   appendix holder is already `Copyright 2026 Qompass AI`; the MIT
   render matches the canonical MIT text modulo its copyright line).

## Publish cues

Dry-run only (wannier never publishes): `buf push --dry-run`
(Buf Schema Registry route); consumers otherwise pin the repo tag
through Go modules.

## Docs pack

- `docs/ARCHITECTURE.md` — contract/generation/implementation
  structure and the CI breaking flow (Mermaid).
- `docs/RULES.md` — the contract discipline as individually
  referenced, severity-tagged rules (TEMPLATE-STANDARD §6 format).
- `docs/SNIPPETS.md` + `docs/snippets/` — gated fragments: hello
  contract, additive change, reserved fields, new version package,
  server implementation, client call.
- `docs/LINKS.md` — official links with dated currency evidence.
- Framework entry: `cells/protobuf/template/frameworks/grpc-buf/README.md`
  (one combined gRPC + Buf entry — see that file for why).
- Payload contract notes: `template/proto/README.md` (field-number
  and reserved-field discipline, rendered into every project).
