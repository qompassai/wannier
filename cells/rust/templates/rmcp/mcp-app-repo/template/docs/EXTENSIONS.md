# Extensions — what this server wires, names, and declines

This server's extension map, in the MCP Repo Checklist's
terms. Extensions are negotiated capabilities layered
**beside** the core surface, never steps in a pipeline: a
client that negotiates nothing still gets the complete core
behaviour. Each entry states its lifecycle status as the
specification itself gives it, what this server does with
it, and — where the answer is "nothing" — the reason, so
nobody mistakes silence for the extension not existing.

## Wired here

- **MCP Apps** (`io.modelcontextprotocol/ui`, SEP-1865,
  Stable 2026-01-26): advertised with the Apps HTML MIME
  type; the dashboard is served as a `ui://` resource over
  the ordinary resources methods. Degradation: a client
  that does not declare the extension receives the tool's
  complete text result — the App is an enhancement, never
  the only path to the data. The two-session proof in
  `tests/apps.rs` is the gate.
- **MCP Tasks** (`io.modelcontextprotocol/tasks`,
  SEP-2663, Stable 2026-07-28): advertised; the lifecycle
  (`tasks/get`, `tasks/update`, `tasks/cancel`) is served
  from rmcp's `TaskManager`. Adoption is per-tool behind
  the fit test and a recorded comparison — the shipped
  policy augments no tool. Doctrine: `docs/TASKS.md`.
- **Prompts** (a core primitive, not an extension): the
  capabilities enable prompts and the handler serves
  `prompts/list` / `prompts/get`; the era guard forwards
  both. The one shipped prompt, `summarize_dashboard`, is
  a summary request over the document `dashboard_data`
  serves — an enhancement in the Apps sense, never the
  only path to the data.

## Skills over MCP — fit test run, verdict: no fit

SEP-2640 (Final SEP, extension at Beta lifecycle stage):
skills as resources under `skill://` URIs, enumeration via
`skills/list` with each skill's frontmatter verbatim, fetch
via `skills/get` with per-file SHA-256 digests in
`sha256:{hex}` form, optional directory reads behind the
`directoryRead` capability, body-first loading as the
consumption contract, and identity as the pair
server-identity + URI — never the URI alone.

The fit test asks three things of a server: a defined skill
set it is the natural home for; consumers that cannot read
its disk tree; a served set that is read-only in shape.
This server fails the first two: it owns no skill corpus,
and its consumers share its disk, where the two slots
(`.agents/skills/`, `.claude/skills/`) already distribute
the repo's skills. **Verdict: no fit — recorded, not
omitted.** The estate's serving server of record is
gunsmith; serving is commissioned for the registry case,
not adopted per-server by momentum.

Two standing facts ride with the verdict:

- **Two doors, one artefact.** The local tree and skills
  over MCP are two doors to the same artefact — a delivery
  route, never a pipeline stage. Served bytes are disk
  bytes, digest-provable.
- **Host consent is the consumption contract** for any
  future consumer of served skills: default deny without an
  explicit runtime declaration; approval bound to the
  identity pair plus the per-file digests; the narrower of
  allowed-tools and host policy governs; fresh consent for
  nested skills. The contract is specified; no host in this
  repo consumes served skills yet, so it binds the first
  future consumer, not this build.

## Named, not built

- **Server Cards** (SEP-2127, Experimental): *note-size
  adoption.* One schema at a well-known location describing
  a **remote** server for pre-connection discovery —
  distinct from `server.json` (install/registry metadata)
  and from the A2A Agent Card (`.well-known/agent-card.json`,
  which this repo ships). This server is stdio-only: it is
  the case cards cover least well, and a card for a server
  with no remote endpoint would invent an endpoint. No card
  is shipped; if this server gains a remote endpoint, the
  card is generated then and this record is updated.
- **Events**: *estate posture — poll mode only.* Event-
  shaped information about this server's state is pulled on
  the client's cadence (re-calling `dashboard_data` returns
  the current document), never pushed as a second channel.
  No Events extension is implemented, and none is adopted
  by being named here.
- **ext-auth**: Enterprise-Managed Authorization and OAuth
  Client Credentials (JWT-assertion form) are Stable
  2026-07-28; the DPoP profile and Workload Identity
  Federation are Experimental. *Nothing taken:* both stable
  forms presuppose an HTTP transport and an authorization
  server; this cell is stdio with neither. Core
  authorization lives in the base specification. When a
  descendant of this template gains a remote transport,
  auth is designed then, against the stable forms — as a
  separate commissioned lane, never bolted on by analogy.
- **Interceptors** (SEP-2624, Experimental): *vocabulary
  only.* A vocabulary for middleware-style interception of
  MCP traffic; its estate neighbour is phlowgard's
  `decide()` shape. This server's era guard is a framing
  and era front door, not an authorization interceptor, and
  is not renamed or re-described as one.
- **Trust and action annotations** (the ex-SEP-1913 /
  SEP-2061 drafts, Experimental): *tracked vocabulary, not
  adopted shapes.* The drafts' `sensitive`/`untrusted`
  result vocabulary and outcome classifiers converge with
  the registry's reserved `verification.tool_classes`; when
  that classifier is built, its output shape is checked
  against the drafts before the estate mints a second
  vocabulary. Separately and already true: this server's
  tools carry the base specification's annotation hints at
  birth (title, read-only, destructive, idempotent,
  open-world) — that is the core surface, not these drafts.
- **Variants** (SEP-2053, Experimental): *track only.* No
  implementations exist anywhere yet; the estate's
  index-first census answers the context-cost problem
  without protocol machinery.

## Adapters at seams

Client configuration is generated from the Agent Card, not
hand-provisioned (estate route D-1606): the card at
`.well-known/agent-card.json` is the adapter's input at the
seam where this repo meets a runtime, and the root
`.mcp.json` in this repo is that same shape for the repo's
own development — its invocation is identical to the
card's. Hand-editing a client config to point at this
server, where a card exists, is the thing the adapter
replaces.

## Packaging note

The payload ships an MCPB `manifest.json` (manifest_version
0.3, binary server type) so this project is bundle-ready:
build the release binary, place it at `server/<binary>`,
and `mcpb pack`. The manifest's tools list is
hand-maintained (`tools_generated: false`) and moves in the
same change as the tool surface.
