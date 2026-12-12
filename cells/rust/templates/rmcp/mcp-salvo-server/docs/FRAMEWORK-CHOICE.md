# Framework choice — web-facing Rust in the estate

The note agents meet when scaffolding web-facing work. It
exists because the Owner's rule (2026-12-12) is that a framework
choice with two or more good answers is a *surfaced decision*,
not a silent default. This cell (Salvo) is one option among
several; this note is the map.

## The default is no web framework

An MCP server is stdio (the `mcp-app-repo` cell) unless a named
need exists: remote or browser-reachable clients, an HTTP face
for a card/webhook/app surface, WebSocket/SSE interaction, or a
task endpoint a network client must reach. "It might need HTTP
someday" is not a need — the transport is part of the server's
identity record (server.json, agent card) and changing it later
is a deliberate act either way.

## Choose the Salvo cell (`rmcp/mcp-salvo-server`) when …

- the server needs a streamable-HTTP MCP face and the
  batteries-included shape pays: CORS/CSRF/rate-limit/
  compression/session as first-party feature-flagged hoops,
  in-tree OpenAPI generation, rustls + ACME termination in
  process, HTTP/1+2+3, WebSocket and SSE in the same tree;
- the surface is small and agent-built (an MCP HTTP face, an
  agent-card endpoint, a webhook receiver, a small admin/app
  face, a WS/SSE interaction surface) and development speed
  matters more than ecosystem depth;
- the team accepts the recorded limits: Salvo crossed 1.0 in
  November 2026, is largely single-maintainer, moves fast, and
  is pinned exactly (`=1.3.0`) in this cell — a Salvo move is
  a deliberate re-proof, never a drift. Review of record:
  `~/workspace/salvo-templates-20261212/RECORD.md`.

## Choose axum when …

- the work lives inside an existing axum/tower codebase
  (glass's hbbs is the incumbent example) — consistency with
  the surrounding tree beats a second framework;
- the surface is long-lived and public, and framework
  longevity + the deepest middleware ecosystem dominate the
  decision;
- a needed middleware exists only as a tower layer (the tower
  ecosystem is the larger one; Salvo's tower-compat adapter
  covers hosting tower *services* like rmcp's, not the whole
  layer ecosystem).

## Choose the edge (vongola / Pingora) when …

- the need is proxying, TLS policy, or edge routing rather
  than an application face. Applications do not re-implement
  edge concerns; the edge fronts them. (CORS design at the
  edge is its own ruling — an app cell's CORS hoop is the
  app-layer shape, not a pre-emption of it.)

## Actix (and any other framework) …

… is not an estate incumbent. Reaching for it is a
new-framework decision of the same class Salvo was: it gets a
review, a spike, and an Owner ruling — it is never a default an
agent picks alone.

## The surfacing rule

When two or more of the above genuinely fit, the agent
scaffolding the work stops and surfaces the choice to the
Owner with the criteria that separate them (transport need,
middleware/OpenAPI leverage, surrounding-tree consistency,
dependency weight, TLS/ACME needs, maintenance profile).
When exactly one fits, the agent proceeds and names the
choice and the criterion in its record. Silence in either
direction — defaulting without a fit, or asking when only one
option fits — is the defect this note exists to prevent.
