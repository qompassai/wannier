# The contract package

`example/core/v1/contract.proto` is the whole contract surface of
this project: one versioned package (`example.core.v1`), one service
(`CoreService`), four messages. It is shaped after the estate's
`rose.core.v1` surface.

## Field-number discipline

Field numbers are the wire contract. Once a number is published it
is **never** reused, renumbered, or retyped — not even after the
field is deleted. The rules, in order:

1. **Allocate sequentially, never recycle.** New fields take the
   next free number. Numbers 1–15 cost one byte on the wire; spend
   them on fields that are always or often present.
2. **Reserve on removal.** Deleting a field means adding its number
   to a `reserved` range AND its name to a `reserved "..."` list in
   the same change (see `GetInfoResponse`, which reserves the
   draft-era numbers 4 and 9–11 at first publication). Buf's lint
   does not check this for you — code review and the breaking gate
   do.
3. **Additive is the default evolution.** A new field with a fresh
   number, a new rpc, a new message, a new enum value: all safe,
   all land in the same package. `buf breaking` (FILE rules) must
   stay green.
4. **Incompatible change = new version package.** If a field's
   meaning or type must change incompatibly, copy the package to
   `example.core.v2`, change it there, and serve both packages
   until consumers migrate. Never edit v1 into v2's semantics.
5. **Deprecate before you remove.** Mark the field
   `option deprecated = true`, ship at least one release, then
   remove + reserve.

## Tooling

- `buf.yaml` — module layout (this directory is the module root's
  `proto/` path), lint rule set `STANDARD`, breaking rule set `FILE`.
- `buf.gen.yaml` — Go code generation with the local
  `protoc-gen-go` / `protoc-gen-go-grpc` plugins, pinned through
  `go.mod` (see `scripts/gen.sh`).
- `buf lint` and `buf build` run in CI on every change;
  `buf breaking` runs against the PR base branch.
