# Rules — contract discipline for this cell

The docs pack's normative content, in the estate's rule format
(TEMPLATE-STANDARD §6): small, individually-referenced,
severity-tagged entries. Cite a rule by its id (`contract-evolve-002`)
in reviews and commit messages. The snippet gate enforces the
machine-checkable half of these rules; review enforces the rest.

## contract-shape-001 — One versioned package per contract surface
**Severity:** high
A contract lives in exactly one package whose suffix is its major
version (`example.core.v1`). The package directory matches the
package name, and the package is never renamed in place — a new
major version is a new package beside the old one.
*Check:* `buf lint` (PACKAGE_VERSION_SUFFIX, PACKAGE_DIRECTORY_MATCH).
*Snippet:* `snippets/hello_contract.proto`.

## contract-shape-002 — Field numbers are allocated, never recycled
**Severity:** critical
A published field number keeps its meaning forever. New fields take
the next free number; numbers 1–15 (one wire byte) go to fields that
are usually present. No tool flags a recycled number reliably — this
rule is enforced by the breaking gate plus review.
*Check:* `buf breaking` + diff review of every `.proto` change.

## contract-evolve-001 — Additive change stays in the package
**Severity:** high
New fields (fresh numbers), new rpcs, new messages, new enum values
land in the existing package. If `buf breaking` (FILE rules) passes,
the change is additive by definition and needs no version bump.
*Snippet:* `snippets/additive_change.proto`.

## contract-evolve-002 — Removal means reserve, in the same change
**Severity:** critical
Deleting a field adds its number to a `reserved` range and its name
to a `reserved "..."` list in the same commit, after at least one
release carrying `option deprecated = true`. A removal without the
reservation is a defect, even if the breaking gate is waived.
*Snippet:* `snippets/reserved_fields.proto`.

## contract-evolve-003 — Incompatible change means a new version package
**Severity:** critical
Retyping a field, changing its semantics, or tightening a validation
contract incompatibly ships as `…v2` beside `…v1`. Servers implement
both packages until consumers migrate; v1 is then deprecated as a
whole package, never edited into v2's shape.
*Snippet:* `snippets/next_version.proto`.

## contract-evolve-004 — Unpublished surfaces may be fixed in place
**Severity:** medium
Before the first release tag, and only then, a breaking fix in place
is permitted: no consumer can hold bytes from an unpublished
contract. The check is objective — no tag, no Buf module digest, no
named consumer. After any of the three exists, rules 001–003 apply
without exception.

## contract-serve-001 — Servers embed Unimplemented and validate at the boundary
**Severity:** high
A server implementation embeds the generated
`Unimplemented*Server`, validates every documented bound at the
handler (named constants, not literals), and answers violations
with `codes.InvalidArgument`. Internal failures are
`codes.Internal` with no internal detail on the wire.
*Snippet:* `snippets/server-impl.go`; payload: `internal/core/server.go`.

## contract-serve-002 — Every client call carries a deadline and an identity check
**Severity:** medium
Client code derives a bounded child context per call (never the
raw parent), wraps errors with the operation name, and — where the
contract offers an identity field — asserts it on the first
response, so a version-package mix-up fails at the call, not at the
first corrupt payload.
*Snippet:* `snippets/client-call.go`; payload: `cmd/contractcheck/main.go`.

## contract-tool-001 — Generation is pinned, local, and reproducible
**Severity:** high
Code generation uses local plugins pinned in `go.mod` (tool
directives), built by `scripts/gen.sh`. Generated code is never
committed and never hand-edited; a diff in `gen/` after regeneration
means the `.proto` or a pin moved — find out which before proceeding.
Remote plugins and `@latest` installs are prohibited in CI.

## contract-tool-002 — The Buf gates are the contract's CI
**Severity:** high
Every change runs `buf lint` (STANDARD), `buf build`, and
`buf breaking` (FILE) against the base branch. A red breaking gate
is not overridden by editing the rule set; the only legitimate
responses are rule contract-evolve-001 (make it additive),
contract-evolve-003 (new package), or contract-evolve-004 (prove it
unpublished).
