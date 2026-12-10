# oauth-server — OAuth Client Credentials template — JWT assertion only (ext-auth)

A wannier cell carrying the **client-acquisition +
server-validation wiring** for OAuth Client Credentials
(`io.modelcontextprotocol/oauth-client-credentials`, Stable,
ext-auth) in the **JWT-assertion shape only** (RFC 7523
`private_key_jwt`): the client signs an assertion
(`iss == sub == client_id`, `aud` = the AS issuer identifier
only, lifetime ≤ 300 s, single-use `jti`), obtains a
short-lived access token, and the server validates it per
request against the AS's JWKS. **No client-secret path exists
in this template** — a secret presentation is refused, not
handled. The estate reference build is tonight's OAuth CC
adoption (`~/workspace/oauth-cc-adoption-20261209/`: standalone
AS, hybrid Ed25519 + ML-DSA-65 signatures, 300 s tokens, no
refresh tokens). Phlowgard composition: OAuth answers "may
this client connect" at the edge; `decide()` answers "may this
call run" inside the server — separate, ordered, never merged.

- **Taxonomy:** language `rust` · framework `rmcp` ·
  use-case `oauth-server` (PLAN vocabulary: MCP extension family).
- **Render address:**
  `wannier copy <wannier-repo>//cells/rust/templates/rmcp/oauth-server <dst> [--ref <ref>] [--data k=v]... [--defaults]`
- **Pins:** std-only Rust core with signature verification injected (the estate profile verifies BOTH hybrid signatures); token TTL pinned at 300 s.
- **Source of record:** modelcontextprotocol/ext-auth @ `7b5b697afaf985f029c25b70147c9689d75e0ab6` (MIT — spec facts re-derived, no text/code taken, read 2026-12-09) + the estate OAuth CC build of record (above) + audit §1.

## Decision tree — is this shape the right tool here?

1. **The server is local stdio reached over SSH/Tailscale.**
   Check: is there an HTTP endpoint at all? If not, the
   transport is the trust boundary. → **Plain local shape**;
   OAuth buys nothing.
2. **The server is served over remote HTTP** (or is being built
   ahead of that day, per the build-ahead doctrine). →
   **This cell**, JWT-assertion form only.
3. **A design proposes a shared client secret.** → **Refused
   shape.** Long-lived secrets in files contradict the estate's
   deliberate-hardening posture; the docs recommend assertions
   and so does this template — there is no secret code path.

**Recommendation:** JWT-assertion OAuth at the HTTP edge only, built ahead of the first remote endpoint (Owner ruling 2026-12-09 20:38 PT); stdio members keep the plain shape.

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
6. Conformance mapping: `auth/basic-metadata-var1` + `auth/basic-dcr` client scenarios and the server auth scenarios (conformance @ 96a6f94) named as the mapping targets; the payload battery is the estate oauthcc battery's shape (forged/expired/wrong-audience/replayed assertions, secret presentation) in miniature.
7. Docs pack complete: this README (decision tree above),
   `docs/ARCHITECTURE.md` (Mermaid), `docs/SNIPPETS.md`,
   `docs/LINKS.md` (dated evidence), `docs/COMPARISON.md`, and
   the `frameworks/` entry.

## Publish cues

Dry-run only (wannier never publishes): `cargo publish --dry-run`.

## Experimental-domain notes (track-only, no templates)

- **Interceptors** (experimental-ext-interceptors @
  `b488d14e34564dbe4e325632bd73d5f29b25af78`, Apache-2.0,
  SEP-2624, read 2026-12-09): an authorisation interceptor is
  exactly the seam this cell documents — OAuth validation at
  the edge, phlowgard's `decide()` inside. If interceptors
  reach Beta, that seam is the estate's candidate mapping.
  Nothing built.
