# managed-config — Enterprise-Managed Authorization — managed-config template (access pattern)

A wannier cell carrying the **lab-shaped managed-config
pattern** as a template entry: access (members, roles, grants)
is described as data in one reviewed place, validated before
anything is applied, and changed through a **plan** (a pure
diff) that a separate reviewed act applies — the shape
modelcontextprotocol/access runs for the MCP project's own
GitHub/Workspace/Discord access, and the testable core of
Enterprise-Managed Authorization
(`io.modelcontextprotocol/enterprise-managed-authorization`,
Stable in ext-auth; estate verdict DEFER, Owner ruling
2026-12-09 20:40 PT, revisit trigger = the multi-site remote
management work — "managing 5 remote sites with computers").

**Named remainder:** the EMA lab build is a separate lane
still in flight. This entry is built from the access repo +
the audit; **reconciliation against the landed lab is a named
remainder**, to be recorded against this entry when the lab
lands.

- **Taxonomy:** language `rust` · framework `access` ·
  use-case `managed-config` (PLAN vocabulary: MCP extension family).
- **Render address:**
  `wannier copy <wannier-repo>//cells/rust/templates/access/managed-config <dst> [--ref <ref>] [--data k=v]... [--defaults]`
- **Pins:** std-only Rust core; permission vocabulary pinned to pull < triage < push < maintain < admin.
- **Source of record:** modelcontextprotocol/access @ `82051a59aa838ecb575a26440353bbeeac56b913` (**no LICENSE file in that tree** — pattern re-derived from described behaviour only, no code or text taken, read 2026-12-09) + ext-auth EMA (MIT) + audit §2/§10.1 item 9.

## Decision tree — is this shape the right tool here?

1. **One operator, one machine, no second human's access to
   manage.** Check: is there an IdP-shaped problem at all? If
   not, EMA's precondition is absent. → **Plain local shape**
   (keys + Tailscale identity), and this cell stays a lab
   pattern.
2. **Several sites / people whose access must be described
   once, reviewed, and applied uniformly** (the Owner's
   5-remote-sites management plan). → **This cell's pattern**:
   config-as-data → validate → plan → reviewed apply.
3. **You need the full EMA wire flow today** (IdP → ID-JAG →
   MCP AS exchange). → **Not in this cell**: the estate has no
   IdP; the wire flow is the deferred half, revisited when the
   IdP context exists.

**Recommendation:** Adopt the managed-config discipline now as the lab pattern; defer the EMA wire adoption until an enterprise IdP context exists (the ruled position).

## Comparison harness (Owner addendum, 2026-12-09 21:07 PT)

"If it makes sense to change tool calls to extensions/tasks/etc
with the MCP app please trial and compare first." Every entry in
this family ships the comparison harness shape: the payload's
`tests/comparison.rs` runs **the same workload** through the
plain tool-call shape and through this entry's extension shape,
and records the comparison table (correctness, latency /
round-trips, client-visible behaviour, failure modes) — the
filled table for this entry is `docs/COMPARISON.md`.
**Extension adoption is additive by default;** converting an
existing tool call into an extension mechanism happens only
where a recorded comparison favours it. The harness is part of
the gate battery below, not an optional extra.

## Gates (template-done, CELL-SHAPE §7 + TEMPLATE-STANDARD §3)

1. Renders via `wannier copy` with `--defaults` and with a named
   `--data` set; `wannier verify` on a render exits 0.
2. The rendered project builds green and `cargo test` passes —
   unit tests split validation / adversarial, plus the
   comparison-harness test (`tests/comparison.rs`).
3. Clippy `-D warnings` and `cargo fmt --check` pass on the render.
4. Rendered LICENSE passes the TEMPLATE-STANDARD checksum gate
   (canonical Apache-2.0 sha256
   `76f610361c92a105857f055f0e6d79fea5b532ac097b03b81e4694a3775feb4b`
   modulo the appendix copyright line, holder `Qompass AI`);
   the payload README carries the Variant B header kit.
5. Every `docs/snippets/` file compiles with `rustc` against the
   payload's language pins.
6. Conformance mapping: no conformance scenario exists for EMA (the conformance requirements sets deliberately cover no authorization-server scenarios, @ 96a6f94) — the payload's validate/plan battery is the gate, mapped to core `server-initialize` for the serving shape.
7. Docs pack complete: this README (decision tree above),
   `docs/ARCHITECTURE.md` (Mermaid), `docs/SNIPPETS.md`,
   `docs/LINKS.md` (dated evidence), `docs/COMPARISON.md`, and
   the `frameworks/` entry.

## Publish cues

Dry-run only (wannier never publishes): `cargo publish --dry-run`.

## Named remainder

- **Reconciliation against the landed EMA lab** (separate lane,
  in flight at this entry's landing, 2026-12-09): when the lab
  build lands, its record is read against this entry and any
  divergence is recorded here under rule 13 (struck through,
  dated, pointing at the correcting evidence) — not silently
  harmonised.
