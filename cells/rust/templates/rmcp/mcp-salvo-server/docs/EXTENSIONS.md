# Neighbour extensions — what this template names, and what it does not build

Read firsthand 2026-12-09 against the modelcontextprotocol-org
repositories (licences checked per repo before any adaptation;
this page is re-derived notes, not copied text). The Apps entry
builds **only** the Apps surface; the rest of the family is
named here so a rendered project — and the sibling template
entries that follow this one — start from the same map.

- **Tasks** (`io.modelcontextprotocol/tasks`, ext-tasks,
  Apache-2.0; SEP-2663, Final): *wired in this template.* The
  standard shape for a genuinely long-running or
  approval-gated call is a durable task handle
  (`CreateTaskResult`, poll `tasks/get`, `input_required` for
  mid-flight input, cooperative `tasks/cancel`) — not a
  bespoke status tool. This template advertises the extension
  and serves the lifecycle from rmcp's `TaskManager`; its one
  tool is synchronous and short, so the shipped adoption
  policy augments nothing — adoption is per-tool, behind a
  recorded comparison (the payload's `docs/TASKS.md` carries
  the doctrine, including the broker seam). Updated
  2026-12-12: the Owner ruled "wire task support now"
  (Conventions walk, audit §6, overruling the hold-staged
  recommendation); the earlier note here — Tasks unadvertised,
  landing on phlow first — is superseded by that ruling and by
  the fleet rollout order in the wiring record (fathom and
  phlow first, per the planning pass).
- **Server Cards** (ext-server-card, Apache-2.0; SEP-2127):
  *note only.* A card is a static document describing a
  **remote** server for pre-connection discovery; it excludes
  primitives and excludes local/install metadata (that is
  `server.json`'s job — the two are siblings, never substitutes).
  This template HAS a remote endpoint (streamable HTTP on
  Salvo), so the calculus inverts: it ships `server.json`
  and the agent card, and the running server serves the
  card at `/.well-known/agent-card.json` — the discovery
  document is live, not just filed. A rendered project that
  also publishes a static Server Card generates it from the
  same identity record; the two never disagree. Card
  generation is the registry T1 rider's format of record.
- **Skills over MCP** (`io.modelcontextprotocol/skills`,
  ext-skills, Apache-2.0, Beta, SEP-2640): *nothing taken.*
  Skill serving is a delivery layer over a census (estate:
  gunsmith-side, registry T2); a dashboard template has no
  skill corpus to serve. Named here only so nobody mistakes
  this cell's silence for the extension not existing.
- **OAuth Client Credentials / Enterprise-Managed
  Authorization** (ext-auth, MIT): *template layer takes
  nothing.* Both presuppose an HTTP transport and an
  authorization server; this cell HAS the transport and
  still takes nothing: the bearer gate in `src/http.rs` is
  a deployment stub, not an authorization design. The
  estate's OAuth CC capability (JWT-assertion form only) and
  the EMA lab are separate builds (audit §10.1 items 7, 9);
  a rendered project that needs real authorization designs
  it against those builds — never by growing the stub hoop
  by analogy.
- **Tool annotations** (experimental-ext-tool-annotations,
  licence NOASSERTION on the repo — treated as unclear, so
  vocabulary is named, never text adapted): two draft
  identifiers — `io.modelcontextprotocol/trust-annotations`
  (a small `sensitive`/`untrusted` vocabulary on result
  `_meta`, plus an `evidenceRef` pointer to out-of-band
  evidence) and `io.modelcontextprotocol/action-metadata`
  (`inputMetadata`/`returnMetadata`/outcome classifiers incl.
  `requires_review` on tool annotations). **Convergence named:**
  the registry's reserved `verification.tool_classes` (per-tool
  MCP-Top-10 risk classes with a basis line) is the estate's
  per-tool risk surface; when its classifier is built, its
  output shape is checked against `action-metadata`'s
  classifiers before the estate mints its own vocabulary in a
  second place (audit §8). This template annotates nothing
  today: the drafts are Experimental and may disappear.
- **Interceptors** (experimental-ext-interceptors, Apache-2.0,
  SEP-2624): *vocabulary note only.* An interceptor is
  middleware that intercepts/validates/transforms operations
  in the client/server path — which is phlowgard's `decide()`
  shape. That mapping belongs to the phlowgard lane; this
  template's Salvo hoops are a transport front door (bounds,
  CORS, a bearer stub), not an authorization interceptor,
  and are not renamed or re-described as one.
- **Variants** (experimental-ext-variants, Apache-2.0,
  SEP-2053): *track only, nothing adapted* (audit §8 posture).
  The estate's index-first census answers the context-cost
  problem without protocol machinery.
- **MCP Bundles** (mcpb, licence: Apache-2.0 for new
  contributions / existing code MIT — the repo's own dual
  statement): *packaging shape taken, no code.* The payload
  ships a `manifest.json` (manifest_version 0.3, binary server
  type) so a rendered project is bundle-ready: build the
  release binary, place it at `server/<binary>`, and
  `mcpb pack` — the bundle launches the binary, which then
  serves its HTTP endpoint. The manifest's `tools` list is hand-maintained
  (`tools_generated: false`) and must move in the same change
  as the tool surface.
- **Reference servers** (modelcontextprotocol/servers,
  Apache-2.0 for new contributions / existing code MIT):
  *patterns read for shape, no code taken.* Two patterns are
  templated into this cell's payload README: the client-config
  block (`mcpServers` url) as the way a user wires the
  server, and the Inspector as the no-client trial path. The
  Everything server's one-server-many-primitives shape is the
  upstream reference for tools+resources cohabiting; this
  template keeps the estate's narrower one-tool shape.
- **Conformance** (modelcontextprotocol/conformance, licence
  NOASSERTION — unclear; scenarios folded by name and
  re-derived, no code or text copied): the applicable server
  scenarios are mapped into the payload's gate test
  (see `template/tests/http.rs.jinja` header). The runner is
  HTTP-URL based; this HTTP template's wire proof is the
  natural home for the scenarios, folded in by name in the
  test header.
